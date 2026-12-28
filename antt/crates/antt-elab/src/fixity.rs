// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Mixfix resolution (spec §2.4): Danielsson–Norell's grammar scheme at a total precedence
//! order, parsed deterministically by precedence climbing over one application sequence whose
//! items the scope checker has already classified — operands are resolved terms, and a name
//! spelled like a name part of an operator usable here *is* that name part (R1).
//!
//! Binding, tightest first: juxtaposition (application, with brace
//! arguments inside the spine), then a restriction `[ φ ↦ u ]` on that spine, then operators by
//! declared level, with `×` the built-in `infixr 2` and `(x : A) ×` a prefix binder at the same
//! level whose scope runs to the end of the sequence. As in DN, an operator of level p stands
//! inside an operand position that requires more than p only in parentheses — this holds for
//! prefix operators and the Σ binder too — and two operators of one level with different
//! associativity do not mix. Operators sharing a first name part in the same role are told
//! apart greedily by the parts that follow (R2); infix/postfix ones must then also share a
//! fixity, since whether the part continues the operand to its left is decided before the
//! winner is known. The next expected parts of the innermost open operators end the hole
//! being parsed there (closest operator wins); after a complete operand, a part that can
//! continue it does (led over nud). A *section* — an operator name keeping some of its holes —
//! is that operator with the kept holes left open; only boundary holes may be deleted.

use crate::hash::{Map, TextMap};

use crate::ast::*;
use crate::cst::Assoc;
use crate::scope::ScopeErrorKind;
use crate::span::Span;
use antt_terms::StackBudget;
use antt_text::atoms::{self, Piece};
use std::rc::Rc;

mod found;
use found::{FResult, FollowsATerm};

pub(crate) mod barred;

// ------------------------------------------------------------------------- the operator table

/// The operators usable where a sequence stands, as the resolver queries them: by name part
/// (R1, R2) and, for an operator it has met, what it denotes. The scope checker answers from its
/// index of the operator-shaped names in scope, reading what a name denotes from the layer that
/// binds it only when asked; the tests give a table extensionally.
pub trait Operators {
    /// the full name, `if◌then◌else◌`
    fn name(&self, op: OpId) -> &str;
    /// its alternation of holes and name parts
    fn pattern(&self, op: OpId) -> &[PatElem];
    /// what it denotes and its fixity here
    fn info(&self, op: OpId) -> OpInfo;
    /// its fixity alone — what the climb asks at every candidate, so worth answering without
    /// the rest of [`Operators::info`] where that is cheaper
    fn fixity(&self, op: OpId) -> Option<Fixity> {
        self.info(op).fixity
    }
    /// the operators whose pattern begins with the name part `part` — after a leading hole when
    /// `led` (infix and postfix use), with it otherwise (prefix and closed use) — in name order,
    /// the order candidates are tried and reported in
    fn starting_with(&self, led: bool, part: &str) -> impl Iterator<Item = OpId> + '_;
    /// every operator with `part` among its name parts, in name order
    fn with_part(&self, part: &str) -> Vec<OpId>;
    /// From now on the answers are for a place beneath `depth` locals: the body of a Σ binder sees the operators that it binds. Gives the depth until now.
    fn answer_beneath(&self, depth: u32) -> u32;
    /// Whether `op` is barred here: it stands in the table, and cannot be used.
    fn barred(&self, _op: OpId) -> bool {
        false
    }
    /// Every fixity that `op` may have. They are several only where it is barred and is offered with more than one: then no one of them is its own, and [`Self::fixity`] gives none.
    fn fixities(&self, op: OpId) -> Vec<Fixity> {
        self.fixity(op).into_iter().collect()
    }
    /// Whether `op`, new notation, is declared for the place where `barred` is hidden, so a use
    /// of `op` written in its parts pays what that hiding would otherwise refuse.
    fn pays(&self, _op: OpId, _barred: OpId) -> bool {
        false
    }
}

/// What an operator denotes where it is used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpInfo {
    /// for an operator bound as a local (a module parameter, a record field) this is
    /// `Head::Local` holding the binder's id
    pub head: Head,
    /// its fixity if one is in scope; closed operators need none, the others are unusable in
    /// operator form without one (and the error says so)
    pub fixity: Option<Fixity>,
    /// where a fixity for it could be declared, said in that error
    pub declarable: Declarable,
}

/// Where an operator's fixity could be declared, for the error at a use that finds none in scope
/// (docs/elaborator/s2 §2.3 and refinement (6): fixity declarations stand among a block's
/// declarations — the file's, a `module _` block's, a `where` block's, a record body's — and
/// hold in that block).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Declarable {
    /// a name bound by any other binder — λ, Π/×, a pattern, `let`, an `elim` case, a `data`
    /// or `record` declaration's parameter: nowhere; only declared names, `module _`
    /// parameters and record fields take a fixity
    Nowhere,
    /// a `module _` parameter: in that module block
    ModuleBlock,
    /// a record field, inside the record's body: among the fields
    RecordBody,
    /// a name this file declares (at the top level, in a `module _` block or a `where` block):
    /// by a fixity declaration in the block that declares it
    Declaration,
    /// an imported name: only in the module that declares it (a fixity travels with the export
    /// and the importing file cannot re-declare it, docs/packaging.md §1.2)
    Import,
    /// a name that an `open` line brought, with no fixity from the record's body (a record type with no name declares none), or a `use` line that is read among declarations: in the block in which the line stands
    Opened,
    /// a name of an `open` line whose value was not typed: its fixity would have come with the type. A use that finds
    /// none draws no error: the declaration is not checked ([`ScopeErrorKind::NotChecked`])
    RefusedOpen,
    /// such a name of a line in a `where` block, whose record was not found ahead. A use that finds no fixity is refused
    OpenNotTold,
}

/// An operator, as an [`Operators`] names it.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub struct OpId(pub u32);

/// One element of an operator's pattern: `if◌then◌else◌` is `[Part, Hole, Part, Hole, Part, Hole]`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PatElem {
    Hole,
    Part(String),
}

/// The alternation of holes and name parts in an operator name ([`antt_text::atoms::pieces`]).
pub fn pattern(name: &str) -> Vec<PatElem> {
    (atoms::pieces(name))
        .map(|piece| match piece {
            Piece::Hole => PatElem::Hole,
            Piece::Atom(atom) => PatElem::Part(atom.to_string()),
        })
        .collect()
}

