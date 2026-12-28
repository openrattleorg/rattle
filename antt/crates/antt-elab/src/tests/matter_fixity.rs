// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the operator parser finds (`crate::fixity`), each finding on a real text: what a Rust caller gets, field by field. EVERY FIELD OF EACH VARIANT IS ASSERTED: nothing else reads those that
//! no word prints. (Two findings that only a table of operators given by hand draws: `super::fixity`. One that nothing is known to draw: `crate::matter::tests`.)

use super::matter_term::{NUMBERS, check, short};
use crate::elab::error::ElabError;
use crate::message::Since;

/// The operators of the rows' texts.
const OPERATORS: &str = "infixl 6 ◌+◌\n◌+◌ : ℕ → ℕ → ℕ\n◌+◌ a b = a\n\ninfixl 7 ◌*◌\n◌*◌ : ℕ → ℕ → ℕ\n◌*◌ a b = a\n\ninfixr 6 ◌∸◌\n◌∸◌ : ℕ → ℕ → ℕ\n◌∸◌ a b = a\n\ninfix 4 ◌≟◌\n◌≟◌ : ℕ → ℕ → ℕ\n◌≟◌ a b = a\n\ninfix 0 if◌then◌else◌\nif◌then◌else◌ : ℕ → ℕ → ℕ → ℕ\nif◌then◌else◌ a b c = b\n\n⟨◌⟩ : ℕ → ℕ\n⟨◌⟩ a = a\n\ninfix 1 ~◌\n~◌ : ℕ → ℕ\n~◌ a = a\n\ninfixl 9 ◌!\n◌! : ℕ → ℕ\n◌! a = a\n\n◌∘◌ : ℕ → ℕ → ℕ\n◌∘◌ a b = a\n\n";

