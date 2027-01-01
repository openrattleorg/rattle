// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The parser (spec §2.3, grammar in Appendix A): hand-written recursive descent over the
//! laid-out token stream. It knows every keyword-headed form, all bracketing and binding
//! structure, and nothing about operators: between structure tokens it collects *application
//! sequences* of items for fixity resolution to shape later. Bracket groups are classified by
//! the punctuation at their top level (`,` makes a tuple; `=` a cofibration; `↦` a
//! system; `:` a binder; square brackets that are neither system nor cofibration hold a list), read from a table built in one pass per outermost group, which is
//! what keeps the descent deterministic without backtracking and linear in the file. The first
//! error stops the file (§1.2: layout makes recovery unreliable).

use crate::cst::*;
use crate::error::{SyntaxError, SyntaxErrorKind};
use crate::habits::Slip;
use crate::matter::parse::{
    AfterTheLastStatement, BarGroup, Finding, MarksBefore, Note, NumeralReadAs, Wanted,
};
use crate::message::Place;
use crate::token::{
    Rw, TokIx, TokKind, Tokens, bad_part_near, looks_tight_bracket, may_hold_a_closer, segments,
};
use antt_terms::StackBudget;

mod found;
pub(crate) mod use_tree;
pub(crate) use found::{note_in_words, noting, quoted, token_of};

type PResult<T> = Result<T, SyntaxError>;

/// Parse a laid-out file. `stack` is the budget of the calling thread
/// (`antt_terms::with_large_stack` hands it to the session): the descent is as deep as the
/// program's nesting and is probed against it, so that text nested deeper than the thread can
/// follow is refused with a located `ResourceLimit` error rather than overflowing the stack —
/// `StackBudget::UNLIMITED` (tests on threads of unknown size) probes nothing.
pub fn parse(src: &str, toks: &Tokens, stack: StackBudget) -> PResult<Cst> {
    let mut p = Parser {
        src,
        toks,
        pos: 0,
        base: 0,
        tail_end: usize::MAX,
        groups: vec![None; toks.len()],
        cst: Cst::default(),
        stack,
        header: true,
        applied: None,
        blocks: Default::default(),
        open_blocks: 0,
        sections: (0, false),
    };
    p.file()?;
    if !p.blocks.is_empty() || p.sections.1 {
        (toks.in_blocks).get_or_init(|| p.cst.declared_in_blocks(src, toks).into());
    }
    Ok(p.cst)
}

/// Parse one term: `toks` is what [`crate::token::lex_stretch`] made of the stretch of `src` that
/// holds it, laid out ([`crate::layout::layout_term`]), and the term is all there is in it. The
/// tree names token `k` of `toks` as `base + k`: the number it has once `toks` is added to the stream
/// that the stretch was cut from ([`Tokens::grow`]).
pub(crate) fn parse_term(
    src: &str,
    toks: &Tokens,
    base: u32,
    stack: StackBudget,
) -> PResult<(Cst, ExprId)> {
    let mut p = Parser {
        src,
        toks,
        pos: 0,
        base,
        tail_end: usize::MAX,
        groups: vec![None; toks.len()],
        cst: Cst::default(),
        stack,
        header: false,
        applied: None,
        blocks: Default::default(),
        open_blocks: 0,
        sections: (0, false),
    };
    if p.at(TokKind::Eof) {
        return Err(p.expected(Wanted::ATerm));
    }
    let e = p.expr()?;
    if !p.at(TokKind::Eof) {
        return Err(p.expected(Wanted::EndOfTheTerm));
    }
    Ok((p.cst, e))
}

/// Parse the tree of one `use` line, what a file writes behind the word `use`: `toks` is what [`crate::token::lex_use_tree`] made of the stretch of `src` that holds it, and it is
/// all there is in it. The tree's token numbers are places in `toks`. (The stretch holds no `use` token, so `UseDecl::kw` is the tree's first token.)
pub(crate) fn parse_use_tree(src: &str, toks: &Tokens, stack: StackBudget) -> PResult<UseDecl> {
    let mut p = Parser {
        src,
        toks,
        pos: 0,
        base: 0,
        tail_end: usize::MAX,
        groups: vec![None; toks.len()],
        cst: Cst::default(),
        stack,
        header: false,
        applied: None,
        blocks: Default::default(),
        open_blocks: 0,
        sections: (0, false),
    };
    p.probe()?;
    // TODO: levels for a module in a host's text, whose level parameters have no name here
    if p.at(TokKind::LParen) {
        return Err(p.expected(Wanted::APath));
    }
    let use_tree::Read { tree, below, from } = use_tree::read(&mut p, false)?;
    if !p.at(TokKind::Eof) {
        return Err(p.expected(Wanted::EndOfTheUseLine));
    }
    Ok(UseDecl {
        kw: tree.span_tokens().0,
        tree,
        below,
        applied: None,
        in_the_body: false,
        from,
    })
}

/// Parse one whole import line with no marks: `toks` is what [`crate::token::lex_import_line`] made of it. The line is the tree's one declaration.
pub(crate) fn parse_import_line(src: &str, toks: &Tokens, stack: StackBudget) -> PResult<Cst> {
    let mut p = Parser {
        src,
        toks,
        pos: 0,
        base: 0,
        tail_end: usize::MAX,
        groups: vec![None; toks.len()],
        cst: Cst::default(),
        stack,
        header: true,
        applied: None,
        blocks: Default::default(),
        open_blocks: 0,
        sections: (0, false),
    };
    p.probe()?;
    if !p.at_rw(Rw::Use) && !p.at_rw(Rw::From) {
        return Err(p.expected(Wanted::FirstWordOfAnImportLine));
    }
    let line = p.use_decl()?;
    if !p.at(TokKind::Eof) {
        return Err(p.expected(Wanted::EndOfTheUseLine));
    }
    p.cst.push_decl(Decl::Use(line));
    Ok(p.cst)
}

/// Whether the name at place `at` begins `pattern abbrev` or `pattern unfoldable abbrev`. No other declaration begins so.
pub(crate) fn is_the_mark_pattern(src: &str, toks: &Tokens, at: usize) -> bool {
    let kind = |at: usize| toks.toks[at].kind;
    let next = at + 1 + usize::from(kind(at + 1) == TokKind::Rw(Rw::Unfoldable));
    kind(next) == TokKind::Rw(Rw::Abbreviation) && toks.written(src, TokIx(at as u32)) == "pattern"
}

/// Whether the name at place `at` is the mark `instance`: it begins a declaration, and another mark or a signature follows; or it stands between `let` and a pattern. Nothing else reads so.
pub(crate) fn is_the_mark_instance(src: &str, toks: &Tokens, at: usize) -> bool {
    let kind = |at: usize| toks.toks[at].kind;
    if at == 0 || toks.written(src, TokIx(at as u32)) != "instance" {
        return false;
    }
    match (kind(at - 1), kind(at + 1)) {
        (TokKind::Rw(Rw::Let), next) => !matches!(next, TokKind::Rw(Rw::Eq | Rw::Colon)),
        (before, TokKind::Rw(word)) => begins_after(before) && word.is_a_mark(),
        (before, TokKind::Name) if is_the_mark_pattern(src, toks, at + 1) => begins_after(before),
        (before, TokKind::Name) if begins_after(before) => {
            let ends = |k: TokKind| {
                use TokKind::{Eof, RBrace, VClose, VSep};
                matches!(
                    k,
                    RBrace | VSep | VClose | Eof | TokKind::Rw(Rw::Colon | Rw::Eq)
                )
            };
            let levels = (kind(at + 2) == TokKind::LBrace)
                .then(|| (at + 3..).find(|j| ends(kind(*j))))
                .flatten()
                .filter(|close| kind(*close) == TokKind::RBrace);
            kind(levels.map_or(at + 2, |close| close + 1)) == TokKind::Rw(Rw::Colon)
        }
        _ => false,
    }
}

/// Whether the name at place `at` begins the declaration `instances S = (…)` or `instances S = x`. Under the signature of a function of that name, or of an operator
/// with the part `instances` or `S`, the same words are a clause.
pub(crate) fn is_the_word_instances(src: &str, toks: &Tokens, at: usize) -> bool {
    use TokKind::{Eof, LBrace, LParen, Name, QName, RParen, VClose, VOpen, VSep};
    let kind = |at: usize| toks.toks.get(at).map_or(Eof, |it| it.kind);
    let text = |at: usize| toks.written(src, TokIx(at as u32));
    let shape = [Name, Name, TokKind::Rw(Rw::Eq)];
    if at == 0 || [at, at + 1, at + 2].map(kind) != shape || text(at) != "instances" {
        return false;
    }
    let mut open = 0;
    let last = (at + 3..).find(|&k| {
        open += i32::from(kind(k) == LParen) - i32::from(kind(k) == RParen);
        open <= 0 || kind(k) == Eof
    });
    let ends = last.is_some_and(|k| matches!(kind(k + 1), VSep | VClose | Eof));
    if !ends || !matches!(kind(at + 3), Name | QName | LParen) {
        return false;
    } else if !kind(at - 1).is_virtual() {
        return kind(at - 1) == TokKind::Rw(Rw::Pub) && at > 1 && kind(at - 2).is_virtual();
    }
    let mut depth = 0;
    for k in (0..at - 1).rev() {
        match kind(k) {
            VClose => depth += 1,
            VOpen if depth > 0 => depth -= 1,
            VOpen | VSep if depth == 0 && kind(at - 1) == VSep => {
                let a_mark = |j: &usize| {
                    matches!(kind(*j), TokKind::Rw(it) if it.is_a_mark())
                        || is_the_mark_instance(src, toks, *j)
                        || is_the_mark_pattern(src, toks, *j)
                };
                let first = (k + 1..at).find(|j| !a_mark(j)).unwrap_or(at);
                let levels = (kind(first + 1) == LBrace)
                    .then(|| (first..at).find(|&j| kind(j) == TokKind::RBrace));
                if kind(levels.flatten().unwrap_or(first) + 1) == TokKind::Rw(Rw::Colon) {
                    let name = text(first);
                    let is = |part: &str| {
                        let part = part.trim_matches(['«', '»']);
                        part == "instances"
                            || name.contains('◌') && part == text(at + 1).trim_matches(['«', '»'])
                    };
                    return !name.split('◌').any(is);
                }
                use Rw::{Data, From, Mod, Module, Mutual, Open, Record, Ruleset, Use};
                let ends = |it| {
                    matches!(
                        it,
                        Data | From | Mod | Module | Mutual | Open | Ruleset | Use
                    )
                };
                match kind(first) {
                    VOpen | Eof => return true,
                    TokKind::Rw(Record) if kind(first + 1) != LBrace => return true,
                    TokKind::Rw(it) if ends(it) => return true,
                    _ if kind(k) == VOpen => return true,
                    _ => {}
                }
            }
            _ => {}
        }
    }
    true
}

/// Whether a declaration, or what its marks stand before, can begin after a token of the kind `before`.
fn begins_after(before: TokKind) -> bool {
    before.is_virtual() || matches!(before, TokKind::Rw(word) if word.is_a_mark())
}

struct Parser<'a> {
    src: &'a str,
    toks: &'a Tokens,
    pos: usize,
    /// what the tree's token numbers are ahead of places in `toks` ([`parse_term`]; 0 for a file)
    base: u32,
    /// where the last λ, `let` or `do` that ended a sequence ended itself (a place in `toks`)
    tail_end: usize,
    /// for each opener token already scanned, what its group holds (`group` fills it)
    groups: Vec<Option<GroupScan>>,
    cst: Cst,
    /// probed by `expr`, `item`, `decl`, `cof_unary` and `level` — between them on every cycle
    /// of the grammar (see [`parse`])
    stack: StackBudget,
    /// the file's header is not over: so far every declaration was a `use`, `mod` or `module` line
    /// (docs/packaging.md §1.1). Only there do such lines stand
    header: bool,
    /// [`UseDecl::applied`] of the line that is being read
    applied: Option<crate::cst::Applied>,
    /// the named blocks so far
    blocks: crate::hash::TextSet<&'a str>,
    /// how many of them are open
    open_blocks: usize,
    /// how many `mod _` blocks are open, and whether one has had a line that applies nothing
    sections: (usize, bool),
}

/// `let lhs (: A)? = e`: the keyword, what it binds, the type if one is written, the `=`, the value.
type LetHead = (TokIx, LetLhs, Option<(TokIx, ExprId)>, TokIx, ExprId);

/// What a bracket group's top level contains, and where it closes.
#[derive(Default, Clone, Copy)]
struct GroupScan {
    close: usize,
    comma: bool,
    /// a `:` not belonging to a `let`
    colon: bool,
    /// an `=` not belonging to a `let`
    eq: bool,
    /// two names and a dot that is no λ's, as in `∀ i. φ`
    forall: bool,
    /// `∧` or `∨`
    sign: bool,
    /// a λ whose dot is still to come
    in_a_lambda: bool,
    mapsto: bool,
}

/// `kw Name {ℓ̄}? params : type where` — what `data` and `record` declarations share.
struct DeclHead {
    kw: TokIx,
    name: TokIx,
    levels: Option<LevelParams>,
    params: Vec<Binder>,
    colon: TokIx,
    ty: ExprId,
    where_kw: TokIx,
}

impl GroupScan {
    /// Of square brackets: a system `[ φ ↦ u | … ]` or the empty system `[ ]`.
    fn is_a_system(&self, open: usize) -> bool {
        self.mapsto || self.close == open + 1
    }

    /// Of square brackets where no binder stands: a list `[ a, b ]`.
    fn is_a_list(&self, open: usize) -> bool {
        !(self.is_a_system(open) || self.eq || self.forall)
    }
}

impl<'a> Parser<'a> {
    // ------------------------------------------------------------------ token access

    /// `Eof` past the last token.
    fn kind(&self, i: usize) -> TokKind {
        self.toks.toks.get(i).map_or(TokKind::Eof, |t| t.kind)
    }

    fn peek(&self) -> TokKind {
        self.kind(self.pos)
    }

    fn at(&self, k: TokKind) -> bool {
        self.peek() == k
    }

    fn at_rw(&self, r: Rw) -> bool {
        self.peek() == TokKind::Rw(r)
    }

    fn at_the_end_of_an_item(&self) -> bool {
        matches!(self.peek(), TokKind::VSep | TokKind::VClose | TokKind::Eof)
    }

    fn ix(&self) -> TokIx {
        TokIx(self.base + self.pos as u32)
    }

    /// The place in `toks` of a token that the tree names.
    fn pos_of(&self, t: TokIx) -> usize {
        (t.0 - self.base) as usize
    }

    fn bump(&mut self) -> TokIx {
        let t = self.ix();
        debug_assert!(self.peek() != TokKind::Eof, "bump past end of file");
        self.pos += 1;
        t
    }