/// An operator name: holes and atoms strictly alternating, at least one of each (`◌+◌`, `if◌then◌else◌`, `[[◌]]`, `◌!`; not
/// `◌`, `a◌◌b` or `max_len`), and each atom itself a name (not `count◌0`, `◌in◌`): the mixfix reader takes only name tokens as name parts (spec §2.4).
pub fn is_operator_name(name: &str) -> bool {
    atoms::alternates(name) && crate::token::part_not_a_name(name).is_none()
}

/// If `text` is `op`'s name with a non-empty proper subset of its holes deleted: the mask of holes
/// *kept* (true), per hole of `op`'s pattern.
pub fn section_of(text: &str, op_name: &str) -> Option<Vec<bool>> {
    let mut kept = Vec::new();
    let mut rest = text;
    for piece in atoms::pieces(op_name) {
        match piece {
            Piece::Atom(atom) => rest = rest.strip_prefix(atom)?,
            Piece::Hole => {
                let after = rest.strip_prefix(antt_text::atoms::HOLE);
                kept.push(after.is_some());
                rest = after.unwrap_or(rest);
            }
        }
    }
    if !rest.is_empty() {
        return None;
    }
    let n_kept = kept.iter().filter(|&&k| k).count();
    (n_kept > 0 && n_kept < kept.len()).then_some(kept)
}

// --------------------------------------------------------------------------------- items

/// An item of an application sequence after scope checking.
#[derive(Clone, Debug)]
pub enum SeqItem {
    /// an atom already resolved to a term (a name, a parenthesized expression, a keyword form…)
    Operand(TmRef),
    /// a name that is a name part of some operator usable here
    Part { text: String, span: Span },
    /// a section token: the operator and which of its holes the token keeps open
    Section {
        op: OpId,
        kept: Vec<bool>,
        span: Span,
    },
    /// `{x = e}` or `⦃x = e⦄`
    Named(ArgLabel, TmRef, Span),
    /// `{ℓ, …}`
    Levels(Vec<Level>, Span),
    /// `[ φ ↦ u | … ]` after the first item: postfix restriction
    Restrict(Vec<Face>, Span),
    /// the built-in `×`: where its token stands
    Times(Span),
    /// `Prim`'s `∧` (`true`) or `∨`, by whatever name. The scope checker reads such a sequence itself.
    Joins(bool, Span),
    /// `(x y : A) ×` — one binder per name (the later ones `repeats`), already in scope for the
    /// rest of the sequence; how many locals are in scope there; and where its `×` token stands
    SigmaBinder(Vec<Binder>, u32, Span, Span),
}

impl SeqItem {
    pub fn span(&self, ast: &Ast) -> Span {
        match self {
            SeqItem::Operand(t) => ast.span(*t),
            SeqItem::Part { span, .. }
            | SeqItem::Section { span, .. }
            | SeqItem::Named(_, _, span)
            | SeqItem::Levels(_, span)
            | SeqItem::Restrict(_, span)
            | SeqItem::Times(span)
            | SeqItem::Joins(_, span)
            | SeqItem::SigmaBinder(_, _, _, span) => *span,
        }
    }
}

/// A resolution error proper; or (kind `ResourceLimit`) the resolver's refusal of a sequence
/// nested deeper than the reading thread's stack can follow; or (kind `NotChecked`) the note that a
/// sequence cannot be read for want of the fixity of an operator that a refused `open` would have
/// brought. They are the scope checker's own kinds, of which mixfix resolution is a phase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixityError {
    pub span: Span,
    pub message: crate::message::Message,
    pub kind: ScopeErrorKind,
    /// The barred operator whose reading refused the sequence, when it is that refusal.
    pub barred: Option<OpId>,
}

impl From<FixityError> for crate::scope::ScopeError {
    fn from(e: FixityError) -> Self {
        crate::scope::ScopeError {
            span: e.span,
            message: e.message,
            kind: e.kind,
        }
    }
}

/// The built-in level of `×` and `(x : A) ×` (spec §2.3, D18).
pub const TIMES_LEVEL: u32 = 2;

/// The result of resolving a sequence: its term, and the operators applied with the spans of
/// their name parts as written (for the resolution table and hover).
pub struct Resolved {
    pub tm: TmRef,
    pub uses: Vec<(OpId, Vec<Span>)>,
}

/// Resolve one application sequence (spanning `seq_span`) into a term of `ast`. The climb is a
/// recursion as deep as the operators nest — a right-associative chain `x ∷ … ∷ nil` or a run of
/// prefix operators is read one frame per operator, however flat it is written — so it probes
/// `stack`, the budget of the calling thread (the scope checker's, [`crate::scope::Scoper::new`]),
/// once per expression read, and refuses a sequence nested deeper than the thread can follow with
/// a located error of kind `ResourceLimit` instead of overflowing the stack (`antt_terms::stack`).
/// That refusal is final: the greedy matcher's fallbacks, which re-read items another way when a
/// read fails, do not apply to it, so what a sequence resolves to never depends on where the
/// stack happened to give out. `StackBudget::UNLIMITED` probes nothing.
/// A refusal for want of a fixity is final too ([`FixityError::wants_a_fixity`]), so a missing fixity line never chooses a reading.
///
/// A sequence that cannot be read, and in which stands a part of an operator that a refused `open` would have brought,
/// with no fixity, is refused with a note of kind `NotChecked`, whatever error the read ended in
/// ([`Declarable::RefusedOpen`]; and see [`Declarable::OpenNotTold`]).
pub fn resolve<O: Operators>(
    ast: &mut Ast,
    ops: &O,
    items: Vec<SeqItem>,
    seq_span: Span,
    stack: StackBudget,
) -> Result<Resolved, FixityError> {
    if barred::stand_among(ops, &items) {
        barred::resolve(ast, ops, items, seq_span, stack)
    } else {
        resolve_over_all(ast, ops, items, seq_span, stack)
    }
}

/// [`resolve`] where every operator that `ops` offers can be used.
fn resolve_over_all<O: Operators>(
    ast: &mut Ast,
    ops: &O,
    items: Vec<SeqItem>,
    seq_span: Span,
    stack: StackBudget,
) -> Result<Resolved, FixityError> {
    let first = ast.len() as u32;
    let mut r = Resolver {
        ast,
        first,
        t: ops,
        items,
        pos: 0,
        stops: Vec::new(),
        links: Map::new(),
        open: Vec::new(),
        log: Vec::new(),
        nodes: Vec::new(),
        seq_span,
        memo: Map::new(),
        stack,
        gave_out: None,
        met_refused: None,
        last_at: Default::default(),
    };
    let result = r.expr(MIN, None);
    // (the memo may still share the refusal that is handed out: then it is copied, this once)
    let owned = |e: Rc<FixityError>| Rc::try_unwrap(e).unwrap_or_else(|shared| (*shared).clone());
    if let Some(e) = r.gave_out {
        return Err(owned(e));
    }
    let read = match result {
        Ok(_) if r.pos < r.items.len() => {
            let sp = r.items[r.pos].span(r.ast);
            r.leftover(sp)
        }
        read => read,
    };
    if read.is_err() {
        r.notes_the_refused_opens();
    }
    let tm = match read {
        Ok((tm, _)) => tm,
        Err(e) => return Err(owned(r.met_refused.take().unwrap_or(e))),
    };
    r.assemble_chains(tm);
    Ok(Resolved {
        tm,
        uses: r.into_uses(),
    })
}