/// Each row: a text, which stands after the natural numbers and [`OPERATORS`] (after the numbers alone, if its first line says so); the matter of the first error that has the row's code,
/// every field, with what was added to the message since, as the report writes it ([`short`]).
const ROWS: &[(&str, &str)] = &[
    // (the first part of an infix operator)
    (
        "t : ℕ\nt = zero * + zero\n",
        r#"{"awaited":false,"code":"operand-missing-before-a-name-part","part":"+"}"#,
    ),
    // (the part that the `if` awaits next)
    (
        "t : ℕ\nt = if zero then zero + else zero\n",
        r#"{"awaited":true,"code":"operand-missing-before-a-name-part","part":"else"}"#,
    ),
    // (it fills a parenthesis: perhaps a section)
    (
        "t : ℕ\nt = (+ zero)\n",
        r#"{"added":[{"form":"noted-by-the-parser","note":{"form":"slip-of-form","slip":{"form":"section"}}}],"awaited":false,"code":"operand-missing-before-a-name-part","part":"+"}"#,
    ),
    // (a definition of the part's spelling, declared before the operator: the item)
    (
        "-- no operators\n+ : ℕ\n+ = zero\n\ninfixl 6 ◌+◌\n◌+◌ : ℕ → ℕ → ℕ\n◌+◌ a b = a\n\nt : ℕ\nt = +\n",
        r#"{"added":[{"form":"noted-by-the-scope-checker","note":{"form":"the-part-hides-a-name","name":"+ = scratch.T.+"}}],"awaited":false,"code":"operand-missing-before-a-name-part","part":"+"}"#,
    ),
    // (one constructor: the item too)
    (
        "-- no operators\ndata A : Type 0 where\n  ⊕ : A\n\ninfixl 6 ◌⊕◌\n◌⊕◌ : ℕ → ℕ → ℕ\n◌⊕◌ a b = a\n\nt : A\nt = ⊕\n",
        r#"{"added":[{"form":"noted-by-the-scope-checker","note":{"form":"the-part-hides-a-name","name":"⊕ = scratch.T.⊕"}}],"awaited":false,"code":"operand-missing-before-a-name-part","part":"⊕"}"#,
    ),
    // (two constructors that share the spelling: the spelling alone)
    (
        "-- no operators\ndata A : Type 0 where\n  ⊕ : A\n\ndata B : Type 0 where\n  ⊕ : B\n\ninfixl 6 ◌⊕◌\n◌⊕◌ : ℕ → ℕ → ℕ\n◌⊕◌ a b = a\n\nt : A\nt = ⊕\n",
        r#"{"added":[{"form":"noted-by-the-scope-checker","note":{"form":"the-part-hides-a-name","name":"⊕"}}],"awaited":false,"code":"operand-missing-before-a-name-part","part":"⊕"}"#,
    ),
    // (a name that an `open` line gave: its spelling alone)
    (
        "record R : Type 0 where\n  one : ℕ\n\nmod _ (r : R) where\n  open r use one as +\n\n  t : ℕ\n  t = +\n",
        r#"{"added":[{"form":"noted-by-the-scope-checker","note":{"form":"the-part-hides-a-name","name":"+"}}],"awaited":false,"code":"operand-missing-before-a-name-part","part":"+"}"#,
    ),
    (
        "t : Type 0\nt = ℕ × × ℕ\n",
        r#"{"code":"operand-missing-before-times"}"#,
    ),
    (
        "t : ℕ\nt = zero +\n",
        r#"{"code":"operand-missing-at-the-end"}"#,
    ),
    (
        "t : ℕ\nt = (zero +)\n",
        r#"{"added":[{"form":"noted-by-the-parser","note":{"form":"slip-of-form","slip":{"form":"section"}}}],"code":"operand-missing-at-the-end"}"#,
    ),
    (
        "t : ℕ\nt = if\n",
        r#"{"before":null,"code":"argument-place-of-an-operator-is-empty","ended_by":["then"],"only_part_read":"if","operators":["if◌then◌else◌"]}"#,
    ),
    (
        "t : ℕ\nt = ⟨ + zero ⟩\n",
        r#"{"before":"+","code":"argument-place-of-an-operator-is-empty","ended_by":["⟩"],"only_part_read":"⟨","operators":["⟨◌⟩"]}"#,
    ),
    (
        "t : ℕ\nt = ⟨ ⟩\n",
        r#"{"before":null,"code":"argument-place-of-an-operator-is-empty","ended_by":["⟩"],"only_part_read":null,"operators":["⟨◌⟩"]}"#,
    ),
    (
        "infix 0 if◌so◌\nif◌so◌ : ℕ → ℕ → ℕ\nif◌so◌ a b = b\n\nt : ℕ\nt = if\n",
        r#"{"before":null,"code":"argument-place-of-an-operator-is-empty","ended_by":["so","then"],"only_part_read":"if","operators":["if◌so◌","if◌then◌else◌"]}"#,
    ),
    (
        "t : ℕ\nt = if zero zero\n",
        r#"{"at_the_end":true,"begun":["if◌then◌else◌"],"code":"name-part-expected-to-continue-an-operator","expected":["then"],"only_part_read":"if"}"#,
    ),
    (
        "t : ℕ\nt = if zero then zero\n",
        r#"{"at_the_end":true,"begun":["if◌then◌else◌"],"code":"name-part-expected-to-continue-an-operator","expected":["else"],"only_part_read":null}"#,
    ),
    (
        "t : ℕ\nt = if zero then zero ⟩\n",
        r#"{"at_the_end":false,"begun":["if◌then◌else◌"],"code":"name-part-expected-to-continue-an-operator","expected":["else"],"only_part_read":null}"#,
    ),
    (
        "t : Type 0\nt = ⟨ ℕ → ℕ ⟩\n",
        r#"{"added":[{"form":"noted-by-the-scope-checker","note":{"form":"cut-by-an-arrow","operators":["⟨◌⟩"]}}],"at_the_end":true,"begun":["⟨◌⟩"],"code":"name-part-expected-to-continue-an-operator","expected":["⟩"],"only_part_read":"⟨"}"#,
    ),
    (
        "t : ℕ\nt = suc ~ zero\n",
        r#"{"code":"application-of-an-operator-as-an-argument","operators":["~◌"],"part":"~"}"#,
    ),
    (
        "t : ℕ\nt = zero then zero\n",
        r#"{"code":"name-part-cannot-stand-here","operators":["if◌then◌else◌"],"part":"then"}"#,
    ),
    (
        "t : ℕ\nt = if λ x. x then zero else zero\n",
        r#"{"added":[{"form":"noted-by-the-scope-checker","note":{"form":"a-tail-reaches-as-far-right-as-it-can"}}],"code":"name-part-cannot-stand-here","operators":["if◌then◌else◌"],"part":"then"}"#,
    ),
    (
        "t : ℕ\nt = suc ◌+ zero\n",
        r#"{"code":"section-as-an-argument","operator":"◌+◌"}"#,
    ),
    (
        "t : Type 0\nt = ℕ (x : ℕ) × ℕ\n",
        r#"{"code":"sigma-binder-after-an-operand"}"#,
    ),
    (
        "t : ℕ\nt = zero ! {x = zero}\n",
        r#"{"code":"cannot-continue-the-expression"}"#,
    ),
    (
        "infixl 3 ◌⊢◌\n◌⊢◌ : ℕ → ℕ → ℕ\n◌⊢◌ a b = a\n\ninfixr 3 ◌⊢◌∶◌\n◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ\n◌⊢◌∶◌ a b c = a\n\nt : ℕ\nt = zero ⊢ zero\n",
        r#"{"code":"first-name-part-shared-but-not-a-fixity","first":{"fixity":{"assoc":{"form":"left"},"level":3},"operator":"◌⊢◌"},"other":{"fixity":{"assoc":{"form":"right"},"level":3},"operator":"◌⊢◌∶◌"}}"#,
    ),
    // (one of the two has none)
    (
        "infixl 3 ◌⊢◌\n◌⊢◌ : ℕ → ℕ → ℕ\n◌⊢◌ a b = a\n\n◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ\n◌⊢◌∶◌ a b c = a\n\nt : ℕ\nt = zero ⊢ zero\n",
        r#"{"code":"first-name-part-shared-but-not-a-fixity","first":{"fixity":{"assoc":{"form":"left"},"level":3},"operator":"◌⊢◌"},"other":{"fixity":null,"operator":"◌⊢◌∶◌"}}"#,
    ),
    (
        "infix 3 √◌\n√◌ : ℕ → ℕ\n√◌ a = a\n\ninfix 4 √◌∶◌\n√◌∶◌ : ℕ → ℕ → ℕ\n√◌∶◌ a b = a\n\nt : ℕ\nt = √ zero\n",
        r#"{"code":"first-name-part-shared-but-not-a-level","first":"√◌","first_level":3,"other":"√◌∶◌","other_level":4}"#,
    ),
    // (the block of `◌!◌` hides it, and `◌!` begins alike)
    (
        "infixr 4 ◌!◌\n◌!◌ : ℕ → ℕ → ℕ\n◌!◌ a b = b\n  where\n  k : ℕ\n  k = zero !\n",
        r#"{"code":"first-name-part-shared-with-a-hidden-operator","hidden":{"fixity":{"assoc":{"form":"right"},"level":4},"operator":"◌!◌"},"used":{"fixity":{"assoc":{"form":"left"},"level":9},"operator":"◌!"}}"#,
    ),
    (
        "t : ℕ\nt = zero ∘ zero\n",
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"where-it-is-declared"},"operator":"◌∘◌"}"#,
    ),
    // (the example of a prefix application has a letter for each of the operator's places: one, and three)
    (
        "◌‼ : ℕ → ℕ\n◌‼ a = a\n\nt : ℕ\nt = zero ‼\n",
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"where-it-is-declared"},"operator":"◌‼"}"#,
    ),
    (
        "◌⟨◌⟩◌ : ℕ → ℕ → ℕ → ℕ\n◌⟨◌⟩◌ a b c = a\n\nt : ℕ\nt = zero ⟨ zero ⟩ zero\n",
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"where-it-is-declared"},"operator":"◌⟨◌⟩◌"}"#,
    ),
    (
        "t : (ℕ → ℕ → ℕ) → ℕ\nt = λ ◌⊕◌. zero ⊕ zero\n",
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"nowhere"},"operator":"◌⊕◌"}"#,
    ),
    (
        "mod _ (◌⊕◌ : ℕ → ℕ → ℕ) where\n  t : ℕ\n  t = zero ⊕ zero\n",
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"in-its-module-block"},"operator":"◌⊕◌"}"#,
    ),
    (
        "record R : Type 0 where\n  ◌⊕◌ : ℕ → ℕ → ℕ\n  q : zero ⊕ zero\n",
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"among-the-fields"},"operator":"◌⊕◌"}"#,
    ),
    (
        "mod _ (m : record { ◌⊕◌ : ℕ → ℕ → ℕ }) where\n  open m use ◌⊕◌\n\n  t : ℕ\n  t = zero ⊕ zero\n",
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"in-the-block-of-the-open-line"},"operator":"◌⊕◌"}"#,
    ),
    (
        "infix 3 ◌⊢◌\n◌⊢◌ : ℕ → ℕ → ℕ\n◌⊢◌ a b = a\n\ninfix 3 ◌⊢◌!\n◌⊢◌! : ℕ → ℕ → ℕ\n◌⊢◌! a b = a\n\nt : ℕ\nt = zero ⊢ zero ! !\n",
        r#"{"code":"expression-on-the-left-binds-looser","fixity":{"assoc":{"form":"left"},"level":9},"level_on_the_left":3}"#,
    ),
    (
        "t : ℕ\nt = zero ≟ zero ≟ zero\n",
        r#"{"code":"operators-of-one-level-side-by-side","earlier":{"assoc":{"form":"non"},"level":4},"later":{"assoc":{"form":"non"},"level":4}}"#,
    ),
    (
        "t : ℕ\nt = zero + zero ∸ zero\n",
        r#"{"code":"operators-of-one-level-side-by-side","earlier":{"assoc":{"form":"left"},"level":6},"later":{"assoc":{"form":"right"},"level":6}}"#,
    ),
    (
        "t : ℕ\nt = if◌thenelse◌ zero\n",
        r#"{"code":"section-fills-an-inner-place","operator":"if◌then◌else◌"}"#,
    ),
    (
        "t : Type 0\nt = ℕ + (x : ℕ) × ℕ\n",
        r#"{"code":"sigma-type-as-an-operand-that-binds-tighter","least_level":7}"#,
    ),
    (
        "t : Type 0\nt = ⟨ (x : ℕ) × ℕ ⟩\n",
        r#"{"code":"something-after-the-body-of-a-sigma-type"}"#,
    ),
    (
        "t : ℕ\nt = zero * ~ zero\n",
        r#"{"code":"looser-prefix-operator-as-an-operand","least_level":8,"level":1,"operator":"~◌"}"#,
    ),
    (
        "t : ℕ\nt = +◌\n",
        r#"{"code":"section-needs-an-operand-on-its-left","operator":"◌+◌"}"#,
    ),
    (
        "t : ℕ\nt = zero * ◌+ zero\n",
        r#"{"code":"looser-section-as-an-operand","least_level":8,"level":6,"operator":"◌+◌"}"#,
    ),
    (
        "t : ℕ\nt = zero + {x = zero}\n",
        r#"{"code":"argument-in-braces-begins-an-operand"}"#,
    ),
    (
        "t : ℕ\nt = zero + [ 0 = 0 ↦ zero ]\n",
        r#"{"code":"restriction-begins-an-operand"}"#,
    ),
];

