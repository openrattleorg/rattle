// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Mixfix resolution tests (spec §2.4) over a synthetic operator table, without the scope
//! checker: a tiny tokenizer classifies space-separated words as name parts, sections,
//! operands or the built-in items, and the resulting tree is printed as an S-expression.

use crate::ast::*;
use crate::cst::Assoc;
use crate::fixity::*;
use crate::scope::ScopeErrorKind;
use crate::span::Span;
use crate::token::TokIx;

/// An operator of the synthetic table.
#[derive(Clone, Debug)]
struct Operator {
    name: String,
    head: Head,
    fixity: Option<Fixity>,
    barred: bool,
    pays: Vec<u32>,
}

/// The table given extensionally: operator `OpId(i)` is `ops[i]`, and candidates come in list
/// order — the tests choose the order; the scope checker's table gives them by name.
struct Table {
    ops: Vec<Operator>,
    patterns: Vec<Vec<PatElem>>,
    /// the operators that are offered with several fixities (their own is then none), and these
    offered: Vec<(OpId, Vec<Fixity>)>,
    /// the operator whose name a Σ binder takes: beneath it, a local with no fixity
    taken: Option<OpId>,
    depth: std::cell::Cell<u32>,
}

impl Table {
    fn new(ops: Vec<Operator>) -> Table {
        let patterns = ops.iter().map(|o| pattern(&o.name)).collect();
        Table {
            ops,
            patterns,
            offered: Vec::new(),
            taken: None,
            depth: std::cell::Cell::new(0),
        }
    }
}

impl Table {
    fn is_local(&self, op: OpId) -> bool {
        self.depth.get() > 0 && self.taken == Some(op)
    }
}

impl Operators for Table {
    fn answer_beneath(&self, depth: u32) -> u32 {
        self.depth.replace(depth)
    }

    fn name(&self, op: OpId) -> &str {
        &self.ops[op.0 as usize].name
    }

    fn pattern(&self, op: OpId) -> &[PatElem] {
        &self.patterns[op.0 as usize]
    }

    fn info(&self, op: OpId) -> OpInfo {
        let o = &self.ops[op.0 as usize];
        OpInfo {
            head: o.head.clone(),
            fixity: o.fixity.filter(|_| !self.is_local(op)),
            declarable: Declarable::Declaration,
        }
    }

    fn starting_with(&self, led: bool, part: &str) -> impl Iterator<Item = OpId> + '_ {
        let part = part.to_string();
        self.patterns
            .iter()
            .enumerate()
            .filter_map(move |(i, pat)| {
                let first = if led {
                    matches!(pat.first(), Some(PatElem::Hole))
                        .then(|| pat.get(1))
                        .flatten()
                } else {
                    pat.first()
                };
                (first == Some(&PatElem::Part(part.clone()))).then_some(OpId(i as u32))
            })
    }

    fn with_part(&self, part: &str) -> Vec<OpId> {
        (0..self.ops.len() as u32)
            .map(OpId)
            .filter(|&id| self.pattern(id).contains(&PatElem::Part(part.to_string())))
            .collect()
    }

    fn barred(&self, op: OpId) -> bool {
        self.ops[op.0 as usize].barred && !self.is_local(op)
    }

    fn fixities(&self, op: OpId) -> Vec<Fixity> {
        match self.offered.iter().find(|(it, _)| *it == op) {
            Some((_, all)) if !self.is_local(op) => all.clone(),
            _ => self.fixity(op).into_iter().collect(),
        }
    }

    fn pays(&self, op: OpId, barred: OpId) -> bool {
        self.ops[op.0 as usize].pays.contains(&barred.0)
    }
}

fn ops() -> Vec<Operator> {
    let mk = |name: &str, fx: Option<(Assoc, u32)>, k: u32| Operator {
        name: name.into(),
        head: Head::global(GlobalId(k)),
        fixity: fx.map(|(assoc, level)| Fixity { assoc, level }),
        barred: false,
        pays: Vec::new(),
    };
    vec![
        mk("◌+◌", Some((Assoc::Left, 6)), 0),
        mk("◌*◌", Some((Assoc::Left, 7)), 1),
        mk("◌∷◌", Some((Assoc::Right, 5)), 2),
        mk("if◌then◌else◌", Some((Assoc::Non, 0)), 3),
        mk("[[◌]]", None, 4),
        mk("-◌", Some((Assoc::Non, 8)), 5),
        mk("◌!", Some((Assoc::Left, 9)), 6),
        mk("◌≡◌", Some((Assoc::Non, 4)), 7),
        mk("◌⊢◌", Some((Assoc::Non, 3)), 8),
        mk("◌⊢◌∶◌", Some((Assoc::Non, 3)), 9),
        mk("◌∘◌", None, 10), // an infix operator with no fixity in scope
        mk("¬◌", Some((Assoc::Non, 8)), 11),
    ]
}

/// Words: lowercase identifiers are operands; `×`; `{x=e}` a named
/// argument; `[r]` a restriction; `Σ` a binder, whose body is beneath it; anything else must be a part or a section of an operator.
fn items(ast: &mut Ast, ops: &[Operator], src: &str) -> Vec<SeqItem> {
    let all_parts: Vec<String> = ops
        .iter()
        .flat_map(|o| pattern(&o.name))
        .filter_map(|e| {
            if let PatElem::Part(s) = e {
                Some(s)
            } else {
                None
            }
        })
        .collect();
    let mut out = Vec::new();
    for (k, w) in src.split_whitespace().enumerate() {
        let span = Span::new(k * 10, k * 10 + w.len());
        if w == "×" {
            out.push(SeqItem::Times(span));
        } else if w == "{x=e}" {
            let t = ast.push(span, Tm::Head(Head::Placeholder));
            out.push(SeqItem::Named(
                super::clauses_depth::braces(TokIx(k as u32)),
                t,
                span,
            ));
        } else if w == "[r]" {
            out.push(SeqItem::Restrict(Vec::new(), span));
        } else if w == "Σ" {
            out.push(SeqItem::SigmaBinder(Vec::new(), 1, span, span));
        } else if let Some((i, kept)) = ops
            .iter()
            .enumerate()
            .find_map(|(i, o)| section_of(w, &o.name).map(|k| (i, k)))
        {
            out.push(SeqItem::Section {
                op: OpId(i as u32),
                kept,
                span,
            });
        } else if all_parts.iter().any(|p| p == w) {
            out.push(SeqItem::Part {
                text: w.into(),
                span,
            });
        } else {
            // an operand named by its word: the word's index encoded as a "global"
            let t = ast.push(span, Tm::Head(Head::global(GlobalId(1000 + k as u32))));
            out.push(SeqItem::Operand(t));
        }
    }
    out
}

fn show(ast: &Ast, words: &[&str], ops: &[Operator], t: TmRef) -> String {
    show_to(ast, words, ops, t, usize::MAX)
}

/// `show`, with subterms more than `depth` nodes down printed as `…`.
fn show_to(ast: &Ast, words: &[&str], ops: &[Operator], t: TmRef, depth: usize) -> String {
    if depth == 0 {
        return "…".into();
    }
    let show = |ast: &Ast, words: &[&str], ops: &[Operator], t: TmRef| {
        show_to(ast, words, ops, t, depth - 1)
    };
    let name = |h: &Head| match h {
        Head::Global(GlobalId(k), _) if *k >= 1000 => words[*k as usize - 1000].to_string(),
        Head::Global(GlobalId(k), _) => ops[*k as usize].name.clone(),
        Head::Placeholder => "_".into(),
        h => format!("{h:?}"),
    };
    match ast.get(t) {
        Tm::Head(h) => name(h),
        Tm::App(f, Arg::Explicit(a)) => format!(
            "({} {})",
            show(ast, words, ops, *f),
            show(ast, words, ops, *a)
        ),
        Tm::App(f, Arg::Named(_, a)) => {
            format!(
                "({} {{x={}}})",
                show(ast, words, ops, *f),
                show(ast, words, ops, *a)
            )
        }
        Tm::App(f, Arg::Levels(_)) => format!("({} {{ℓ}})", show(ast, words, ops, *f)),
        Tm::OpApp { op, args, .. } => {
            let args: Vec<String> = args
                .iter()
                .map(|a| a.map_or("□".into(), |a| show(ast, words, ops, a)))
                .collect();
            format!("[{} {}]", name(op), args.join(" "))
        }
        Tm::Proj(e, _) => format!("{}.f", show(ast, words, ops, *e)),
        Tm::ProjN(e, k, _) => format!("{}.{k}", show(ast, words, ops, *e)),
        Tm::Sub(e, _) => format!("{}[r]", show(ast, words, ops, *e)),
        Tm::Times(bs) => {
            let cs: Vec<String> = bs.iter().map(|b| show(ast, words, ops, b.ty)).collect();
            format!("(× {})", cs.join(" "))
        }
        other => format!("{other:?}"),
    }
}