    fn text(&self, i: usize) -> &'a str {
        self.toks.toks[i].span.text(self.src)
    }

    fn at_name_text(&self, s: &str) -> bool {
        self.peek() == TokKind::Name && self.text(self.pos) == s
    }

    /// An error at token `i`. When a name on that line, or among `context`, looks like a bracket
    /// written tight against its contents (`[i = 0 ↦ a]` lexes `[i` and `a]` as names), say so:
    /// it is the mistake the free-standing `[ | ]` design expects (Q8 of the surface page).
    /// And when a name before it has a part that is not a name, say that ([`bad_part_near`]).
    /// And when what stands there is written so in another language, say antt's way ([`Self::written_so_elsewhere`]).
    fn err_in(
        &self,
        i: usize,
        context: std::ops::Range<usize>,
        msg: impl Into<crate::message::Message>,
    ) -> SyntaxError {
        let mut message: crate::message::Message = msg.into();
        if !self.header
            && self.is_a_dot_before_a_brace(i)
            && found::asks(&message, found::Asked::SomethingElse)
        {
            message = crate::message::Message::of(Finding::GroupOutsideTheHeader);
        }
        let line = self.toks.toks[i].line;
        let on_line = (0..=i.min(self.toks.len() - 1))
            .rev()
            .take_while(|&j| self.toks.toks[j].line == line);
        let open = !context.is_empty() && self.kind(context.start) == TokKind::Rw(Rw::LBrack);
        let tight = on_line
            .chain(context)
            .filter(|&j| self.kind(j) == TokKind::Name)
            .map(|j| self.text(j))
            .find(|w| looks_tight_bracket(w) || open && may_hold_a_closer(w));
        if let Some(w) = tight {
            let name = found::quoted(w);
            found::noting(&mut message, Note::ReadAsOneName { name });
        }
        if let Some((at, name)) = bad_part_near(self.src, &self.toks.toks, i) {
            let name = found::quoted(name);
            found::noting(&mut message, Note::PartIsNoName { at, name });
        }
        let empty_parentheses = i > 0
            && (self.kind(i - 1), self.kind(i)) == (TokKind::LParen, TokKind::RParen)
            && found::asks(&message, found::Asked::AnExpression);
        let touch = |a: usize, b: usize| self.toks.toks[a].span.end == self.toks.toks[b].span.start;
        // (not in a pattern: left of a clause's `=`, or of a case's `↦`)
        let in_a_term = || {
            let before = (0..i).rev().map(|j| self.kind(j));
            let ends = |k: &TokKind| matches!(k, TokKind::Rw(Rw::Eq | Rw::Colon | Rw::MapsTo));
            let begins =
                |k: &TokKind| k.is_virtual() || matches!(k, TokKind::Rw(Rw::LBrack | Rw::Bar));
            (before.into_iter().find(|k| ends(k) || begins(k))).is_some_and(|k| ends(&k))
        };
        // (in a file, whose first token opens its block: a front end that hands over a term has its own words for `()`)
        let a_call = empty_parentheses
            && self.kind(0).is_virtual()
            && i > 1
            && touch(i - 2, i - 1)
            && in_a_term()
            && matches!(
                self.kind(i - 2),
                TokKind::Name | TokKind::QName | TokKind::ProjName
            );
        if a_call {
            let slip = Slip::EmptyParenthesesAfterAName;
            found::noting(&mut message, Note::SlipOfForm { slip });
        }
        let written = match empty_parentheses {
            true if a_call => None,
            true => Some("()").filter(|both| crate::habits::way(both).is_some()),
            false => self.written_so_elsewhere(i).map(|j| self.text(j)),
        };
        if let Some(written) = written {
            let written = found::quoted(written);
            found::noting(&mut message, Note::WrittenSoElsewhere { written });
        }
        // (`axiom` is reserved, and a text may still use it as a name. So where something else
        // was expected at the word, the refusal says how it is written as a name.)
        if let TokKind::Rw(word @ Rw::Axiom) = self.kind(i)
            && let Some(escaped) = word.escaped()
            && !message.finding().contains(&escaped)
            && found::asks(&message, found::Asked::SomethingElse)
        {
            found::noting(&mut message, Note::IfMeantAsAName { word });
        }
        if self.is_a_number(i) && found::asks(&message, found::Asked::AName) {
            let slip = Slip::BareNumber;
            found::noting(&mut message, Note::SlipOfForm { slip });
        }
        SyntaxError::parse(self.toks.toks[i].span, message)
    }

    /// Whether the group that opens at `open` is `(0 : A)` where a binder can stand: behind no term, and before a `→` or a `×`. The parser stands at its colon.
    fn binds_a_number(&self, open: usize) -> bool {
        let mut depth = 0;
        let close = (open..self.toks.len() - 1).find(|&j| {
            let k = self.kind(j);
            depth += i32::from(k.opens_bracket()) - i32::from(k.closes_bracket());
            depth == 0
        });
        let signs = |j: usize, more: &[Rw]| matches!(self.kind(j), TokKind::Rw(sign) if [Rw::Arrow, Rw::Times].contains(&sign) || more.contains(&sign));
        self.pos == open + 2
            && self.is_a_number(open + 1)
            && (open.checked_sub(1)).is_some_and(|j| signs(j, &[Rw::Colon, Rw::Eq]))
            && close.is_some_and(|j| signs(j + 1, &[]))
    }

    fn is_a_number(&self, i: usize) -> bool {
        matches!(self.kind(i), TokKind::Numeral(_) | TokKind::BigNumeral)
    }

    /// The token whose text, around an error at token `i`, says something in the manner of another language, of which [`crate::habits::way`] has antt's way. Looks at
    /// the token, then the declaration's first token (that first, if the token is the word right after it), then back through the declaration for an opener. A first token after which a
    /// `:` or `=` stands outside brackets is a name that the text declares. The way back ends at an `=`, before which a clause's own
    /// variables stand, and an opener with which the declaration breaks off has opened nothing.
    fn written_so_elsewhere(&self, i: usize) -> Option<usize> {
        use crate::habits::{way, way_of_an_opener};
        let before = || (0..i).rev().take_while(|&j| !self.kind(j).is_virtual());
        let declared = |first: usize| {
            let mut depth = 0;
            (first + 1..i).any(|j| {
                let k = self.kind(j);
                depth += i32::from(k.opens_bracket()) - i32::from(k.closes_bracket());
                depth == 0 && matches!(k, TokKind::Rw(Rw::Colon | Rw::Eq))
            })
        };
        // (a file's tokens begin with the one that opens its block, so `first` is 0 only in a term read alone, which is no declaration)
        let first = (before().last()).filter(|&first| first > 0 && !declared(first));
        let at_an_end = self.kind(i).is_virtual() || self.kind(i) == TokKind::Eof;
        // (`←` and `arith` are antt's own: near an error they are mostly in their place)
        let antts = |j: usize| matches!(self.text(j), "←" | "arith");
        let told = |j: usize| way(self.text(j)).filter(|_| !antts(j)).map(|_| j);
        // (in `open import M` the second word is the foreign one)
        let imports = |j: usize| [self.text(j), self.text(j + 1)] == ["open", "import"];
        let first = first.map(|j| j + usize::from(imports(j)));
        // (in `field fun : A` the second word is the text's own name)
        let a_word = self.text(i).starts_with(char::is_alphabetic);
        let leads = first.filter(|j| j + 1 == i && a_word).and_then(told);
        let near = leads.or_else(|| told(i)).or_else(|| first.and_then(told));
        near.or_else(|| {
            before()
                .take_while(|&j| self.kind(j) != TokKind::Rw(Rw::Eq))
                .filter(|&j| j + 1 < i || !at_an_end)
                .find(|&j| way_of_an_opener(self.text(j)).is_some())
        })
    }

    /// What a group `(e : A)`, after which the parser stops at the current token, may have been meant for, by where it stands in its
    /// declaration: right of a `=`, a term with its type; with neither a `:` nor a `=` outside brackets before it, a binder before the
    /// signature's colon, or, in a statement of a `do` block, which has no signature, a term with its type again. In a signature's type
    /// it is a binder as antt has them, and in a case's pattern it is neither. (Out of line, as [`Self::noting_a_slip`] is.)
    #[cold]
    #[inline(never)]
    fn slip_of_a_typed_group(&self) -> Option<Slip> {
        let begins = (0..self.pos)
            .rev()
            .take_while(|&j| !self.kind(j).is_virtual())
            .last()?;
        // (past a declaration's marks)
        let mark = |j: &usize| matches!(self.kind(*j), TokKind::Rw(word) if word.is_a_mark());
        let first = (begins..self.pos).find(|j| !mark(j))?;
        if self.kind(first) != TokKind::Name || self.at_rw(Rw::MapsTo) {
            return None;
        }
        // (the keyword of the block that the declaration or statement stands in)
        let mut closed = 0;
        let opener = (0..begins).rev().find(|&j| match self.kind(j) {
            TokKind::VClose => {
                closed += 1;
                false
            }
            TokKind::VOpen if closed > 0 => {
                closed -= 1;
                false
            }
            k => k == TokKind::VOpen,
        });
        let of_do = opener.is_some_and(|j| j > 0 && self.kind(j - 1) == TokKind::Rw(Rw::Do));
        let (mut depth, mut colon, mut eq) = (0, false, false);
        for j in first..self.pos {
            let k = self.kind(j);
            depth += i32::from(k.opens_bracket()) - i32::from(k.closes_bracket());
            colon |= depth == 0 && k == TokKind::Rw(Rw::Colon);
            eq |= depth == 0 && k == TokKind::Rw(Rw::Eq);
        }
        match (eq, colon) {
            (true, _) => Some(Slip::Ascription),
            (false, true) => None,
            (false, false) if of_do => Some(Slip::Ascription),
            (false, false) => Some(Slip::BindersBeforeTheColon),
        }
    }

    /// `e`, a refusal that the parser makes at the current token, with the hint for `slip`, unless it has a hint of
    /// [`Self::written_so_elsewhere`] already. (Out of line: its callers stand between two calls of `expr`, whose frames are to stay small.)
    #[cold]
    #[inline(never)]
    fn noting_a_slip(&self, slip: Slip, mut e: SyntaxError) -> SyntaxError {
        if self.written_so_elsewhere(self.pos).is_none() {
            found::noting(&mut e.message, Note::SlipOfForm { slip });
        }
        e
    }

    /// `e`, the refusal of the left side of a clause that begins at `start`, with the hint on copatterns if it stands at a projection.
    #[cold]
    #[inline(never)]
    fn noting_a_copattern(&self, start: usize, e: SyntaxError) -> SyntaxError {
        match (self.pos > start).then(|| self.kind(self.pos - 1)) {
            Some(TokKind::ProjName | TokKind::ProjNum(_)) => self.noting_a_slip(Slip::Copattern, e),
            _ => e,
        }
    }

    /// The refusal of binders with no `→` after them, with the hint for what the last group may have been meant for.
    #[cold]
    #[inline(never)]
    fn no_arrow_after_the_binders(&self) -> SyntaxError {
        let e = self.expected(Wanted::ArrowAfterTheBinders);
        if self.at(TokKind::LBrace) && self.kind(self.pos + 1) == TokKind::LBrace {
            return self.noting_a_slip(Slip::TwoBraces, e);
        }
        // (the last of them is `(x : A)`, not `{x : A}` or `[ φ ]`)
        let typed = self.pos > 0 && self.kind(self.pos - 1) == TokKind::RParen;
        match self.slip_of_a_typed_group().filter(|_| typed) {
            // (with something after it that could go on, the likelier slip is the arrow or the `×` that the refusal names)
            Some(Slip::Ascription) if self.item_start() => e,
            Some(slip) => self.noting_a_slip(slip, e),
            None => e,
        }
    }

    /// The refusal of a binder `(x : A)` in the middle of an expression with no `×` after it, with the hint for what it may have been meant for.
    #[cold]
    #[inline(never)]
    fn no_times_after_the_binder(&self) -> SyntaxError {
        let mut e = self.expected(Wanted::TimesAfterTheSigmaBinder);
        // (`Σ (x : A) , B`: the word stands right before the binder)
        let mut depth = 0;
        let opens = (0..self.pos).rev().find(|&j| {
            let k = self.kind(j);
            depth += i32::from(k.closes_bracket()) - i32::from(k.opens_bracket());
            depth == 0
        });
        if let Some(before) = opens.and_then(|j| j.checked_sub(1))
            && ["Σ", "Sigma"].contains(&self.text(before))
            && self.written_so_elsewhere(self.pos).is_none()
        {
            let written = found::quoted(self.text(before));
            found::noting(&mut e.message, Note::WrittenSoElsewhere { written });
            return e;
        }
        let slip = self.slip_of_a_typed_group();
        // (a term that is read alone begins at the first token, and is no declaration)
        let alone = (0..self.pos).all(|j| !self.kind(j).is_virtual());
        if self.at_rw(Rw::Arrow) && (alone || slip != Some(Slip::BindersBeforeTheColon)) {
            return self.noting_a_slip(Slip::FunctionTypeInTheMiddle, e);
        }
        match slip {
            Some(slip) => self.noting_a_slip(slip, e),
            None => e,
        }
    }

    /// The refusal of a `let`'s binding with no `in` after it, with the hint if a second binding or a type stands there.
    #[cold]
    #[inline(never)]
    fn no_in_after_a_let(&self) -> SyntaxError {
        let e = self.expected(Wanted::Word { word: Rw::In });
        match self.peek() {
            TokKind::Rw(Rw::Eq | Rw::Colon) | TokKind::Semi => {
                self.noting_a_slip(Slip::LetOfTwo, e)
            }
            k if k.is_virtual() || k == TokKind::Eof => self.noting_a_slip(Slip::LetWithNoIn, e),
            _ => e,
        }
    }

    /// `e`, with the hint if several names, with or without commas, and then a `:` stand from `start` on, or if a comma has cut an operator's name.
    #[cold]
    #[inline(never)]
    fn noting_several_names(&self, start: usize, e: SyntaxError) -> SyntaxError {
        // (`C[◌,◌]` is meant as one name)
        let cuts = |j: usize| {
            let (before, after) = (self.text(j - 1), self.text(j + 1));
            before.ends_with('◌') && after.starts_with('◌') && !after.ends_with('◌')
        };
        let listed = |&j: &usize| match self.kind(j) {
            TokKind::Name => !self.text(j).ends_with(':') && self.text(j) != "instance",
            TokKind::Comma => j > start && !cuts(j),
            _ => false,
        };
        let after = start + (start..self.toks.len()).take_while(listed).count();
        match self.kind(after) {
            TokKind::Rw(Rw::Colon) if after > start + 1 => {
                self.noting_a_slip(Slip::SeveralNamesBeforeAColon, e)
            }
            TokKind::Comma if after > start && cuts(after) => {
                self.noting_a_slip(Slip::CommaInAName, e)
            }
            _ => e,
        }
    }

    /// `e`, the refusal where the brace of `{x = e}` is to close, with the hint if a `;` or a `,` stands there.
    #[cold]
    #[inline(never)]
    fn noting_several_in_a_brace(&self, e: SyntaxError) -> SyntaxError {
        match matches!(self.peek(), TokKind::Semi | TokKind::Comma) {
            true => self.noting_a_slip(Slip::SeveralInABrace, e),
            false => e,
        }
    }

    /// `e`, the refusal of a reserved word where a λ's binder is wanted, with the hint if the word is `where`.
    #[cold]
    #[inline(never)]
    fn a_reserved_word_after_a_lambda(&self, e: SyntaxError) -> SyntaxError {
        match self.peek() {
            TokKind::Rw(Rw::Where) => self.noting_a_slip(Slip::BracesAfterALambda, e),
            _ => e,
        }
    }

    /// The refusal of what is no binder of a λ, at its `first` or a later place, with the hint if that is `()`.
    #[cold]
    #[inline(never)]
    fn no_lambda_binder(&self, first: bool) -> SyntaxError {
        let mut e = self.expected(match first {
            true => Wanted::ALambdaBinder,
            false => Wanted::ALambdaBinderOrTheDot,
        });
        if self.at(TokKind::LParen) && self.kind(self.pos + 1) == TokKind::RParen {
            let written = found::quoted("()");
            found::noting(&mut e.message, Note::WrittenSoElsewhere { written });
        }
        e
    }

    /// The kind of the first token from here on that `ends`, and of the one after it.
    fn next_that(&self, ends: impl Fn(TokKind) -> bool) -> (TokKind, TokKind) {
        let last = self.toks.len() - 1;
        let at = (self.pos..last)
            .find(|&j| ends(self.kind(j)))
            .unwrap_or(last);
        (self.kind(at), self.kind((at + 1).min(last)))
    }

    /// The name that is wanted inside the brackets that `open` opens: `in_braces`, if they are braces.
    fn name_in(&self, open: TokIx, in_braces: Wanted) -> Wanted {
        match self.kind(self.pos_of(open)) {
            TokKind::LInstance => Wanted::NameInInstanceBrackets,
            _ => in_braces,
        }
    }

    /// The refusal of a `{` or `⦃` among a λ's binders with no name after it. A brace gets a hint.
    #[cold]
    #[inline(never)]
    fn no_name_in_a_lambdas_brackets(&self, open: TokIx) -> SyntaxError {
        let e = self.expected_name(self.name_in(open, Wanted::NameOfAnImplicit));
        match self.kind(self.pos_of(open)) {
            TokKind::LBrace if !self.at_a_second_brace() => {
                self.noting_a_slip(Slip::BracesAfterALambda, e)
            }
            _ => e,
        }
    }

    /// `e`, the refusal of what stands where a λ's binder is to close, with the hint if it began with `⦃`. (A brace's: [`Self::not_closed`].)
    #[cold]
    #[inline(never)]
    fn in_a_lambdas_brackets(&self, open: TokIx, e: SyntaxError) -> SyntaxError {
        match self.kind(self.pos_of(open)) {
            TokKind::LInstance => self.noting_a_slip(Slip::InstanceBracketsAfterALambda, e),
            _ => e,
        }
    }

    /// `e`, a refusal in the head of the `data` or `record` declaration that began with `kw`, with the hint if a `data`'s head stops at `=` or `where`.
    #[cold]
    #[inline(never)]
    fn in_a_head(&self, kw: TokIx, e: SyntaxError) -> SyntaxError {
        match (self.kind(self.pos_of(kw)), self.peek()) {
            (TokKind::Rw(Rw::Data), TokKind::Rw(Rw::Eq | Rw::Where)) => {
                self.noting_a_slip(Slip::DataWithNoType, e)
            }
            _ => e,
        }
    }

    fn err(&self, i: usize, msg: impl Into<crate::message::Message>) -> SyntaxError {
        self.err_in(i, 0..0, msg)
    }

    /// The error for the numeral at the current token, too large for `u32`, where `what` is wanted.
    #[cold]
    #[inline(never)]
    fn too_large(&self, what: NumeralReadAs) -> SyntaxError {
        let finding = Finding::NumeralTooLargeFor {
            numeral: self.token(self.pos),
            read_as: what,
        };
        self.finds(self.pos, move |_| finding)
    }

    /// [`Parser::expected`] where what is expected is a NAME that may be written escaped (so not
    /// an operator on a fixity line): for a reserved word found there, the error
    /// also says how to write it as a name.
    #[cold]
    #[inline(never)]
    fn expected_name(&self, what: Wanted) -> SyntaxError {
        match self.kind(self.pos) {
            TokKind::Rw(rw) if rw.escaped().is_some() => {
                let finding = Finding::ExpectedAndFound {
                    expected: what,
                    found: self.token(self.pos),
                    as_a_name: Some(rw),
                };
                self.finds(self.pos, move |_| finding)
            }
            _ => self.expected(what),
        }
    }

    #[cold]
    #[inline(never)]
    fn expected(&self, what: Wanted) -> SyntaxError {
        if self.at_rw(Rw::Rest) {
            return self.finds(self.pos, |_| Finding::RestOutOfPlace);
        }
        // (A reserved word gets no note here: the words turn up in ordinary syntax errors, and it would be
        // noise. Where a name is expected: `expected_name`.)
        // (No instance argument stands in a record's braces or in a list of names.)
        let names = [Wanted::AFieldName, Wanted::AFieldOfTheRecord, Wanted::APath];
        let two_braces = self.at_a_second_brace() && !names.contains(&what);
        // (where a binder or its colon is wanted, and a name close by ends in one)
        let binds = matches!(
            what,
            Wanted::Word { word: Rw::Colon }
                | Wanted::ABraceGroupOfArguments
                | Wanted::ALambdaBinder
                | Wanted::ALambdaBinderOrTheDot
        );
        let near = self.pos.saturating_sub(3)..(self.pos + 2).min(self.toks.len());
        let tight =
            binds && { near }.any(|j| self.kind(j) == TokKind::Name && self.text(j).ends_with(':'));
        let finding = Finding::ExpectedAndFound {
            expected: what,
            found: self.token(self.pos),
            as_a_name: None,
        };
        let e = self.finds(self.pos, move |_| finding);
        match two_braces {
            true => self.noting_a_slip(Slip::TwoBraces, e),
            false if tight => self.noting_a_slip(Slip::ColonSetTight, e),
            false => e,
        }
    }

    /// The parser stands at the second brace of `{{`.
    fn at_a_second_brace(&self) -> bool {
        self.at(TokKind::LBrace) && self.pos > 0 && self.kind(self.pos - 1) == TokKind::LBrace
    }

    /// Refuse to descend further when the thread's stack is past its budget: the located
    /// `ResourceLimit` error at the current token. One compare on the hot path.
    #[inline]
    fn probe(&self) -> PResult<()> {
        if self.stack.exhausted() {
            return Err(self.too_deep());
        }
        Ok(())
    }

    /// `Err` of [`Self::too_deep`], as a [`PResult`] of any type, so that the caller's frame needs no slot for the error.
    #[cold]
    #[inline(never)]
    fn too_deep_for<T>(&self) -> PResult<T> {
        Err(self.too_deep())
    }

    #[cold]
    #[inline(never)]
    fn too_deep(&self) -> SyntaxError {
        let i = self.pos.min(self.toks.toks.len().saturating_sub(1));
        SyntaxError::too_deep(self.toks.toks[i].span, self.stack.bytes())
    }

    fn expect(&mut self, k: TokKind, what: Wanted) -> PResult<TokIx> {
        if self.peek() == k {
            Ok(self.bump())
        } else {
            Err(self.expected(what))
        }
    }

    /// Whether token `i` is a dot with a brace right after it. Only a `use` line and the list of an `open` line take one.
    fn is_a_dot_before_a_brace(&self, i: usize) -> bool {
        let dot = &self.toks.toks[i];
        dot.kind == TokKind::Dot && self.src[dot.span.end as usize..].starts_with('{')
    }

    /// Reads the dot that ends a binder, and refuses one with a brace right after it.
    fn binder_dot(&mut self, what: Wanted) -> PResult<TokIx> {
        match self.is_a_dot_before_a_brace(self.pos) {
            true => Err(self.expected(what)),
            false => self.expect(TokKind::Dot, what),
        }
    }

    /// Reads a name on a line of the header, or a path if `dotted`. Refuses a dotted name that begins `package`: that word stands only right behind `use`, where the lexer has taken it off the token.
    fn name_in_the_header(&mut self, what: Wanted, dotted: bool) -> PResult<TokIx> {
        let mut parts = segments(self.src, self.toks.toks[self.pos].span);
        match self.peek() {
            TokKind::QName if parts.next().map(|s| s.kind) == Some(TokKind::Rw(Rw::Package)) => {
                Err(self.finds(self.pos, |_| Finding::PackageElsewhereInAHeader))
            }
            TokKind::QName if dotted => Ok(self.bump()),
            _ => self.expect_name(what),
        }
    }

    fn expect_rw(&mut self, r: Rw) -> PResult<TokIx> {
        self.expect(TokKind::Rw(r), Wanted::Word { word: r })
    }

    fn expect_name(&mut self, what: Wanted) -> PResult<TokIx> {
        match self.peek() {
            TokKind::Name => Ok(self.bump()),
            _ => Err(self.expected_name(what)),
        }
    }

    /// A label in the braces of `record { … }`: a name, or a numeral in plain digits, `0`, `12`. (A number has one spelling as a label, as in core text.)
    fn label(&mut self) -> PResult<TokIx> {
        match self.peek() {
            TokKind::Numeral(n) if self.text(self.pos) == n.to_string() => Ok(self.bump()),
            _ => self.expect_name(Wanted::AFieldName),
        }
    }

    /// `as x` behind the label of a field of a record type, if it is next.
    fn field_alias(&mut self) -> PResult<Option<(TokIx, TokIx)>> {
        match self.at_rw(Rw::As) {
            true => Ok(Some((
                self.bump(),
                self.expect_name(Wanted::BinderOfAField)?,
            ))),
            false => Ok(None),
        }
    }

    /// Close the group opened at token `open`: the closer must be next.
    fn close(&mut self, open: TokIx) -> PResult<TokIx> {
        let want = self.kind(self.pos_of(open)).closer().expect("an opener");
        if self.peek() == want {
            Ok(self.bump())
        } else {
            Err(self.not_closed(open, want))
        }
    }

    /// [`Self::close`]'s refusal, with the hint for what stands where the closer is wanted. (Out of line: `close`'s callers go as deep as the
    /// text is nested, and what a refusal needs is to be in no frame of theirs.)
    #[cold]
    #[inline(never)]
    fn not_closed(&self, open: TokIx, want: TokKind) -> SyntaxError {
        if self.at_rw(Rw::Rest) {
            return self.finds(self.pos, |_| Finding::RestOutOfPlace);
        }
        let o = &self.toks.toks[self.pos_of(open)];
        let before = self.pos_of(open).checked_sub(1).map(|j| self.kind(j));
        let slip = match (before, self.kind(self.pos_of(open)), self.peek()) {
            // (the group is still open here, so what stands in it is passed over as inside a bracket)
            (_, TokKind::LParen, TokKind::Rw(Rw::Colon)) => {
                match self.binds_a_number(self.pos_of(open)) {
                    true => Some(Slip::BareNumber),
                    false => (self.slip_of_a_typed_group()).filter(|s| *s == Slip::Ascription),
                }
            }
            (Some(TokKind::Rw(Rw::Lambda)), TokKind::LBrace, _) => Some(Slip::BracesAfterALambda),
            (_, TokKind::LParen, TokKind::Rw(Rw::Bar)) => {
                let ends = |k| matches!(k, TokKind::RParen | TokKind::Rw(Rw::MapsTo | Rw::Eq));
                (self.next_that(|k| ends(k) || k.is_virtual()).0 == TokKind::RParen)
                    .then_some(Slip::OrPattern)
            }
            _ => None,
        };
        let finding = Finding::GroupNotClosed {
            closer: found::token_of(want, ""),
            opener: self.token(self.pos_of(open)),
            opened_at: Place::of(o),
            found: self.token(self.pos),
        };
        // (a name may have taken the `]`, lines above)
        let inside = match want {
            TokKind::Rw(Rw::RBrack) => self.pos_of(open)..self.pos,
            _ => 0..0,
        };
        let e = self.finds_in(self.pos, inside, move |_| finding);
        match slip {
            Some(slip) => self.noting_a_slip(slip, e),
            None => e,
        }
    }

    /// The bracket group opening at `open`: where it closes and what punctuation its top level
    /// holds. The first request for a group scans to its closer once, recording every group
    /// nested inside on the way, so each token is scanned once per outermost group.
    fn group(&mut self, open: usize) -> PResult<GroupScan> {
        if let Some(g) = self.groups[open] {
            return Ok(g);
        }
        // (opener index, what its top level holds so far, `let`s awaiting their `=`)
        let mut stack: Vec<(usize, GroupScan, u32)> = vec![(open, GroupScan::default(), 0)];
        let mut i = open + 1;
        loop {
            let k = self.kind(i);
            // a `do` block inside the group: what it holds is not at the group's top level. (The
            // layout pass ends it before the closer of the bracket that it was opened in.)
            let in_a_block = self.kind(stack.last().expect("nonempty").0) == TokKind::VOpen;
            match k {
                TokKind::VOpen => stack.push((i, GroupScan::default(), 0)),
                TokKind::VClose if in_a_block => {
                    stack.pop();
                }
                _ => {}
            }
            if k == TokKind::VOpen || (k.is_virtual() && in_a_block) {
                i += 1;
                continue;
            }
            if k.is_virtual() || k == TokKind::Eof {
                let (o, _, _) = *stack.last().expect("nonempty");
                let ot = &self.toks.toks[o];
                return Err(
                    self.finds_in(i, o..i, move |this| Finding::GroupNeverClosed {
                        opener: this.token(o),
                        opened_at: Place::of(ot),
                        reached: this.token(i),
                    }),
                );
            }
            if k.opens_bracket() {
                stack.push((i, GroupScan::default(), 0));
            } else if k.closes_bracket() {
                let (o, mut scan, _) = stack.pop().expect("nonempty while scanning");
                let want = self.kind(o).closer().expect("an opener");
                if k != want {
                    let ot = &self.toks.toks[o];
                    return Err(
                        self.finds(i, move |this| Finding::GroupClosedByAnotherCloser {
                            closer: found::token_of(want, ""),
                            opener: this.token(o),
                            opened_at: Place::of(ot),
                            found: this.token(i),
                        }),
                    );
                }
                scan.close = i;
                self.groups[o] = Some(scan);
                if stack.is_empty() {
                    return Ok(scan);
                }
            } else {
                let (_, scan, lets) = stack.last_mut().expect("nonempty");
                match k {
                    TokKind::Comma => scan.comma = true,
                    // a `let x : A = …` owns the `:` and `=` that follow it
                    TokKind::Rw(Rw::Colon) if *lets == 0 => scan.colon = true,
                    TokKind::Rw(Rw::Let) => *lets += 1,
                    TokKind::Rw(Rw::Eq) if *lets > 0 => *lets -= 1,
                    TokKind::Rw(Rw::Eq) => scan.eq = true,
                    TokKind::Name => scan.sign |= self.is_a_sign(i),
                    TokKind::Rw(Rw::Lambda) => scan.in_a_lambda = true,
                    TokKind::Dot if std::mem::take(&mut scan.in_a_lambda) => {}
                    TokKind::Dot => scan.forall |= i >= 2 && self.binds_a_dimension(i - 2),
                    TokKind::Rw(Rw::MapsTo) => scan.mapsto = true,
                    _ => {}
                }
            }
            i += 1;
        }
    }

    // ------------------------------------------------------------------ blocks and declarations

    fn file(&mut self) -> PResult<()> {
        let open = self.expect(TokKind::VOpen, Wanted::StartOfTheFile)?;
        let block = self.block_items(open, |p| p.decl())?;
        self.cst.file = block.items;
        self.lines_alone_beside_two_dots()?;
        self.under_the_module_line()?;
        if !self.at(TokKind::Eof) {
            return Err(self.expected(Wanted::EndOfFile));
        }
        Ok(())
    }

    /// A file with a line `use (a.b ..)` has no names for its parameters, so nothing in it may take them.
    fn lines_alone_beside_two_dots(&self) -> PResult<()> {
        let cst = &self.cst;
        let rest = cst.decls.iter().find_map(|d| match d {
            Decl::Use(line) => line.applied.as_ref()?.rest,
            _ => None,
        });
        let takes_them = |d: &DeclId| {
            let mut d = cst.decl(*d);
            while let Decl::Marked { inner, .. } = d {
                d = cst.decl(*inner);
            }
            match d {
                Decl::Use(line) => line.applied.as_ref().is_some_and(|it| !it.names_nothing()),
                Decl::Module {
                    levels: None,
                    params,
                    ..
                } if d.is_the_module_line() => !params.is_empty(),
                _ => !d.is_of_the_header(),
            }
        };
        match rest.filter(|_| cst.file.iter().any(takes_them)) {
            Some(rest) => Err(self.finds(self.pos_of(rest), |_| Finding::TwoDotsBesideMore)),
            None => Ok(()),
        }
    }

    /// Makes the file's declarations the body of its `module` line, if it has one, and puts that line behind the others of the header.
    fn under_the_module_line(&mut self) -> PResult<()> {
        let cst = &self.cst;
        let is_the_line = |d: &DeclId| cst.decl(*d).is_the_module_line();
        let mut lines = cst.file.iter().filter(|d| is_the_line(d));
        let Some(&line) = lines.next() else {
            return Ok(());
        };
        if let Some(second) = lines.next() {
            let at = self.pos_of(cst.first_of_a_decl(*second));
            return Err(self.finds(at, |_| Finding::SecondModuleLine));
        }
        let of_the_header = |d: &DeclId| {
            let mut d = *d;
            while let Decl::Marked { inner, .. } = cst.decl(d) {
                d = *inner;
            }
            cst.decl(d).is_of_the_header()
        };
        let others = cst.file.iter().filter(|d| **d != line);
        let (mut header, declarations): (Vec<_>, Vec<_>) = others.partition(|d| of_the_header(d));
        header.push(line);
        self.cst.file = header;
        if let Decl::Module { body, .. } = self.cst.decl_mut(line) {
            body.items = declarations;
        }
        Ok(())
    }

    /// Items of a layout block whose `VOpen` has been consumed (`kw` is the keyword, or the
    /// `VOpen` itself for the file).
    fn block_items<T>(
        &mut self,
        kw: TokIx,
        mut item: impl FnMut(&mut Self) -> PResult<T>,
    ) -> PResult<Block<T>> {
        let mut items = Vec::new();
        if self.at(TokKind::VClose) {
            self.bump();
            return Ok(Block { kw, items });
        }
        let of_do = self.kind(self.pos_of(kw)) == TokKind::Rw(Rw::Do);
        loop {
            let start_line = self.toks.toks[self.pos].line;
            items.push(item(self)?);
            match self.peek() {
                TokKind::VSep => {
                    self.bump();
                }
                // between two statements. (A record's `;` never comes here: the layout pass has ended
                // the block before it, §2.2 (6).)
                TokKind::Semi if of_do => {
                    self.bump();
                    if matches!(self.peek(), TokKind::Semi | TokKind::VSep | TokKind::VClose) {
                        return Err(self.lone_semi(self.pos - 1, true));
                    }
                }
                TokKind::VClose => {
                    self.bump();
                    return Ok(Block { kw, items });
                }
                _ if of_do => return Err(self.cannot_go_on(true, start_line)),
                _ => return Err(self.noting_an_instance(self.cannot_go_on(false, start_line))),
            }
        }
    }

    /// `e`, with the hint on `instance` if the item in hand begins with that word, and it stands alone on its line or the item stops at a `where` or a name.
    #[cold]
    #[inline(never)]
    fn noting_an_instance(&self, e: SyntaxError) -> SyntaxError {
        let before = (0..self.pos)
            .rev()
            .take_while(|&j| !self.kind(j).is_virtual());
        let slip = |first: usize| {
            self.text(first) == "instance"
                && (self.toks.toks[first].line < self.toks.toks[first + 1].line
                    || matches!(self.peek(), TokKind::Rw(Rw::Where) | TokKind::Name))
        };
        match before.last().is_some_and(slip) {
            true => self.noting_a_slip(Slip::InstanceOfAnotherForm, e),
            false => e,
        }
    }

    /// [`Self::block_items`]'s refusal of the current token, which neither parts two items nor ends the block. `start_line`: where the item
    /// before it began.
    #[cold]
    #[inline(never)]
    fn cannot_go_on(&self, of_do: bool, start_line: u32) -> SyntaxError {
        let k = self.peek();
        // a stray token on the declaration's first line cannot be an indentation slip; on a
        // later line the likelier story is a mis-indented new declaration or continuation
        let same_line = self.toks.toks[self.pos].line == start_line;
        if same_line {
            // (what a sign of antt's own, so placed, may have meant: in a signature or a clause, which begin with
            // a name, and not beside a hint of `err_in`)
            let begins_with_a_name = (0..self.pos)
                .rev()
                .take_while(|&j| !self.kind(j).is_virtual())
                .last()
                .is_some_and(|first| self.kind(first) == TokKind::Name);
            let stray = crate::habits::way_of_a_stray(self.text(self.pos))
                .filter(|_| !of_do && begins_with_a_name)
                .filter(|_| self.written_so_elsewhere(self.pos).is_none())
                .filter(|_| !looks_tight_bracket(self.text(self.pos - 1)))
                .map(|_| Note::StraySign {
                    sign: found::quoted(self.text(self.pos)),
                });
            return self.finds_noting(
                self.pos,
                move |this| Finding::CannotContinue {
                    found: this.token(this.pos),
                    in_a_do_block: of_do,
                },
                stray,
            );
        }
        let line = self.toks.toks[self.pos].line;
        let first_on_line = (0..=self.pos)
            .rev()
            .take_while(|&j| self.toks.toks[j].line == line)
            .last()
            .unwrap_or(self.pos);
        let e = self.finds(first_on_line, move |this| {
            Finding::LineReadAsAContinuation {
                found: this.token(this.pos),
                in_a_do_block: of_do,
            }
        });
        // (a bar that begins the line, and no case of a system or an `elim` whose bracket was closed too soon)
        let a_case = (self.pos..self.toks.len())
            .take_while(|&j| self.toks.toks[j].line == line)
            .any(|j| self.kind(j) == TokKind::Rw(Rw::MapsTo));
        match k {
            TokKind::Rw(Rw::Bar) if !of_do && self.pos == first_on_line && !a_case => {
                self.noting_a_slip(Slip::LeadingBar, e)
            }
            _ => e,
        }
    }

    /// A layout keyword was just consumed as `kw`; parse its block.
    fn block<T>(
        &mut self,
        kw: TokIx,
        item: impl FnMut(&mut Self) -> PResult<T>,
    ) -> PResult<Block<T>> {
        self.expect(TokKind::VOpen, Wanted::ABlock)?;
        self.block_items(kw, item)
    }

    /// The declarations of a `mutual` block: at least one.
    fn nonempty_block(&mut self, kw: TokIx) -> PResult<Block<DeclId>> {
        let block = self.block(kw, |p| p.decl())?;
        if block.items.is_empty() {
            return Err(self.finds(self.pos_of(kw), move |_| {
                Finding::MutualBlockWithNoDeclaration
            }));
        }
        Ok(block)
    }

    fn decl(&mut self) -> PResult<DeclId> {
        // `where` blocks and modules nest declarations
        self.probe()?;
        let below_a_block = self.open_blocks == 0 && !self.blocks.is_empty();
        self.header &= self.header_line_ahead() && (!below_a_block || self.a_named_block_ahead());
        let d = match self.peek() {
            TokKind::Rw(Rw::Infix | Rw::Infixl | Rw::Infixr) => Decl::Fixity(self.fixity()?),
            TokKind::Rw(Rw::Data) => Decl::Data(self.data()?),
            TokKind::Rw(Rw::Record) if !self.at_a_records_pattern() => Decl::Record(self.record()?),
            TokKind::Rw(Rw::Mutual) => {
                let kw = self.bump();
                Decl::Mutual(self.nonempty_block(kw)?)
            }
            // TODO: delete this word, once the texts say `mod`
            TokKind::Rw(Rw::Module) => self.module()?,
            TokKind::Rw(Rw::Mod) if self.header && self.the_files_line_at(self.pos) => {
                self.the_files_line()?
            }
            TokKind::Rw(Rw::Mod) if self.kind(self.pos + 1) == TokKind::Rw(Rw::Underscore) => {
                self.module()?
            }
            TokKind::Rw(Rw::Open) => Decl::Open(self.open_decl()?),
            // (the layout pass has opened a block after it, so the arm below does not see its `:`)
            TokKind::Rw(Rw::Do) => {
                return Err(self.finds(self.pos, move |_| Finding::DeclarationBeginsWithDo));
            }
            // a reserved word where a declaration's name stands (`use : T`, `pub : T`): say so,
            // rather than what the word's own grammar makes of the `:`
            // (`sig_ahead` scans a brace group after the word; if that group is broken, let the
            // word's own grammar report it as before — `Type {` wants "expected a universe level")
            TokKind::Rw(rw)
                if rw.is_wordlike()
                    && rw != Rw::Underscore
                    && self.sig_ahead().unwrap_or(false) =>
            {
                return Err(
                    self.finds(self.pos, move |_| Finding::ReservedWordDeclared {
                        word: rw,
                    }),
                );
            }
            TokKind::Rw(Rw::Mod) if self.a_named_block_at(self.pos) => {
                let (at, block) = (self.pos + 2, self.named_block());
                block.map_err(|e| self.unless_in_braces(at, e))?
            }
            TokKind::Rw(Rw::Mod) if self.kind(self.pos + 2) == TokKind::Rw(Rw::Eq) => {
                return Err(self.finds(self.pos + 2, |_| Finding::ModWithAnEqualsSign));
            }
            TokKind::Rw(Rw::Mod)
                if self.kind(self.pos + 1) == TokKind::QName
                    && let next = self.kind(self.pos + 2)
                    && (next == TokKind::Rw(Rw::Where) || next.opens_bracket()) =>
            {
                return Err(self.finds(self.pos + 1, |_| Finding::NamedBlockWithADottedName));
            }
            TokKind::Rw(Rw::Mod)
                if !self.header && matches!(self.kind(self.pos + 1), TokKind::Rw(_)) =>
            {
                return Err(self.finds(self.pos + 1, |_| Finding::NamedBlockWithNoName));
            }
            TokKind::Rw(line @ (Rw::Use | Rw::From | Rw::Mod))
                if line == Rw::Mod && (!self.header || self.open_blocks > 0)
                    || !self.header && !self.a_line_among_declarations() =>
            {
                let below = self.block_below().filter(|_| line != Rw::Mod);
                return Err(self.finds(self.pos, move |_| match below {
                    Some(line) => Finding::UseAboveItsBlock { line },
                    None => Finding::HeaderLineBelowADeclaration { line },
                }));
            }
            TokKind::Rw(Rw::Use | Rw::From) => Decl::Use(self.use_decl()?),
            TokKind::Rw(Rw::Mod) => {
                let kw = self.bump();
                let name = self.name_in_the_header(Wanted::NameOfAChildModule, false)?;
                Decl::Mod { kw, name }
            }
            TokKind::Rw(word) if word.is_a_mark() => self.marked()?,
            TokKind::Name if self.at_the_mark_instance() => self.instance()?,
            TokKind::Name if self.at_the_mark_pattern() => Decl::Marked {
                kw: self.bump(),
                mark: Mark::Pattern,
                inner: self.decl()?,
            },
            word if word == TokKind::Rw(Rw::Ruleset)
                || is_the_word_instances(self.src, self.toks, self.pos) =>
            {
                let kw = self.bump();
                let name = self.expect_name(Wanted::NameOfASet)?;
                let eq = self.expect_rw(Rw::Eq)?;
                let list = self.atom()?;
                Decl::Ruleset { kw, name, eq, list }
            }
            TokKind::Rw(Rw::Unfolding) if self.at_a_bundle() => self.bundle()?,
            TokKind::Rw(Rw::Unfolding) => {
                let kw = self.bump();
                let mut names = Vec::new();
                while matches!(self.peek(), TokKind::Name | TokKind::QName) {
                    names.push(self.bump());
                }
                if names.is_empty() {
                    return Err(self.expected(Wanted::NamesOfTheDefinitionsToUnfold));
                }
                if !matches!(self.peek(), TokKind::VSep | TokKind::VClose | TokKind::Eof) {
                    return Err(self.finds(self.pos, move |this| {
                        Finding::UnfoldingTakesOnlyNames {
                            found: this.token(this.pos),
                        }
                    }));
                }
                Decl::Unfolding { kw, names }
            }
            // `sig ::= Name {ℓ̄}? ':' …`; a clause never has `:` second (nor a brace group of bare
            // names before one), and may begin with any item: `(x ∷ xs) ++ ys = …`, `[] ++ ys = …`
            TokKind::Name if self.sig_ahead()? => self.sig()?,
            TokKind::QName
            | TokKind::Numeral(_)
            | TokKind::BigNumeral
            | TokKind::Rw(Rw::Underscore)
                if self.sig_ahead()? =>
            {
                return Err(
                    self.finds(self.pos, move |this| Finding::SignatureOfNoPlainName {
                        found: this.token(this.pos),
                    }),
                );
            }
            _ if self.item_start() => self.def()?,
            TokKind::Rw(Rw::Bar) => {
                return Err(
                    self.noting_a_slip(Slip::LeadingBar, self.expected(Wanted::ADeclaration))
                );
            }
            _ => return Err(self.expected(Wanted::ADeclaration)),
        };
        Ok(self.cst.push_decl(d))
    }

    /// A declaration inside a `where` block: fixities, `open` lines, signatures and definitions only
    /// (spec §4.12; D3: no `data`/`record` there).
    fn where_decl(&mut self) -> PResult<DeclId> {
        self.probe()?;
        // (the one mark that a `where` block takes)
        let instance = (self.at_the_mark_instance()).then(|| self.bump());
        if self.at(TokKind::Name) && self.at_the_mark_pattern() {
            self.bump();
        }
        if let TokKind::Rw(
            r @ (Rw::Data
            | Rw::Record
            | Rw::Mutual
            | Rw::Module
            | Rw::Use
            | Rw::From
            | Rw::Mod
            | Rw::Pub
            | Rw::Unfoldable
            | Rw::Abbreviation
            | Rw::Axiom
            | Rw::Ruleset
            | Rw::Unfolding),
        ) = self.peek()
            && !self.at_a_records_pattern()
            // (`unfolding : T` declares the word as a name: `decl`'s arm on reserved words says so)
            && !(matches!(
                r,
                Rw::Unfolding
                    | Rw::Use
                    | Rw::Mod
                    | Rw::Pub
                    | Rw::Unfoldable
                    | Rw::Abbreviation
                    | Rw::Axiom
            ) && self.sig_ahead().unwrap_or(false))
        {
            return Err(self.finds(self.pos, move |_| Finding::NotInAWhereBlock { word: r }));
        }
        let inner = match is_the_word_instances(self.src, self.toks, self.pos) {
            true => self.def().map(|it| self.cst.push_decl(it))?,
            false => self.decl()?,
        };
        Ok(match instance {
            Some(kw) => {
                let mark = Mark::Instance;
                self.cst.push_decl(Decl::Marked { kw, mark, inner })
            }
            None => inner,
        })
    }

    fn fixity(&mut self) -> PResult<Fixity> {
        let assoc = match self.peek() {
            TokKind::Rw(Rw::Infix) => Assoc::Non,
            TokKind::Rw(Rw::Infixl) => Assoc::Left,
            _ => Assoc::Right,
        };
        let kw = self.bump();
        let level = match self.peek() {
            TokKind::Numeral(_) => self.bump(),
            TokKind::BigNumeral => return Err(self.too_large(NumeralReadAs::APrecedenceLevel)),
            _ => return Err(self.expected(Wanted::APrecedenceLevel)),
        };
        let mut names = Vec::new();
        while self.at(TokKind::Name) {
            names.push(self.bump());
        }
        if names.is_empty() {
            return Err(self.expected(Wanted::OperatorNamesOfAFixity));
        }
        Ok(Fixity {
            kw,
            assoc,
            level,
            names,
        })
    }

    /// `{ℓ ℓ'}`: a brace group holding only names — after a data type's, record's, module's or
    /// definition's name. A brace group with `:` or `=` inside is not one.
    fn level_params(&mut self) -> PResult<Option<LevelParams>> {
        if !self.at(TokKind::LBrace) {
            return Ok(None);
        }
        let scan = self.group(self.pos)?;
        if scan.colon || scan.eq {
            return Ok(None);
        }
        let open = self.bump();
        let (mut names, mut bounds) = (Vec::new(), Vec::new());
        while (self.at(TokKind::Name) && !self.at_name_text("≥")) || self.at(TokKind::LParen) {
            let opened = self.at(TokKind::LParen).then(|| self.bump());
            let name = self.expect_name(Wanted::LevelParameterNames)?;
            names.push(name);
            if opened.is_some() || (names.len() == 1 && self.at_name_text("≥")) {
                if !self.at_name_text("≥") {
                    return Err(self.expected(Wanted::LevelParameterNames));
                }
                self.bump();
                let least = self.level()?;
                self.cst.bounds.push((name, least.clone()));
                let parentheses = match opened {
                    Some(opened) => Some((opened, self.close(opened)?)),
                    None => None,
                };
                bounds.push(LevelBound {
                    name,
                    least,
                    parentheses,
                });
                if opened.is_none() {
                    break;
                }
            }
        }
        if names.is_empty() || !self.at(TokKind::RBrace) {
            return Err(self.expected(Wanted::LevelParameterNames));
        }
        let close = self.close(open)?;
        Ok(Some(LevelParams {
            open,
            names,
            bounds,
            close,
        }))
    }

    /// Binders up to (not including) the token `stop`.
    fn telescope(&mut self, stop: Rw) -> PResult<Vec<Binder>> {
        let mut tele = Vec::new();
        while !self.at_rw(stop) {
            match self.binder()? {
                Some(b) => tele.push(b),
                None => {
                    return Err(self.expected(Wanted::ABinderOr { stop }));
                }
            }
        }
        Ok(tele)
    }

    /// Is a signature's head next — `Name :` or `Name {ℓ̄} :` (a brace group of bare names, then
    /// the colon)?
    fn sig_ahead(&mut self) -> PResult<bool> {
        if self.kind(self.pos + 1) == TokKind::Rw(Rw::Colon) {
            return Ok(true);
        }
        if self.kind(self.pos + 1) != TokKind::LBrace {
            return Ok(false);
        }
        let scan = self.group(self.pos + 1)?;
        Ok(!scan.colon && !scan.eq && self.kind(scan.close + 1) == TokKind::Rw(Rw::Colon))
    }

    /// `record {}`, `record { ..` or `record { x =`, with which a clause of an operator may begin.
    fn at_a_records_pattern(&self) -> bool {
        self.at_rw(Rw::Record)
            && self.kind(self.pos + 1) == TokKind::LBrace
            && (matches!(
                self.kind(self.pos + 2),
                TokKind::RBrace | TokKind::Rw(Rw::Rest)
            ) || self.kind(self.pos + 3) == TokKind::Rw(Rw::Eq))
    }

    fn at_the_mark_instance(&self) -> bool {
        self.at(TokKind::Name) && is_the_mark_instance(self.src, self.toks, self.pos)
    }

    /// `instance`, the other marks, and a signature.
    fn instance(&mut self) -> PResult<Decl> {
        let (kw, next) = (self.bump(), self.pos);
        if self.at(TokKind::Name) && self.at_the_mark_pattern() {
            return Err(self.finds(next, |_| Finding::MarksOutOfOrder));
        }
        let inner = self.decl()?;
        let mut under = inner;
        while let Decl::Marked { inner, .. } = self.cst.decl(under) {
            under = *inner;
        }
        if !matches!(self.cst.decl(under), Decl::Sig { .. }) {
            return Err(self.finds(next, |_| Finding::InstanceBeforeNoSignature));
        }
        let mark = Mark::Instance;
        Ok(Decl::Marked { kw, mark, inner })
    }

    /// At `unfolding`: whether `K =` follows.
    fn at_a_bundle(&self) -> bool {
        let kind = |k: usize| self.toks.toks.get(self.pos + k).map(|it| it.kind);
        (kind(1), kind(2)) == (Some(TokKind::Name), Some(TokKind::Rw(Rw::Eq)))
    }

    fn bundle(&mut self) -> PResult<Decl> {
        let (kw, name, eq) = (self.bump(), self.bump(), self.bump());
        let one = |p: &mut Self| match p.peek() {
            TokKind::Name | TokKind::QName => Ok(p.bump()),
            _ => Err(p.expected(Wanted::NamesOfTheDefinitionsToUnfold)),
        };
        let open = self.at(TokKind::LParen).then(|| self.bump());
        let mut names = vec![one(self)?];
        let mut last = names[0];
        if let Some(open) = open {
            if self.at(TokKind::Comma) {
                self.bump();
                names.extend(self.separated(TokKind::Comma, TokKind::RParen, one)?);
            }
            last = self.close(open)?;
        } else if matches!(self.peek(), TokKind::Name | TokKind::QName | TokKind::Comma) {
            return Err(self.finds(self.pos, |_| Finding::BundleWithoutParentheses));
        }
        Ok(Decl::Bundle {
            kw,
            name,
            eq,
            names,
            last,
        })
    }

    fn at_the_mark_pattern(&self) -> bool {
        is_the_mark_pattern(self.src, self.toks, self.pos)
    }

    /// `f {ℓ̄}? : A` — the level parameters after the name, before the colon, as on `data`,
    /// `record` and `module` heads and in the core text format: they are schematic parameters of
    /// the declaration, not binders of the type.
    fn sig(&mut self) -> PResult<Decl> {
        let name = self.bump();
        let levels = self.level_params()?;
        let colon = self.expect_rw(Rw::Colon)?;
        let ty = self.expr()?;
        Ok(Decl::Sig {
            name,
            colon,
            levels,
            ty,
        })
    }

    fn def(&mut self) -> PResult<Decl> {
        let start = self.pos;
        let lhs = self
            .seq(Vec::new())
            .map_err(|e| self.noting_a_copattern(start, e))
            .map_err(|e| self.noting_a_reserved_word(start, e))?;
        if !self.at_rw(Rw::Eq) {
            let mut neither = self.finds_in(start, start..self.pos, move |this| {
                Finding::NeitherSignatureNorDefinition {
                    begins: this.quoted(start),
                    before: this.token(this.pos),
                }
            });
            // (a symbol from another language in place of `:` or `=`; words other than `rewrite` are skipped, since a word may be a variable)
            let signs = (start..self.pos)
                .map(|j| self.text(j))
                .filter(|t| !t.starts_with(char::is_alphabetic) || *t == "rewrite");
            if self.written_so_elsewhere(start).is_none()
                && let Some(sign) = signs.into_iter().find(|t| crate::habits::way(t).is_some())
            {
                let written = found::quoted(sign);
                found::noting(&mut neither.message, Note::WrittenSoElsewhere { written });
            } else if self.text(start).ends_with(':') {
                neither = self.noting_a_slip(Slip::ColonSetTight, neither);
            } else if self.written_so_elsewhere(start).is_none() {
                neither = self.noting_several_names(start, neither);
            }
            return Err(self.noting_a_reserved_word(start, neither));
        }
        let eq = self.bump();
        let body = self.expr()?;
        let wh = if self.at_rw(Rw::Where) {
            let kw = self.bump();
            let block = self.block(kw, |p| p.where_decl())?;
            if block.items.is_empty() {
                return Err(self.finds(self.pos_of(kw), |_| Finding::WhereBlockWithNoDeclaration));
            }
            Some(block)
        } else {
            None
        };
        Ok(Decl::Def { lhs, eq, body, wh })
    }

    /// The common head of `data` and `record`: `kw Name {ℓ̄}? params : type where`.
    fn decl_head(&mut self, what: Wanted) -> PResult<DeclHead> {
        let kw = self.bump();
        let name = self.expect_name(what)?;
        let levels = self.level_params()?;
        let params = self
            .telescope(Rw::Colon)
            .map_err(|e| self.in_a_head(kw, e))?;
        let colon = self.expect_rw(Rw::Colon)?;
        let ty = self.expr()?;
        let where_kw = self
            .expect_rw(Rw::Where)
            .map_err(|e| self.in_a_head(kw, e))?;
        Ok(DeclHead {
            kw,
            name,
            levels,
            params,
            colon,
            ty,
            where_kw,
        })
    }

    fn data(&mut self) -> PResult<DataDecl> {
        let DeclHead {
            kw,
            name,
            levels,
            params,
            colon,
            ty,
            where_kw,
        } = self.decl_head(Wanted::NameOfADataType)?;
        let cons = self.block(where_kw, |p| {
            if matches!(p.peek(), TokKind::Rw(Rw::Infix | Rw::Infixl | Rw::Infixr)) {
                return Ok(ConDecl::Fixity(p.fixity()?));
            }
            let mut names = Vec::new();
            while p.at(TokKind::Name) {
                names.push(p.bump());
            }
            if names.is_empty() {
                let e = p.expected_name(Wanted::AConstructorName);
                return Err(match p.peek() {
                    TokKind::Rw(Rw::Bar) => p.noting_a_slip(Slip::LeadingBar, e),
                    _ => e,
                });
            }
            if p.at(TokKind::LBrace) {
                return Err(p.finds(p.pos, |_| Finding::ConstructorDeclaresLevelParameters));
            }
            let colon = p.expect_rw(Rw::Colon)?;
            let ty = p.expr()?;
            Ok(ConDecl::Con { names, colon, ty })
        })?;
        Ok(DataDecl {
            kw,
            name,
            levels,
            params,
            colon,
            ty,
            cons,
        })
    }

    fn record(&mut self) -> PResult<RecordDecl> {
        let DeclHead {
            kw,
            name,
            levels,
            params,
            colon,
            ty,
            where_kw,
        } = self.decl_head(Wanted::NameOfARecord)?;
        let mut items = Vec::new();
        self.block(where_kw, |p| {
            if matches!(p.peek(), TokKind::Rw(Rw::Infix | Rw::Infixl | Rw::Infixr)) {
                return p.fixity().map(|f| items.push(FieldDecl::Fixity(f)));
            }
            let public = p.at_rw(Rw::Pub).then(|| p.bump());
            // (`open : T` names a field by the reserved word, which `label` refuses)
            if p.at_rw(Rw::Open) && p.kind(p.pos + 1) != TokKind::Rw(Rw::Colon) {
                return p.field_open(public, items.last_mut());
            }
            let name = p.label()?;
            if p.at(TokKind::LBrace) {
                return Err(p.finds(p.pos, |_| Finding::FieldDeclaresLevelParameters));
            }
            let alias = p.field_alias()?;
            let colon = (p.expect_rw(Rw::Colon))
                .map_err(|e| p.noting_several_names(p.pos - 1, p.noting_an_instance(e)))?;
            let ty = p.expr()?;
            items.push(FieldDecl::Field {
                public,
                name,
                alias,
                colon,
                ty,
                opened: None,
            });
            Ok(())
        })?;
        let fields = Block {
            kw: where_kw,
            items,
        };
        Ok(RecordDecl {
            kw,
            name,
            levels,
            params,
            colon,
            ty,
            fields,
        })
    }

    /// `open f use *` or `open f use` and a list, in a record's body, from the word `open` on. `above`: the item before it, which must be the field `f`.
    fn field_open(&mut self, public: Option<TokIx>, above: Option<&mut FieldDecl>) -> PResult<()> {
        let kw = self.bump();
        let field = self.label()?;
        let use_kw = self.expect(TokKind::Rw(Rw::Use), Wanted::WhatAnOpenedFieldBrings)?;
        let (list, last) = match self.peek() {
            _ if self.at_name_text("*") => (None, self.bump()),
            TokKind::LBrace | TokKind::Name | TokKind::Numeral(_) => {
                let list = self.list_of_an_open(use_kw)?;
                let close = list.close;
                (Some(list), close)
            }
            _ => return Err(self.expected(Wanted::WhatAnOpenedFieldBrings)),
        };
        match above {
            Some(FieldDecl::Field {
                name,
                opened: opened @ None,
                ..
            }) if self.toks.text(self.src, *name) == self.toks.text(self.src, field) => {
                *opened = Some(FieldOpen {
                    public,
                    kw,
                    field,
                    list,
                    last,
                });
                Ok(())
            }
            _ => Err(self.finds(self.pos_of(field), |_| Finding::OpenNotUnderItsField)),
        }
    }

    fn module(&mut self) -> PResult<Decl> {
        let kw = self.bump();
        if self.header && self.open_blocks == 0 {
            let levels = self.level_params()?;
            let mut params = Vec::new();
            while let Some(binder) = self.binder()? {
                params.push(binder);
            }
            if self.at_rw(Rw::Where) {
                return Err(self.finds(self.pos, |_| Finding::ModuleLineOfAnotherForm));
            }
            let items = Vec::new();
            return Ok(Decl::Module {
                kw,
                underscore: None,
                own: None,
                name: None,
                in_the_header: false,
                again: Vec::new(),
                levels,
                params,
                body: Block {
                    kw: self.ix(),
                    items,
                },
            });
        }
        if !self.at_rw(Rw::Underscore) {
            return Err(self.finds(self.pos, |_| Finding::ModuleLineOfAnotherForm));
        }
        let underscore = Some(self.bump());
        let levels = self.level_params()?;
        let params = self.telescope(Rw::Where)?;
        let (where_kw, from) = (self.expect_rw(Rw::Where)?, self.cst.decls.len());
        self.sections.0 += 1;
        let body = self.block(where_kw, |p| p.decl())?;
        self.sections.0 -= 1;
        self.sections.1 |= self.lines_of_a_block(from, true)?;
        Ok(Decl::Module {
            kw,
            underscore,
            own: None,
            name: None,
            in_the_header: false,
            again: Vec::new(),
            levels,
            params,
            body,
        })
    }

    fn a_named_block_at(&self, i: usize) -> bool {
        let next = self.kind(i + 2);
        (self.kind(i), self.kind(i + 1)) == (TokKind::Rw(Rw::Mod), TokKind::Name)
            && (matches!(next, TokKind::Rw(Rw::Where) | TokKind::Name) || next.opens_bracket())
    }

    fn a_named_block_ahead(&self) -> bool {
        let at = self.pos + usize::from(self.at_rw(Rw::Pub));
        self.a_named_block_at(at) && !self.the_files_line_at(at)
    }

    /// `mod X {ℓ̄} Γ where` and its body.
    #[inline(never)]
    fn named_block(&mut self) -> PResult<Decl> {
        let (kw, at, name) = (self.bump(), self.pos, self.bump());
        let (levels, mut again) = (self.level_params()?, Vec::new());
        let a_name = |p: &Self| match p.peek() {
            TokKind::LBrace if p.text(p.pos + 1) == "≥" => false,
            TokKind::LBrace | TokKind::LInstance => p.kind(p.pos + 2).closes_bracket(),
            next => next == TokKind::Name,
        };
        while a_name(self) {
            again.extend(self.lam_binder()?);
        }
        let names = (self.pos + 1..).take_while(|k| self.kind(*k) == TokKind::Name);
        if self.at(TokKind::LBrace) && self.kind(self.pos + 1 + names.count()).closes_bracket() {
            return Err(self.finds(self.pos, |_| Finding::NamesOfAReopeningInOneBrace));
        }
        let params = match again.is_empty() {
            true => self.telescope(Rw::Where)?,
            false => Vec::new(),
        };
        let where_kw = self.expect_rw(Rw::Where)?;
        self.blocks
            .insert(self.toks.text(self.src, TokIx(at as u32)));
        let (from, nested) = (self.cst.decls.len(), self.open_blocks > 0);
        self.open_blocks += 1;
        let body = self.block(where_kw, |p| p.decl())?;
        self.open_blocks -= 1;
        if body.items.is_empty() {
            return Err(self.finds(at - 1, |_| Finding::NamedBlockWithNoDeclaration));
        }
        self.header &= !nested;
        self.lines_of_a_block(from, false)?;
        Ok(Decl::Module {
            kw,
            underscore: Some(name),
            own: None,
            name: Some(name),
            in_the_header: self.header,
            again,
            levels,
            params,
            body,
        })
    }

    /// `e`, unless it lies in the first line of a named block, and that breaks off behind a brace at `at`.
    #[cold]
    fn unless_in_braces(&self, at: usize, e: SyntaxError) -> SyntaxError {
        let line = |k: usize| self.toks.get(TokIx(k as u32)).line;
        let begun = (at..self.pos).any(|k| self.kind(k) == TokKind::Rw(Rw::Where));
        match self.kind(at) == TokKind::LBrace && line(at) < line(at + 1) && !begun {
            true => self.finds(at, |_| Finding::NamedBlockInBraces),
            false => e,
        }
    }

    /// The line of a named block further down that is spelled as the path which is next begins.
    #[cold]
    fn block_below(&self) -> Option<u64> {
        let text = |k: usize| self.toks.text(self.src, TokIx(k as u32));
        let first = antt_text::show::first_name(text(self.pos + 1));
        let mut below = (self.pos + 1..).take_while(|k| self.kind(*k) != TokKind::Eof);
        let at = below.find(|k| self.a_named_block_at(*k) && text(k + 1) == first)?;
        Some(u64::from(self.toks.get(TokIx(at as u32)).line) + 1)
    }

    /// Holds the `use` lines among the declarations since there were `from`, or the `plain` ones, to what a block may have. Whether one applies nothing.
    fn lines_of_a_block(&mut self, from: usize, plain: bool) -> PResult<bool> {
        let mut any = false;
        for d in &mut self.cst.decls[from..] {
            if let Decl::Use(line) = d
                && !(plain && line.applied.is_some())
            {
                (line.in_the_body, any) = (true, any || line.applied.is_none());
                let gives = |it: &Applied| it.rest.is_some();
                if line.applied.as_ref().is_some_and(gives)
                    || (line.leaves(false, false).iter())
                        .any(|it| it.syntax || it.glob(self.src, self.toks))
                {
                    let at = (line.kw.0 - self.base) as usize;
                    return Err(self.finds(at, |_| Finding::NoLineForANamedBlock));
                }
            }
        }
        Ok(any)
    }

    /// Whether the `use` that is next may stand below the header: it applies a module, stands in a named block, begins at one, or lists items in a `mod _` block.
    fn a_line_among_declarations(&self) -> bool {
        let first =
            || antt_text::show::first_name(self.toks.text(self.src, TokIx(self.pos as u32 + 1)));
        self.at_a_line_that_applies_a_module()
            || self.open_blocks > 0
            || self.sections.0 > 0 && self.at_rw(Rw::From)
            || self.blocks.contains(first())
    }

    /// Whether `mod M {ℓ̄} Γ where` begins at `i`, at the top level and with nothing indented below it: the file is its body.
    fn the_files_line_at(&self, i: usize) -> bool {
        let mut open = 0usize;
        let ends = |k: &usize| {
            let kind = self.kind(*k);
            open = (open + usize::from(kind.opens_bracket()))
                .saturating_sub(kind.closes_bracket().into());
            kind == TokKind::Eof
                || open == 0 && (kind.is_virtual() || kind == TokKind::Rw(Rw::Where))
        };
        let word = (i..).find(ends).expect("a text ends");
        let empty = [TokKind::Rw(Rw::Where), TokKind::VOpen, TokKind::VClose];
        self.kind(i) == TokKind::Rw(Rw::Mod)
            && self.kind(i + 1) == TokKind::Name
            && self.open_blocks == 0
            && (word..).zip(empty).all(|(k, kind)| self.kind(k) == kind)
    }

    fn the_files_line(&mut self) -> PResult<Decl> {
        let (kw, own) = (self.bump(), Some(self.bump()));
        let levels = self.level_params()?;
        let params = self.telescope(Rw::Where)?;
        let where_kw = self.expect_rw(Rw::Where)?;
        Ok(Decl::Module {
            kw,
            underscore: None,
            own,
            name: None,
            in_the_header: false,
            again: Vec::new(),
            levels,
            params,
            body: self.block(where_kw, |p| p.decl())?,
        })
    }

    /// Whether a line of the header is next: `use`, `from`, `mod X` or `mod X where`, perhaps after marks, or `module` and a bracket.
    fn header_line_ahead(&self) -> bool {
        let mut i = self.pos;
        if self.kind(i) == TokKind::Rw(Rw::Module) {
            return self.kind(i + 1).opens_bracket();
        } else if self.header && self.kind(i) == TokKind::Rw(Rw::Mod) && self.the_files_line_at(i) {
            return true;
        }
        while matches!(self.kind(i), TokKind::Rw(Rw::Pub | Rw::Unfoldable)) {
            i += 1;
        }
        matches!(self.kind(i), TokKind::Rw(Rw::Use | Rw::From | Rw::Mod))
            && !matches!(self.kind(i + 1), TokKind::Rw(Rw::Colon | Rw::Underscore))
            && !(self.a_named_block_at(i) && self.kind(i + 2) != TokKind::Rw(Rw::Where))
    }

    /// A declaration with `unfoldable`, `abbrev`, `axiom` or `pub` in front of it; the parser stands at the first of them.
    /// The marks come in that one order (what is said of the body first, and `pub` next to the name), each at most
    /// once, on the line of what they mark. `axiom` says that there is no body, so it stands beside neither of the first two, and in front of a
    /// signature alone.
    fn marked(&mut self) -> PResult<Decl> {
        const ORDER: [Rw; 4] = [Rw::Unfoldable, Rw::Abbreviation, Rw::Axiom, Rw::Pub];
        let rank = |w: Rw| ORDER.iter().position(|o| *o == w);
        let mut marks: Vec<(TokIx, Rw)> = Vec::new();
        while let TokKind::Rw(word) = self.peek()
            && let Some(r) = rank(word)
            // (`pub : T` declares the word as a name: `decl`'s arm on reserved words says so)
            && !self.sig_ahead()?
        {
            match marks.last().and_then(|(_, last)| rank(*last)) {
                Some(last) if last == r => {
                    return Err(
                        self.finds(self.pos, move |_| Finding::MarkWrittenTwice { mark: word })
                    );
                }
                Some(last) if last > r => {
                    return Err(self.finds(self.pos, |_| Finding::MarksOutOfOrder));
                }
                Some(_) if word == Rw::Axiom => {
                    let of_a_body = marks.last().map_or(Rw::Abbreviation, |(_, w)| *w);
                    return Err(
                        self.finds(self.pos, move |_| Finding::MarkOfABodyOnAnAxiom {
                            mark: of_a_body,
                        }),
                    );
                }
                _ => marks.push((self.bump(), word)),
            }
        }
        if self.at(TokKind::Name) && self.at_the_mark_pattern() || self.at_the_mark_instance() {
            return Err(self.finds(self.pos, |_| Finding::MarksOutOfOrder));
        }
        let has = |w: Rw| marks.iter().any(|(_, m)| *m == w);
        // (a reserved word where a signature's name stands, `pub let : N`, goes on to `decl`, whose arm on reserved words says
        // how to escape it. A word that opens a declaration of its own, `pub data : T`, is told by that declaration's
        // parser what it wants next; none of them takes a `:` there, so no mark comes to stand where it must not)
        let signature =
            matches!(self.peek(), TokKind::Name | TokKind::Rw(_)) && self.sig_ahead()?;
        let before = match self.peek() {
            _ if signature => None,
            // (a name goes on to `decl`, as below: `axiom f (n : ℕ) : ℕ` is told of its binders as `f (n : ℕ) : ℕ` is)
            _ if has(Rw::Axiom) && self.peek() != TokKind::Name => {
                Some(MarksBefore::AxiomBeforeNoSignature)
            }
            TokKind::Rw(Rw::Use | Rw::From) if !has(Rw::Abbreviation) => None,
            TokKind::Rw(Rw::Mod)
                if has(Rw::Pub) && self.header && self.the_files_line_at(self.pos) =>
            {
                return Err(self.finds(self.pos, |_| Finding::PubOnTheFilesLine));
            }
            TokKind::Rw(Rw::Mod)
                if has(Rw::Pub) && self.kind(self.pos + 1) == TokKind::Rw(Rw::Underscore) =>
            {
                Some(MarksBefore::PubBeforeABlock)
            }
            TokKind::Rw(Rw::Mod | Rw::Data | Rw::Record | Rw::Ruleset)
                if marks.len() == 1 && has(Rw::Pub) =>
            {
                None
            }
            // (a block unfolds as a whole, so what is said of the body stands on the block, and `pub` on its members)
            TokKind::Rw(Rw::Mutual) if !has(Rw::Pub) => None,
            TokKind::Rw(Rw::Mutual | Rw::Module) if has(Rw::Pub) => {
                Some(MarksBefore::PubBeforeABlock)
            }
            TokKind::Rw(
                Rw::Use | Rw::From | Rw::Mod | Rw::Data | Rw::Record | Rw::Ruleset | Rw::Module,
            ) => Some(MarksBefore::MarkOfABodyBeforeNoDefinition),
            TokKind::Rw(Rw::Unfolding) if self.at_a_bundle() => (marks.len() > 1 || !has(Rw::Pub))
                .then_some(MarksBefore::MarkOfABodyBeforeNoDefinition),
            TokKind::Rw(Rw::Unfolding) => Some(MarksBefore::AnUnfoldingLine),
            // (a clause: the scope checker refuses the mark, at the word, and the clause still counts)
            TokKind::Name => None,
            _ => Some(MarksBefore::NoDeclaration),
        };
        if let Some(before) = before {
            let last = marks.last().map_or(Rw::Pub, |(_, w)| *w);
            return Err(
                self.finds(self.pos, move |this| Finding::MarksBeforeWhatTakesNone {
                    last,
                    before,
                    found: this.token(this.pos),
                }),
            );
        }
        let inner = self.decl()?;
        let under = |(kw, word): (TokIx, Rw), inner: DeclId| Decl::Marked {
            kw,
            mark: match word {
                Rw::Pub => Mark::Pub,
                Rw::Abbreviation => Mark::Abbreviation,
                Rw::Axiom => Mark::Axiom,
                _ => Mark::Unfoldable,
            },
            inner,
        };
        let first = marks.remove(0);
        let inner = (marks.into_iter().rev()).fold(inner, |d, m| self.cst.push_decl(under(m, d)));
        Ok(under(first, inner))
    }

    /// `use (a.b`, `use a.b t` or `from a.b t`.
    fn at_a_line_that_applies_a_module(&self) -> bool {
        let third = self.pos + 2;
        match self.peek() {
            TokKind::Rw(Rw::From) => self.kind(third) != TokKind::Rw(Rw::Use),
            TokKind::Rw(Rw::Use) => {
                self.kind(self.pos + 1) == TokKind::LParen
                    || self.kind(third) == TokKind::Rw(Rw::Rest)
                    || self.item_start_at(third)
            }
            _ => false,
        }
    }

    /// `use tree` or `from a.b use list` (docs/packaging.md §1; `cst::UseDecl`).
    fn use_decl(&mut self) -> PResult<UseDecl> {
        let (from, kw) = (self.at_rw(Rw::From), self.bump());
        let use_tree::Read { tree, below, from } = use_tree::read(self, from)?;
        let applied = self.applied.take();
        let goes_into = matches!(self.peek(), TokKind::ProjName | TokKind::Dot);
        if from.is_none() && (self.at(TokKind::LBrace) || (applied.is_some() && goes_into)) {
            return Err(self.finds(self.pos, |_| Finding::ModuleAppliedInAnotherForm));
        }
        Ok(UseDecl {
            kw,
            tree,
            below,
            applied,
            in_the_body: !self.header,
            from,
        })
    }

    /// `open t use` and a list (docs/surface-syntax.md §2.2 "record", open; `cst::OpenDecl`).
    fn open_decl(&mut self) -> PResult<OpenDecl> {
        let kw = self.bump();
        let start = self.pos;
        let value = self.expr()?;
        if let Some(hole) = self.a_hole_since(start) {
            return Err(self.finds(hole, |_| Finding::HoleInTheValueOfAnOpen));
        }
        if self.peek() != TokKind::Rw(Rw::Use)
            && (self.blocks).contains(self.toks.text(self.src, TokIx(start as u32)))
        {
            return Err(self.finds(start - 1, |_| Finding::OpenOfANamedBlock));
        }
        let use_kw = self.expect(TokKind::Rw(Rw::Use), Wanted::TheListOfAnOpen)?;
        let using = self.list_of_an_open(use_kw)?;
        Ok(OpenDecl { kw, value, using })
    }

    fn a_hole_since(&self, start: usize) -> Option<usize> {
        (start..self.pos).find(|&i| {
            matches!(
                self.kind(i),
                TokKind::Hole | TokKind::NamedHole | TokKind::HoleOpen
            )
        })
    }

    /// The list after the `use` of an `open` line.
    fn list_of_an_open(&mut self, kw: TokIx) -> PResult<UsingList> {
        let (mut items, mut groups) = (Vec::new(), Vec::new());
        // TODO: delete the outer braces, once the texts have none
        let bare = (!self.at(TokKind::LBrace)).then_some(kw);
        let (open, close) = self.fields_to_open(bare, &mut Vec::new(), &mut items, &mut groups)?;
        Ok(UsingList {
            kw,
            open,
            items,
            groups,
            close,
        })
    }

    /// `{a [as b], f.a, f.{…}, …}`, under the fields `under`: its two braces. With no braces, behind the `use` at `bare`: that word and the last token.
    fn fields_to_open(
        &mut self,
        bare: Option<TokIx>,
        under: &mut Vec<TokIx>,
        items: &mut Vec<UsingItem>,
        groups: &mut Vec<FieldGroup>,
    ) -> PResult<(TokIx, TokIx)> {
        // groups nest
        self.probe()?;
        let open = bare.unwrap_or_else(|| self.bump());
        let a_field = matches!(self.peek(), TokKind::Name | TokKind::Numeral(_));
        if bare.is_some() && (!a_field || self.at_name_text("*")) {
            return Err(self.expected(Wanted::TheListOfAnOpen));
        } else if bare.is_none() && self.at(TokKind::RBrace) {
            return Err(self.finds(self.pos, |_| Finding::ListOfAnOpenIsEmpty));
        }
        // (copied once for the names of a group, so that a chain of groups costs its length once)
        let mut shared: Option<std::sync::Arc<[TokIx]>> = None;
        let close = bare.map_or(TokKind::RBrace, |_| TokKind::Eof);
        self.separated(TokKind::Comma, close, |p| {
            if bare.is_some() && p.at_the_end_of_an_item() {
                return Ok(());
            } else if bare.is_some() && p.at_name_text("*") {
                return Err(p.finds(p.pos, |_| Finding::StarBesideMore));
            }
            let around = under.len();
            let name = loop {
                let field = match p.peek() {
                    TokKind::Numeral(n) if p.text(p.pos) == n.to_string() => p.bump(),
                    _ => p.expect_name(Wanted::AFieldOfTheRecord)?,
                };
                if !p.at_a_tight_dot(field)? {
                    break field;
                }
                p.bump();
                under.push(field);
                if p.at(TokKind::LBrace) {
                    let (open, close) = p.fields_to_open(None, under, items, groups)?;
                    under.truncate(around);
                    groups.push(FieldGroup { field, open, close });
                    return Ok(());
                }
            };
            let alias = if p.at_rw(Rw::As) {
                Some((p.bump(), p.expect_name(Wanted::NameToOpenItAs)?))
            } else {
                None
            };
            items.push(UsingItem {
                under: match under.len() == around {
                    true => shared.get_or_insert_with(|| under[..].into()).clone(),
                    false => under[..].into(),
                },
                name,
                alias,
            });
            under.truncate(around);
            Ok(())
        })?;
        match bare {
            Some(_) => Ok((open, TokIx(self.ix().0 - 1))),
            None => Ok((open, self.close(open)?)),
        }
    }

    /// Whether a dot follows `path`, the token just read. A space on either side of the dot is refused.
    fn at_a_tight_dot(&self, path: TokIx) -> PResult<bool> {
        if !self.at(TokKind::Dot) {
            return Ok(false);
        }
        let (before, at, after) = (
            self.toks.span(path).end,
            self.toks.span(self.ix()),
            self.toks.span(TokIx(self.ix().0 + 1)).start,
        );
        if before != at.start || at.end != after {
            return Err(self.finds(self.pos, |_| Finding::SpaceRoundTheDotOfAGroup));
        }
        Ok(true)
    }

    fn separated<T>(
        &mut self,
        sep: TokKind,
        close: TokKind,
        mut one: impl FnMut(&mut Self) -> PResult<T>,
    ) -> PResult<Vec<T>> {
        let mut out = Vec::new();
        while !self.at(close) {
            out.push(one(self)?);
            if self.at(sep) {
                self.bump();
            } else {
                break;
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------------ binders

    /// A reserved word where a binder's name must stand — `(com : A)`, `{in : A}`, `λ coe.`,
    /// `let as = …`: the error says so, rather than whatever the word's own grammar would make
    /// of what follows (`com` applied to `:`, say). (Out of line: it is asked where a binder is read, in functions that recurse as deep as the text nests, and its result, an error or none, is as wide as an error.)
    #[inline(never)]
    fn reserved_as_binder(&self, i: usize) -> Option<SyntaxError> {
        match self.kind(i) {
            TokKind::Rw(rw) if rw.is_wordlike() && rw != Rw::Underscore => {
                Some(self.finds(i, move |_| Finding::ReservedWordAsABinder { word: rw }))
            }
            _ => None,
        }
    }

    /// Adds a note to `e`, an error in the pattern that began at token `start`, if a reserved word in
    /// it may have been meant as a name: the word where reading stopped (`f as bs = as`), or the one
    /// that took the names and `_` before a sign that ends a pattern for its arguments (`f com W = W`).
    /// Never `let`, `λ`, `where`, `Type`, `𝕀`, `𝔽` (far more often themselves). Not where `e` shows the escape already or calls the word a part of a name.
    fn noting_a_reserved_word(&self, start: usize, mut e: SyntaxError) -> SyntaxError {
        let ended = matches!(
            self.peek(),
            TokKind::Rw(Rw::Eq | Rw::MapsTo) | TokKind::RParen | TokKind::Comma
        );
        let took_the_names = (start..self.pos)
            .rev()
            .find(|&i| !matches!(self.kind(i), TokKind::Name | TokKind::Rw(Rw::Underscore)))
            .filter(|_| ended);
        let word =
            (Some(self.pos).into_iter().chain(took_the_names)).find_map(|i| match self.kind(i) {
                TokKind::Rw(
                    Rw::Let | Rw::Unfold | Rw::Lambda | Rw::Where | Rw::Type | Rw::I | Rw::F,
                ) => None,
                TokKind::Rw(rw) => rw.escaped().map(|name| (rw, name)),
                _ => None,
            });
        if let Some((rw, name)) = word
            && !e.message.finding().contains(&name)
            && !e
                .message
                .finding()
                .contains(&format!("the part `{}`", rw.spelling()))
        {
            found::noting(&mut e.message, Note::IfMeantAsAName { word: rw });
        }
        e
    }

    /// `(`, `{` or `⦃`, then names among which a reserved word stands, then `:` — a typed binder but
    /// for that word: its error (else `None`, and the group parses as whatever it is).
    fn reserved_in_binder_group(&self) -> Option<SyntaxError> {
        if !matches!(
            self.peek(),
            TokKind::LParen | TokKind::LBrace | TokKind::LInstance
        ) {
            return None;
        }
        let mut i = self.pos + 1;
        let mut bad = None;
        loop {
            match self.kind(i) {
                TokKind::Name | TokKind::Rw(Rw::Underscore) => {}
                // `let` and `λ` head binding forms of their own inside the parentheses — `(let x
                // : A = e in …)` — and report a reserved name themselves
                TokKind::Rw(Rw::Let | Rw::Unfold | Rw::Lambda | Rw::Do) => return None,
                TokKind::Rw(rw) if rw.is_wordlike() => bad = bad.or(Some(i)),
                _ => break,
            }
            i += 1;
        }
        if self.kind(i) == TokKind::Rw(Rw::Colon) {
            bad.and_then(|b| self.reserved_as_binder(b))
        } else {
            None
        }
    }

    /// `( Name+ :` — the start of a typed binder (names may be `_`).
    fn typed_binder_ahead(&self) -> bool {
        if !self.at(TokKind::LParen) {
            return false;
        }
        let mut i = self.pos + 1;
        let mut n = 0;
        while matches!(self.kind(i), TokKind::Name | TokKind::Rw(Rw::Underscore)) {
            i += 1;
            n += 1;
        }
        n > 0 && self.kind(i) == TokKind::Rw(Rw::Colon)
    }

    /// `blanks`: `_` counts as a name.
    fn binder_names(&mut self, blanks: bool) -> Vec<TokIx> {
        let mut names = Vec::new();
        while self.at(TokKind::Name) || (blanks && self.at_rw(Rw::Underscore)) {
            names.push(self.bump());
        }
        names
    }

    /// `(x y : A)` — the caller has checked `typed_binder_ahead`.
    fn typed_binder(&mut self) -> PResult<TypedBinder> {
        let open = self.bump();
        let names = self.binder_names(true);
        let colon = self.expect_rw(Rw::Colon)?;
        let ty = self.expr()?;
        let close = self.close(open)?;
        Ok(TypedBinder {
            open,
            names,
            colon,
            ty,
            close,
        })
    }

    /// One Π/telescope binder if one is next: `(x : A)`, `{x : A}`, `⦃x : A⦄`, `[ φ ]`.
    fn binder(&mut self) -> PResult<Option<Binder>> {
        if let Some(e) = self.reserved_in_binder_group() {
            return Err(e);
        }
        if self.typed_binder_ahead() {
            return Ok(Some(Binder::Typed(self.typed_binder()?)));
        }
        match self.peek() {
            TokKind::LBrace | TokKind::LInstance if self.group(self.pos)?.colon => {
                // (an instance argument is given by its name alone, so one called `_` could never be given)
                let blanks = self.at(TokKind::LBrace);
                let open = self.bump();
                let names = self.binder_names(blanks);
                if names.is_empty() || self.at_rw(Rw::Underscore) {
                    let names = self.name_in(open, Wanted::NamesOfAnImplicitBinder);
                    return Err(self.expected(names));
                }
                let colon = self.expect_rw(Rw::Colon)?;
                let ty = self.expr()?;
                let close = self.close(open)?;
                Ok(Some(Binder::Implicit(TypedBinder {
                    open,
                    names,
                    colon,
                    ty,
                    close,
                })))
            }
            TokKind::Rw(Rw::LBrack) if !self.group(self.pos)?.is_a_system(self.pos) => {
                let open = self.bump();
                let cof = self.cof()?;
                let close = self.close(open)?;
                Ok(Some(Binder::Cof { open, cof, close }))
            }
            _ => Ok(None),
        }
    }

    // ------------------------------------------------------------------ expressions

    fn expr(&mut self) -> PResult<ExprId> {
        // (Its rules are out of line, and nothing of this function's own outlives a call. So in a release build the compiler hands over to a rule by a jump, and a level of nesting
        // costs that rule's frame and no other's. Inlined here, the rules shared one frame as wide as all of them need together. The jump is the compiler's choice: the nests are
        // measured.)
        if self.stack.exhausted() {
            return self.too_deep_for();
        }
        match self.peek() {
            TokKind::Rw(Rw::Lambda) => self.lam(),
            TokKind::Rw(Rw::Let) => self.let_(),
            TokKind::Rw(Rw::Unfold) => self.unfold_(),
            TokKind::Rw(Rw::Do) => self.do_(),
            _ => self.pi_or_seq(),
        }
    }

    #[inline(never)]
    fn pi_or_seq(&mut self) -> PResult<ExprId> {
        let mut binders = Vec::new();
        loop {
            if let Some(e) = self.reserved_in_binder_group() {
                return Err(e);
            }
            if self.typed_binder_ahead() {
                let b = self.typed_binder()?;
                if self.at_rw(Rw::Times) {
                    // a Σ binder is an item: whatever preceded it must have been items too
                    let Some(mut items) = cof_binders_as_items(&mut binders) else {
                        return Err(self.finds(self.pos, |_| Finding::TimesContinuesAPiTelescope));
                    };
                    let times = self.bump();
                    items.push(Item::SigmaBinder { binder: b, times });
                    return self.seq_then_arrow(items);
                }
                binders.push(Binder::Typed(b));
                continue;
            }
            if self.at_rw(Rw::LBrack) && self.at_a_list(!binders.is_empty())? {
                break;
            }
            match self.binder()? {
                Some(b) => binders.push(b),
                None => break,
            }
        }
        if binders.is_empty() {
            return self.seq_then_arrow(Vec::new());
        }
        if !self.at_rw(Rw::Arrow) {
            // leading `[ φ ]` groups with no telescope arrow after them were items all along
            // (`[ φ ] [ ψ ] x`); `[ φ ] → A` took the Π path above
            if let Some(items) = cof_binders_as_items(&mut binders) {
                return self.seq_then_arrow(items);
            }
            return Err(self.no_arrow_after_the_binders());
        }
        let arrow = self.bump();
        let cod = self.expr()?;
        Ok(self.cst.push_expr(Expr::Pi {
            binders,
            arrow,
            cod,
        }))
    }

    /// Whether the `[` at hand opens a list, where a binder may stand. `[ x ]`, `[ (x) ]` and `[ x ∧ y ]` may hold a cofibration, and do in three places: behind another binder (`behind_one`);
    /// before a `→`, with nothing but bracket groups between; and as a binder's whole type, `(p : [ x ])`.
    #[inline(never)]
    fn at_a_list(&mut self, behind_one: bool) -> PResult<bool> {
        let whole = self.group(self.pos)?;
        if !whole.is_a_list(self.pos) {
            return Ok(false);
        }
        let last = whole.close - 1;
        let ends_in_a_comma = self.kind(last) == TokKind::Comma;
        let (mut inside, mut close) = (self.pos + 1, whole.close - usize::from(ends_in_a_comma));
        while self.kind(inside) == TokKind::LParen && self.group(inside)?.close + 1 == close {
            (inside, close) = (inside + 1, close - 1);
        }
        let innermost = self.group(inside - 1)?;
        let a_name = self.kind(inside) == TokKind::Name && inside + 1 == close;
        let mut after = whole.close + 1;
        // (`[ f x y ] → A` may be a list or a face under other names, which the scope checker tells)
        let no_list = behind_one || self.kind(after).opens_bracket() || innermost.sign;
        let plainly = a_name || innermost.eq || innermost.forall;
        if !(plainly || no_list) {
            return Ok(true);
        }
        let names =
            |t: &usize| matches!(self.kind(*t), TokKind::Name | TokKind::Rw(Rw::Underscore));
        let colon = (self.pos.checked_sub(1)).filter(|t| self.kind(*t) == TokKind::Rw(Rw::Colon));
        let opened = colon.and_then(|colon| (0..colon).rev().find(|t| !names(t)));
        // (the field of a record type is no binder)
        let typed = opened.is_some_and(|t| {
            self.kind(t).opens_bracket() && (t == 0 || self.kind(t - 1) != TokKind::Rw(Rw::Record))
        });
        if !(behind_one || (typed && self.kind(after).closes_bracket())) {
            while self.kind(after).opens_bracket() {
                after = self.group(after)?.close + 1;
            }
            if self.kind(after) != TokKind::Rw(Rw::Arrow) {
                return Ok(true);
            }
        }
        if !(plainly || self.reads_as_a_face(inside, close)?) {
            return Ok(true);
        }
        // (the formatter drops such a comma, so it cannot be what makes a list)
        match ends_in_a_comma {
            true => Err(self.finds(last, |_| Finding::CommaAfterACofibration)),
            false => Ok(false),
        }
    }

    fn seq_then_arrow(&mut self, first: Vec<Item>) -> PResult<ExprId> {
        let dom = self.term_seq(first)?;
        if self.at_rw(Rw::Arrow) {
            // what a tail ends is no arrow's domain. (A λ's or a `let`'s body takes any `→` that
            // follows; after a `do` block a line further left could begin with one.)
            if self.tail_end == self.pos {
                return Err(self.finds(self.pos, |_| Finding::ArrowAfterADoBlock));
            }
            let arrow = self.bump();
            let cod = self.expr()?;
            Ok(self.cst.push_expr(Expr::Arrow { dom, arrow, cod }))
        } else {
            Ok(dom)
        }
    }

    #[inline(never)]
    fn lam(&mut self) -> PResult<ExprId> {
        let kw = self.bump();
        let mut binders = Vec::new();
        loop {
            if let Some(b) = self.lam_binder()? {
                binders.push(b);
                continue;
            }
            match self.peek() {
                TokKind::Dot if !binders.is_empty() => break,
                _ if self.at_a_projection() => {
                    return Err(self.finds(self.pos, |_| Finding::ProjectionWhereBindersEnd));
                }
                TokKind::QName => {
                    return Err(self.finds(self.pos, move |this| {
                        Finding::QualifiedNameWhereBindersEnd {
                            text: this.quoted(this.pos),
                        }
                    }));
                }
                _ => {
                    return Err(self.no_lambda_binder(binders.is_empty()));
                }
            }
        }
        let dot = self.binder_dot(Wanted::DotAfterTheBoundDimension)?;
        let body = self.expr()?;
        Ok(self.cst.push_expr(Expr::Lam {
            kw,
            binders,
            dot,
            body,
        }))
    }

    /// `record { … }`: the word, the brace, the sign of its fields (`=` or `:`; none if it has no field), the fields, the closing brace.
    #[allow(clippy::type_complexity)]
    fn record_braces(&mut self) -> PResult<(TokIx, TokIx, Option<Rw>, Vec<RecField>, TokIx)> {
        let kw = self.bump();
        let (open, sign, fields, close) = self.braces_of_fields(None)?;
        Ok((kw, open, sign, fields, close))
    }

    /// `record r { f = e; … }`. The value is one token, or one bracket group with its projections, which is how the layout pass knows the braces (its rule (6)).
    #[inline(never)]
    fn record_update(&mut self) -> PResult<Item> {
        let (kw, of) = (self.bump(), self.atom()?);
        let (open, _, fields, close) = self.braces_of_fields(Some(Rw::Eq))?;
        Ok(Item::RecordUpdate {
            kw,
            of,
            open,
            fields,
            close,
        })
    }

    /// The braces of [`Self::record_braces`]. `sign`: the sign of the fields, if it is known; otherwise the first field tells a type from a value, and the others follow it.
    fn braces_of_fields(
        &mut self,
        mut sign: Option<Rw>,
    ) -> PResult<(TokIx, Option<Rw>, Vec<RecField>, TokIx)> {
        let open = self.expect(TokKind::LBrace, Wanted::BraceOfARecord)?;
        let may_rest = sign.is_none();
        let fields = self.separated(TokKind::Semi, TokKind::RBrace, |p| {
            let start = p.pos;
            // (last, and where the braces may be a pattern's: whoever reads the tree finds it before the closing brace, [`Tokens::rest_before`])
            if p.at_rw(Rw::Rest) {
                p.bump();
                let ends = p.pos + usize::from(p.at(TokKind::Semi));
                return match (may_rest && sign != Some(Rw::Colon), p.kind(ends)) {
                    (true, TokKind::RBrace) => Ok(None),
                    _ => Err(p.finds(start, |_| Finding::RestOutOfPlace)),
                };
            }
            // (an update, whose sign is known ahead, may give a field further in: `record r { f.g = e }`)
            let name = match !may_rest && p.at(TokKind::QName) {
                true => p.bump(),
                false => (p.label()).map_err(|e| {
                    match p.at(TokKind::QName) && p.kind(p.pos + 1) == TokKind::Rw(Rw::Eq) {
                        true => p.noting_a_slip(Slip::DottedLabelInALiteral, e),
                        false => p.noting_a_block_before(start, e),
                    }
                })?,
            };
            let alias = match sign {
                Some(Rw::Eq) => None,
                _ => p.field_alias()?,
            };
            let colon = (alias.is_some() || p.at_rw(Rw::Colon)) && sign != Some(Rw::Eq);
            let first = sign.is_none();
            let sign = *sign.get_or_insert(if colon { Rw::Colon } else { Rw::Eq });
            let renames_a_value = match alias {
                Some(_) => first && p.at_rw(Rw::Eq),
                None => p.at_rw(Rw::As),
            };
            let last = alias.map_or(name, |(_, binder)| binder);
            let tight = sign == Rw::Eq && p.text(p.pos_of(last)).ends_with(':');
            let eq = p
                .expect_rw(sign)
                .map_err(|e| match tight {
                    true => p.noting_a_slip(Slip::ColonSetTight, e),
                    false if p.text(start) == "‹private" => p.noting_a_slip(Slip::PastedMark, e),
                    false if renames_a_value => p.noting_a_slip(Slip::AsInARecordsValue, e),
                    false => p.noting_several_names(p.pos - 1, e),
                })
                .map_err(|e| p.noting_a_block_before(start, e))?;
            let val = p.expr()?;
            Ok(Some(RecField {
                name,
                alias,
                eq,
                val,
            }))
        })?;
        let fields = fields.into_iter().flatten().collect();
        let close = self.close(open).map_err(|e| match self.peek() {
            TokKind::Comma => self.noting_a_slip(Slip::CommaInARecord, e),
            TokKind::Rw(next) if Some(next) == sign => self.noting_a_slip(Slip::CommaInARecord, e),
            _ => e,
        })?;
        Ok((open, sign, fields, close))
    }

    /// [`Self::record_braces`] where a pattern stands: `record { x = p; y = q }`.
    fn record_pattern(&mut self) -> PResult<(TokIx, TokIx, Vec<RecField>, TokIx)> {
        let (kw, open, sign, fields, close) = self.record_braces()?;
        if let (Some(Rw::Colon), Some(first)) = (sign, fields.first()) {
            return Err(self.finds(self.pos_of(first.eq), |_| {
                Finding::RecordTypeWhereAPatternIsWanted
            }));
        }
        Ok((kw, open, fields, close))
    }

    /// Whether `((p , q) : A)` or `(record { … } : A)` is next: a `(`, then a tuple or a `record`'s braces, then a `:`.
    fn annotated_pattern_ahead(&mut self) -> PResult<bool> {
        let inner = self.pos + 1;
        let after = match self.kind(inner) {
            TokKind::LParen => match self.group(inner)? {
                g if g.comma => g.close + 1,
                _ => return Ok(false),
            },
            TokKind::Rw(Rw::Record) if self.kind(inner + 1) == TokKind::LBrace => {
                self.group(inner + 1)?.close + 1
            }
            _ => return Ok(false),
        };
        Ok(self.kind(after) == TokKind::Rw(Rw::Colon))
    }

    /// One binder of a λ, if one is next.
    fn lam_binder(&mut self) -> PResult<Option<LamBinder>> {
        if self.at_rw(Rw::Record) {
            let (kw, open, fields, close) = self.record_pattern()?;
            return Ok(Some(LamBinder::Record {
                kw,
                open,
                fields,
                close,
            }));
        }
        if let Some(e) = self
            .reserved_in_binder_group()
            .or_else(|| self.reserved_as_binder(self.pos))
        {
            return Err(self.a_reserved_word_after_a_lambda(e));
        }
        Ok(Some(match self.peek() {
            TokKind::Name => LamBinder::Name(self.bump()),
            TokKind::Rw(Rw::Underscore) => LamBinder::Underscore(self.bump()),
            TokKind::LBrace | TokKind::LInstance => {
                let open = self.bump();
                if self.peek() != TokKind::Name {
                    return Err(self.no_name_in_a_lambdas_brackets(open));
                }
                let name = self.bump();
                let rename = if self.at_rw(Rw::Eq) {
                    let eq = self.bump();
                    Some((
                        eq,
                        self.expect_name(self.name_in(open, Wanted::NameToBind))?,
                    ))
                } else {
                    None
                };
                let close = (self.close(open)).map_err(|e| self.in_a_lambdas_brackets(open, e))?;
                LamBinder::Implicit {
                    open,
                    name,
                    rename,
                    close,
                }
            }
            TokKind::LParen if self.typed_binder_ahead() => LamBinder::Typed(self.typed_binder()?),
            TokKind::LParen if self.annotated_pattern_ahead()? => {
                let open = self.bump();
                let pat = if self.at_rw(Rw::Record) {
                    let (kw, open, fields, close) = self.record_pattern()?;
                    AnnotatedPat::Record {
                        kw,
                        open,
                        fields,
                        close,
                    }
                } else {
                    let start = self.pos;
                    let (open, elems, close) = self
                        .tuple()
                        .map_err(|e| self.noting_a_reserved_word(start, e))?;
                    AnnotatedPat::Tuple { open, elems, close }
                };
                let colon = self.expect_rw(Rw::Colon)?;
                let ty = self.expr()?;
                let close = self.close(open)?;
                LamBinder::Annotated {
                    open,
                    pat,
                    colon,
                    ty,
                    close,
                }
            }
            TokKind::LParen if self.group(self.pos)?.comma => {
                let start = self.pos;
                let (open, elems, close) = self
                    .tuple()
                    .map_err(|e| self.noting_a_reserved_word(start, e))?;
                LamBinder::Tuple { open, elems, close }
            }
            _ => return Ok(None),
        }))
    }

    /// `(e , e , …)` with at least two components (a trailing comma allowed).
    fn tuple(&mut self) -> PResult<(TokIx, Vec<ExprId>, TokIx)> {
        let open = self.bump();
        let elems = self.separated(TokKind::Comma, TokKind::RParen, |p| p.expr())?;
        if elems.len() < 2 {
            return Err(self.finds(self.pos_of(open), |_| Finding::TupleOfOneComponent));
        }
        let close = self.close(open)?;
        Ok((open, elems, close))
    }

    #[inline(never)]
    fn let_(&mut self) -> PResult<ExprId> {
        let head = self.let_head()?;
        self.let_in(head)
    }

    /// `in e`, after `head`. (Always inlined, so that a nest of `let`s pays for no frame of it: see
    /// [`Self::tail`].)
    #[inline(always)]
    fn let_in(&mut self, (kw, lhs, ty, eq, val): LetHead) -> PResult<ExprId> {
        if !self.at_rw(Rw::In) {
            return Err(self.no_in_after_a_let());
        }
        let in_kw = self.bump();
        let body = self.expr()?;
        Ok(self.cst.push_expr(Expr::Let {
            kw,
            lhs,
            ty,
            eq,
            val,
            in_kw,
            body,
        }))
    }

    /// `unfold g h in e` (§4.15): names as on an `unfolding` line, and a body that reaches as far right as a `let`'s.
    #[inline(never)]
    fn unfold_(&mut self) -> PResult<ExprId> {
        let kw = self.bump();
        let mut names = Vec::new();
        while matches!(self.peek(), TokKind::Name | TokKind::QName) {
            names.push(self.bump());
        }
        if names.is_empty() {
            return Err(self.expected(Wanted::NamesOfTheDefinitionsToUnfold));
        }
        let in_kw = self.expect_rw(Rw::In)?;
        let body = self.expr()?;
        Ok(self.cst.push_expr(Expr::Unfold {
            kw,
            names,
            in_kw,
            body,
        }))
    }

    /// `let lhs (: A)? = e`: a `let` up to its `in`, and the whole of a `do` block's.
    fn let_head(&mut self) -> PResult<LetHead> {
        let kw = self.bump();
        if let Some(e) = (self.reserved_as_binder(self.pos)).filter(|_| !self.at_rw(Rw::Record)) {
            return Err(e);
        }
        let lhs = match self.peek() {
            _ if self.at_the_mark_instance() => {
                self.bump();
                LetLhs::Instance(self.expect_name(Wanted::NameAfterLetInstance)?)
            }
            TokKind::Name => LetLhs::Name(self.bump()),
            TokKind::Rw(Rw::Record) => {
                let (kw, open, fields, close) = self.record_pattern()?;
                LetLhs::Record {
                    kw,
                    open,
                    fields,
                    close,
                }
            }
            TokKind::LParen => {
                let start = self.pos;
                let (open, elems, close) = self
                    .tuple()
                    .map_err(|e| self.noting_a_reserved_word(start, e))?;
                LetLhs::Tuple { open, elems, close }
            }
            _ => {
                return Err(self.expected(Wanted::WhatALetBinds));
            }
        };
        let ty = if self.at_rw(Rw::Colon) {
            let colon = self.bump();
            Some((colon, self.expr()?))
        } else {
            None
        };
        let eq = (self.expect_rw(Rw::Eq)).map_err(|e| self.noting_arguments_of_a_let(kw, e))?;
        let val = self.expr()?;
        Ok((kw, lhs, ty, eq, val))
    }

    /// `e`, the refusal where the `=` of the `let` at `kw` is wanted, with a hint if items stand between the name and an `=`: on the colon if the name ends in one, else on functions.
    #[cold]
    #[inline(never)]
    fn noting_arguments_of_a_let(&self, kw: TokIx, e: SyntaxError) -> SyntaxError {
        let name = self.pos_of(kw) + 1;
        let ends = |k: TokKind| matches!(k, TokKind::Rw(Rw::Eq | Rw::In)) || k.is_virtual();
        match self.pos == name + 1
            && self.text(name) != "mut"
            && self.item_start()
            && self.next_that(ends).0 == TokKind::Rw(Rw::Eq)
        {
            true if self.text(name).ends_with(':') => self.noting_a_slip(Slip::ColonSetTight, e),
            true => self.noting_a_slip(Slip::LetOfAFunction, e),
            false => e,
        }
    }

    /// `do` and its block (§2.3 "`do`"). (Never inlined: see [`Self::tail`].)
    #[inline(never)]
    fn do_(&mut self) -> PResult<ExprId> {
        let kw = self.bump();
        let block = self.block(kw, |p| p.stmt())?;
        match block.items.last() {
            None => Err(self.finds(self.pos_of(kw), |_| Finding::DoBlockWithNoStatement)),
            Some(Stmt::Expr(_)) => Ok(self.cst.push_expr(Expr::Do(block))),
            Some(last) => {
                let (first, end) = self.cst.stmt_toks(last);
                let same_line =
                    self.toks.toks[self.pos_of(end)].line == self.toks.toks[self.pos].line;
                // (`in` at the statements' column has ended the block: §2.2 (5c))
                let then = match (last, self.peek()) {
                    (Stmt::Let { .. }, TokKind::Rw(Rw::In)) => {
                        AfterTheLastStatement::AnInOnTheNextLine
                    }
                    (_, TokKind::Semi) if same_line => AfterTheLastStatement::TheSemicolonOfARecord,
                    _ if (self.pos_of(first)..self.pos_of(end)).any(|k| {
                        (self.kind(k), self.kind(k + 1)) == (TokKind::VClose, TokKind::Name)
                    }) =>
                    {
                        AfterTheLastStatement::ALineThatWentOn
                    }
                    _ => AfterTheLastStatement::SomethingElse,
                };
                Err(self.finds(self.pos_of(first), move |_| {
                    Finding::LastStatementOfADoBlockBinds { then }
                }))
            }
        }
    }

    /// Is the name `←` at token `i`? It is reserved nowhere; a statement reads it as its arrow.
    fn arrow_at(&self, i: usize) -> bool {
        self.kind(i) == TokKind::Name && self.text(i) == "←"
    }

    /// The error for the `;` at token `i` of a `do` block, which on one side (`after` it, or before
    /// it) does not meet a statement.
    fn lone_semi(&self, i: usize, after: bool) -> SyntaxError {
        let beside = if after { i + 1 } else { i - 1 };
        // (then the statement is there, on another line, and that line has parted the two)
        let beside_a_new_line = self.kind(beside) == TokKind::VSep;
        let finding = move |_: &Self| match beside_a_new_line {
            true => Finding::SemicolonBesideANewLine,
            false => Finding::SemicolonWithNoStatement { after },
        };
        self.finds(i, finding)
    }

    /// Adds a note to `e`, the refusal of the name or the `=` of the record field that begins at token
    /// `start`, if the `;` before that field ended a `do` block: what stands there may have been
    /// meant for a statement of the block, so the note says whose the `;` is.
    #[cold]
    fn noting_a_block_before(&self, start: usize, mut e: SyntaxError) -> SyntaxError {
        if self.kind(start - 1) == TokKind::Semi && self.kind(start - 2) == TokKind::VClose {
            let semi = &self.toks.toks[start - 1];
            let at = Place::of(semi);
            found::noting(&mut e.message, Note::SemicolonEndedADoBlock { at });
        }
        e
    }

    /// The refusal of the `in` at hand, after which the next statement of a `do` block begins.
    #[cold]
    #[inline(never)]
    fn in_ends_a_statement(&mut self) -> SyntaxError {
        self.bump();
        let e = self.expected(Wanted::AnExpression);
        self.noting_a_slip(Slip::InEndsAStatement, e)
    }

    /// One statement of a `do` block: `b ← e`, `let lhs (: A)? = e`, or an expression.
    fn stmt(&mut self) -> PResult<Stmt> {
        if self.at(TokKind::Semi) {
            return Err(self.lone_semi(self.pos, false));
        }
        if self.at_rw(Rw::Let) {
            let (kw, lhs, ty, eq, val) = self.let_head()?;
            // (with an `in` it is the expression)
            return Ok(if self.at_rw(Rw::In) {
                if matches!(self.kind(self.pos + 1), TokKind::VSep | TokKind::Semi) {
                    return Err(self.in_ends_a_statement());
                }
                Stmt::Expr(self.let_in((kw, lhs, ty, eq, val))?)
            } else {
                Stmt::Let {
                    kw,
                    lhs,
                    ty,
                    eq,
                    val,
                }
            });
        }
        // `b ←`: one token, or one bracket group (with `record` before it, for a record's pattern), and then the arrow
        let after = match self.peek() {
            TokKind::LParen | TokKind::LBrace | TokKind::LInstance => {
                self.group(self.pos)?.close + 1
            }
            TokKind::Rw(Rw::Record) if self.kind(self.pos + 1) == TokKind::LBrace => {
                self.group(self.pos + 1)?.close + 1
            }
            _ => self.pos + 1,
        };
        if self.arrow_at(after) {
            let Some(binder) = self.lam_binder()? else {
                return Err(self.expected(Wanted::ALambdaBinderBeforeABind));
            };
            assert_eq!(self.pos, after, "a binder is one token or one group");
            if let LamBinder::Typed(t) = &binder
                && let [_, second, ..] = t.names.as_slice()
            {
                return Err(self.finds(self.pos_of(*second), |_| {
                    Finding::BindOfADoBlockBindsSeveral
                }));
            }
            let arrow = self.bump();
            let val = self.expr()?;
            self.no_other_arrow(val)?;
            return Ok(Stmt::Bind { binder, arrow, val });
        }
        let e = self.expr()?;
        self.no_other_arrow(e)?;
        Ok(Stmt::Expr(e))
    }

    /// At the top level of a statement `←` is the statement's arrow and nothing else: `e`, which is
    /// the rest of one, has none.
    fn no_other_arrow(&self, e: ExprId) -> PResult<()> {
        if let Expr::Seq(items) = self.cst.expr(e)
            && let Some(arrow) = items.iter().find_map(|it| match it {
                Item::Name(t) if self.arrow_at(self.pos_of(*t)) => Some(*t),
                _ => None,
            })
        {
            return Err(self.finds(self.pos_of(arrow), move |_| Finding::BindOfADoBlockMatches));
        }
        Ok(())
    }

    fn item_start(&self) -> bool {
        self.item_start_at(self.pos)
    }

    fn item_start_at(&self, i: usize) -> bool {
        matches!(
            self.kind(i),
            TokKind::Name
                | TokKind::QName
                | TokKind::Numeral(_)
                | TokKind::BigNumeral
                | TokKind::Text
                | TokKind::Hole
                | TokKind::NamedHole
                | TokKind::HoleOpen
                | TokKind::SyntaxOpen
                | TokKind::ProjName
                | TokKind::ProjNum(_)
                | TokKind::LParen
                | TokKind::LBrace
                | TokKind::LInstance
                | TokKind::Rw(
                    Rw::Underscore
                        | Rw::LBrack
                        | Rw::Times
                        | Rw::Record
                        | Rw::Type
                        | Rw::I
                        | Rw::F
                        | Rw::Coe
                        | Rw::Fcoe
                        | Rw::Tcoe
                        | Rw::Hcom
                        | Rw::Com
                        | Rw::Elim
                )
        )
    }

    /// Is a `λ`, a `let`, an `unfold` or a `do` next? After the items of a term's sequence, or where a keyword
    /// form's last argument stands, it needs no parentheses. It reaches as far right as it can; a `do`, to the end of its block.
    fn at_tail(&self) -> bool {
        matches!(
            self.peek(),
            TokKind::Rw(Rw::Lambda | Rw::Let | Rw::Unfold | Rw::Do)
        )
    }

    /// The application sequence of a pattern (a clause's left side, a case's): no `λ` or `let` ends it.
    fn seq(&mut self, items: Vec<Item>) -> PResult<ExprId> {
        let items = self.items(items)?;
        Ok(self.cst.push_expr(Expr::Seq(items)))
    }

    /// The application sequence of a term.
    fn term_seq(&mut self, items: Vec<Item>) -> PResult<ExprId> {
        let mut items = self.items(items)?;
        if self.at_tail() && self.tail_end != self.pos {
            self.tail(&mut items)?;
        }
        Ok(self.cst.push_expr(Expr::Seq(items)))
    }

    /// What ends a term's sequence, or a `do` block inside it. (This function is never inlined and [`Self::items`] always is:
    /// every level of a nested term pays for the frames between two calls of [`Self::expr`], so
    /// larger frames there mean that less deeply nested text runs out of stack.)
    #[inline(never)]
    fn tail(&mut self, items: &mut Vec<Item>) -> PResult<()> {
        loop {
            let e = self.expr()?;
            items.push(Item::Tail(e));
            self.tail_end = self.pos;
            if !self.goes_on_behind(e, items)? {
                return Ok(());
            }
        }
    }

    /// If `e` is a `do` block that a line further left has ended, and a name begins that line: reads the items from there on. Whether a tail follows them.
    #[inline(never)]
    fn goes_on_behind(&mut self, e: ExprId, items: &mut Vec<Item>) -> PResult<bool> {
        let a_name = self.at(TokKind::Name) && !self.arrow_at(self.pos + 1);
        if !(a_name && matches!(self.cst.expr(e), Expr::Do(_))) {
            return Ok(false);
        }
        *items = self.items(std::mem::take(items))?;
        Ok(self.at_tail() && self.tail_end != self.pos)
    }

    /// The items already read, then items until a structure token: at least one in all.
    #[inline(always)]
    fn items(&mut self, mut items: Vec<Item>) -> PResult<Vec<Item>> {
        while self.item_start() {
            let it = self.item(true)?;
            if matches!(it, Item::Proj(_)) {
                self.a_projection_may_follow(items.last())?;
            }
            items.push(it);
            // (a coercion that ends in a `do` block ends the sequence, as the block alone would)
            if self.tail_end == self.pos {
                break;
            }
        }
        if items.is_empty() {
            return Err(self.expected(Wanted::AnExpression));
        }
        Ok(items)
    }

    /// Refuses the projection just read unless it touches the item `before` it, and that is a term in parentheses, a use of a plug-in's syntax or a projection.
    #[inline(never)]
    fn a_projection_may_follow(&self, before: Option<&Item>) -> PResult<()> {
        let at = self.pos - 1;
        let span = |k: usize| self.toks.toks[k].span;
        match before {
            Some(
                Item::Paren { .. }
                | Item::Tuple { .. }
                | Item::Action { .. }
                | Item::Syntax { .. }
                | Item::Proj(_),
            ) if span(at - 1).end == span(at).start => Ok(()),
            _ => Err(self.finds(at, |_| Finding::ProjectionTouchesNoTerm)),
        }
    }

    fn at_a_projection(&self) -> bool {
        matches!(self.peek(), TokKind::ProjName | TokKind::ProjNum(_))
    }

    /// The last argument of a keyword form: an atom, or what may end a sequence (`coe r s (i. A) λ x. e`),
    /// which then ends the sequence that the form stands in. So `ends` says whether
    /// the form itself stands last there: not if it is an earlier argument of another form.
    #[inline(never)]
    fn last_atom(&mut self, ends: bool) -> PResult<ExprId> {
        if !self.at_tail() {
            return self.atom_that(ends);
        }
        if !ends {
            return Err(
                self.finds(self.pos, move |this| Finding::NeedsParenthesesHere {
                    found: this.token(this.pos),
                }),
            );
        }
        let e = self.expr()?;
        self.tail_end = self.pos;
        Ok(e)
    }

    /// One of the two dimensions of the form that the reserved word at `form` begins.
    fn argument(&mut self, form: usize) -> PResult<ExprId> {
        if let (TokKind::Rw(word), false) = (self.kind(form), self.item_start() || self.at_tail()) {
            return Err(
                self.finds(form, move |_| Finding::ReservedWordShortOfArguments {
                    word,
                }),
            );
        }
        self.atom()
    }

    /// One item wrapped as a one-item sequence: the "atom" arguments of keyword forms.
    fn atom(&mut self) -> PResult<ExprId> {
        self.atom_that(false)
    }

    /// [`Self::atom`]; `ends`: nothing of the form that takes it, or of a form around that, comes
    /// after it.
    fn atom_that(&mut self, ends: bool) -> PResult<ExprId> {
        if !self.item_start() {
            return Err(self.expected(Wanted::AnAtomicExpression));
        }
        let at = self.pos;
        let it = self.item(ends)?;
        if matches!(
            it,
            Item::Proj(_)
                | Item::Times(_)
                | Item::SigmaBinder { .. }
                | Item::NamedArg { .. }
                | Item::Levels { .. }
                | Item::InstancePun { .. }
        ) {
            return Err(self.finds(at, |_| Finding::AtomicExpressionWantedHere));
        }
        self.with_its_projections(it)
    }

    /// The atom that `it` begins: `it`, and the projections behind it.
    #[inline(never)]
    fn with_its_projections(&mut self, it: Item) -> PResult<ExprId> {
        let mut items = vec![it];
        while self.at_a_projection() {
            let projection = Item::Proj(self.bump());
            self.a_projection_may_follow(items.last())?;
            items.push(projection);
        }
        Ok(self.cst.push_expr(Expr::Seq(items)))
    }

    /// The cap of `hcom`/`com`: an atom, and not the tube list come early.
    fn cap(&mut self, kw: Rw) -> PResult<ExprId> {
        if self.at_rw(Rw::LBrack) && self.group(self.pos)?.is_a_system(self.pos) {
            return Err(self.finds(self.pos, move |_| Finding::TubesBeforeTheCap { former: kw }));
        }
        self.atom()
    }

    /// One item. `ends`: it may be the last of its sequence, so that a keyword form may end in a
    /// `λ` ([`Self::last_atom`]).
    fn item(&mut self, ends: bool) -> PResult<Item> {
        self.probe()?;
        Ok(match self.peek() {
            TokKind::Name => Item::Name(self.bump()),
            TokKind::QName => Item::QName(self.bump()),
            TokKind::Numeral(_) | TokKind::BigNumeral => Item::Numeral(self.bump()),
            TokKind::Text => Item::Text(self.bump()),
            TokKind::Rw(Rw::Underscore) => Item::Underscore(self.bump()),
            TokKind::Hole | TokKind::NamedHole => Item::Hole(self.bump()),
            TokKind::ProjName | TokKind::ProjNum(_) => Item::Proj(self.bump()),
            TokKind::Rw(Rw::Times) => Item::Times(self.bump()),
            TokKind::Rw(Rw::I) => Item::I(self.bump()),
            TokKind::Rw(Rw::F) => Item::F(self.bump()),
            TokKind::HoleOpen => {
                self.group(self.pos)?; // reports an unclosed `{!` against the opener
                let open = self.bump();
                let inner = if self.at(TokKind::HoleClose) {
                    None
                } else {
                    Some(self.expr()?)
                };
                let close = self.close(open)?;
                Item::HoleFilled { open, inner, close }
            }
            // (the lexer writes the three together)
            TokKind::SyntaxOpen => Item::Syntax {
                open: self.bump(),
                body: self.bump(),
                close: self.bump(),
            },
            TokKind::LParen => self.paren_item()?,
            TokKind::LBrace => self.brace_item()?,
            TokKind::LInstance => self.instance_item()?,
            TokKind::Rw(Rw::LBrack) => {
                let scan = self.group(self.pos)?;
                if scan.is_a_system(self.pos) {
                    Item::Sys(self.sys()?)
                } else if scan.is_a_list(self.pos) {
                    self.list()?
                } else {
                    let open = self.bump();
                    let cof = self.cof()?;
                    let close = self.close(open)?;
                    Item::CofBrack { open, cof, close }
                }
            }
            TokKind::Rw(Rw::Record)
                if matches!(
                    self.kind(self.pos + 1),
                    TokKind::Name
                        | TokKind::QName
                        | TokKind::Hole
                        | TokKind::NamedHole
                        | TokKind::HoleOpen
                        | TokKind::LParen
                        | TokKind::Rw(Rw::Underscore)
                ) =>
            {
                self.record_update()?
            }
            TokKind::Rw(Rw::Record) => {
                let (kw, open, sign, fields, close) = self.record_braces()?;
                match sign {
                    Some(Rw::Colon) => Item::RecTy {
                        kw,
                        open,
                        fields,
                        close,
                    },
                    _ => Item::RecordLit {
                        kw,
                        open,
                        fields,
                        close,
                    },
                }
            }
            TokKind::Rw(Rw::Type) => {
                let kw = self.bump();
                let level = self.level_atom()?;
                Item::Type { kw, level }
            }
            TokKind::Rw(Rw::Coe | Rw::Fcoe | Rw::Tcoe) => {
                let (at, kw) = (self.pos, self.bump());
                let r = self.argument(at)?;
                let s = self.argument(at)?;
                let line = self.line()?;
                let body = self.last_atom(ends)?;
                Item::Coe {
                    kw,
                    r,
                    s,
                    line,
                    body,
                }
            }
            TokKind::Rw(Rw::Hcom) => {
                let (at, kw) = (self.pos, self.bump());
                let r = self.argument(at)?;
                let s = self.argument(at)?;
                let cap = self.cap(Rw::Hcom)?;
                let tubes = self.tubes()?;
                Item::Hcom {
                    kw,
                    r,
                    s,
                    cap,
                    tubes,
                }
            }
            TokKind::Rw(Rw::Com) => {
                let (at, kw) = (self.pos, self.bump());
                let r = self.argument(at)?;
                let s = self.argument(at)?;
                let line = self.line()?;
                let cap = self.cap(Rw::Com)?;
                let tubes = self.tubes()?;
                Item::Com {
                    kw,
                    r,
                    s,
                    line,
                    cap,
                    tubes,
                }
            }
            TokKind::Rw(Rw::Elim) => self.elim()?,
            _ => return Err(self.expected(Wanted::AnExpression)),
        })
    }

    /// `[ e , … ]` (a trailing comma allowed).
    #[inline(never)]
    fn list(&mut self) -> PResult<Item> {
        let open = self.bump();
        let elems = self.separated(TokKind::Comma, TokKind::Rw(Rw::RBrack), |p| p.expr())?;
        let close = self.close(open)?;
        Ok(Item::List { open, elems, close })
    }

    fn paren_item(&mut self) -> PResult<Item> {
        if self.typed_binder_ahead() {
            let binder = self.typed_binder()?;
            if !self.at_rw(Rw::Times) {
                return Err(self.no_times_after_the_binder());
            }
            let times = self.bump();
            return Ok(Item::SigmaBinder { binder, times });
        }
        let scan = self.group(self.pos)?;
        // `(← e)`. (`(←)` is the name in brackets, and so is the head of `(«←» e)`. `(← e , f)` is a tactic's list. In `(← = 0)` and `(← ∧ φ)`,
        // the `←` is a variable.)
        let goes_on = self.kind(self.pos + 2) != TokKind::RParen && !self.is_a_sign(self.pos + 2);
        if !(scan.comma || scan.eq || scan.forall) && self.arrow_at(self.pos + 1) && goes_on {
            let open = self.bump();
            let arrow = self.bump();
            let inner = self.expr()?;
            let close = self.close(open)?;
            return Ok(Item::Action {
                open,
                arrow,
                inner,
                close,
            });
        }
        if scan.comma {
            let (open, elems, close) = self.tuple()?;
            Ok(Item::Tuple { open, elems, close })
        } else if scan.eq || scan.forall {
            let open = self.bump();
            let cof = self.cof()?;
            let close = self.close(open)?;
            Ok(Item::CofParen { open, cof, close })
        } else {
            let open = self.bump();
            let inner = self.expr()?;
            let close = self.close(open)?;
            Ok(Item::Paren { open, inner, close })
        }
    }

    fn brace_item(&mut self) -> PResult<Item> {
        let scan = self.group(self.pos)?;
        if scan.colon {
            return Err(self.finds(self.pos, |_| Finding::ImplicitBinderInsideAnExpression));
        }
        let open = self.bump();
        if scan.eq {
            let name = self.expect_name(Wanted::NameOfAnImplicitArgument)?;
            let eq = self.expect_rw(Rw::Eq)?;
            let val = self.expr()?;
            let close = (self.close(open)).map_err(|e| self.noting_several_in_a_brace(e))?;
            Ok(Item::NamedArg {
                open,
                name,
                eq,
                val,
                close,
            })
        } else {
            let levels = self.separated(TokKind::Comma, TokKind::RBrace, |p| p.level())?;
            if levels.is_empty() || !self.at(TokKind::RBrace) {
                let e = self.expected(Wanted::ABraceGroupOfArguments);
                // (`{A B} → …` lacks a type)
                let binds = self.next_that(|k| k == TokKind::RBrace).1 == TokKind::Rw(Rw::Arrow);
                return Err(match !levels.is_empty() && self.item_start() && !binds {
                    true => self.noting_a_slip(Slip::UnnamedInBraces, e),
                    false => e,
                });
            }
            let close = self.close(open)?;
            Ok(Item::Levels {
                open,
                levels,
                close,
            })
        }
    }

    /// `⦃x = e⦄` or `⦃x⦄`
    #[inline(never)]
    fn instance_item(&mut self) -> PResult<Item> {
        if self.group(self.pos)?.colon {
            return Err(self.finds(self.pos, |_| Finding::InstanceBinderInsideAnExpression));
        }
        let open = self.bump();
        let name = self.expect_name(Wanted::NameInInstanceBrackets)?;
        if self.at(TokKind::RInstance) {
            let close = self.bump();
            return Ok(Item::InstancePun { open, name, close });
        }
        let eq = (self.expect_rw(Rw::Eq))
            .map_err(|e| self.noting_a_slip(Slip::UnnamedInInstanceBrackets, e))?;
        let val = self.expr()?;
        let close = self.close(open)?;
        Ok(Item::NamedArg {
            open,
            name,
            eq,
            val,
            close,
        })
    }

    /// `(i. A)`
    fn line(&mut self) -> PResult<Line> {
        let open = self.expect(TokKind::LParen, Wanted::ALine)?;
        let name = match self.peek() {
            TokKind::Name | TokKind::Rw(Rw::Underscore) => self.bump(),
            _ => return Err(self.expected(Wanted::DimensionBinderOfALine)),
        };
        let dot = self.binder_dot(Wanted::DotAfterTheDimensionBinder)?;
        let body = self.expr()?;
        let close = self.close(open)?;
        Ok(Line {
            open,
            name,
            dot,
            body,
            close,
        })
    }

    /// `[ |? x (| x)* ]` or `[ ]`.
    fn bar_group<T>(
        &mut self,
        what: BarGroup,
        mut one: impl FnMut(&mut Self) -> PResult<T>,
    ) -> PResult<(TokIx, Vec<T>, TokIx)> {
        if !self.at_rw(Rw::LBrack) && self.at_name_text("[]") {
            return Err(self.finds(self.pos, |_| Finding::EmptyBracketsAreAName {
                group: what.clone(),
            }));
        }
        let open = self.expect(
            TokKind::Rw(Rw::LBrack),
            Wanted::BracketBeginning {
                group: what.clone(),
            },
        )?;
        let mut items = Vec::new();
        if self.at_rw(Rw::Bar) {
            self.bump();
            items.push(one(self)?);
        } else if !self.at_rw(Rw::RBrack) {
            items.push(one(self)?);
        }
        while self.at_rw(Rw::Bar) {
            self.bump();
            items.push(one(self)?);
        }
        if matches!(self.peek(), TokKind::Comma | TokKind::Semi) {
            return Err(
                self.finds(self.pos, |this| Finding::PartsAreSetApartByBars {
                    group: what.clone(),
                    found: this.token(this.pos),
                }),
            );
        }
        let close = self.close(open)?;
        Ok((open, items, close))
    }

    fn sys(&mut self) -> PResult<Sys> {
        let (open, faces, close) = self.bar_group(BarGroup::ASystem, |p| {
            let cof = p.cof()?;
            let mapsto = p.expect_rw(Rw::MapsTo)?;
            let body = p.expr()?;
            Ok(Face { cof, mapsto, body })
        })?;
        Ok(Sys { open, faces, close })
    }

    fn tubes(&mut self) -> PResult<Tubes> {
        if self.item_start() && !self.text(self.pos).starts_with('[') {
            let group = BarGroup::TheTubes;
            let e = self.expected(Wanted::BracketBeginning { group });
            return Err(self.noting_a_slip(Slip::CallAsACap, e));
        }
        let (open, tubes, close) = self.bar_group(BarGroup::TheTubes, |p| {
            let cof = p.cof()?;
            let mapsto = p.expect_rw(Rw::MapsTo)?;
            let name = match p.peek() {
                TokKind::Name | TokKind::Rw(Rw::Underscore)
                    if p.kind(p.pos + 1) == TokKind::Dot =>
                {
                    p.bump()
                }
                _ => {
                    return Err(p.expected(Wanted::DimensionBinderOfATube));
                }
            };
            let dot = p.binder_dot(Wanted::DotAfterTheDimensionBinder)?;
            let body = p.expr()?;
            Ok(Tube {
                cof,
                mapsto,
                name,
                dot,
                body,
            })
        })?;
        Ok(Tubes { open, tubes, close })
    }

    fn elim(&mut self) -> PResult<Item> {
        let kw = self.bump();
        let (scrut, motives) = if self.at_the_cases()? || self.at_bare_brackets_name() {
            (None, None)
        } else {
            let scrut = self.atom()?;
            let motives = if self.at_rw(Rw::As) {
                let as_kw = self.bump();
                if self.at_rw(Rw::LBrack) {
                    return Err(self.expected(Wanted::AMotiveAfterAs));
                }
                let mut ms = vec![self.atom()?];
                while !self.at_rw(Rw::LBrack) && !self.at_bare_brackets_name() {
                    ms.push(self.atom()?);
                }
                Some((as_kw, ms))
            } else {
                None
            };
            (Some(scrut), motives)
        };
        let begins = self.pos;
        // (not a bracket that is set tight, which has a note of its own)
        let more = !self.text(begins).starts_with('[') && self.item_start();
        let group = self.bar_group(BarGroup::TheCases, |p| {
            let start = p.pos;
            let lhs = p
                .seq(Vec::new())
                .map_err(|e| p.noting_a_reserved_word(start, e))?;
            let mapsto = p
                .expect_rw(Rw::MapsTo)
                .map_err(|e| match p.at_rw(Rw::Bar) {
                    true => p.noting_a_slip(Slip::OrPattern, e),
                    false => p.noting_a_reserved_word(start, e),
                })?;
            let body = p.expr()?;
            Ok(Case { lhs, mapsto, body })
        });
        let (open, cases, close) = group.map_err(|e| {
            let opens = |k| matches!(k, TokKind::Rw(Rw::LBrack | Rw::As));
            let ends = |k: TokKind| opens(k) || k == TokKind::Rw(Rw::MapsTo) || k.is_virtual();
            match more && self.pos == begins && opens(self.next_that(ends).0) {
                true => self.noting_a_slip(Slip::CallAfterElim, e),
                false => e,
            }
        })?;
        Ok(Item::Elim {
            kw,
            scrut,
            motives,
            cases: Cases { open, cases, close },
        })
    }

    /// Right behind `elim`: whether a `[` is next that opens the cases. A list is the scrutinee if motives or cases follow.
    #[inline(never)]
    fn at_the_cases(&mut self) -> PResult<bool> {
        if !self.at_rw(Rw::LBrack) {
            return Ok(false);
        }
        let group = self.group(self.pos)?;
        let next = self.kind(group.close + 1);
        Ok(!group.is_a_list(self.pos) || !matches!(next, TokKind::Rw(Rw::As | Rw::LBrack)))
    }

    /// The name `[]` standing where a case list should begin (nothing item-like after it): the
    /// user meant the empty list `[ ]`.
    fn at_bare_brackets_name(&self) -> bool {
        // (in `elim [] …` the name is the scrutinee if motives or cases follow)
        let next = self.pos + 1;
        self.at_name_text("[]")
            && !(self.kind(next) == TokKind::Rw(Rw::As) || self.item_start_at(next))
    }

    // ------------------------------------------------------------------ cofibrations, levels

    fn cof(&mut self) -> PResult<Cof> {
        self.probe()?;
        let lhs = self.cof_unary()?;
        let next = self.kind(self.pos + 1);
        if matches!(self.peek(), TokKind::Name | TokKind::QName)
            && !matches!(next, TokKind::Rw(Rw::Eq | Rw::MapsTo))
        {
            let op = self.bump();
            let rhs = self.cof()?;
            return Ok(Cof::Joined(Box::new(lhs), op, Box::new(rhs)));
        }
        Ok(lhs)
    }

    fn is_a_sign(&self, i: usize) -> bool {
        self.kind(i) == TokKind::Name && matches!(self.text(i), "∧" | "∨")
    }

    /// Whether the tokens from `from` up to `to` are a cofibration's.
    fn reads_as_a_face(&mut self, from: usize, to: usize) -> PResult<bool> {
        // (a refusal is dear, and a nest of lists would make one at each level)
        if (from..to).any(|i| self.kind(i) == TokKind::Rw(Rw::LBrack)) {
            return Ok(false);
        }
        let here = std::mem::replace(&mut self.pos, from);
        let read = self.cof().map(|_| self.pos == to);
        self.pos = here;
        read.or_else(|no| match no.kind {
            SyntaxErrorKind::ResourceLimit => Err(no),
            _ => Ok(false),
        })
    }

    /// Whether `∀ i.`, by whatever name, begins at token `i`.
    fn binds_a_dimension(&self, i: usize) -> bool {
        matches!(self.kind(i), TokKind::Name | TokKind::QName)
            && [self.kind(i + 1), self.kind(i + 2)] == [TokKind::Name, TokKind::Dot]
    }

    fn cof_unary(&mut self) -> PResult<Cof> {
        self.probe()?;
        let next = self.kind(self.pos + 1);
        let a_binder_follows = matches!(next, TokKind::Name | TokKind::Rw(Rw::Underscore))
            && !self.is_a_sign(self.pos + 1);
        match self.peek() {
            _ if self.binds_a_dimension(self.pos) || self.at_name_text("∀") && a_binder_follows =>
            {
                let kw = self.bump();
                let name = self.expect_name(Wanted::BoundDimension)?;
                let dot = self.binder_dot(Wanted::DotAfterTheBoundDimension)?;
                let body = self.cof()?;
                Ok(Cof::Forall {
                    kw,
                    name,
                    dot,
                    body: Box::new(body),
                })
            }
            TokKind::LParen => {
                let open = self.bump();
                let inner = self.cof()?;
                let close = self.close(open)?;
                Ok(Cof::Paren {
                    open,
                    inner: Box::new(inner),
                    close,
                })
            }
            TokKind::Name | TokKind::Numeral(_) | TokKind::BigNumeral => {
                let lhs = self.dim()?;
                if self.at_rw(Rw::Eq) {
                    let eq = self.bump();
                    let rhs = self.dim()?;
                    Ok(Cof::Eq(lhs, eq, rhs))
                } else {
                    match lhs {
                        Dim::Var(t) => Ok(Cof::Var(t)),
                        Dim::End(t) => {
                            Err(self.finds(self.pos_of(t), |_| Finding::EqualsWantedInACofibration))
                        }
                    }
                }
            }
            _ => Err(self.expected(Wanted::ACofibration)),
        }
    }

    fn dim(&mut self) -> PResult<Dim> {
        match self.peek() {
            TokKind::Numeral(0 | 1) => Ok(Dim::End(self.bump())),
            TokKind::Name => Ok(Dim::Var(self.bump())),
            _ => Err(self.expected(Wanted::ADimension)),
        }
    }

    fn level(&mut self) -> PResult<Level> {
        self.probe()?;
        let lhs = self.level_plus()?;
        if self.at_name_text("⊔") {
            let op = self.bump();
            let rhs = self.level()?;
            return Ok(Level::Max(Box::new(lhs), op, Box::new(rhs)));
        }
        Ok(lhs)
    }

    fn level_plus(&mut self) -> PResult<Level> {
        let mut l = self.level_atom()?;
        while self.at_name_text("+") {
            let op = self.bump();
            let n = match self.peek() {
                TokKind::Numeral(_) => self.bump(),
                TokKind::BigNumeral => return Err(self.too_large(NumeralReadAs::AUniverseLevel)),
                _ => return Err(self.expected(Wanted::ANumeralAfterPlusInALevel)),
            };
            l = Level::Plus(Box::new(l), op, n);
        }
        Ok(l)
    }

    fn level_atom(&mut self) -> PResult<Level> {
        self.probe()?;
        match self.peek() {
            TokKind::Numeral(_) => Ok(Level::Num(self.bump())),
            TokKind::BigNumeral => Err(self.too_large(NumeralReadAs::AUniverseLevel)),
            TokKind::Name if !self.at_name_text("+") && !self.at_name_text("⊔") => {
                Ok(Level::Var(self.bump()))
            }
            // a blank: `_`, or `?ℓN` as antt prints one. The scope checker tells it from a name
            TokKind::Rw(Rw::Underscore) => Ok(Level::Var(self.bump())),
            TokKind::NamedHole if crate::token::is_a_printed_level_blank(self.text(self.pos)) => {
                Ok(Level::Var(self.bump()))
            }
            TokKind::LParen => {
                let open = self.bump();
                let inner = self.level()?;
                let close = self.close(open)?;
                Ok(Level::Paren {
                    open,
                    inner: Box::new(inner),
                    close,
                })
            }
            _ => Err(self.expected(Wanted::AUniverseLevel)),
        }
    }
}

/// Leading `[ φ ]` groups read as binders turn out to be items when no telescope arrow follows
/// (`[ φ ] [ ψ ] x`, `[ φ ] (a : A) × B`): convert them, if they are all of that shape.
fn cof_binders_as_items(binders: &mut Vec<Binder>) -> Option<Vec<Item>> {
    if !binders.iter().all(|b| matches!(b, Binder::Cof { .. })) {
        return None;
    }
    Some(
        binders
            .drain(..)
            .map(|b| match b {
                Binder::Cof { open, cof, close } => Item::CofBrack { open, cof, close },
                _ => unreachable!("checked above"),
            })
            .collect(),
    )
}