/// What each row's error says, whole, in the rows' order. Only a test that spells a finding's sentence keeps its wording from changing unnoticed.
const SAYS: &[&str] = &[
    "an operand is missing before `+`",
    "an operand is missing before `else`",
    "an operand is missing before `+` (note: a section has a `◌` where an operand is left out, `(a +◌)`, `(◌+ a)`)",
    "an operand is missing before `+` (here `+` is read as part of an operator; to use the name `+` that is in scope, write `(+)`)",
    "an operand is missing before `⊕` (here `⊕` is read as part of an operator; to use the name `⊕` that is in scope, write `(⊕)`)",
    "an operand is missing before `⊕` (here `⊕` is read as part of an operator; to use the name `⊕` that is in scope, write `(⊕)`)",
    "an operand is missing before `+` (here `+` is read as part of an operator; to use the name `+` that is in scope, write `(+)`)",
    "an operand is missing before `×`",
    "an operand is missing at the end",
    "an operand is missing at the end (note: a section has a `◌` where an operand is left out, `(a +◌)`, `(◌+ a)`)",
    "an operand is missing here: `if` is the first name part of `if◌then◌else◌`, which wants one before `then`; if a variable `if` was meant, write `(if)` for an existing one, or give a new one another name",
    "an operand is missing before `+`: `⟨` is the first name part of `⟨◌⟩`, which wants one before `⟩`; if a variable `⟨` was meant, write `(⟨)` for an existing one, or give a new one another name",
    "an operand is missing here: `⟨◌⟩` wants one before `⟩`",
    "an operand is missing here: `if` is the first name part of `if◌so◌` / `if◌then◌else◌`, which want one before `so` / `then`; if a variable `if` was meant, write `(if)` for an existing one, or give a new one another name",
    "expected `then` to continue `if◌then◌else◌` begun here; if a variable `if` was meant, write `(if)` for an existing one, or give a new one another name",
    "expected `else` to continue `if◌then◌else◌` begun here",
    "expected `else` to continue `if◌then◌else◌` begun here",
    "expected `⟩` to continue `⟨◌⟩` begun here; if a variable `⟨` was meant, write `(⟨)` for an existing one, or give a new one another name (`⟨◌⟩` cannot hold a bare `→`: put the arrow and its two sides in parentheses)",
    "`~` begins an application of `~◌` here, which must be parenthesized to be an argument",
    "`then` is a name part of `if◌then◌else◌` and cannot stand here; if a variable of that name is meant, rename it or write `(then)`",
    "`then` is a name part of `if◌then◌else◌` and cannot stand here; if a variable of that name is meant, rename it or write `(then)`; or, if it goes on with an operator begun further left: the λ, `let` or `do` between them reaches as far right as it can, so parenthesize the λ, `let` or `do`",
    "this section of `◌+◌` must be parenthesized to be an argument",
    "a Σ binder `(x : A) ×` cannot follow an operand; it begins a type",
    "this cannot continue the expression",
    "`◌⊢◌` and `◌⊢◌∶◌` share their first name part but not a fixity; give them the same fixity, or apply one of them prefix (`◌⊢◌∶◌ x y z`)",
    "`◌⊢◌` and `◌⊢◌∶◌` share their first name part but not a fixity; give them the same fixity, or apply one of them prefix (`◌⊢◌∶◌ x y z`)",
    "`√◌` and `√◌∶◌` share their first name part but not a level; give them one, or apply one prefix",
    "`◌!` and `◌!◌` share their first name part but not a fixity, and `◌!◌` is hidden here; give them the same fixity, or apply `◌!` prefix (`◌! x`)",
    "`◌∘◌` is used as an operator but no fixity for it is in scope; declare one where it is declared (`infixl 20 ◌∘◌`, say) or apply it prefix (`◌∘◌ x y`)",
    "`◌‼` is used as an operator but no fixity for it is in scope; declare one where it is declared (`infixl 20 ◌‼`, say) or apply it prefix (`◌‼ x`)",
    "`◌⟨◌⟩◌` is used as an operator but no fixity for it is in scope; declare one where it is declared (`infixl 20 ◌⟨◌⟩◌`, say) or apply it prefix (`◌⟨◌⟩◌ x y z`)",
    "`◌⊕◌` is used as an operator but no fixity for it is in scope; only a declared name, a `mod _` parameter or a record field can be given one, and this name is bound by another binder (a λ, a Π or `×`, a pattern, a `let`, a case, a `data` or `record` parameter); apply it prefix (`◌⊕◌ x y`)",
    "`◌⊕◌` is used as an operator but no fixity for it is in scope; declare one in its `mod _` block (`infixl 20 ◌⊕◌`, say, among the block's declarations) or apply it prefix (`◌⊕◌ x y`)",
    "`◌⊕◌` is used as an operator but no fixity for it is in scope; declare one among the record's fields (`infixl 20 ◌⊕◌`, say) or apply it prefix (`◌⊕◌ x y`)",
    "`◌⊕◌` is used as an operator but no fixity for it is in scope; an `open` or `use` line brought it without one: declare one among the declarations of that line's block (`infixl 20 ◌⊕◌`, say) or apply it prefix (`◌⊕◌ x y`)",
    "the expression on the left binds looser than this operator takes; parenthesize it",
    "non-associative operators of one level side by side; parenthesize",
    "operators of one precedence level whose associativity does not let them stand side by side (left with right, either with non; a prefix operator's operand admits only right-associative operators of its level); parenthesize",
    "a section of `if◌then◌else◌` may fill only its first or last argument place from the context; write a λ for this one",
    "a Σ type `(x : A) × …` in an operand position that binds tighter; parenthesize it",
    "a dependent pair type `(x : A) × …` extends to the end of the expression it stands in, but something follows its body here; parenthesize the Σ type",
    "`~◌` (level 1) begins an operand here that a tighter operator takes; parenthesize the `~◌` application",
    "this section needs an operand on its left; parenthesize it together with one",
    "this section of `◌+◌` (level 6) begins an operand here that a tighter operator takes; parenthesize it",
    "an argument in braces or in `⦃ ⦄` follows the function it is given to",
    "a restriction `[ φ ↦ u ]` follows the type it restricts",
];