fn res(src: &str) -> String {
    res_with(ops(), src)
}

fn res_with(ops: Vec<Operator>, src: &str) -> String {
    let mut ast = Ast::default();
    let its = items(&mut ast, &ops, src);
    let words: Vec<&str> = src.split_whitespace().collect();
    let n = words.len();
    let table = Table::new(ops.clone());
    match resolve(
        &mut ast,
        &table,
        its,
        Span::new(0, n * 10),
        antt_terms::StackBudget::UNLIMITED,
    ) {
        Ok(r) => show(&ast, &words, &ops, r.tm),
        Err(e) => format!("ERR {}", e.message.finding()),
    }
}

/// Two findings that no text draws from the scope checker's table, in which one spelling is one operator and whose stack is the session's: as data, every field.
#[test]
fn what_only_a_table_given_by_hand_draws_has_its_fields() {
    use crate::matter::{Matter, resource_limit, scope};
    let refused = |ops: Vec<Operator>, src: &str, stack| {
        let mut ast = Ast::default();
        let its = items(&mut ast, &ops, src);
        let whole = Span::new(0, src.split_whitespace().count() * 10);
        match resolve(&mut ast, &Table::new(ops), its, whole, stack) {
            Ok(_) => panic!("not refused: {src}"),
            Err(e) => e,
        }
    };
    let twice = vec![
        mk("◌+◌", Some((Assoc::Left, 6)), 0),
        mk("◌+◌", Some((Assoc::Left, 6)), 1),
    ];
    let e = refused(twice, "a + b", antt_terms::StackBudget::UNLIMITED);
    let Some(Matter::Scope(found)) = e.message.matter() else {
        panic!("{}", e.message.finding())
    };
    let scope::Finding::AmbiguousOperator { candidates } = &**found else {
        panic!("{}", e.message.finding())
    };
    let spelled: Vec<_> = candidates
        .iter()
        .map(|c| (c.whole(), c.spelled()))
        .collect();
    assert_eq!(spelled, [(None, "◌+◌"), (None, "◌+◌")]);
    assert_eq!((e.span, e.kind), (Span::new(10, 11), ScopeErrorKind::Scope));
    assert_eq!(e.message.finding(), "ambiguous operator: `◌+◌` or `◌+◌`");
    // (a right-associative chain, read one level an operator, under a budget of 2 MiB, of which one is the margin; the thread has more)
    let e = std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let stack = antt_terms::StackBudget::at_thread_entry(2 << 20);
            refused(ops(), &format!("{}x", "x ∷ ".repeat(100_000)), stack)
        })
        .expect("a thread")
        .join()
        .expect("no panic");
    let Some(Matter::ResourceLimit(found)) = e.message.matter() else {
        panic!("{}", e.message.finding())
    };
    let resource_limit::Finding::OperatorsNestTooDeep { stack_mib } = **found else {
        panic!("{}", e.message.finding())
    };
    assert_eq!((stack_mib, e.kind), (2, ScopeErrorKind::ResourceLimit));
    assert_eq!(
        e.message.finding(),
        "deep nesting: resolving the operators in this needs more than the 2 MiB of stack the checker runs with — they nest deeper than the reader can follow (a limit of this build of the checker, not a judgment about the input; inputs close to it may pass on one build and not another)"
    );
}

#[test]
fn precedence_and_associativity() {
    assert_eq!(res("a + b * c"), "[◌+◌ a [◌*◌ b c]]");
    assert_eq!(res("a * b + c"), "[◌+◌ [◌*◌ a b] c]");
    assert_eq!(res("a + b + c"), "[◌+◌ [◌+◌ a b] c]");
    assert_eq!(res("x ∷ y ∷ zs"), "[◌∷◌ x [◌∷◌ y zs]]");
    assert_eq!(res("a + b ∷ xs"), "[◌∷◌ [◌+◌ a b] xs]");
    // juxtaposition binds tightest and associates left
    assert_eq!(res("f x y + g z"), "[◌+◌ ((f x) y) (g z)]");
}

#[test]
fn spine_items() {
    assert_eq!(res("f {x=e} y {x=e}"), "(((f {x=_}) y) {x=_})");
    assert_eq!(
        res("f x [r]"),
        "((f x))[r]".replace("((f x))[r]", "(f x)[r]")
    );
    assert_eq!(res("a + b [r]"), "[◌+◌ a b[r]]");
    assert_eq!(res("A × B × C"), "(× A B C)");
    // × is infixr 2, looser than ≡ at 4
    assert_eq!(res("a ≡ b × c"), "(× [◌≡◌ a b] c)");
}

#[test]
fn prefix_postfix_closed() {
    assert_eq!(res("- a + b"), "[◌+◌ [-◌ a] b]");
    assert_eq!(res("a + - b"), "[◌+◌ a [-◌ b]]");
    assert_eq!(res("a ! !"), "[◌! [◌! a]]");
    assert_eq!(res("a ! + b"), "[◌+◌ [◌! a] b]");
    assert_eq!(res("[[ a + b ]]"), "[[[◌]] [◌+◌ a b]]");
    // a closed operator is an atom, so it can be an argument
    assert_eq!(res("f [[ a ]] x"), "((f [[[◌]] a]) x)");
    // a prefix operator is not an argument without parentheses
    assert!(res("f - a").starts_with("ERR"), "{}", res("f - a"));
    assert_eq!(res("¬ ¬ a"), "[¬◌ [¬◌ a]]");
}

#[test]
fn internal_holes_and_closest_operator() {
    assert_eq!(res("if a then b else c"), "[if◌then◌else◌ a b c]");
    assert_eq!(
        res("if a then b else c + d"),
        "[if◌then◌else◌ a b [◌+◌ c d]]"
    );
    assert_eq!(
        res("if a then if b then c else d else e"),
        "[if◌then◌else◌ a [if◌then◌else◌ b c d] e]"
    );
    // the inner `if` takes the only `else`; the outer one is then missing its `else`
    assert!(
        res("if a then if b then c else d").contains("expected `else`"),
        "{}",
        res("if a then if b then c else d")
    );
    assert!(
        res("if a then b").contains("expected `else`"),
        "{}",
        res("if a then b")
    );
    assert!(res("a then b").starts_with("ERR"), "{}", res("a then b"));
    // an empty argument place says whose it is and what ends it; after a first name part alone at
    // the end of the sequence, also how a variable of that name is written
    assert_eq!(
        res("if"),
        "ERR an operand is missing here: `if` is the first name part of `if◌then◌else◌`, which wants \
         one before `then`; if a variable `if` was meant, write `(if)` for an existing one, or give a new one another name"
    );
    assert_eq!(
        res("if a b"),
        "ERR expected `then` to continue `if◌then◌else◌` begun here; if a variable `if` was meant, write `(if)` for an existing one, or give a new one another name"
    );
    // right after a first name part, a part that begins no operand and wants one before it — a led
    // part, an enclosing open operator's next part — leaves the place as empty as the end does
    for (src, part) in [("[[ + a ]]", "+"), ("if [[ then a else b", "then")] {
        assert_eq!(
            res(src),
            format!(
                "ERR an operand is missing before `{part}`: `[[` is the first name part of `[[◌]]`, \
                 which wants one before `]]`; if a variable `[[` was meant, write `([[)` for an existing one, or give a new one another name"
            )
        );
    }
    // any other part there is itself the likelier slip and keeps its own message
    for (src, part) in [("f [[ then a", "then"), ("if else a", "else")] {
        assert_eq!(
            res(src),
            format!(
                "ERR `{part}` is a name part of `if◌then◌else◌` and cannot stand here; if a variable of \
                 that name is meant, rename it or write `({part})`"
            )
        );
    }
    assert_eq!(
        res("[[ [[ ]] ]]"),
        "ERR an operand is missing here: `[[◌]]` wants one before `]]`"
    );
    assert_eq!(
        res("[[ ]]"),
        "ERR an operand is missing here: `[[◌]]` wants one before `]]`"
    );
    assert_eq!(
        res("if a then else c"),
        "ERR an operand is missing here: `if◌then◌else◌` wants one before `else`"
    );
    assert_eq!(
        res_with(
            vec![
                mk("if◌so◌", Some((Assoc::Non, 0)), 0),
                mk("if◌then◌else◌", Some((Assoc::Non, 0)), 1)
            ],
            "if"
        ),
        "ERR an operand is missing here: `if` is the first name part of `if◌so◌` / `if◌then◌else◌`, \
         which want one before `so` / `then`; if a variable `if` was meant, write `(if)` for an existing one, or give a new one another name"
    );
    for src in ["a ⟦ ⟧", "a ⟦"] {
        assert_eq!(
            res_with(vec![mk("◌⟦◌⟧", Some((Assoc::Left, 9)), 0)], src),
            "ERR an operand is missing here: `◌⟦◌⟧` wants one before `⟧`"
        );
    }
}