/// The start offsets, sorted, of the parts that end a closed operator when `items` are resolved, `None` standing for an operand at `at`.
pub(crate) fn closing_parts<O: Operators>(
    ops: &O,
    items: Vec<Option<SeqItem>>,
    at: Span,
    stack: StackBudget,
) -> Result<Box<[u32]>, FixityError> {
    let mut scratch = Ast::default();
    let blank = SeqItem::Operand(scratch.push(at, Tm::Tuple(Vec::new())));
    let items = (items.into_iter()).map(|it| it.unwrap_or_else(|| blank.clone()));
    let uses = resolve(&mut scratch, ops, items.collect(), at, stack)?.uses;
    Ok(closing_among(ops, &uses))
}

/// [`closing_parts`] of a sequence that is resolved already and applies the operators `uses`.
pub(crate) fn closing_among<O: Operators>(ops: &O, uses: &[(OpId, Vec<Span>)]) -> Box<[u32]> {
    // (a section has one span for all its parts, so it never matches)
    let closing = uses
        .iter()
        .filter_map(|(op, parts)| match (ops.pattern(*op), &parts[..]) {
            ([PatElem::Part(_), .., PatElem::Part(_)], [_, .., last]) => Some(last.start),
            _ => None,
        });
    let mut closing = Box::from_iter(closing);
    closing.sort_unstable();
    closing
}

/// Below every declared level.
const MIN: i64 = -1;

struct Resolver<'a, O: Operators> {
    ast: &'a mut Ast,
    /// the arena's length when resolution began: the nodes from there on are this resolver's,
    /// the ones before it operands resolved earlier (opaque here)
    first: u32,
    t: &'a O,
    items: Vec<SeqItem>,
    pos: usize,
    /// per open hole, innermost last: the name parts that end it (rule (i))
    stops: Vec<Vec<String>>,
    /// the `Times` nodes built here by `×`/`(x : A) ×` steps, each a link of a chain that a
    /// further step may extend (a parenthesized Σ is an operand and never flattened): empty in
    /// the arena until [`Resolver::assemble_chains`] writes the component lists of the ones the
    /// result reaches, see [`Link`]
    links: Map<u32, Link>,
    /// The operator uses recorded so far, as a tree of reads rather than one flat list, so that
    /// the memo can stand for a read's uses by reference instead of by copy (a copy per entry is
    /// quadratic on an operator chain, every enclosing read's copy containing its sub-reads').
    /// `open` holds the events of the reads under way, each read's after its caller's — an
    /// event is a use the read built itself or a finished sub-read it contains; when a read
    /// finishes, its events move to the end of `log` as one node of `nodes` and a single
    /// `Sub` of that node takes their place in the caller's stretch. `log` and `nodes` only
    /// grow: a rewind after an abandoned greedy hole truncates `open` alone, so the nodes the
    /// memo refers to stay whole, and a memo hit is one `Sub` pushed. [`Resolver::into_uses`]
    /// flattens the tree once, at the end.
    open: Vec<UseEvent>,
    log: Vec<UseEvent>,
    /// node → its events' range in `log`
    nodes: Vec<std::ops::Range<u32>>,
    seq_span: Span,
    /// packrat memo of `expr`: a greedy hole read that is abandoned (the longer candidate did not
    /// continue) leaves its sub-reads here, so re-reading the same items costs nothing — without
    /// it a chain of a shorter operator whose longer sibling never completes is exponential
    memo: Map<MemoKey, Memo>,
    /// the calling thread's budget, probed by `expr` (see [`resolve`])
    stack: StackBudget,
    /// set when the probe fired: the sequence is refused with this error whatever the read that
    /// was under way made of it (a fallback may have turned the failure into another reading)
    gave_out: Option<Rc<FixityError>>,
    /// set when an operator that a refused `open` would have brought was met with no fixity
    /// ([`Declarable::RefusedOpen`]). If the sequence cannot be read, it is refused with this note,
    /// whatever error the read ended in: that error can follow from the refusal alone, and nothing here
    /// can tell. A true error of the user's is then said once the `open` is mended
    met_refused: Option<Rc<FixityError>>,
    /// for each name part, the last item that it is
    last_at: std::cell::OnceCell<TextMap<String, usize>>,
}

/// (position, minimum level, opener, innermost stop parts) — everything `expr`'s result depends on.
type MemoKey = (usize, i64, Option<(u32, u8)>, Option<Vec<String>>);

struct Memo {
    /// (a refusal is shared, not copied: see [`FResult`])
    result: FResult<(TmRef, Option<u32>)>,
    end: usize,
    /// the read's node (see [`Resolver::open`]): what a hit contributes to the uses
    node: u32,
}

/// A `Times` node built here, before its components are assembled. A `×` chain nests to the
/// right, so the node for `A × B × C × …` is reached from the inside out, one link per `×`
/// step, and giving every link its full component list as it is built copies the rest of the
/// chain at each of them — quadratic: a 70,000-component chain took 58 GB. A link records only
/// what its own step contributes and where the chain goes on; the lists are written once, at
/// the end, for the links the resulting term reaches ([`Resolver::assemble_chains`]) — not for
/// every link that heads a chain: abandoned greedy reads can leave many heads over one long tail
/// the memo served them, and assembling those would cost their number times its length. The
/// links reached are heads, never links some step extended, because a link a step extends is
/// never also used whole: a link is
/// built by one read and memoized under that read's one key, whose position is the item after
/// a `×` token or a Σ binder item; the only readers at such a position are the `×` step and
/// the Σ binder's body read that just consumed that item (a rewind returns to just after a name
/// part, a memo hit to a read's end), and both extend what they read — the first time or when
/// the memo serves it again. So extended links, like abandoned heads, stay empty —
/// unreferenced, as the other nodes abandoned reads leave behind are. (Only the linear bound
/// rests on that: an extended link reached whole would still be assembled to the right Σ type,
/// the suffix of its chain, as the copying code built it.)
struct Link {
    /// this step's own binders: the Σ binder group, or the one anonymous component on the left
    head: Vec<Binder>,
    tail: Tail,
}