#[test]
fn each_finding_has_its_fields() {
    assert_eq!(SAYS.len(), ROWS.len());
    let mut wrong = Vec::new();
    for (k, (text, matter)) in ROWS.iter().enumerate() {
        let src = match text.strip_prefix("-- no operators\n") {
            Some(text) => format!("{NUMBERS}{text}"),
            None => format!("{NUMBERS}{OPERATORS}{text}"),
        };
        let c = check(src.clone());
        let wanted: serde_json::Value = serde_json::from_str(matter).expect(matter);
        let code = |e: &ElabError| e.message.matter().map(|found| found.code());
        let all = || (c.stopped.iter()).chain(c.decls.iter().flat_map(|d| d.errors.iter()));
        let Some(e) = all().find(|e| code(e) == wanted["code"].as_str()) else {
            let told: Vec<_> = all()
                .map(|e| code(e).map_or_else(|| e.words().into_owned(), String::from))
                .collect();
            wrong.push(format!("ROW {k} NOT FOUND AMONG {told:?}"));
            continue;
        };
        assert_eq!(
            e.message.matter().expect("it has a code").kind(),
            e.kind,
            "{text}"
        );
        assert_eq!(e.message.since(), Since::Whole, "{text}");
        let found = short(e, &src);
        if found != wanted {
            wrong.push(format!("ROW {k} FOUND {found}\nROW {k} WANTED {wanted}"));
        }
        if SAYS.get(k).copied() != Some(&*e.words()) {
            wrong.push(format!(
                "ROW {k} SAYS {:?}\nROW {k} WANTED {:?}",
                e.words(),
                SAYS[k]
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// An operator that is imported with no fixity can be given one only where it is declared.
#[test]
fn an_imported_operator_with_no_fixity() {
    use crate::session::{CheckOptions, MemoryModules, check_with};
    let entry = "from L.A use N, z, ◌⊕◌\n\nt : N\nt = z ⊕ z\n";
    let files = [(
        "L.A".to_string(),
        "pub data N : Type 0 where\n  z : N\n\npub ◌⊕◌ : N → N → N\n◌⊕◌ a b = a\n".to_string(),
    )];
    let c = antt_terms::with_large_stack(move |stack| {
        check_with(
            entry,
            "L.Main",
            &mut MemoryModules(files.into_iter().collect()),
            CheckOptions::on(stack),
        )
    });
    let e = (c.stopped.as_ref())
        .or_else(|| c.decls.iter().find_map(|d| d.errors.first()))
        .expect("it is refused");
    let wanted: serde_json::Value = serde_json::from_str(
        r#"{"code":"operator-with-no-fixity-in-scope","could_be_declared":{"form":"in-the-module-that-declares-it"},"operator":"◌⊕◌"}"#,
    )
    .expect("it is JSON");
    assert_eq!(short(e, entry), wanted, "{}", e.words());
    assert_eq!(
        e.words(),
        "`◌⊕◌` is used as an operator but no fixity for it is in scope; it is imported without one, and a fixity can only be declared in the module that declares the name (it travels with the export): declare it there, or apply it prefix here (`◌⊕◌ x y`)"
    );
}

/// The note on a declaration that is not checked for want of the fixity of an operator that a refused `open` would have brought. The session keeps a note's words alone
/// (`Checked::decls`, `notes`): so the matter is read where the scope checker tells its session of the group.
#[test]
fn the_note_on_an_operator_of_a_refused_open() {
    use super::scope::FakeSession;
    use crate::ast::GlobalId;
    use crate::scope::*;
    use crate::span::Span;
    use crate::token::TokIx;
    struct Listening {
        session: FakeSession,
        told: Vec<ScopeError>,
    }
    impl Admit for Listening {
        fn admit(
            &mut self,
            toks: Toks<'_>,
            globals: &mut GlobalTable,
            group: &Scoped,
        ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
            self.session.admit(toks, globals, group)
        }

        fn unscoped(
            &mut self,
            toks: Toks<'_>,
            globals: &mut GlobalTable,
            file: FileId,
            group: Option<TokIx>,
            names: &[(TokIx, GlobalKind, Option<Span>)],
            err: &ScopeError,
        ) -> Vec<(TokIx, GlobalId)> {
            self.told.push(err.clone());
            (self.session).unscoped(toks, globals, file, group, names, err)
        }
    }
    let src = format!(
        "{NUMBERS}record R : Type 0 where\n  x : ℕ\n\nr : R\nr = record {{ x = zero }}\n\nopen r use ◌*◌\n\nu : ℕ\nu = zero * zero\n"
    );
    let stack = antt_terms::StackBudget::UNLIMITED;
    let (toks, cst) = crate::parse_file(&src, stack).expect("it parses");
    let (mut globals, file) = (GlobalTable::default(), FileId(0));
    let mut listening = Listening {
        session: FakeSession { file },
        told: Vec::new(),
    };
    let mut s = Scoper::new(&src, &toks, &cst, file, &mut globals, stack);
    (s.file(&cst.file, &mut listening)).expect("the file goes on");
    let note = (listening.told.iter())
        .find(|e| e.kind == ScopeErrorKind::NotChecked)
        .expect("a declaration is not checked");
    assert_eq!(note.span.text(&src), "*");
    assert_eq!(note.message.since(), Since::Whole);
    let wanted: serde_json::Value = serde_json::from_str(
        r#"{"code":"not-checked-for-an-operator-of-a-refused-open","operator":"◌*◌"}"#,
    )
    .expect("it is JSON");
    assert_eq!(short(&ElabError::from(note.clone()), &src), wanted);
}