#[test]
fn shared_first_parts_and_ambiguity() {
    // `◌⊢◌` and `◌⊢◌∶◌` share `⊢`: told apart by whether `∶` follows
    assert_eq!(res("g ⊢ t ∶ a"), "[◌⊢◌∶◌ g t a]");
    assert_eq!(res("g ⊢ t"), "[◌⊢◌ g t]");
    assert!(
        res("a ≡ b ≡ c").contains("non-associative"),
        "{}",
        res("a ≡ b ≡ c")
    );
    assert!(res("f ∘ g").contains("no fixity"), "{}", res("f ∘ g"));
}

#[test]
fn sections() {
    assert_eq!(res("x ∷◌"), "[◌∷◌ x □]");
    assert_eq!(res("◌∷ xs"), "[◌∷◌ □ xs]");
    assert_eq!(res("f x ∷◌"), "[◌∷◌ (f x) □]");
}

/// `×` chains are assembled after the climb from the resulting term (fixity.rs `Link`): a chain
/// standing inside an operator's argument, inside a closed operator that is itself a component,
/// or under a loose prefix operator is reached and built like one at the top.
#[test]
fn times_chains_inside_operator_arguments() {
    assert_eq!(res("[[ a × b ]] × c"), "(× [[[◌]] (× a b)] c)");
    assert_eq!(res("[[ a × b × c ]]"), "[[[◌]] (× a b c)]");
    assert_eq!(
        res("if a × b then c else d × e × f"),
        "[if◌then◌else◌ (× a b) c (× d e f)]"
    );
    assert_eq!(
        res("f x × [[ a ≡ b × c ]] y"),
        "(× (f x) ([[[◌]] (× [◌≡◌ a b] c)] y))"
    );
    let loose = vec![
        mk("~◌", Some((Assoc::Non, 1)), 0),
        mk("◌!", Some((Assoc::Left, 9)), 1),
    ];
    assert_eq!(res_with(loose, "~ a ! × b"), "[~◌ (× [◌! a] b)]");
}

/// The highest level that can be declared. One more than it is no `u32`: a right- or
/// non-associative operator there once wrapped "above its level" round to 0 in a release build,
/// so that it took any left operand, and panicked in a build that checks for overflow.
#[test]
fn the_highest_level_has_nothing_above_it() {
    let top = |assoc| {
        vec![
            mk("◌⊕◌", Some((assoc, u32::MAX)), 0),
            mk("◌+◌", Some((Assoc::Left, 6)), 1),
        ]
    };
    for assoc in [Assoc::Left, Assoc::Right, Assoc::Non] {
        assert_eq!(res_with(top(assoc), "a ⊕ b"), "[◌⊕◌ a b]");
        assert_eq!(res_with(top(assoc), "a + b ⊕ c"), "[◌+◌ a [◌⊕◌ b c]]");
    }
    assert_eq!(
        res_with(top(Assoc::Right), "a ⊕ b ⊕ c"),
        "[◌⊕◌ a [◌⊕◌ b c]]"
    );
    assert_eq!(res_with(top(Assoc::Left), "a ⊕ b ⊕ c"), "[◌⊕◌ [◌⊕◌ a b] c]");
    assert!(res_with(top(Assoc::Non), "a ⊕ b ⊕ c").starts_with("ERR non-associative operators"));
}

fn mk(name: &str, fx: Option<(Assoc, u32)>, k: u32) -> Operator {
    Operator {
        name: name.into(),
        head: Head::global(GlobalId(k)),
        fixity: fx.map(|(assoc, level)| Fixity { assoc, level }),
        barred: false,
        pays: Vec::new(),
    }
}

#[test]
fn review_regressions() {
    // rule (i) with several candidates: every open candidate's next part ends the hole
    let angle = vec![
        mk("⟨◌∣◌⟩", None, 0),
        mk("⟨◌⟩", None, 1),
        mk("◌∣◌", Some((Assoc::Left, 5)), 2),
        mk("⟨◌,◌⟩", None, 3),
    ];
    assert_eq!(res_with(angle.clone(), "⟨ a ∣ b ⟩"), "[⟨◌∣◌⟩ a b]");
    assert_eq!(res_with(angle, "⟨ a , b ⟩"), "[⟨◌,◌⟩ a b]");
    // a non-associative operator followed by a non-led part does not panic
    assert!(
        res("if a ≡ b then c else d").starts_with("[if◌then◌else◌"),
        "{}",
        res("if a ≡ b then c else d")
    );
    // postfix next to its longer sibling: told apart by whether an operand follows
    let bang = vec![
        mk("◌!", Some((Assoc::Left, 9)), 0),
        mk("◌!◌", Some((Assoc::Left, 9)), 1),
        mk("◌!◌>", Some((Assoc::Left, 9)), 2),
        mk("◌>◌", Some((Assoc::Non, 4)), 3),
        mk("◌+◌", Some((Assoc::Left, 6)), 4),
    ];
    assert_eq!(res_with(bang.clone(), "a !"), "[◌! a]");
    assert_eq!(res_with(bang.clone(), "a ! b"), "[◌!◌ a b]");
    assert_eq!(res_with(bang.clone(), "a ! !"), "[◌! [◌! a]]");
    // stops do not leak from an abandoned longer candidate
    assert_eq!(res_with(bang, "a ! + b > c"), "[◌>◌ [◌+◌ [◌! a] b] c]");
    // the shorter candidate after a would-be hole is re-read at the right level
    let turn = vec![
        mk("◌⊢◌", Some((Assoc::Left, 3)), 0),
        mk("◌⊢◌∶◌", Some((Assoc::Left, 3)), 1),
        mk("◌,◌", Some((Assoc::Right, 1)), 2),
    ];
    assert_eq!(res_with(turn.clone(), "g ⊢ a , b"), "[◌,◌ [◌⊢◌ g a] b]");
    assert_eq!(res_with(turn, "g ⊢ t ⊢ u"), "[◌⊢◌ [◌⊢◌ g t] u]");
    // × does not flatten through parentheses (words here cannot nest, so check via a Σ chain)
    assert_eq!(res("A × B × C"), "(× A B C)");
    // a loose prefix operator cannot begin a tighter operator's operand; nor mixed associativity
    let mixed = vec![
        mk("◌+◌", Some((Assoc::Left, 6)), 0),
        mk("◌∸◌", Some((Assoc::Right, 6)), 1),
        mk("~◌", Some((Assoc::Non, 1)), 2),
        mk("◌*◌", Some((Assoc::Left, 7)), 3),
    ];
    assert!(
        res_with(mixed.clone(), "a + b ∸ c").contains("associativity"),
        "{}",
        res_with(mixed.clone(), "a + b ∸ c")
    );
    assert!(
        res_with(mixed.clone(), "a ∸ b + c").contains("associativity"),
        "{}",
        res_with(mixed.clone(), "a ∸ b + c")
    );
    assert!(
        res_with(mixed.clone(), "a * ~ b").contains("parenthesize"),
        "{}",
        res_with(mixed.clone(), "a * ~ b")
    );
    assert_eq!(res_with(mixed, "~ a + b"), "[~◌ [◌+◌ a b]]");
    // a prefix application as an argument says what to do
    assert!(
        res("f ¬ a").contains("must be parenthesized to be an argument"),
        "{}",
        res("f ¬ a")
    );
    // a closed operator and a prefix one may share a first part
    let bars = vec![mk("∣◌∣", None, 0), mk("∣◌⟫◌", Some((Assoc::Non, 8)), 1)];
    assert_eq!(res_with(bars.clone(), "∣ a ∣"), "[∣◌∣ a]");
    assert_eq!(res_with(bars, "∣ a ⟫ b"), "[∣◌⟫◌ a b]");
}