/// How a [`Link`]'s chain goes on.
enum Tail {
    /// with the components of another link built here (an unparenthesized chain on the right)
    Link(TmRef),
    /// with the last component, anonymous, marked by the `×` before it
    Last(Binder),
}

/// One event of a read, for the uses tree ([`Resolver::open`]).
enum UseEvent {
    /// an operator application the read built itself: the operator and its parts' spans
    Use(OpId, Vec<Span>),
    /// everything a finished sub-read contributed, by node
    Sub(u32),
}

/// The outcome of matching an operator's pattern: the winner, the spans of the name parts
/// consumed, and the arguments read for its holes (one per hole of the pattern in force).
type Matched = (Cand, Vec<Span>, Vec<Option<TmRef>>);

/// A candidate operator while its pattern is being matched: the operator, the pattern in
/// force (a section's has its kept holes removed), how far it is matched, and for a section
/// which of the original holes stay open.
#[derive(Clone, Debug)]
struct Cand {
    op: OpId,
    pat: Vec<PatElem>,
    at: usize,
    /// per hole of the ORIGINAL pattern: does this use leave it open (sections only)
    open: Vec<bool>,
}

impl Cand {
    fn trailing_hole_only(&self) -> bool {
        self.at + 1 == self.pat.len() && self.pat[self.at] == PatElem::Hole
    }

    fn complete(&self) -> bool {
        self.at == self.pat.len() || self.trailing_hole_only()
    }

    fn ends_in_a_part(&self) -> bool {
        matches!(self.pat.last(), Some(PatElem::Part(_)))
    }

    fn wants_internal_hole(&self) -> bool {
        self.at + 1 < self.pat.len() && self.pat[self.at] == PatElem::Hole
    }
}