#[test]
fn review_regressions_2() {
    // a led section keeping an internal hole; a led section of a three-hole operator
    let eq = vec![
        mk("◌≡⟨◌⟩◌", Some((Assoc::Right, 2)), 0),
        mk("◌⊢◌∶◌", Some((Assoc::Non, 3)), 1),
    ];
    assert_eq!(res_with(eq.clone(), "x ≡⟨◌⟩ y"), "[◌≡⟨◌⟩◌ x □ y]");
    assert_eq!(res_with(eq, "g ⊢◌∶ a"), "[◌⊢◌∶◌ g □ a]");
    // DN's left-operand rule: a complete operator application below a postfix's level
    let post = vec![
        mk("◌⊢◌", Some((Assoc::Non, 3)), 0),
        mk("◌!", Some((Assoc::Left, 9)), 1),
        mk("◌⊢◌!", Some((Assoc::Non, 3)), 2),
    ];
    assert!(
        res_with(post.clone(), "a ⊢ b ! !").starts_with("ERR"),
        "{}",
        res_with(post.clone(), "a ⊢ b ! !")
    );
    // a postfix operator chains left whatever its declared associativity
    let pf = vec![
        mk("◌!", Some((Assoc::Non, 9)), 0),
        mk("◌+◌", Some((Assoc::Left, 6)), 1),
    ];
    assert_eq!(res_with(pf.clone(), "n ! !"), "[◌! [◌! n]]");
    assert_eq!(res_with(pf, "n ! + n"), "[◌+◌ [◌! n] n]");
    // so it does where an infix operator shares its first part
    for assoc in [Assoc::Right, Assoc::Non] {
        let shared = vec![
            mk("◌!", Some((assoc, 5)), 0),
            mk("◌!◌", Some((assoc, 5)), 1),
            mk("◌∷◌", Some((Assoc::Right, 5)), 2),
            mk("¬◌", Some((Assoc::Non, 5)), 3),
            mk("◌+◌", Some((Assoc::Left, 5)), 4),
            mk("◌⊢◌", Some((Assoc::Right, 4)), 5),
            mk("◌⊢◌∎", Some((Assoc::Right, 4)), 6),
        ];
        for refused in ["a ∷ b !", "a ! ∷ b", "¬ a !", "a + b ! c", "a ⊢ b ⊢ c ∎"] {
            let said = res_with(shared.clone(), refused);
            assert!(said.contains("associativity"), "{refused}: {said}");
        }
        assert_eq!(res_with(shared.clone(), "a ! !"), "[◌! [◌! a]]");
        assert_eq!(res_with(shared.clone(), "a + b !"), "[◌! [◌+◌ a b]]");
        assert_eq!(res_with(shared, "a ⊢ b ⊢ c"), "[◌⊢◌ a [◌⊢◌ b c]]");
    }
    // a hole that cannot be read falls back to the complete candidate
    let neg = vec![mk("¬◌", Some((Assoc::Non, 8)), 0), mk("¬◌¬", None, 1)];
    assert_eq!(res_with(neg, "¬ ¬ a"), "[¬◌ [¬◌ a]]");
}

/// `names` as a table: a name, and for one with a fixity `l`, `r` or `n` and the level, `◌+◌:l6`.
fn table(names: &str) -> Vec<Operator> {
    let one = |(word, k): (&str, u32)| {
        let Some((name, fixity)) = word.split_once(':') else {
            return mk(word, None, k);
        };
        let assoc = match &fixity[..1] {
            "l" => Assoc::Left,
            "r" => Assoc::Right,
            _ => Assoc::Non,
        };
        mk(
            name,
            Some((assoc, fixity[1..].parse().expect("a level"))),
            k,
        )
    };
    names.split_whitespace().zip(0..).map(one).collect()
}

/// A text whose reading asks for a fixity that is not in scope is refused, and not read another way. It stands where the longer operator's next part is not among the items that follow.
#[test]
fn no_reading_turns_on_a_missing_fixity() {
    let none =
        |op: &str| format!("ERR `{op}` is used as an operator but no fixity for it is in scope");
    let holds = |names: &str, texts: &[(&str, &str)]| {
        for (text, wanted) in texts {
            let said = res_with(table(names), text);
            assert!(said.starts_with(wanted), "{names}: {text}: {said}");
        }
    };
    // whether an operand begins behind `!` is asked of the level of `-◌`
    let bang = "◌!:l5 ◌!◌:l5 ◌-◌:l4";
    holds(&format!("{bang} -◌:r8"), &[("a ! - b", "[◌!◌ a [-◌ b]]")]);
    holds(&format!("{bang} -◌:r3"), &[("a ! - b", "[◌-◌ [◌! a] b]")]);
    let minus = none("-◌");
    holds(
        &format!("{bang} -◌ ◌?:l5 ⟦◌⟧ ⟦◌⟧◌⟫"),
        &[
            ("a ! - b", &minus),
            ("⟦ a ! - b ⟧", &minus),
            ("⟦ a ⟧ - b ⟫", &minus),
            ("a - b", "[◌-◌ a b]"),
            ("a ? - b", "[◌-◌ [◌? a] b]"),
            ("⟦ a ⟧ - b", "[◌-◌ [⟦◌⟧ a] b]"),
            ("⟦ a ⟧ - ⟦ b ⟧ c ⟫", &minus),
            ("a - b !", "[◌-◌ a [◌! b]]"),
        ],
    );
    // the place of `~◌!` is read first, and meets `⊕`
    let wave = "⟨◌⟩ ⟨◌⊕◌⟩ ~◌:r2 ~◌! ◌!:l1 ¬◌:r8 ¬◌¬";
    holds(
        &format!("{wave} ◌⊕◌:l6"),
        &[("⟨ ~ a ⊕ b ! ⟩", "[⟨◌⟩ [~◌! [◌⊕◌ a b]]]")],
    );
    let plus = none("◌⊕◌");
    holds(
        &format!("{wave} ◌⊕◌"),
        &[
            ("⟨ ~ a ⊕ b ! ⟩", &plus),
            ("⟨ ~ ~ a ⊕ b ! ⟩", &plus),
            // (the place of `¬◌¬` is empty, and the second reading meets it)
            ("⟨ ~ ¬ ¬ a ⊕ b ! ⟩", &plus),
            ("⟨ ~ a ⊕ b ⟩", "[⟨◌⊕◌⟩ [~◌ a] b]"),
            ("⟨ ~ a ⊕ b ⟩ !", &plus),
            ("⟨ ~ a ! ⊕ b ⟩", "[⟨◌⊕◌⟩ [~◌! a] b]"),
            ("⟨ a ! ⊕ ~ b ⟩", "[⟨◌⊕◌⟩ [◌! a] [~◌ b]]"),
        ],
    );
    // two that begin alike and have no one fixity
    let two = [("⟨ ~ a ⊕ b ! ⟩", "ERR `◌⊕◌` and `◌⊕◌∎` share")];
    holds(&format!("{wave} ◌⊕◌ ◌⊕◌∎:l6"), &two);
    holds(&format!("{wave} ◌⊕◌:l7 ◌⊕◌∎:l6"), &two);
    holds(
        "⟦◌⟧ ⟦◌⟧◌⟫ ◌⟫:l9 ◌-◌:l4 -◌:r8 -◌of◌:r7",
        &[("⟦ a ⟧ - b ⟫", "ERR `-◌` and `-◌of◌` share")],
    );
    // where the place of `~◌%◌` ends turns on which of two levels is meant
    let wave = "⟪◌⟫ ~◌:r2 ~◌%◌:r2 -◌%◌:r7 ◌-◌:l4";
    let (text, read) = ("⟪ ~ a ! - b % c ⟫", "[⟪◌⟫ [~◌%◌ [◌-◌ [◌! a] b] c]]");
    holds(&format!("{wave} ⟪◌!◌⟫ ◌!:l9 ◌!◌:l9"), &[(text, read)]);
    let share = "ERR `◌!` and `◌!◌` share";
    holds(&format!("{wave} ⟪◌!◌⟫ ◌!:l5 ◌!◌:l9"), &[(text, share)]);
    let more = "⟪◌-◌⟫ ◌!:l9 ◌!◌:l9 ◌%◌:l4";
    holds(&format!("{wave} {more} -◌:r7"), &[(text, read)]);
    let share = "ERR `-◌%◌` and `-◌` share";
    holds(&format!("{wave} {more} -◌:r12"), &[(text, share)]);
    let more = "⟦◌⟧ ⟦◌⟧◌:r9 ◌⟧◌:l4 ⟪◌⟦◌⟫ ◌!:l3 ◌!◌:l3";
    let text = "⟪ ~ a ! ⟦ a ⟧ - b % c ⟫";
    let read = "[⟪◌⟫ [~◌%◌ [◌!◌ a [◌-◌ [⟦◌⟧ a] b]] c]]";
    holds(&format!("{wave} ⟦◌⊳◌:r9 {more}"), &[(text, read)]);
    let share = "ERR `⟦◌⊳◌` and `⟦◌⟧◌` share";
    holds(&format!("{wave} ⟦◌⊳◌:r5 {more}"), &[(text, share)]);
}

/// The refusal says how the part is had as another operator's, where one has it behind an operand.
#[test]
fn a_refusal_for_a_missing_fixity_names_the_other_operator() {
    let wave = "⟨◌⟩ ⟨◌⊕◌⟩ ~◌:r2 ~◌! ◌⊕◌";
    for (names, text, other) in [
        ("◌!:l9 ◌!◌:l9 ◌-◌:l6 -◌", "t ! - u", Some(("-", "◌-◌"))),
        ("◌!:l9 ◌!◌:l9 ◌-◌:l6 -◌", "- u", None),
        ("◌!:l9 ◌!◌:l9 ◌-◌:l6 -◌", "t - - u", None),
        ("◌!:l9 ◌!◌:l9 -◌", "t ! - u", None),
        ("∣◌∣ ◌-◌:l6 -◌", "∣ - t ∣", None),
        ("∣◌∣ ◌-◌:l6 -◌", "∣ ∣ - t ∣ ∣", None),
        (
            "∣◌∣ ◌!:l9 ◌!◌:l9 ◌-◌:l6 -◌",
            "∣ t ∣ ! - u",
            Some(("-", "◌-◌")),
        ),
        (wave, "a ⊕ b", None),
        (wave, "⟨ ~ ~ a ⊕ b ! ⟩", Some(("⊕", "⟨◌⊕◌⟩"))),
    ] {
        let (mut ast, ops) = (Ast::default(), table(names));
        let its = items(&mut ast, &ops, text);
        let (whole, stack) = (Span::new(0, 200), antt_terms::StackBudget::UNLIMITED);
        let read = resolve(&mut ast, &Table::new(ops), its, whole, stack);
        let said = read.err().expect("refused").message.to_string();
        let way = other.map_or("is meant as a part of".into(), |(part, other)| {
            format!("if `{part}` is meant as a part of `{other}`")
        });
        assert_eq!(said.matches(&way).count(), other.iter().len(), "{said}");
    }
}

/// Drawn tables, each with operators that begin alike, and drawn texts: what is read while fixities are missing or clash is read so, or refused, whatever fixities are then declared.
#[test]
fn a_fixity_that_is_declared_later_gives_no_other_reading() {
    const ALIKE: [&str; 10] = [
        "1◌ 1◌2",
        "1◌ 1◌2◌",
        "◌1 ◌1◌",
        "◌1◌ ◌1◌2",
        "◌1◌ ◌1◌2◌",
        "◌1 ◌1◌2",
        "1◌2 1◌2◌",
        "1◌2 1◌2◌3",
        "1◌2◌ 1◌2◌3◌",
        "◌1 ◌1◌ ◌1◌2",
    ];
    const MORE: [&str; 5] = ["1◌", "◌1", "◌1◌", "1◌2", "1◌2◌3"];
    let seed = std::cell::Cell::new(77u32);
    let draw = |below: usize| {
        let mut x = seed.get();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        seed.set(x);
        x as usize % below
    };
    fn text(names: &[String], depth: usize, draw: &dyn Fn(usize) -> usize) -> String {
        if depth == 0 || draw(4) == 0 {
            return "a".into();
        }
        let pieces = pattern(&names[draw(names.len())]).into_iter();
        let pieces = pieces.map(|it| match it {
            PatElem::Part(part) => part,
            PatElem::Hole => text(names, depth - 1, draw),
        });
        Vec::from_iter(pieces).join(" ")
    }
    let fixity = || format!(":{}{}", ["l", "r", "n"][draw(3)], draw(7));
    let (mut read, mut refused) = (0, 0);
    for _ in 0..1500 {
        let shapes = [
            ALIKE[draw(10)],
            ALIKE[draw(10)],
            MORE[draw(5)],
            MORE[draw(5)],
        ];
        let shapes = shapes.map(|it| {
            let part = |it: String, of| it.replace(of, ["p", "q", "r", "s"][draw(4)]);
            ['1', '2', '3'].into_iter().fold(it.to_string(), part)
        });
        let mut names = Vec::from_iter(shapes.join(" ").split(' ').map(String::from));
        names.sort();
        names.dedup();
        // (those that begin alike share a fixity; all of one beginning lack theirs, or one does)
        let begins = |name: &str| {
            name.starts_with('◌') as usize * 4
                + (name.trim_start_matches('◌').as_bytes()[0] - b'p') as usize
        };
        let (declared, lacks, alone) = (
            [(); 8].map(|()| fixity()),
            &names[draw(names.len())],
            draw(2) == 0,
        );
        let with = |missing: &str, alone: bool| {
            let line = names.iter().map(|name| {
                match name == lacks || !alone && begins(name) == begins(lacks) {
                    true => format!("{name}{missing}"),
                    false => format!("{name}{}", declared[begins(name)]),
                }
            });
            Vec::from_iter(line).join(" ")
        };
        let (its_own, another) = (&declared[begins(lacks)], fixity());
        let needs_one = |name: &String| name.trim_matches('◌') != name;
        let has_to_share =
            |name: &String| name != lacks && begins(name) == begins(lacks) && needs_one(name);
        let later = (0..6).map(|_| fixity()).chain([its_own.clone()]);
        let later = Vec::from_iter(later.map(|it| with(&it, alone)));
        let mut pairs = vec![(with("", alone), later)];
        if its_own[2..] != another[2..] && needs_one(lacks) && names.iter().any(has_to_share) {
            let mended = vec![with(its_own, true), with(&another, false)];
            pairs.push((with(&another, true), mended));
        }
        for text in (0..30).map(|_| text(&names, 2 + draw(2), &draw)) {
            for (first, later) in &pairs {
                let at_first = res_with(table(first), &text);
                if at_first.starts_with("ERR") {
                    refused += 1;
                    continue;
                }
                read += 1;
                for later in later {
                    let then = res_with(table(later), &text);
                    assert!(
                        then == at_first || then.starts_with("ERR"),
                        "{first}, then {later}: {text}: {at_first}, then {then}"
                    );
                }
            }
        }
    }
    assert!(
        read > 5000 && refused > 5000,
        "{read} read, {refused} refused"
    );
}

/// Where declared levels give the place of a longer operator no reading, the shorter one is read.
#[test]
fn a_clash_of_levels_in_a_longer_operators_place_leaves_the_shorter_one() {
    let wave = "⟨◌⟩ ⟨◌⊕◌⟩ ~◌:r2 ~◌! ◌!:l1 ◌⊕◌:l6 ◌⊗◌:r6";
    let bars = "∣◌∣ ∣◌∣◌∣ -◌:r6 ◌-◌:l6 ◌+◌:l6";
    for (names, text, wanted) in [
        (wave, "⟨ ~ a ⊕ b ⊗ c ! ⟩", "[⟨◌⊕◌⟩ [~◌ a] [◌! [◌⊗◌ b c]]]"),
        (wave, "~ a ⊕ b ⊗ c !", "ERR operators of one"),
        (bars, "∣ a ∣ - b + ∣ c ∣", "[◌+◌ [◌-◌ [∣◌∣ a] b] [∣◌∣ c]]"),
    ] {
        let said = res_with(table(names), text);
        assert!(said.starts_with(wanted), "{text}: {said}");
    }
}

#[test]
fn shared_prefix_chains_are_not_exponential() {
    // `◌⊢◌` complete and `◌⊢◌∶◌` longer, sharing `⊢`: a long `⊢` chain is read once per position
    let turn = vec![
        mk("◌⊢◌", Some((Assoc::Left, 3)), 0),
        mk("◌⊢◌∶◌", Some((Assoc::Left, 3)), 1),
    ];
    let chain = format!("g{}", " ⊢ a".repeat(200));
    let t0 = super::OnCpu::start();
    let r = res_with(turn.clone(), &chain);
    assert!(r.starts_with("[◌⊢◌ [◌⊢◌"), "{}", &r[..60.min(r.len())]);
    assert!(
        t0.elapsed() < std::time::Duration::from_secs(2),
        "[needs a calm machine] {:?}",
        t0.elapsed()
    );
    // the memo changes cost, not results: the `∶` goes to the nearest open `⊢` (closest
    // operator wins), the earlier ones are the shorter operator, left-nested
    assert_eq!(
        res_with(turn.clone(), "g ⊢ a ⊢ b ⊢ c ∶ d"),
        "[◌⊢◌∶◌ [◌⊢◌ [◌⊢◌ g a] b] c d]"
    );
    assert_eq!(
        res_with(turn.clone(), "g ⊢ a ∶ b ⊢ c"),
        "[◌⊢◌ [◌⊢◌∶◌ g a b] c]"
    );
    let chain2 = format!("g{} ∶ c", " ⊢ a".repeat(200));
    let r = res_with(turn, &chain2);
    assert!(
        !r.starts_with("ERR") || r.contains("parenthesize"),
        "{}",
        &r[..80.min(r.len())]
    );
}