impl<O: Operators> Resolver<'_, O> {
    fn name(&self, id: OpId) -> &str {
        self.t.name(id)
    }

    fn fixity(&self, id: OpId) -> Option<Fixity> {
        self.t.fixity(id)
    }

    fn peek(&self) -> Option<&SeqItem> {
        self.items.get(self.pos)
    }

    /// Consume the next item (a clone: a rewind after a greedy hole may read it again).
    fn take(&mut self) -> SeqItem {
        let it = self.items[self.pos].clone();
        self.pos += 1;
        it
    }

    fn peek_part(&self) -> Option<&str> {
        match self.peek() {
            Some(SeqItem::Part { text, .. }) => Some(text.as_str()),
            _ => None,
        }
    }

    /// Is the next item a part that ends the hole being parsed?
    fn at_stop(&self) -> bool {
        matches!((self.peek_part(), self.stops.last()), (Some(p), Some(top)) if top.iter().any(|s| s == p))
    }

    /// Where an "operand missing at the end" points: the end of the sequence.
    fn end_span(&self) -> Span {
        Span::at(self.seq_span.end as usize)
    }

    // ---- candidates

    /// Operators (and sections) whose pattern in force starts with `first` in role `led` (true:
    /// the pattern begins with a hole, i.e. infix/postfix use).
    fn candidates(&self, first: &SeqItem, led: bool) -> Vec<Cand> {
        match first {
            SeqItem::Part { text, .. } => self
                .t
                .starting_with(led, text)
                .map(|id| {
                    let pat = self.t.pattern(id);
                    let holes = pat.iter().filter(|e| **e == PatElem::Hole).count();
                    Cand {
                        op: id,
                        pat: pat.to_vec(),
                        at: 0,
                        open: vec![false; holes],
                    }
                })
                .collect(),
            SeqItem::Section { op, kept, .. } => {
                let full = self.t.pattern(*op);
                let mut pat = Vec::new();
                let mut h = 0;
                for e in full {
                    match e {
                        PatElem::Hole => {
                            if !kept[h] {
                                pat.push(PatElem::Hole);
                            }
                            h += 1;
                        }
                        PatElem::Part(s) => pat.push(PatElem::Part(s.clone())),
                    }
                }
                let starts_hole = matches!(pat.first(), Some(PatElem::Hole));
                if starts_hole == led {
                    vec![Cand {
                        op: *op,
                        pat,
                        at: 0,
                        open: kept.clone(),
                    }]
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        }
    }

    /// Infix/postfix candidates sharing a first part must share a fixity: whether the part
    /// continues the operand to its left is decided now, before the winner is known.
    fn led_fixity(&mut self, cands: &[Cand], span: Span) -> FResult<Fixity> {
        let f0 = self.fixity(cands[0].op);
        for c in &cands[1..] {
            if self.fixity(c.op) != f0 {
                // (beside a candidate that has a fixity, one of a refused `open` that has none "does not share it")
                for c in cands {
                    if self.fixity(c.op).is_none() {
                        self.of_a_refused_open(c.op, span);
                    }
                }
                return self.share_no_fixity(cands[0].op, c.op, span);
            }
        }
        match f0 {
            Some(fixity) => Ok(fixity),
            None => self.no_fixity(cands[0].op, span),
        }
    }

    // ---- the climb

    /// An expression at binding power ≥ `min` — the right operand of `opener` when given — with
    /// the level of the loosest operator at its top (`None`: an atom or application), which is
    /// what a further operator taking it as a left operand is checked against. Memoized.
    fn expr(&mut self, min: i64, opener: Option<Fixity>) -> FResult<(TmRef, Option<u32>)> {
        // every cycle of the climb passes here (a right operand, a prefix operator's operand, an
        // internal hole, a closed operator as an argument): one compare per expression read
        if self.stack.exhausted() {
            return self.too_deep();
        }
        let assoc = |a: Assoc| match a {
            Assoc::Left => 0u8,
            Assoc::Right => 1,
            Assoc::Non => 2,
        };
        let key: MemoKey = (
            self.pos,
            min,
            opener.map(|f| (f.level, assoc(f.assoc))),
            self.stops.last().cloned(),
        );
        if let Some(m) = self.memo.get(&key) {
            let (result, end, node) = (m.result.clone(), m.end, m.node);
            self.pos = end;
            self.open.push(UseEvent::Sub(node));
            return result;
        }
        let from = self.open.len();
        let result = self.expr_uncached(min, opener);
        let node = self.close_read(from);
        let m = Memo {
            result: result.clone(),
            end: self.pos,
            node,
        };
        self.memo.insert(key, m);
        result
    }

    /// The read whose events begin at `open[from]` has finished: file them as a node and leave
    /// one reference to it in their place (see [`Resolver::open`]).
    fn close_read(&mut self, from: usize) -> u32 {
        let lo = self.log.len() as u32;
        self.log.extend(self.open.drain(from..));
        self.nodes.push(lo..self.log.len() as u32);
        let node = (self.nodes.len() - 1) as u32;
        self.open.push(UseEvent::Sub(node));
        node
    }

    /// The uses of the reading that stands, in the order they were built (an application's
    /// operands' before its own): the tree under the events still open — by the end, the one
    /// reference to the whole sequence's read — flattened without recursion, since it is as
    /// deep as the operators nest.
    fn into_uses(self) -> Vec<(OpId, Vec<Span>)> {
        let Resolver {
            open,
            mut log,
            nodes,
            ..
        } = self;
        let root = log.len()..log.len() + open.len();
        log.extend(open);
        let mut out = Vec::new();
        let mut pending = vec![root];
        while let Some(range) = pending.last_mut() {
            let Some(i) = range.next() else {
                pending.pop();
                continue;
            };
            match &mut log[i] {
                UseEvent::Use(op, parts) => {
                    // a node is reached once: the reads that stand consume disjoint or nested
                    // stretches of the sequence, and a nested one through one chain of `Sub`s
                    debug_assert!(!parts.is_empty(), "an operator use emitted twice");
                    out.push((*op, std::mem::take(parts)));
                }
                UseEvent::Sub(n) => {
                    let r = &nodes[*n as usize];
                    pending.push(r.start as usize..r.end as usize);
                }
            }
        }
        out
    }

    fn expr_uncached(&mut self, min: i64, opener: Option<Fixity>) -> FResult<(TmRef, Option<u32>)> {
        let (mut lhs, mut top) = self.operand(min)?;
        let mut last: Option<Fixity> = None;
        loop {
            if self.at_stop() {
                break;
            }
            let Some(next) = self.peek() else { break };
            // (a postfix and an infix operator share this part: only the later parts tell which it is)
            let mut untold = false;
            let (mut fx, span) = match next {
                SeqItem::Times(span) => (
                    Fixity {
                        assoc: Assoc::Right,
                        level: TIMES_LEVEL,
                    },
                    *span,
                ),
                SeqItem::Part { span, .. } | SeqItem::Section { span, .. } => {
                    let span = *span;
                    let cands = self.candidates(next, true);
                    if cands.is_empty() {
                        break; // not a led part: the caller decides what it is
                    }
                    let mut fx = self.led_fixity(&cands, span)?;
                    // a postfix operator sits in the left chain whatever its declared
                    // associativity (as a prefix one nests to the right)
                    if cands.iter().all(Cand::ends_in_a_part) {
                        fx.assoc = Assoc::Left;
                    } else {
                        untold = cands.iter().any(Cand::ends_in_a_part);
                    }
                    (fx, span)
                }
                _ => break,
            };
            if (fx.level as i64) < min {
                break;
            }
            if !untold {
                self.may_follow(fx, span, top, [last, opener])?;
            }
            let right_min = match fx.assoc {
                Assoc::Right => fx.level as i64,
                _ => fx.level as i64 + 1,
            };
            match self.take() {
                SeqItem::Times(times_at) => {
                    let (rhs, _) = self.expr(right_min, Some(fx))?;
                    let start = self.ast.span(lhs);
                    lhs = self.times(None, times_at, lhs, rhs, start);
                }
                it @ SeqItem::Part { .. } => {
                    let cands = self.candidates(&it, true);
                    let (cand, parts, mut args) =
                        self.match_pattern(cands, 2, span, right_min, Some(fx))?;
                    if untold {
                        if cand.ends_in_a_part() {
                            fx.assoc = Assoc::Left;
                        }
                        self.may_follow(fx, span, top, [last, opener])?;
                    }
                    args.insert(0, Some(lhs));
                    lhs = self.op_app(cand, parts, args, self.ast.span(lhs));
                }
                it @ SeqItem::Section { .. } => {
                    let cand = self.candidates(&it, true).remove(0);
                    let (cand, parts, mut args) =
                        self.match_section(cand, span, right_min, Some(fx))?;
                    args.insert(0, Some(lhs));
                    lhs = self.op_app(cand, parts, args, self.ast.span(lhs));
                }
                _ => unreachable!("matched above"),
            }
            top = Some(top.map_or(fx.level, |t| t.min(fx.level)));
            last = Some(fx);
        }
        Ok((lhs, top))
    }

    /// Refuses the operator at `span`, of fixity `fx`, if it cannot take the operand on its left or cannot stand beside the operators `before` it. `top`: the level of that
    /// operand's loosest operator. `before`: the last operator of this chain, and the one whose right operand this is.
    fn may_follow(
        &self,
        fx: Fixity,
        span: Span,
        top: Option<u32>,
        before: [Option<Fixity>; 2],
    ) -> FResult<()> {
        // the operand on the left must be one this operator can take: above its level, or at
        // it on the associative side (an atom or application always is)
        // (in i64: a level may be u32::MAX)
        let left_min = match fx.assoc {
            Assoc::Left => fx.level as i64,
            _ => fx.level as i64 + 1,
        };
        if let Some(t) = top
            && (t as i64) < left_min
            && !(t == fx.level && before[0].is_some())
        {
            return self.left_binds_looser(span, t, fx);
        }
        // one level, one associativity: DN has no parse for `a + b ∸ c` with `infixl 6 ◌+◌`
        // and `infixr 6 ◌∸◌`, nor for `a ≡ b ≡ c`
        for prev in before.into_iter().flatten() {
            if prev.level == fx.level && (prev.assoc != fx.assoc || fx.assoc == Assoc::Non) {
                return self.one_level_side_by_side(span, prev, fx);
            }
        }
        Ok(())
    }

    /// Build the node for a matched operator; `start` is where its source span begins.
    fn op_app(
        &mut self,
        cand: Cand,
        parts: Vec<Span>,
        args: Vec<Option<TmRef>>,
        start: Span,
    ) -> TmRef {
        assert_eq!(
            args.len(),
            cand.pat.iter().filter(|e| **e == PatElem::Hole).count(),
            "one argument per hole in force"
        );
        let args = interleave_open(&cand, args);
        let end = self.last_span(&args, &parts);
        self.open.push(UseEvent::Use(cand.op, parts.clone()));
        let op = self.t.info(cand.op).head;
        self.ast
            .push(start.join(end), Tm::OpApp { op, parts, args })
    }

    fn last_span(&self, args: &[Option<TmRef>], parts: &[Span]) -> Span {
        let a = args.iter().flatten().last().map(|t| self.ast.span(*t));
        let p = parts.last().copied();
        match (a, p) {
            (Some(a), Some(p)) => {
                if a.end >= p.end {
                    a
                } else {
                    p
                }
            }
            (Some(a), None) => a,
            (None, Some(p)) => p,
            (None, None) => self.end_span(),
        }
    }

    /// `lhs × rhs` or `(x̄ : A) × rhs`: one `Times`, extended when `rhs` is itself a chain built here
    /// (a parenthesized `(B × C)` is an operand and stays nested) — as a [`Link`], its node empty
    /// until [`Resolver::assemble_chains`] reaches it from the result.
    fn times(
        &mut self,
        binders: Option<Vec<Binder>>,
        times_at: Span,
        lhs: TmRef,
        rhs: TmRef,
        start: Span,
    ) -> TmRef {
        let component = |ty| Binder {
            name: None,
            marker: Some(times_at),
            kind: BinderKind::Explicit,
            ty,
            repeats: false,
        };
        let head = binders.unwrap_or_else(|| vec![component(lhs)]);
        let tail = if self.links.contains_key(&rhs.0) {
            Tail::Link(rhs)
        } else {
            Tail::Last(component(rhs))
        };
        let t = self
            .ast
            .push(start.join(self.ast.span(rhs)), Tm::Times(Vec::new()));
        self.links.insert(t.0, Link { head, tail });
        t
    }

    /// Write the component list of every `Times` node the result `root` reaches — each the
    /// head of a chain: its links' binders in order, then the last component, built once however
    /// long the chain (see [`Link`]). A work list over the nodes this resolver built (it builds
    /// only the kinds matched here; operands resolved before it are opaque), not a recursion: the
    /// term is as deep as the operators nest.
    fn assemble_chains(&mut self, root: TmRef) {
        let mut pending = vec![root];
        while let Some(t) = pending.pop() {
            if t.0 < self.first {
                continue;
            }
            if let Some(mut link) = self.links.get(&t.0) {
                let mut all = Vec::new();
                loop {
                    all.extend(link.head.iter().cloned());
                    match &link.tail {
                        Tail::Link(next) => link = &self.links[&next.0],
                        Tail::Last(last) => {
                            all.push(last.clone());
                            break;
                        }
                    }
                }
                pending.extend(all.iter().map(|b| b.ty));
                debug_assert!(
                    matches!(self.ast.get(t), Tm::Times(v) if v.is_empty()),
                    "a link is a placeholder until assembled, and reached once"
                );
                self.ast.replace(t, Tm::Times(all));
                continue;
            }
            match self.ast.get(t) {
                Tm::App(f, arg) => {
                    pending.push(*f);
                    match arg {
                        Arg::Explicit(a) | Arg::Named(_, a) => pending.push(*a),
                        Arg::Levels(_) => {}
                    }
                }
                Tm::Proj(e, _) | Tm::ProjN(e, ..) | Tm::Sub(e, _) => pending.push(*e),
                Tm::OpApp { args, .. } => pending.extend(args.iter().flatten().copied()),
                _ => unreachable!("mixfix resolution built a node it does not walk"),
            }
        }
    }

    /// The first part of the candidates has been consumed (it sits at pattern index
    /// `start - 1`); parse internal holes and subsequent parts, narrowing the candidates greedily
    /// by the parts present, until one is complete. `trailing_min` is the level a trailing
    /// operand must respect, `opener` the fixity it is parsed under; when the winner's pattern
    /// ends in a hole that operand is parsed here too and returned as the last argument.
    fn match_pattern(
        &mut self,
        mut cands: Vec<Cand>,
        start: usize,
        first_span: Span,
        trailing_min: i64,
        opener: Option<Fixity>,
    ) -> FResult<Matched> {
        for c in &mut cands {
            c.at = start;
        }
        let mut parts = vec![first_span];
        let mut args: Vec<Option<TmRef>> = Vec::new();
        loop {
            let longer: Vec<Cand> = cands
                .iter()
                .filter(|c| c.wants_internal_hole())
                .cloned()
                .collect();
            let complete: Vec<Cand> = cands.iter().filter(|c| c.complete()).cloned().collect();
            if longer.is_empty() {
                return self.finish(complete, parts, args, first_span, trailing_min, opener);
            }
            let stop_parts: Vec<String> = longer
                .iter()
                .map(|c| match &c.pat[c.at + 1] {
                    PatElem::Part(s) => s.clone(),
                    PatElem::Hole => unreachable!("operator names alternate holes and parts"),
                })
                .collect();
            // some candidate wants an internal hole here: read it greedily, unless only a
            // complete candidate can use what follows
            if !complete.is_empty()
                && !(self.next_starts_operand(MIN) && self.still_to_come(&stop_parts))
            {
                return self.finish(complete, parts, args, first_span, trailing_min, opener);
            }
            // a rewind restores the position and drops what the abandoned read recorded under this
            // one (`open`); arena nodes and use nodes it built stay, unreferenced unless the memo
            // serves them again
            let (save_pos, save_open) = (self.pos, self.open.len());
            self.stops.push(stop_parts.clone());
            let hole = self.hole(&longer);
            self.stops.pop();
            let arg = match hole {
                Ok((arg, _)) => arg,
                // nothing readable as the longer candidate's hole: the complete one it is (unless
                // the read gave out on the stack: that refusal is the sequence's, see `resolve`;
                // or lacked a fixity, with which the longer candidate might go on)
                Err(e)
                    if !complete.is_empty() && self.gave_out.is_none() && !e.wants_a_fixity() =>
                {
                    self.pos = save_pos;
                    self.open.truncate(save_open);
                    return self
                        .finish(complete, parts, args, first_span, trailing_min, opener)
                        .map_err(|again| if again.wants_a_fixity() { again } else { e });
                }
                Err(e) => return Err(e),
            };
            // the part that follows decides who continues; complete candidates are dropped when
            // some candidate continues (greedy)
            let next = self.peek_part().map(str::to_string);
            let continuing: Vec<Cand> = longer
                .iter()
                .filter(
                    |c| matches!((&c.pat[c.at + 1], &next), (PatElem::Part(s), Some(n)) if s == n),
                )
                .cloned()
                .collect();
            if continuing.is_empty() {
                if !complete.is_empty() {
                    // the shorter operator after all: what was read as an internal hole is its
                    // trailing operand (or nothing of its); re-read it at the right level
                    self.pos = save_pos;
                    self.open.truncate(save_open);
                    return self.finish(complete, parts, args, first_span, trailing_min, opener);
                }
                return self.part_expected(&stop_parts, &longer);
            }
            args.push(Some(arg));
            let SeqItem::Part { span, .. } = self.take() else {
                unreachable!("peeked a part")
            };
            parts.push(span);
            cands = continuing
                .into_iter()
                .map(|mut c| {
                    c.at += 2;
                    c
                })
                .collect();
        }
    }

    /// Among candidates complete here, pick the one the next item calls for — with a trailing
    /// hole iff an operand follows — and read that trailing operand.
    fn finish(
        &mut self,
        complete: Vec<Cand>,
        parts: Vec<Span>,
        mut args: Vec<Option<TmRef>>,
        first_span: Span,
        trailing_min: i64,
        opener: Option<Fixity>,
    ) -> FResult<Matched> {
        let operand_follows = self.next_starts_operand(trailing_min);
        let fitting: Vec<&Cand> = complete
            .iter()
            .filter(|c| c.trailing_hole_only() == operand_follows)
            .collect();
        let pick = match fitting.len() {
            1 => fitting[0].clone(),
            0 => match complete.len() {
                0 => return self.no_operator_matches(first_span),
                // the only complete candidate does not fit what follows: let it read (or not)
                // and have the ordinary errors speak
                _ => complete[0].clone(),
            },
            _ => return self.ambiguous(first_span, &fitting),
        };
        let mut done = pick;
        if done.trailing_hole_only() {
            let (rhs, _) = self.expr(trailing_min, opener)?;
            args.push(Some(rhs));
            done.at = done.pat.len();
        }
        Ok((done, parts, args))
    }

    /// A section item stands for all of its operator's parts at once: only the deleted holes at
    /// its two ends take arguments from the sequence (an internal deleted hole would need the
    /// parts written separately, which is just the operator).
    fn match_section(
        &mut self,
        cand: Cand,
        span: Span,
        trailing_min: i64,
        opener: Option<Fixity>,
    ) -> FResult<Matched> {
        let internal_deleted = cand
            .pat
            .windows(3)
            .any(|w| matches!(w, [PatElem::Part(_), PatElem::Hole, PatElem::Part(_)]));
        if internal_deleted {
            return self.section_fills_an_inner_place(span, cand.op);
        }
        let mut done = cand;
        // the leading hole (if any) was the operand to the left; then skip the (adjacent) parts
        if matches!(done.pat.first(), Some(PatElem::Hole)) {
            done.at = 1;
        }
        while matches!(done.pat.get(done.at), Some(PatElem::Part(_))) {
            done.at += 1;
        }
        let mut args = Vec::new();
        if done.trailing_hole_only() {
            let (rhs, _) = self.expr(trailing_min, opener)?;
            args.push(Some(rhs));
            done.at = done.pat.len();
        }
        Ok((done, vec![span], args))
    }

    /// An internal hole of the operators `wanting` (each with `at` on that hole): a full
    /// expression, ended by the innermost stop parts.
    fn hole(&mut self, wanting: &[Cand]) -> FResult<(TmRef, Option<u32>)> {
        // right after an operator's first name part, a part that begins no operand and wants one
        // before it (a led part, `+`; an enclosing open operator's next part, `then`) leaves the
        // place as good as empty: reading on could only fail at that part, and blame it
        let stray = match self.peek() {
            Some(SeqItem::Part { text, .. })
                if Self::first_part_only(wanting) && !self.at_stop() =>
            {
                // (the part's own readings first: the scan of the open holes is as deep as the nesting)
                let enclosing = &self.stops[..self.stops.len().saturating_sub(1)];
                self.t.starting_with(false, text).next().is_none()
                    && (self.t.starting_with(true, text).next().is_some()
                        || enclosing.iter().flatten().any(|p| p == text))
            }
            _ => false,
        };
        if self.at_stop() || self.peek().is_none() || stray {
            return self.empty_place(wanting, stray);
        }
        self.expr(MIN, None)
    }

    /// Whether nothing but the first name part of the operators `wanting` has been read, their name
    /// beginning with it.
    fn first_part_only(wanting: &[Cand]) -> bool {
        wanting
            .first()
            .is_some_and(|c| c.at == 1 && matches!(c.pat.first(), Some(PatElem::Part(_))))
    }

    /// Whether one of `parts` is among the items that are not read yet.
    #[inline(never)]
    fn still_to_come(&self, parts: &[String]) -> bool {
        let last_at = self.last_at.get_or_init(|| {
            let all = (self.items.iter().zip(0..)).filter_map(|(item, k)| match item {
                SeqItem::Part { text, .. } => Some((text.clone(), k)),
                _ => None,
            });
            all.collect()
        });
        (parts.iter()).any(|part| last_at.get(part).is_some_and(|last| *last >= self.pos))
    }

    /// Could the next item begin an operand acceptable at level `min`? A prefix operator with no fixity could: it is refused when it is read.
    fn next_starts_operand(&self, min: i64) -> bool {
        match self.peek() {
            None => false,
            _ if self.at_stop() => false,
            Some(SeqItem::Operand(_)) => true,
            Some(SeqItem::SigmaBinder(..)) => (TIMES_LEVEL as i64) >= min,
            Some(it @ (SeqItem::Part { .. } | SeqItem::Section { .. })) => {
                let nud = self.candidates(it, false);
                !nud.is_empty()
                    && nud.iter().any(|c| {
                        let prefix = matches!(c.pat.last(), Some(PatElem::Hole));
                        !prefix || self.fixity(c.op).is_none_or(|f| (f.level as i64) >= min)
                    })
            }
            Some(_) => false,
        }
    }

    /// An operand acceptable at level `min`: an atom, a closed operator, a prefix operator or
    /// section or Σ binder of level ≥ `min`; then the juxtaposition spine; then restrictions.
    /// Returns the level of the prefix operator it is, if it is one.
    fn operand(&mut self, min: i64) -> FResult<(TmRef, Option<u32>)> {
        let (mut head, level) = self.nud(min)?;
        if level.is_some() {
            // a prefix application is complete: no spine (its operand took it)
            return Ok((head, level));
        }
        loop {
            if self.at_stop() {
                break;
            }
            let Some(next) = self.peek() else { break };
            match next {
                SeqItem::Operand(_) | SeqItem::Named(..) | SeqItem::Levels(..) => {
                    let it = self.take();
                    let sp = self.ast.span(head).join(it.span(self.ast));
                    head = match it {
                        SeqItem::Operand(t) => self.ast.push(sp, Tm::App(head, Arg::Explicit(t))),
                        SeqItem::Named(x, t, _) => {
                            self.ast.push(sp, Tm::App(head, Arg::Named(x, t)))
                        }
                        SeqItem::Levels(ls, _) => self.ast.push(sp, Tm::App(head, Arg::Levels(ls))),
                        _ => unreachable!("matched above"),
                    };
                }
                SeqItem::Part { .. } => {
                    // a closed operator is an atom and so an argument; a prefix one or a led part
                    // ends the spine (the caller reports a prefix one standing here)
                    let nud = self.candidates(next, false);
                    let closed_only = !nud.is_empty()
                        && nud
                            .iter()
                            .all(|c| !matches!(c.pat.last(), Some(PatElem::Hole)));
                    if closed_only && self.candidates(next, true).is_empty() {
                        let (arg, _) = self.nud(MIN)?;
                        let span = self.ast.span(head).join(self.ast.span(arg));
                        head = self.ast.push(span, Tm::App(head, Arg::Explicit(arg)));
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        while let Some(SeqItem::Restrict(..)) = self.peek() {
            let SeqItem::Restrict(faces, span) = self.take() else {
                unreachable!()
            };
            let sp = self.ast.span(head).join(span);
            head = self.ast.push(sp, Tm::Sub(head, faces));
        }
        Ok((head, None))
    }

    /// The start of an operand at level `min`; the second component is the level when it is a
    /// prefix operator application (which is then the whole operand).
    fn nud(&mut self, min: i64) -> FResult<(TmRef, Option<u32>)> {
        let Some(first) = self.peek() else {
            return self.no_operand_at_the_end();
        };
        let first_span = first.span(self.ast);
        if self.at_stop() {
            return self.no_operand_before(first_span, true);
        }
        match first {
            SeqItem::Operand(_) => {
                let SeqItem::Operand(t) = self.take() else {
                    unreachable!()
                };
                Ok((t, None))
            }
            SeqItem::SigmaBinder(..) => {
                if (TIMES_LEVEL as i64) < min {
                    return self.sigma_type_as_a_tighter_operand(first_span, min);
                }
                let SeqItem::SigmaBinder(binders, depth, times_at, span) = self.take() else {
                    unreachable!()
                };
                let fx = Fixity {
                    assoc: Assoc::Right,
                    level: TIMES_LEVEL,
                };
                let outside = self.t.answer_beneath(depth);
                let body = self.expr(TIMES_LEVEL as i64, Some(fx));
                self.t.answer_beneath(outside);
                let (rhs, _) = body?;
                // its names are in scope to the end of the sequence (the scope checker bound them
                // there), so nothing of this sequence may follow its body
                if self.peek().is_some() {
                    return self.something_after_the_body_of_a_sigma_type();
                }
                let first_ty = binders[0].ty;
                let t = self.times(Some(binders), times_at, first_ty, rhs, span);
                Ok((t, Some(TIMES_LEVEL)))
            }
            SeqItem::Part { span, .. } => {
                let span = *span;
                let cands = self.candidates(first, false);
                if cands.is_empty() {
                    let led = self.candidates(first, true);
                    return match led.is_empty() {
                        true => self.leftover(span),
                        false => self.no_operand_before(span, false),
                    };
                }
                // the level of a prefix use: shared by the prefix candidates (closed ones need none)
                let prefix: Vec<&Cand> = cands
                    .iter()
                    .filter(|c| matches!(c.pat.last(), Some(PatElem::Hole)))
                    .collect();
                let mut level: Option<Fixity> = None;
                for c in &prefix {
                    let Some(f) = self.fixity(c.op) else {
                        return self.no_fixity(c.op, span);
                    };
                    match level {
                        None => level = Some(f),
                        Some(g) if g.level != f.level => {
                            return self.share_no_level(
                                span,
                                (prefix[0].op, c.op),
                                (g.level, f.level),
                            );
                        }
                        _ => {}
                    }
                }
                if let Some(f) = level
                    && (f.level as i64) < min
                {
                    return self.looser_prefix_as_an_operand(span, prefix[0].op, f.level, min);
                }
                self.take();
                // a prefix operator's operand is parsed at its own level (prefix operators nest to
                // the right, as in DN)
                let trailing_min = level.map_or(MIN, |f| f.level as i64);
                let opener = level.map(|f| Fixity {
                    assoc: Assoc::Right,
                    level: f.level,
                });
                let (cand, parts, args) =
                    self.match_pattern(cands, 1, span, trailing_min, opener)?;
                let is_prefix = matches!(cand.pat.last(), Some(PatElem::Hole));
                let t = self.op_app(cand, parts, args, span);
                Ok((
                    t,
                    if is_prefix {
                        level.map(|f| f.level)
                    } else {
                        None
                    },
                ))
            }
            SeqItem::Section { span, op, .. } => {
                let (span, op) = (*span, *op);
                let cands = self.candidates(first, false);
                if cands.is_empty() {
                    return self.section_needs_an_operand_on_its_left(span, op);
                }
                let cand = cands[0].clone();
                let is_prefix = matches!(cand.pat.last(), Some(PatElem::Hole));
                let fx = self.fixity(op);
                if is_prefix {
                    let Some(f) = fx else {
                        return self.no_fixity(op, span);
                    };
                    if (f.level as i64) < min {
                        return self.looser_section_as_an_operand(span, op, f.level, min);
                    }
                }
                self.take();
                let trailing_min = fx.map_or(MIN, |f| f.level as i64);
                let opener = fx.map(|f| Fixity {
                    assoc: Assoc::Right,
                    level: f.level,
                });
                let (cand, parts, args) = self.match_section(cand, span, trailing_min, opener)?;
                let t = self.op_app(cand, parts, args, span);
                Ok((t, if is_prefix { fx.map(|f| f.level) } else { None }))
            }
            SeqItem::Named(..) | SeqItem::Levels(..) => {
                self.follows_nothing(first_span, FollowsATerm::Braces)
            }
            SeqItem::Restrict(..) => self.follows_nothing(first_span, FollowsATerm::Restriction),
            SeqItem::Times(..) => self.no_operand_before_times(first_span),
            SeqItem::Joins(..) => unreachable!("read by the scope checker"),
        }
    }
}

/// Insert `None` for the holes a section leaves open, so the result has one entry per hole of the
/// operator's full pattern.
fn interleave_open(cand: &Cand, filled: Vec<Option<TmRef>>) -> Vec<Option<TmRef>> {
    if cand.open.iter().all(|&o| !o) {
        return filled;
    }
    assert_eq!(
        cand.open.iter().filter(|&&o| !o).count(),
        filled.len(),
        "the filled operands are not one per hole that is not open"
    );
    let mut filled = filled.into_iter();
    cand.open
        .iter()
        .map(|&open| {
            if open {
                None
            } else {
                filled.next().expect("counted")
            }
        })
        .collect()
}