/// Long operator chains from flat source resolve in time and memory linear in their length. The test guards against a
/// packrat memo that stores, per expression read, a copy of the operator uses recorded during
/// it — on a chain every enclosing read's copy contains its sub-reads', so `antt check` of a
/// 32,000-element `z ∷ … ∷ []` takes 29 s and 20 GB — and against flattening a `×` chain by copying
/// the rest of the chain at every step, 70,000 components exhausting a 32 GiB cap (release
/// build); the uses are a tree the memo refers into and a chain's components
/// are assembled once. Three right-nested shapes — an
/// `infixr` chain, the built-in `×` chain, a run of prefix operators — a left-nested one, and a
/// prefix run whose every operator first reads the `×` chain after it greedily and abandons it, and an
/// `infixr` chain that is refused at its far end by a finding that lists 300 operators, which the memo keeps at every level (shared: copied, it would take the chain's length times the list),
/// and a chain of brackets, each of which begins a longer operator whose last part never comes,
/// each resolved at 40,000 and at 160,000 operators on a thread with the checker's 1 GiB stack
/// (the climb recurses once per operator; the budget would refuse, not overflow, if it ran out):
/// four times the length may cost at most ten times the processor time (best of three; at these
/// lengths an operator's cost rises by a third at most, below them up to threefold for `×`), the
/// result is the chain it should be with one recorded use per operator written, and — where the
/// system reports it (Linux) — the process's peak resident memory grows by less than 2 GiB
/// across the 160,000 runs, stack included, where the copies would need tens. Each shape is resolved
/// in a process of its own ([`one_shape_of_long_chain`]), so that the peak is that shape's: in
/// the test binary's own process the high-water mark counts whatever test runs beside this one.
/// One chain shape is still quadratic and deliberately absent: a left-associative operator
/// sharing its first name part with a longer one (`review_regressions`' `turn` table), each of
/// whose uses first reads the rest of the chain as the longer
/// operator's hole.
#[test]
fn long_operator_chains_are_linear() {
    for (shape, ..) in LONG_CHAINS {
        let out = std::process::Command::new(std::env::current_exe().expect("this binary"))
            .args(["--exact", "tests::fixity::one_shape_of_long_chain"])
            .args(["--ignored", "--nocapture"])
            .env("ANTT_LONG_CHAIN", shape)
            // (under it glibc writes over every block that it hands out, so room that a growing
            // list has reserved and never used counts as resident)
            .env_remove("MALLOC_PERTURB_")
            .output()
            .expect("the process starts");
        let said = String::from_utf8_lossy(&out.stdout);
        // (a process that ran no test ends well too: it has to say that it resolved the shape)
        let resolved = said
            .lines()
            .find(|l| l.starts_with(&format!("resolved {shape}:")));
        assert!(
            out.status.success() && resolved.is_some(),
            "the process that resolves {shape} ended with {}, and {} a line `resolved {shape}: …`:\n{said}\n{}",
            out.status,
            if resolved.is_some() {
                "printed"
            } else {
                "did not print"
            },
            String::from_utf8_lossy(&out.stderr)
        );
        println!("{}", resolved.expect("asked above"));
    }
}

/// (shape, the top of the expected term, recorded uses at 160,000)
const LONG_CHAINS: [(&str, &str, usize); 7] = [
    ("cons", "[◌∷◌ z [◌∷◌ z [◌∷◌ z [◌∷◌ z [◌∷◌ … …]]]]]", 160_000),
    ("times", "(× ×160001)", 0),
    ("prefix", "[¬◌ [¬◌ [¬◌ [¬◌ [¬◌ …]]]]]", 160_000),
    ("plus", "[◌+◌ [◌+◌ [◌+◌ [◌+◌ [◌+◌ … …] a] a] a] a]", 160_000),
    ("greedy", "(× ×80002)", 80_001),
    ("refused", "ERR name-part-cannot-stand-here ×300", 0),
    (
        "brackets",
        "[◌-◌ [◌-◌ [◌-◌ [◌-◌ [◌-◌ … …] [⟦◌⟧ …]] [⟦◌⟧ a]] [⟦◌⟧ a]] [⟦◌⟧ a]]",
        80_000,
    ),
];

/// Not a test by itself: the process that [`long_operator_chains_are_linear`] starts. It resolves
/// the shape of [`LONG_CHAINS`] that `ANTT_LONG_CHAIN` names and holds it to that test's bounds.
/// Without that variable it does nothing.
#[test]
#[ignore = "long_operator_chains_are_linear runs it, in a process of its own"]
fn one_shape_of_long_chain() {
    let Ok(named) = std::env::var("ANTT_LONG_CHAIN") else {
        return;
    };
    const STACK: usize = antt_terms::STACK_BYTES;
    /// the operator table and the words: the unit tests' table, plus for `greedy` a closed
    /// `¬◌□` beside the prefix `¬◌`, so that every `¬` first reads everything after it as the
    /// longer operator's hole and abandons that — each abandoned read leaving a `×` chain head of
    /// its own over the one tail the memo serves them all (assembling every head, rather than the
    /// ones the result reaches, was quadratic here)
    fn chain(shape: &str, n: usize) -> (Vec<Operator>, String) {
        let mut table = ops();
        let words = match shape {
            "cons" => format!("{}nil", "z ∷ ".repeat(n)),
            "times" => format!("a{}", " × a".repeat(n)),
            "prefix" => format!("{}a", "¬ ".repeat(n)),
            "plus" => format!("a{}", " + a".repeat(n)),
            "greedy" => {
                table.push(mk("¬◌□", None, 12));
                format!("{}a{} × ¬ a □", "¬ ".repeat(n / 2), " × a".repeat(n / 2))
            }
            "refused" => {
                table.extend(
                    (0..300).map(|k| mk(&format!("q{k}◌⊛◌"), Some((Assoc::Non, 1)), 12 + k)),
                );
                format!("{}⊛", "z ∷ ".repeat(n))
            }
            "brackets" => {
                table = self::table("⟦◌⟧ ⟦◌⟧◌⟫ ◌-◌:l6 -◌:r8");
                format!("a{}", " - ⟦ a ⟧".repeat(n / 4))
            }
            _ => unreachable!(),
        };
        (table, words)
    }
    /// (seconds taken, uses recorded, the first characters of the printed result)
    fn run(shape: &'static str, n: usize) -> (std::time::Duration, usize, String) {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn(move || {
                let stack = antt_terms::StackBudget::at_thread_entry(STACK);
                let (ops, src) = chain(shape, n);
                let mut ast = Ast::default();
                let its = items(&mut ast, &ops, &src);
                let words: Vec<&str> = src.split_whitespace().collect();
                let table = Table::new(ops.clone());
                let started = super::OnCpu::start();
                let r = resolve(&mut ast, &table, its, Span::new(0, words.len() * 10), stack);
                let took = started.elapsed();
                let r = match r {
                    Ok(r) => r,
                    // (of a refusal, its code and how many operators it lists)
                    Err(e) => match e.message.matter() {
                        Some(crate::matter::Matter::Scope(found)) => match &**found {
                            crate::matter::scope::Finding::PartCannotStandHere {
                                operators,
                                ..
                            } => {
                                let code = e.message.matter().expect("matched").code();
                                return (took, 0, format!("ERR {code} ×{}", operators.len()));
                            }
                            _ => panic!("{shape} ×{n}: {}", e.message.finding()),
                        },
                        _ => panic!("{shape} ×{n}: {}", e.message.finding()),
                    },
                };
                // only the top of the tree is compared (and a `×` chain by its length)
                let shown = match ast.get(r.tm) {
                    Tm::Times(bs) => format!("(× ×{})", bs.len()),
                    _ => show_to(&ast, &words, &ops, r.tm, 5),
                };
                (took, r.uses.len(), shown)
            })
            .unwrap()
            .join()
            .unwrap_or_else(|_| panic!("{shape} ×{n}: the thread died"))
    }
    let chains = LONG_CHAINS.into_iter().filter(|c| c.0 == named);
    for (shape, head, uses_expected) in chains {
        let (n, large_n) = (40_000, 160_000);
        let small = (0..3).map(|_| run(shape, n).0).min().expect("three runs");
        let peak_before = peak_resident_kib();
        let (large, uses, shown) = (0..3)
            .map(|_| run(shape, large_n))
            .min_by_key(|r| r.0)
            .expect("three runs");
        let mut grew = "an amount that this system does not report".to_string();
        if let (Some(before), Some(after)) = (peak_before, peak_resident_kib()) {
            assert!(
                after.saturating_sub(before) < 2 << 20,
                "{shape} ×{large_n}: peak resident memory grew by {} MiB",
                after.saturating_sub(before) >> 10
            );
            grew = format!("{} MiB", after.saturating_sub(before) >> 10);
        }
        assert_eq!(shown, head, "{shape} ×{large_n}");
        assert_eq!(uses, uses_expected, "{shape} ×{large_n}: recorded uses");
        assert!(
            large < small * 10,
            "[needs a calm machine] {shape}: {n} operators took {small:?} but {large_n} took {large:?} — more than 10×, so not linear"
        );
        println!(
            "\nresolved {shape}: {small:?} at {n}, {large:?} at {large_n}; the peak grew by {grew}"
        );
    }
}

/// A small seeded generator (xorshift), for the drawn tables and texts below.
struct Seeded(u32);

impl Seeded {
    fn draw(&mut self, below: usize) -> usize {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x as usize % below
    }
}

const DRAWN_SHAPES: [&str; 12] = [
    "◌⊢◌",
    "◌∶◌",
    "◌⊢◌∶◌",
    "◌⇒◌",
    "◌!",
    "◌!◌",
    "⟨◌⟩",
    "◌⟨◌⟩",
    "⟨◌∣◌⟩",
    "-◌",
    "◌-◌",
    "¬◌",
];

/// A drawn table of 1 to 4 of the shapes, levels 4 to 8, any associativity; `None` where
/// candidates of one first part and role clash (another fixity for led ones, another level for
/// two prefix ones).
fn drawn_table(rng: &mut Seeded) -> Option<Vec<Operator>> {
    let mut picked: Vec<usize> = Vec::new();
    while picked.len() < 1 + rng.draw(4) {
        let shape = rng.draw(DRAWN_SHAPES.len());
        if !picked.contains(&shape) {
            picked.push(shape);
        }
    }
    let mut out = Vec::new();
    for (k, &shape) in picked.iter().enumerate() {
        let assoc = [Assoc::Left, Assoc::Right, Assoc::Non][rng.draw(3)];
        out.push(mk(
            DRAWN_SHAPES[shape],
            Some((assoc, 4 + rng.draw(5) as u32)),
            k as u32,
        ));
    }
    let first_and_role = |op: &Operator| {
        let pat = pattern(&op.name);
        let led = matches!(pat.first(), Some(PatElem::Hole));
        let first = match if led { pat.get(1) } else { pat.first() } {
            Some(PatElem::Part(part)) => part.clone(),
            _ => String::new(),
        };
        (led, first)
    };
    for (i, op) in out.iter().enumerate() {
        let (led, first) = first_and_role(op);
        let pat = pattern(&op.name);
        let prefix = !led && matches!(pat.last(), Some(PatElem::Hole));
        for other in out.iter().skip(i + 1) {
            let (other_led, other_first) = first_and_role(other);
            if first != other_first || led != other_led {
                continue;
            }
            let other_pat = pattern(&other.name);
            let other_prefix = !other_led && matches!(other_pat.last(), Some(PatElem::Hole));
            let clash = (led && op.fixity != other.fixity)
                || (prefix
                    && other_prefix
                    && op.fixity.map(|f| f.level) != other.fixity.map(|f| f.level));
            if clash {
                return None;
            }
        }
    }
    Some(out)
}

/// A drawn text of 1 to 8 items: operands, and the table's parts.
fn drawn_text(rng: &mut Seeded, ops: &[Operator]) -> String {
    let mut pool: Vec<String> = vec!["a".into(), "b".into()];
    for op in ops {
        for elem in pattern(&op.name) {
            if let PatElem::Part(part) = elem
                && !pool.contains(&part)
            {
                pool.push(part);
            }
        }
    }
    (0..1 + rng.draw(8))
        .map(|_| pool[rng.draw(pool.len())].clone())
        .collect::<Vec<_>>()
        .join(" ")
}

fn shown_table(ops: &[Operator]) -> String {
    ops.iter()
        .map(|op| match op.fixity {
            Some(f) => format!(
                "{}:{}{}",
                op.name,
                match f.assoc {
                    Assoc::Left => "l",
                    Assoc::Right => "r",
                    Assoc::Non => "n",
                },
                f.level
            ),
            None => op.name.clone(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Resolve `src` over `ops`: whether it read, whether it was refused as ambiguous, and the
/// operators it used.
fn read_once(ops: &[Operator], src: &str) -> (bool, bool, Vec<OpId>) {
    let mut ast = Ast::default();
    let its = items(&mut ast, ops, src);
    let whole = Span::new(0, src.split_whitespace().count() * 10);
    match resolve(
        &mut ast,
        &Table::new(ops.to_vec()),
        its,
        whole,
        antt_terms::StackBudget::UNLIMITED,
    ) {
        Ok(r) => (true, false, r.uses.into_iter().map(|(op, _)| op).collect()),
        Err(e) => {
            let ambiguous = matches!(e.message.matter(), Some(crate::matter::Matter::Scope(found)) if matches!(&**found, crate::matter::scope::Finding::AmbiguousOperator { .. }));
            (false, ambiguous, Vec::new())
        }
    }
}

/// The second reader over `src`: whether it reads to the end, and the barred operator a
/// reading uses, if any does.
fn second_reads(ops: &[Operator], src: &str) -> Option<Option<OpId>> {
    second_reads_over(&Table::new(ops.to_vec()), src)
}

fn second_reads_over(table: &Table, src: &str) -> Option<Option<OpId>> {
    let mut ast = Ast::default();
    let its = items(&mut ast, &table.ops, src);
    barred::reads(
        &ast,
        table,
        &its,
        Span::new(0, src.split_whitespace().count() * 10),
        antt_terms::StackBudget::UNLIMITED,
    )
    .expect("an unlimited budget does not give out")
    .map(|barred| barred.map(|it| it.op))
}

#[test]
fn without_a_clash_both_readers_agree() {
    let mut rng = Seeded(0x5eed_0001);
    let (mut read, mut refused, mut skipped) = (0, 0, 0);
    for _ in 0..20_000 {
        let Some(ops) = drawn_table(&mut rng) else {
            skipped += 1;
            continue;
        };
        let src = drawn_text(&mut rng, &ops);
        let (is_ok, ambiguous, _) = read_once(&ops, &src);
        if ambiguous {
            skipped += 1;
            continue;
        }
        let can_read = second_reads(&ops, &src).is_some();
        assert_eq!(can_read, is_ok, "{}: {src}", shown_table(&ops));
        if is_ok {
            read += 1;
        } else {
            refused += 1;
        }
    }
    assert!(
        read > 0 && refused > 0,
        "{read} read, {refused} refused, {skipped} skipped"
    );
}

#[test]
fn a_barred_operator_reads_what_it_read_before() {
    let mut rng = Seeded(0x5eed_0002);
    let (mut used, mut not_used, mut skipped) = (0, 0, 0);
    for _ in 0..20_000 {
        let Some(ops) = drawn_table(&mut rng) else {
            skipped += 1;
            continue;
        };
        let src = drawn_text(&mut rng, &ops);
        let g = rng.draw(ops.len());
        let (is_ok, ambiguous, uses) = read_once(&ops, &src);
        if ambiguous {
            skipped += 1;
            continue;
        }
        let mut barred_ops = ops.clone();
        barred_ops[g].barred = true;
        let reports = second_reads(&barred_ops, &src) == Some(Some(OpId(g as u32)));
        let live_uses = is_ok && uses.contains(&OpId(g as u32));
        assert_eq!(
            reports,
            live_uses,
            "{} with index {g} barred: {src}",
            shown_table(&ops)
        );
        if live_uses {
            used += 1;
        } else {
            not_used += 1;
        }
    }
    assert!(
        used > 0 && not_used > 0,
        "{used} used, {not_used} not used, {skipped} skipped"
    );
}

/// A barred operator that is offered with two fixities is found where it is found with one of them, and only there.
#[test]
fn a_barred_operator_with_two_fixities_reads_what_it_reads_with_either() {
    let mut rng = Seeded(0x5eed_0003);
    let (mut by_one_alone, mut by_neither) = (0, 0);
    for _ in 0..20_000 {
        let Some(mut ops) = drawn_table(&mut rng) else {
            continue;
        };
        let src = drawn_text(&mut rng, &ops);
        let g = rng.draw(ops.len());
        let Some(one) = ops[g].fixity else { continue };
        let other = Fixity {
            assoc: [Assoc::Left, Assoc::Right, Assoc::Non][rng.draw(3)],
            level: rng.draw(10) as u32,
        };
        ops[g].barred = true;
        let it = OpId(g as u32);
        let mut found_with = |fixity| {
            ops[g].fixity = Some(fixity);
            second_reads(&ops, &src) == Some(Some(it))
        };
        let (with_one, with_other) = (found_with(one), found_with(other));
        let said = format!("{} at {one:?} and {other:?}: {src}", ops[g].name);
        let table = offered_with(ops, g, &[one, other]);
        let with_both = second_reads_over(&table, &src) == Some(Some(it));
        assert_eq!(with_both, with_one || with_other, "{said}");
        by_one_alone += usize::from(with_one != with_other);
        by_neither += usize::from(!with_both);
    }
    assert!(
        by_one_alone > 0 && by_neither > 0,
        "{by_one_alone} by one alone, {by_neither} by neither"
    );
}

/// The table of `ops`, of which the one at `barred` is barred and offered with each of `all`.
fn offered_with(mut ops: Vec<Operator>, barred: usize, all: &[Fixity]) -> Table {
    ops[barred].barred = true;
    ops[barred].fixity = match all {
        [its_own] => Some(*its_own),
        _ => None,
    };
    let mut table = Table::new(ops);
    table.offered.push((OpId(barred as u32), all.to_vec()));
    table
}

fn accepts(table: &Table, src: &str) -> bool {
    let mut ast = Ast::default();
    let its = items(&mut ast, &table.ops, src);
    let whole = Span::new(0, src.split_whitespace().count() * 10);
    let stack = antt_terms::StackBudget::UNLIMITED;
    resolve(&mut ast, table, its, whole, stack).is_ok()
}

/// What another fixity makes possible at a place must not hide what the first one reads there.
#[test]
fn another_fixity_hides_no_reading_of_a_barred_operator() {
    use Assoc::{Left, Non, Right};
    let at = |assoc, level| Fixity { assoc, level };
    // `(a !) - (- (b ∶ c))` with `-◌` at 4: at 7 it could be the operand of `◌!◌`
    let minus = vec![
        mk("-◌", None, 0),
        mk("◌-◌", Some((Right, 3)), 1),
        mk("◌!", Some((Left, 6)), 2),
        mk("◌!◌", Some((Left, 6)), 3),
        mk("◌∶◌", Some((Non, 6)), 4),
    ];
    // the operators that are not barred read this one whole
    let closed = vec![
        mk("-◌;◌", None, 0),
        mk("-◌;", Some((Non, 3)), 1),
        mk("◌-", Some((Left, 3)), 2),
        mk("-◌", Some((Non, 3)), 3),
        mk("◌;", Some((Right, 7)), 4),
    ];
    for (ops, src, [one, other]) in [
        (minus, "a ! - - b ∶ c", [at(Right, 4), at(Right, 7)]),
        (closed, "- - a ; - ; a ; ;", [at(Left, 6), at(Right, 3)]),
    ] {
        let found = |all: &[Fixity]| {
            let table = offered_with(ops.clone(), 0, all);
            assert!(!accepts(&table, src), "{all:?}: {src}");
            second_reads_over(&table, src) == Some(Some(OpId(0)))
        };
        assert!(found(&[one]) || found(&[other]), "{src}");
        assert!(found(&[one, other]) && found(&[other, one]), "{src}");
    }
}

/// Beneath a binder that takes its name, a barred operator is a local: it has none of the fixities that the barred one is offered with.
#[test]
fn a_local_has_no_fixity_of_the_barred_operator_that_it_covers() {
    let its = |level| Fixity {
        assoc: Assoc::Right,
        level,
    };
    for all in [&[its(0)][..], &[its(0), its(1)], &[its(1), its(0)]] {
        let mut table = offered_with(vec![mk("-◌", None, 0)], 0, all);
        table.taken = Some(OpId(0));
        let found = second_reads_over(&table, "- Σ - a");
        assert_eq!(found, Some(Some(OpId(0))), "{all:?}");
    }
}

/// Seven barred operators with two fixities each have 128 ways to be read: too many to try, so the text is refused for the first of them.
#[test]
fn too_many_ways_to_read_barred_operators_are_a_refusal() {
    let words = ["+", "*", "∷", "≡", "∘", "⋆", "∙"];
    for many in [6, 7] {
        let names = words[..many].iter().map(|word| format!("◌{word}◌"));
        let mut ops = Vec::from_iter(names.zip(0..).map(|(name, k)| mk(&name, None, k)));
        ops.iter_mut().for_each(|op| op.barred = true);
        let mut table = Table::new(ops);
        for k in 0..many as u32 {
            let all = [4, 5].map(|level| Fixity {
                assoc: Assoc::Left,
                level,
            });
            table.offered.push((OpId(k), all.to_vec()));
        }
        // (an operator at the end has no operand after it, so there is no reading of any kind)
        let src = format!("a {} a {}", words[..many].join(" a "), words[0]);
        let expected = (many == 7).then_some(Some(OpId(0)));
        assert_eq!(second_reads_over(&table, &src), expected, "{src}");
    }
}

/// Resolve `src` over `ops`, showing the reading or giving the refusal.
fn outcome(ops: Vec<Operator>, src: &str) -> Result<String, FixityError> {
    let mut ast = Ast::default();
    let its = items(&mut ast, &ops, src);
    let words: Vec<&str> = src.split_whitespace().collect();
    let whole = Span::new(0, words.len() * 10);
    match resolve(
        &mut ast,
        &Table::new(ops.clone()),
        its,
        whole,
        antt_terms::StackBudget::UNLIMITED,
    ) {
        Ok(r) => Ok(show(&ast, &words, &ops, r.tm)),
        Err(e) => Err(e),
    }
}

#[test]
fn a_barred_operator_and_the_debts_of_its_neighbors() {
    // ⋆ infixr 6, hidden ◌⊢◌∶◌ infixr 5, live ◌⊢◌ infixr 7 that pays, live ◌∶◌ infixr 4
    let led = |pays: bool| {
        let mut ops = vec![
            mk("◌⋆◌", Some((Assoc::Right, 6)), 0),
            mk("◌⊢◌∶◌", Some((Assoc::Right, 5)), 1),
            mk("◌⊢◌", Some((Assoc::Right, 7)), 2),
            mk("◌∶◌", Some((Assoc::Right, 4)), 3),
        ];
        ops[1].barred = true;
        if pays {
            ops[2].pays.push(1);
        }
        ops
    };
    let e = outcome(led(true), "a ⋆ b ⊢ c ∶ d").expect_err("the barred operator reads it whole");
    assert_eq!(e.barred, Some(OpId(1)));
    assert!(
        e.message.finding().contains("cannot stand here"),
        "{}",
        e.message.finding()
    );
    assert_eq!(outcome(led(true), "a ⊢ b").expect("paid"), "[◌⊢◌ a b]");
    let e = outcome(led(false), "a ⊢ b").expect_err("an unpaid debt");
    assert_eq!(e.barred, None);
    assert!(
        e.message
            .finding()
            .contains("share their first name part but not a fixity"),
        "{}",
        e.message.finding()
    );
    // the same three for prefixes: hidden ⊢◌∶◌ infixr 5, live ⊢◌ infixr 7
    let prefix = |pays: bool| {
        let mut ops = vec![
            mk("◌⋆◌", Some((Assoc::Right, 6)), 0),
            mk("⊢◌∶◌", Some((Assoc::Right, 5)), 1),
            mk("⊢◌", Some((Assoc::Right, 7)), 2),
        ];
        ops[1].barred = true;
        if pays {
            ops[2].pays.push(1);
        }
        ops
    };
    let e = outcome(prefix(true), "⊢ a ⋆ b ∶ c").expect_err("the barred operator reads it whole");
    assert_eq!(e.barred, Some(OpId(1)));
    assert!(
        e.message.finding().contains("cannot stand here"),
        "{}",
        e.message.finding()
    );
    assert_eq!(outcome(prefix(true), "⊢ a").expect("paid"), "[⊢◌ a]");
    let e = outcome(prefix(false), "⊢ a").expect_err("an unpaid debt");
    assert_eq!(e.barred, None);
    assert!(
        e.message
            .finding()
            .contains("share their first name part but not a fixity"),
        "{}",
        e.message.finding()
    );
}

#[test]
fn a_barred_postfix_beside_a_closed_operator() {
    // hidden postfix ◌⟨◌⟩ beside a live closed ⟨◌⟩
    let mut ops = vec![mk("◌⟨◌⟩", Some((Assoc::Left, 6)), 0), mk("⟨◌⟩", None, 1)];
    ops[0].barred = true;
    let e = outcome(ops.clone(), "f ⟨ x ⟩").expect_err("the barred postfix reads it whole");
    assert_eq!(e.barred, Some(OpId(0)));
    assert_eq!(outcome(ops, "⟨ x ⟩").expect("read"), "[⟨◌⟩ x]");
    // hidden closed ⟨◌⟩ beside a live ◌⟨◌⟩
    let mut ops = vec![mk("⟨◌⟩", None, 0), mk("◌⟨◌⟩", Some((Assoc::Left, 6)), 1)];
    ops[0].barred = true;
    assert_eq!(outcome(ops.clone(), "f ⟨ x ⟩").expect("read"), "[◌⟨◌⟩ f x]");
    let e = outcome(ops, "⟨ x ⟩").expect_err("the barred closed operator reads it whole");
    assert_eq!(e.barred, Some(OpId(0)));
}

/// The process's high-water resident set size (`VmHWM`), where `/proc` reports it.
fn peak_resident_kib() -> Option<usize> {
    std::fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))?
        .trim()
        .strip_suffix("kB")?
        .trim()
        .parse()
        .ok()
}
