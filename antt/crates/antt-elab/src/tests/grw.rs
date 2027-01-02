// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `grw L t` (spec §4.13, "Rewriting by a relation"), end to end.

use crate::elab::error::ElabErrorKind as EK;
use crate::session::{Checked, Status, check_file};

fn with<R: Send + 'static>(src: &str, f: impl FnOnce(&Checked) -> R + Send + 'static) -> R {
    let src = src.to_string();
    antt_terms::with_large_stack(move |_| f(&check_file(&src, antt_terms::StackBudget::UNLIMITED)))
}

/// (status, first error kind, first error message) of declaration `n`.
fn verdict(c: &Checked, n: &str) -> (Status, Option<EK>, String) {
    let d = (c.decls.iter().find(|d| d.name == n)).unwrap_or_else(|| panic!("no report for {n}"));
    let first = d.errors.first();
    (
        d.status,
        first.map(|e| e.kind.clone()),
        first.map(|e| e.message.finding()).unwrap_or_default(),
    )
}

fn admitted(c: &Checked, names: &[&str]) {
    for n in names {
        let (s, _, m) = verdict(c, n);
        assert_eq!(s, Status::Admitted, "{n}: {m}");
    }
}

/// A small logic of assertions, abstract: a preorder `⊢`, a star that is monotone in both arguments, a modality, a wand that is
/// contravariant on the left, and a quantifier.
const PRE: &str = r#"mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0) (sep : Pr → Pr → Pr) (upd : Pr → Pr) (wand : Pr → Pr → Pr)
    (ex : (A : Type 0) → (A → Pr) → Pr)
    (id⊢ : (P : Pr) → ent P P)
    (via : (P R Q : Pr) → ent P Q → ent Q R → ent P R)
    (monoL : (P P' Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q))
    (monoR : (P Q Q' : Pr) → ent Q Q' → ent (sep P Q) (sep P Q'))
    (mono∗ : (P P' Q Q' : Pr) → ent P P' → ent Q Q' → ent (sep P Q) (sep P' Q'))
    (upd-mono : (P Q : Pr) → ent P Q → ent (upd P) (upd Q))
    (wand-mono : (P P' Q Q' : Pr) → ent P' P → ent Q Q' → ent (wand P Q) (wand P' Q'))
    (ex-mono : (A : Type 0) (K K' : A → Pr) → ((x : A) → ent (K x) (K' x)) → ent (ex A K) (ex A K'))
    (assoc : (P Q R : Pr) → ent (sep (sep P Q) R) (sep P (sep Q R)))
    (a b c d : Pr) (ab : ent a b) (bc : ent b c) where

  infix 26 ◌⊢◌
  infixr 35 ◌∗◌
  abbrev ◌⊢◌ : Pr → Pr → Type 0
  P ⊢ Q = ent P Q

  abbrev ◌∗◌ : Pr → Pr → Pr
  P ∗ Q = sep P Q
"#;

/// A rule is applied at the root, under one congruence, under several, on either side of a star, and several rules in turn.
#[test]
fn rewrites_the_left_side() {
    let src = format!(
        "{PRE}
  root : a ⊢ b
  root = grw (via, ab) (id⊢ b)

  left : a ∗ d ⊢ b ∗ d
  left = grw (via, monoL, monoR, ab) (id⊢ (b ∗ d))

  right : d ∗ a ⊢ d ∗ b
  right = grw (via, monoL, monoR, ab) (id⊢ (d ∗ b))

  deep : d ∗ upd (a ∗ d) ⊢ d ∗ upd (b ∗ d)
  deep = grw (via, monoL, monoR, upd-mono, ab) (id⊢ (d ∗ upd (b ∗ d)))

  twice : d ∗ a ⊢ d ∗ c
  twice = grw (via, monoL, monoR, ab, bc) (id⊢ (d ∗ c))

  bare : (a ∗ d) ∗ c ⊢ b ∗ (d ∗ c)
  bare = grw (via, monoL, monoR, assoc, ab) (id⊢ (b ∗ (d ∗ c)))
"
    );
    with(&src, |c| {
        admitted(c, &["root", "left", "right", "deep", "twice", "bare"])
    });
}

/// With `mono∗` alone the part that stays gets the listed reflexivity.
#[test]
fn a_part_that_stays_gets_reflexivity() {
    let src = format!(
        "{PRE}
  both : a ∗ d ⊢ b ∗ d
  both = grw (via, id⊢, mono∗, ab) (id⊢ (b ∗ d))

  none : a ∗ d ⊢ b ∗ d
  none = grw (via, mono∗, ab) (id⊢ (b ∗ d))
"
    );
    with(&src, |c| {
        admitted(c, &["both"]);
        let (s, k, m) = verdict(c, "none");
        assert_eq!(
            (s, k),
            (Status::Rejected, Some(EK::RewriteNoOccurrence)),
            "{m}"
        );
    });
}

/// The mark gives the direction, and the variance says where it is sound.
#[test]
fn directions_and_variance() {
    let src = format!(
        "{PRE}
  on-the-right : d ⊢ b → d ⊢ c
  on-the-right h = grw (via, ← bc) h

  contra : wand b d ⊢ wand a d
  contra = grw (via, id⊢, wand-mono, ← ab) (id⊢ (wand a d))

  contra-right : wand b d ⊢ wand a d
  contra-right = grw (via, id⊢, wand-mono, ab) (id⊢ (wand b d))

  unsound : b ∗ d ⊢ a ∗ d
  unsound = grw (via, monoL, monoR, ← ab) (id⊢ (a ∗ d))
"
    );
    with(&src, |c| {
        admitted(c, &["on-the-right", "contra", "contra-right"]);
        let (s, k, m) = verdict(c, "unsound");
        assert_eq!(
            (s, k),
            (Status::Rejected, Some(EK::RewriteNoOccurrence)),
            "{m}"
        );
    });
}

/// Under a binder the instance may mention the bound variable.
#[test]
fn under_a_binder() {
    let src = format!(
        "{PRE}
  under : (A : Type 0) (F G : A → Pr) → ((x : A) → F x ⊢ G x) → ex A (λ x. F x ∗ d) ⊢ ex A (λ x. G x ∗ d)
  under A F G h = grw (via, monoL, monoR, ex-mono, h) (id⊢ (ex A (λ x. G x ∗ d)))
"
    );
    with(&src, |c| admitted(c, &["under"]));
}

/// What is refused, and what it is told.
#[test]
fn refusals() {
    for (body, kind, why) in [
        (
            "grw (via, monoL, monoR) (id⊢ (a ∗ d))",
            EK::TacticRefused,
            "needs a rule in its list",
        ),
        (
            "grw (monoL, monoR, ab) (id⊢ (a ∗ d))",
            EK::TacticRefused,
            "no transitivity of the list fits the goal",
        ),
        (
            "grw (via, ab) (id⊢ (a ∗ d))",
            EK::RewriteNoOccurrence,
            "No listed congruence goes into",
        ),
        (
            "grw (via, monoL, monoR, bc) (id⊢ (a ∗ d))",
            EK::RewriteNoOccurrence,
            "this rule rewrites nothing",
        ),
        (
            "grw (via, monoL, monoR, ← via, ab) (id⊢ (a ∗ d))",
            EK::TacticRefused,
            "is no rule: drop the",
        ),
        (
            "grw (via, monoL, monoR, a) (id⊢ (a ∗ d))",
            EK::TacticRefused,
            "ends in no relation",
        ),
    ] {
        let src = format!("{PRE}\n  x : a ∗ d ⊢ a ∗ d\n  x = {body}\n");
        let why = why.to_string();
        with(&src, move |c| {
            let (s, k, m) = verdict(c, "x");
            assert_eq!((s, k), (Status::Rejected, Some(kind)), "{m}");
            assert!(m.contains(&why), "{why:?} in {m:?}");
        });
    }
}

/// The same as data, as a caller of antt's library reads it: whose call, what sort of failure, and the typed enum through the view over antt's own tactics.
#[test]
fn refusals_as_data() {
    use crate::elab::forms::grw::{Finding, NoKind, NoRule};
    use crate::elab::forms::{Failure, failure};
    use crate::matter::{Class, Matter};
    let read = |body: &str, look: fn(Class, &Finding)| {
        let src = format!("{PRE}\n  x : a ∗ d ⊢ a ∗ d\n  x = {body}\n");
        with(&src, move |c| {
            let d = (c.decls.iter().find(|d| d.name == "x")).expect("a report");
            let by = (d.errors[0].message.matter())
                .and_then(Matter::by_a_tactic)
                .expect("a tactic's own finding");
            assert_eq!(by.tactic().map(|t| t.spelled()), Some("grw"));
            let Some(Failure::Grw(finding)) = failure(by) else {
                panic!("{by:?}")
            };
            look(by.class(), finding);
        });
    };
    read(
        "grw (via, monoL, monoR) (id⊢ (a ∗ d))",
        |class, finding| {
            assert_eq!(class, Class::CallIllFormed);
            assert!(matches!(finding, Finding::ListHasNoRule), "{finding:?}");
        },
    );
    read(
        "grw (via, monoL, monoR, a) (id⊢ (a ∗ d))",
        |class, finding| {
            assert_eq!(class, Class::EntryUnusable);
            let Finding::EntryIsOfNoKind { entry, why } = finding else {
                panic!("{finding:?}")
            };
            assert_eq!((entry.text(), why), (Some("a"), &NoKind::EndsInNoRelation));
        },
    );
    for (marked, what) in [
        ("via", NoRule::Transitivity),
        ("monoL", NoRule::Congruence),
        ("id⊢", NoRule::Reflexivity),
    ] {
        let src = format!(
            "{PRE}\n  x : a ∗ d ⊢ a ∗ d\n  x = grw (via, id⊢, monoL, monoR, ← {marked}, ab) (id⊢ (a ∗ d))\n"
        );
        with(&src, move |c| {
            let d = (c.decls.iter().find(|d| d.name == "x")).expect("a report");
            let by = (d.errors[0].message.matter())
                .and_then(Matter::by_a_tactic)
                .expect("a tactic's own finding");
            let Some(Finding::MarkOnNoRule { entry, is }) = by.as_a() else {
                panic!("{by:?}")
            };
            // (an entry is quoted as it is written, with its mark)
            assert_eq!((entry.text(), is), (Some(&*format!("← {marked}")), &what));
        });
    }
    read("grw (via, ab) (id⊢ (a ∗ d))", |class, finding| {
        assert_eq!(class, Class::NothingFound);
        let Finding::RuleRewritesNothing {
            goal,
            rule,
            back,
            stopped_at,
            ..
        } = finding
        else {
            panic!("{finding:?}")
        };
        assert_eq!(
            (&*goal.print(), rule.text(), *back),
            ("a ∗ d ⊢ a ∗ d", Some("ab"), false)
        );
        assert!(!stopped_at.is_empty());
    });
}

/// An argument's type may itself be something applied to two of the lemma's arguments, as `Pr M u` is. That is no premise, since
/// what follows depends on the argument, so it makes no congruence of a rule.
#[test]
fn a_type_applied_to_two_arguments_is_no_premise() {
    let src = "mod _ (Pr : (M : Type 0) → M → Type 0) (ent : (M : Type 0) (u : M) → Pr M u → Pr M u → Type 0)
    (sep : (M : Type 0) (u : M) → Pr M u → Pr M u → Pr M u)
    (via : (M : Type 0) (u : M) (P R Q : Pr M u) → ent M u P Q → ent M u Q R → ent M u P R)
    (assoc : (M : Type 0) (u : M) (P Q R : Pr M u) → ent M u (sep M u (sep M u P Q) R) (sep M u P (sep M u Q R)))
    (M : Type 0) (u : M) (a b c d : Pr M u) where

  x : ent M u (sep M u a (sep M u b c)) d → ent M u (sep M u (sep M u a b) c) d
  x h = grw (via, assoc) h
";
    with(src, |c| admitted(c, &["x"]));
}

/// A type that only stands for a relation applied is read as that, where the relation has a transitivity in the list. And a side
/// that is the place only once both have computed is found, if the rule has nothing left to be found.
#[test]
fn definitions_are_looked_through() {
    let src = format!(
        "{PRE}
  abbrev Leads : Pr → Pr → Pr → Type 0
  Leads P Q R = P ⊢ Q

  stands-for : Leads a b d → a ∗ d ⊢ b ∗ d
  stands-for h = grw (via, monoL, monoR, h) (id⊢ (b ∗ d))

  goal-too : a ⊢ b → Leads (a ∗ d) (b ∗ d) c
  goal-too h = grw (via, monoL, monoR, h) (id⊢ (b ∗ d))

  abbrev twice : Pr → Pr
  twice P = P ∗ P

  computes : twice a ⊢ c → d ∗ (a ∗ a) ⊢ d ∗ c
  computes h = grw (via, monoL, monoR, h) (id⊢ (d ∗ c))
"
    );
    with(&src, |c| {
        admitted(c, &["stands-for", "goal-too", "computes"])
    });
}

const CLASS: &str = "record Ord (A : Type 0) : Type 1 where
  le : A → A → Type 0

axiom B : Type 0
axiom le_b : B → B → Type 0
axiom other : B → B → Type 0
axiom f : {A : Type 0} → A → A
axiom g : {A : Type 0} → A → A
axiom Lawful : (A : Type 0) → Ord A → Type 0

instance abbrev ord_b : Ord B
ord_b = record { le = le_b }

instance axiom lawful_b : Lawful B ord_b
";

/// Lemmas of [`CLASS`], with `le` for their relation.
fn of_the_class(le: &str) -> String {
    let over = "{A : Type 0} ⦃o : Ord A⦄ ⦃l : Lawful A o⦄";
    format!(
        "{CLASS}
abbrev Le : {{A : Type 0}} ⦃o : Ord A⦄ → A → A → Type 0
Le ⦃o⦄ = o.le

axiom via : {over} (x y z : A) → {le} x y → {le} y z → {le} x z
axiom same : {over} (x : A) → {le} x x
axiom mono : {over} (x y : A) → {le} x y → {le} (g x) (g y)
axiom below : {over} (x : A) → {le} (f x) x
"
    )
}

/// An argument in `⦃ ⦄` that neither the place nor the statement wanted shows is looked up.
#[test]
fn an_instance_argument_is_looked_up() {
    let src = of_the_class("Le ⦃o = o⦄")
        + "
declared : (x : B) → Le (g (f x)) (g x)
declared x = grw (via, same, mono, below)

bound : (A : Type 0) ⦃o : Ord A⦄ ⦃l : Lawful A o⦄ (x : A) → Le (g (f x)) (g x)
bound A x = grw (via, same, mono, below)

none : (A : Type 0) ⦃o : Ord A⦄ (x : A) → Le (f x) x
none A x = grw (via, same, below)

written : (A : Type 0) ⦃o : Ord A⦄ (l : Lawful A o) (x : A) → Le (f x) x
written A l x = grw (via ⦃l = l⦄, same ⦃l = l⦄, below ⦃l = l⦄)
";
    with(&src, |c| {
        admitted(c, &["declared", "bound", "written"]);
        let none = c.decls.iter().find(|d| d.name == "none").expect("none");
        let said = none.errors[0].message.to_string();
        assert!(said.contains("write it in the list"), "{said}");
    });
}

/// The relation may be a field of the lemma's own argument. If that is in `⦃ ⦄` and has unfolded, the type of the sides tells it.
#[test]
fn a_relation_that_is_a_field_of_an_argument() {
    let src = of_the_class("o.le")
        + "
unfolded : (x : B) → le_b (g (f x)) (g x)
unfolded x = grw (via, same, mono, below)

another : ⦃o : Ord B⦄ (p : Ord B) ⦃l : Lawful B p⦄ (x : B) → p.le (g (f x)) (g x)
another p x = grw (via, same, mono, below)

axiom via_any : (A : Type 0) (o : Ord A) (x y z : A) → o.le x y → o.le y z → o.le x z

plain : (o : Ord B) (x y z : B) → o.le x y → o.le y z → o.le x z
plain o x y z h t = grw (via_any, h) t

no_field : (x y : B) → other x y → other (f x) y
no_field x y t = grw (via, below) t
";
    with(&src, |c| {
        admitted(c, &["unfolded", "another", "plain"]);
        let said = verdict(c, "no_field").2;
        assert!(said.contains("no transitivity of the list fits"), "{said}");
    });
}

/// The table may come from a named set, and a rule too: a set is its list.
#[test]
fn the_table_in_a_set() {
    let pre = "data Pr : Type 0 where
  atom : Pr
  sep : Pr → Pr → Pr

data ent : Pr → Pr → Type 0 where
  same : (P : Pr) → ent P P
  then : (P Q R : Pr) → ent P Q → ent Q R → ent P R
  onL : (P P' Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q)

via : (P Q R : Pr) → ent P Q → ent Q R → ent P R
via P Q R h k = then P Q R h k

monoL : (P P' Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q)
monoL P P' Q h = onL P P' Q h

id⊢ : (P : Pr) → ent P P
id⊢ P = same P

ruleset table = (via, id⊢, monoL)
";
    let src = format!(
        "{pre}
x : (a b d : Pr) → ent a b → ent (sep a d) (sep b d)
x a b d h = grw (table, h) (id⊢ (sep b d))

drop : (P Q : Pr) → ent (sep P Q) (sep P Q)
drop P Q = same (sep P Q)

ruleset wrong = (via, drop)

y : (a b d : Pr) → ent a b → ent (sep a d) (sep b d)
y a b d h = grw (wrong, h) (id⊢ (sep b d))
"
    );
    let written = src.replace("grw (wrong, h)", "grw (via, drop, h)");
    assert_ne!(src, written);
    let of_the_list = with(&written, |c| verdict(c, "y"));
    with(&src, move |c| {
        admitted(c, &["x", "wrong"]);
        // (`drop` is a rule, which rewrites nothing here: so says the call, of the set as of the list)
        let (s, k, m) = verdict(c, "y");
        assert_eq!(
            (s, k.clone()),
            (Status::Rejected, Some(EK::RewriteNoOccurrence)),
            "{m}"
        );
        assert_eq!((s, k, m), of_the_list);
    });
}

/// While a side of the goal holds an unknown the call gives no term, and the refusal tells of the unknown.
#[test]
fn a_side_that_is_not_yet_determined() {
    let src = format!(
        "{PRE}
  ignore : {{Q : Pr}} → a ∗ d ⊢ Q → Pr
  ignore h = a

  open-right : Pr
  open-right = ignore (grw (via, monoL, monoR, ab) (id⊢ (b ∗ d)))

  nothing-there : Pr
  nothing-there = ignore (grw (via, monoL, monoR, bc) (id⊢ (b ∗ d)))
"
    );
    with(&src, |c| {
        for name in ["open-right", "nothing-there"] {
            let (s, k, m) = verdict(c, name);
            assert_eq!(
                (s, k),
                (Status::Rejected, Some(EK::RewriteUndetermined)),
                "{m}"
            );
        }
    });
}

/// Two congruences may reach one part, as `monoR` and `mono∗` do.
/// On a chain of 40 stars the refusal must still come within bounded steps, not some 2⁴⁰ of them.
#[test]
fn a_part_is_walked_once() {
    let chain = "d ∗ ".repeat(40) + "d";
    let src = format!(
        "{PRE}
  long : {chain} ⊢ {chain}
  long = grw (via, id⊢, monoL, monoR, mono∗, ab) (id⊢ d)
"
    );
    with(&src, |c| {
        let (s, k, m) = verdict(c, "long");
        assert_eq!(
            (s, k),
            (Status::Rejected, Some(EK::RewriteNoOccurrence)),
            "{m}"
        );
    });
}

/// Equal parts are paid for once: in `x40 = sep x39 x39` the two `x39` are equal.
/// The steps must not double with each definition.
#[test]
fn equal_parts_in_nodes_of_their_own_are_walked_once() {
    let chain: String = (1..=40)
        .map(|n| {
            let m = n - 1;
            format!("  abbrev x{n} : Pr\n  x{n} = sep x{m} x{m}\n\n")
        })
        .collect();
    let src = format!(
        "{PRE}
  abbrev x0 : Pr
  x0 = d

{chain}  nothing : x40 ⊢ x40
  nothing = grw (via, id⊢, monoL, monoR, ab)
"
    );
    with(&src, |c| {
        refused(c, "nothing", EK::RewriteNoOccurrence, "rewrites nothing")
    });
}

/// A value that shares its parts costs what it holds, not what it would print. The two halves of `t (suc n)` are shared, and
/// the steps must not double with each level.
/// So too with the connective behind a definition. And of equal parts the first is rewritten.
#[test]
fn a_value_that_shares_its_parts_is_not_read_back() {
    let src = format!(
        "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

{PRE}
  abbrev t : ℕ → Pr
  t zero = d
  t (suc n) = sep (t n) (t n)

  abbrev u : ℕ → Pr
  u zero = d
  u (suc n) = u n ∗ u n

  abbrev w : ℕ → Pr
  w zero = a
  w (suc n) = sep (w n) (w n)

  nothing : t 40 ⊢ t 40
  nothing = grw (via, id⊢, monoL, monoR, ab)

  nothing-behind-a-definition : u 40 ⊢ u 40
  nothing-behind-a-definition = grw (via, id⊢, monoL, monoR, ab)

  the-first : w 2 ⊢ (b ∗ a) ∗ (a ∗ a)
  the-first = grw (via, id⊢, monoL, monoR, ab)
"
    );
    with(&src, |c| {
        refused(c, "nothing", EK::RewriteNoOccurrence, "rewrites nothing");
        refused(
            c,
            "nothing-behind-a-definition",
            EK::RewriteNoOccurrence,
            "rewrites nothing",
        );
        admitted(c, &["the-first"]);
    });
}

/// So too where the shared parts are constructors.
/// One that is not of the argument's type is still refused: `box u` is no `Box Tr`.
#[test]
fn constructors_that_share_their_parts_are_not_read_back() {
    let src = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

data Tr : Type 0 where
  lf : Tr
  lf2 : Tr
  nd : Tr → Tr → Tr

data U : Type 0 where
  u : U

data Box (A : Type 0) : Type 0 where
  box : A → Box A

mod _ (le : Tr → Tr → Type 0)
    (le-refl : (x : Tr) → le x x)
    (le-tr : (x y z : Tr) → le x y → le y z → le x z)
    (ndL : (x x' y : Tr) → le x x' → le (nd x y) (nd x' y))
    (ndR : (x y y' : Tr) → le y y' → le (nd x y) (nd x y'))
    (up : le lf lf2) (down : le lf2 lf) where

  abbrev tr : ℕ → Tr
  tr zero = lf
  tr (suc n) = nd (tr n) (tr n)

  the-first : le (tr 2) (nd (nd lf2 lf) (nd lf lf))
  the-first = grw (le-tr, le-refl, ndL, ndR, up)

  nothing : le (tr 40) (tr 40)
  nothing = grw (le-tr, le-refl, ndL, ndR, down)

mod _ (R : (A : Type 0) → A → A → Type 0)
    (r-refl : (A : Type 0) (x : A) → R A x x)
    (r-tr : (A : Type 0) (x y z : A) → R A x y → R A y z → R A x z)
    (only-trees : (x y : Box Tr) → R (Box Tr) x y → R (Box (Box Tr)) (box x) (box y))
    (h : R (Box U) (box u) (box u)) where

  of-another-type : R (Box (Box U)) (box (box u)) (box (box u))
  of-another-type = grw (r-tr, r-refl, only-trees, h)
";
    with(src, |c| {
        admitted(c, &["the-first"]);
        refused(c, "nothing", EK::RewriteNoOccurrence, "rewrites nothing");
        refused(
            c,
            "of-another-type",
            EK::RewriteNoOccurrence,
            "is not of the argument's type",
        );
    });
}

/// With no last argument, what is left of the goal is closed by a listed reflexivity, or the call is refused.
#[test]
fn with_no_last_argument() {
    let src = format!(
        "{PRE}
  closes : d ∗ a ⊢ d ∗ c
  closes = grw (via, id⊢, monoL, monoR, ab, bc)

  among-others : Pr → d ∗ a ⊢ d ∗ b
  among-others x = (grw (via, id⊢, monoL, monoR, ab))

  stops-short : d ∗ a ⊢ d ∗ c
  stops-short = grw (via, id⊢, monoL, monoR, ab)

  no-reflexivity : d ∗ a ⊢ d ∗ b
  no-reflexivity = grw (via, monoL, monoR, ab)
"
    );
    with(&src, |c| {
        admitted(c, &["closes", "among-others"]);
        for n in ["stops-short", "no-reflexivity"] {
            let (s, k, m) = verdict(c, n);
            assert_eq!((s, k), (Status::Rejected, Some(EK::TacticRefused)), "{m}");
            assert!(m.contains("which no reflexivity of the list proves"), "{m}");
        }
    });
}

/// A premise counts as a part only if both its sides are arguments of the lemma's own.
/// One whose side is built from an argument that the match leaves open is a side condition, and is not walked.
#[test]
fn a_premise_over_an_open_argument_is_no_part() {
    let src = format!(
        "{PRE}
  odd : ((P Q X : Pr) → ent P Q → ent (sep X X) Q → ent (upd P) (upd Q)) → upd a ⊢ upd b
  odd strange = grw (via, id⊢, strange, ab)
"
    );
    with(&src, |c| {
        let (s, k, m) = verdict(c, "odd");
        assert_eq!(
            (s, k),
            (Status::Rejected, Some(EK::RewriteNoOccurrence)),
            "{m}"
        );
    });
}

fn refused(c: &Checked, n: &str, kind: EK, says: &str) {
    let (s, k, m) = verdict(c, n);
    assert_eq!((s, k), (Status::Rejected, Some(kind)), "{n}: {m}");
    assert!(m.contains(says), "{n}: {says:?} in {m:?}");
}

/// An argument may be proposed a value of another type, as with two function types or a λ.
/// Such a value is refused, and antt does not panic.
#[test]
fn what_the_matcher_proposes_is_held_to_its_type() {
    let src = "data A : Type 0 where
  a0 : A

mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0)
    (via : (P Q R : Pr) → ent P Q → ent Q R → ent P R)
    (pk : (T : Type 0) → T → Pr)
    (h : (f : A → Pr) → ent (pk (A → Pr) f) (f a0))
    (c d : Pr) (k : ent d c) where

  x : ent (pk ((Pr → Pr) → Pr) (λ g. g d)) c
  x = grw (via, h) k
";
    with(src, |c| {
        refused(c, "x", EK::RewriteNoOccurrence, "rewrites nothing")
    });
}

/// A congruence with an argument that the match leaves open, and that is no premise, does not fit: no part is walked under a
/// binder whose type holds it. One that the place shows under a binder is found.
#[test]
fn no_part_is_walked_under_an_open_argument() {
    let src = "mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0)
    (via : (P Q R : Pr) → ent P Q → ent Q R → ent P R)
    (A₀ B : Type 0) (a0 : A₀)
    (ex : (X : Type 0) → (X → Pr) → Pr)
    (exfun-mono : (A : Type 0) (K K' : (A → B) → Pr) → ((f : A → B) → ent (K f) (K' f))
        → ent (ex (A → B) K) (ex (A → B) K'))
    (Q : B → Pr) (later : Pr → Pr)
    (h : (P : Pr) → ent (later P) P)
    (c : Pr) where

  x : ent (ex (A₀ → B) (λ f. Q (f a0))) c → ent (ex (A₀ → B) (λ f. later (Q (f a0)))) c
  x k = grw (via, exfun-mono, h) k

  y : ((A : Type 0) (g : (A → B) → A₀ → B) (K K' : (A → B) → Pr) → ((f : A → B) → ent (K f) (K' f))
        → ent (ex (A₀ → B) (λ f. K (λ _. f a0))) (ex (A₀ → B) (λ f. K' (λ _. f a0))))
    → ent (ex (A₀ → B) (λ f. Q (f a0))) c → ent (ex (A₀ → B) (λ f. later (Q (f a0)))) c
  y mono k = grw (via, mono, h) k
";
    with(src, |c| {
        assert_eq!(verdict(c, "x").0, Status::Admitted);
        refused(c, "y", EK::RewriteNoOccurrence, "rewrites nothing")
    });
}

/// Lemmas declared in the call's own `mod _` block and named bare, over a relation and connectives that are abstract; one of
/// them is used under a binder.
#[test]
fn declared_lemmas_of_the_calls_own_block() {
    let src = "mod _ (Pr : Type 0) (le : Pr → Pr → Type 0) (star : Pr → Pr → Pr) (some : (A : Type 0) → (A → Pr) → Pr)
    (le-refl : (P : Pr) → le P P) (le-trans : (P Q R : Pr) → le P Q → le Q R → le P R)
    (star-l : (P P' Q : Pr) → le P P' → le (star P Q) (star P' Q))
    (some-le : (A : Type 0) (K K' : A → Pr) → ((x : A) → le (K x) (K' x)) → le (some A K) (some A K')) where

  infix 26 ◌⊢◌
  infixr 35 ◌∗◌
  ◌⊢◌ : Pr → Pr → Type 0
  P ⊢ Q = le P Q

  ◌∗◌ : Pr → Pr → Pr
  P ∗ Q = star P Q

  ex : (A : Type 0) → (A → Pr) → Pr
  ex A K = some A K

  id⊢ : (P : Pr) → P ⊢ P
  unfolding ◌⊢◌
  id⊢ P = le-refl P

  via : (P Q R : Pr) → P ⊢ Q → Q ⊢ R → P ⊢ R
  unfolding ◌⊢◌
  via P Q R h k = le-trans P Q R h k

  monoL : (P P' Q : Pr) → P ⊢ P' → P ∗ Q ⊢ P' ∗ Q
  unfolding ◌⊢◌ ◌∗◌
  monoL P P' Q h = star-l P P' Q h

  ex-mono : (A : Type 0) (K K' : A → Pr) → ((x : A) → K x ⊢ K' x) → ex A K ⊢ ex A K'
  unfolding ◌⊢◌ ex
  ex-mono A K K' h = some-le A K K' h

  ruleset table = (via, id⊢, monoL, ex-mono)

  sealed : (a b d : Pr) → a ⊢ b → a ∗ d ⊢ b ∗ d
  sealed a b d h = grw (table, h)

  sealed-under : (A : Type 0) (F G : A → Pr) (d : Pr) → ((x : A) → F x ⊢ G x) → ex A (λ x. F x ∗ d) ⊢ ex A (λ x. G x ∗ d)
  sealed-under A F G d h = grw (table, h)
";
    with(src, |c| admitted(c, &["sealed", "sealed-under"]));
}

/// Under a binder too a part is walked once. And a congruence whose side unfolds to its bare argument has the place itself for a
/// part, which is not entered.
#[test]
fn the_walk_ends() {
    let chain = "x ∗ ".repeat(40) + "x";
    let src = format!(
        "{PRE}
  long-under : ex Pr (λ x. {chain}) ⊢ ex Pr (λ x. {chain})
  long-under = grw (via, id⊢, monoL, monoR, mono∗, ex-mono, ab)

  abbrev wrap : Pr → Pr
  wrap P = P

  loops : ((P Q : Pr) → P ⊢ Q → wrap P ⊢ wrap Q) → a ∗ d ⊢ b ∗ d
  loops wrap-mono = grw (via, id⊢, wrap-mono, monoL, ab)
"
    );
    with(&src, |c| {
        refused(c, "long-under", EK::RewriteNoOccurrence, "rewrites nothing");
        admitted(c, &["loops"]);
    });
}

/// Variance under a binder, and turned round twice. Which of two instances is taken goes by the list's order of congruences.
#[test]
fn more_of_variance_and_order() {
    let src = format!(
        "{PRE}
  contra-under : ex Pr (λ x. wand b x) ⊢ ex Pr (λ x. wand a x)
  contra-under = grw (via, id⊢, wand-mono, ex-mono, ← ab)

  twice-round : wand (wand a d) d ⊢ wand (wand b d) d
  twice-round = grw (via, id⊢, wand-mono, ab)

  left-first : a ∗ a ⊢ b ∗ a
  left-first = grw (via, id⊢, monoL, monoR, ab)

  right-first : a ∗ a ⊢ a ∗ b
  right-first = grw (via, id⊢, monoR, monoL, ab)
"
    );
    with(&src, |c| {
        admitted(
            c,
            &["contra-under", "twice-round", "left-first", "right-first"],
        );
    });
}

/// What more is refused, and what it is told.
#[test]
fn more_refusals() {
    let src = format!(
        "{PRE}
  ignore : {{Q : Pr}} → a ∗ d ⊢ Q → Pr
  ignore h = a

  closes-open : Pr
  closes-open = ignore (grw (via, id⊢, monoL, monoR, ab))

  other-way : b ∗ d ⊢ a ∗ d
  other-way = grw (via, id⊢, monoL, monoR, ← ab)

  left-open : ((X : Pr) → a ⊢ X ∗ a) → a ⊢ d ∗ a
  left-open h = grw (via, id⊢, h)

  no-relation : Pr → Pr
  no-relation = grw (via, ab) (id⊢ a)

  under-its-own : ((G : Pr → Pr) (P Q : Pr) → P ⊢ Q → G P ⊢ G Q) → upd a ⊢ upd b
  under-its-own any = grw (via, id⊢, any, ab)

  another-relation : (bi : Pr → Pr → Type 0) → bi a b → a ⊢ b
  another-relation bi h = grw (via, id⊢, h)
"
    );
    with(&src, |c| {
        refused(
            c,
            "closes-open",
            EK::RewriteUndetermined,
            "what is left of the goal after the last rule",
        );
        refused(
            c,
            "other-way",
            EK::RewriteNoOccurrence,
            "only a lemma that runs the other way would be sound",
        );
        refused(
            c,
            "left-open",
            EK::RewriteNoOccurrence,
            "does not show all of the rule's arguments",
        );
        refused(
            c,
            "no-relation",
            EK::TacticRefused,
            "no transitivity of the list fits the goal",
        );
        refused(
            c,
            "under-its-own",
            EK::TacticRefused,
            "an argument applied or eliminated fits no place",
        );
        refused(
            c,
            "another-relation",
            EK::RewriteNoOccurrence,
            "rewrites nothing",
        );
    });
}

/// At a whole side of the goal a rule that takes no argument is used when it equals the side by computation.
#[test]
fn a_whole_side_by_conversion() {
    let src = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0) (sep : Pr → Pr → Pr) (emp : Pr)
    (via : (P Q R : Pr) → ent P Q → ent Q R → ent P R) (a c : Pr) where

  abbrev copies : ℕ → Pr
  copies zero = emp
  copies (suc n) = sep a (copies n)

  abbrev pick : ℕ → Pr → Pr → Pr
  pick zero P Q = P
  pick (suc n) P Q = Q

  x : ent (pick (suc zero) c (copies (suc zero))) c → ent (sep a emp) c
  x h = grw (via, h) (via c c c (via c c c ?p ?q) ?r)
";
    // (only that the rule is found: what is left is holes)
    with(src, |c| {
        let (_, k, m) = verdict(c, "x");
        assert_ne!(k, Some(EK::RewriteNoOccurrence), "{m}");
    });
}

/// A congruence may carry a proof under an operation that is a field of an argument of its own.
#[test]
fn under_a_field_of_a_law_record() {
    let src = "record Mag (A : Type 0) : Type 0 where
  op : A → A → A

mod _ (A : Type 0) (le : A → A → Type 0) (M : Mag A)
    (le-refl : (x : A) → le x x) (le-trans : (x y z : A) → le x y → le y z → le x z)
    (op-le : (N : Mag A) (x y z : A) → le x y → le (N.op x z) (N.op y z))
    (a b c : A) (ab : le a b) where

  x : le (M.op a c) (M.op b c)
  x = grw (le-trans, le-refl, op-le, ab)
";
    with(src, |c| admitted(c, &["x"]));
}

/// An entry stands at the head of an application: a constructor by itself is refused.
#[test]
fn a_constructor_is_no_entry() {
    let src = "data Pr : Type 0 where
  atom : Pr

data ent : Pr → Pr → Type 0 where
  same : (P : Pr) → ent P P
  then : (P Q R : Pr) → ent P Q → ent Q R → ent P R

x : (a b : Pr) → ent a b → ent a b
x a b h = grw (then, h) (same b)
";
    with(src, |c| {
        refused(c, "x", EK::TacticRefused, "Declare a lemma for it")
    });
}

/// A written entry may have implicit arguments, which its own elaboration settles.
#[test]
fn an_entry_with_implicit_arguments() {
    let src = format!(
        "{PRE}
  pass : {{P Q : Pr}} → P ⊢ Q → P ⊢ Q
  pass h = h

  solved : d ∗ a ⊢ d ∗ c
  solved = grw (via, id⊢, monoL, monoR, pass ab, pass bc)
"
    );
    with(&src, |c| admitted(c, &["solved"]));
}

/// A relation may have sides of two types. What a place becomes must be of the place's type:
/// here `d0.fst` would be a projection from no record.
#[test]
fn what_a_place_becomes_is_held_to_its_type() {
    let src = "record Two (A : Type 0) : Type 0 where
  fst : A
  snd : A

data D : Type 0 where
  d0 : D

mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0)
    (via : (P Q R : Pr) → ent P Q → ent Q R → ent P R)
    (le : Two Pr → Two Pr → Type 0) (het : Two Pr → D → Type 0)
    (fst-mono : (p q : Two Pr) → le p q → ent p.fst q.fst)
    (t0 : Two Pr) (h : het t0 d0) (c : Pr) (k : ent t0.fst c) where

  x : ent t0.fst c
  x = grw (via, fst-mono, h) k
";
    with(src, |c| {
        refused(c, "x", EK::RewriteNoOccurrence, "rewrites nothing")
    });
}

/// A side that is a constructor applied is rewritten like any other.
#[test]
fn a_side_that_is_a_constructor_applied() {
    let src = "data N : Type 0 where
  z : N
  s : N → N

mod _ (le : N → N → Type 0) (tr : (a b c : N) → le a b → le b c → le a c)
    (s-le : (a b : N) → le a b → le (s a) (s b))
    (h : le (s z) z) (k : le z z) (k' : le (s z) z) where

  x : le (s z) z
  x = grw (tr, h) k

  y : le (s (s z)) z
  y = grw (tr, s-le, h) k'
";
    with(src, |c| admitted(c, &["x", "y"]));
}

/// Guards against a panic. `P'' : F P'` has a type that depends on what the first part becomes.
/// The congruence is not used there, and antt does not panic.
#[test]
fn an_argument_whose_type_depends_on_what_a_part_becomes() {
    let src = "data N : Type 0 where
  n0 : N

data Pr : Type 0 where
  pa : Pr
  pb : Pr
  wrapL : Pr → Pr

data ent : Pr → Pr → Type 0 where
  ax : (x y : Pr) → ent x y

abbrev F : Pr → Type 0
F pa = Pr
F pb = N → Pr
F (wrapL p) = Pr

abbrev g : (X : Pr) → F X → Pr
g pa y = y
g pb y = y n0
g (wrapL p) y = y

abbrev R2 : (X : Pr) → F X → Type 0
R2 pa y = ent y y
R2 pb y = ent (y n0) (y n0)
R2 (wrapL p) y = ent y y

via : (P Q R : Pr) → ent P Q → ent Q R → ent P R
via P Q R p q = ax P R

C : (P P' : Pr) (P'' : F P') → ent P P' → R2 P' P'' → ent (wrapL P) (g P' P'')
C P P' P'' p q = ax (wrapL P) (g P' P'')

h : ent pa pb
h = ax pa pb

x : ent (wrapL pa) pa
x = grw (via, C, h) (ax pa pa)
";
    with(src, |c| {
        refused(
            c,
            "x",
            EK::RewriteNoOccurrence,
            "does not show its argument `P''`",
        )
    });
}

/// Two congruences may go under one binder. The steps must not double with each level.
#[test]
fn two_congruences_under_one_binder() {
    let nested = (0..24).fold("d".to_string(), |body, n| format!("ex Pr (λ x{n}. {body})"));
    let src = format!(
        "{PRE}
  deep : ((A : Type 0) (K K' : A → Pr) → ((x : A) → ent (K x) (K' x)) → ent (ex A K) (ex A K')) → {nested} ⊢ {nested}
  deep ex-mono2 = grw (via, id⊢, ex-mono, ex-mono2, ab)
"
    );
    with(&src, |c| {
        refused(c, "deep", EK::RewriteNoOccurrence, "rewrites nothing")
    });
}

/// So too where the innermost body holds a Π type or a record value.
#[test]
fn two_congruences_under_one_binder_over_what_is_told_by_its_node() {
    let nested = |core: &str| {
        (0..20).fold(core.to_string(), |body, n| {
            format!("ex Pr (λ x{n}. {body})")
        })
    };
    let (pi, rec) = (
        nested("g ((y : Pr) → Pr)"),
        nested("gr (record { fst = x0; snd = d })"),
    );
    let src = format!(
        "record Tw (A : Type 0) : Type 0 where
  fst : A
  snd : A

{PRE}
  over-a-type : (g : Type 0 → Pr)
    → ((A : Type 0) (K K' : A → Pr) → ((x : A) → ent (K x) (K' x)) → ent (ex A K) (ex A K')) → {pi} ⊢ {pi}
  over-a-type g ex-mono2 = grw (via, id⊢, ex-mono, ex-mono2, ab)

  over-a-record : (gr : Tw Pr → Pr)
    → ((A : Type 0) (K K' : A → Pr) → ((x : A) → ent (K x) (K' x)) → ent (ex A K) (ex A K')) → {rec} ⊢ {rec}
  over-a-record gr ex-mono2 = grw (via, id⊢, ex-mono, ex-mono2, ab)
"
    );
    with(&src, |c| {
        refused(
            c,
            "over-a-type",
            EK::RewriteNoOccurrence,
            "rewrites nothing",
        );
        refused(
            c,
            "over-a-record",
            EK::RewriteNoOccurrence,
            "rewrites nothing",
        );
    });
}

/// `box u0` does not show the `A` of `box-mono`. It is found in the statement wanted there, `Rel (Box U) …`,
/// against the conclusion's `Rel (Box A) …`; so are a level, and a rule's parameter.
#[test]
fn a_parameter_that_only_the_relation_shows() {
    let src = "data U : Type 0 where
  u0 : U
  u1 : U

data Rel {ℓ} (A : Type ℓ) : A → A → Type ℓ where
  rax : (x y : A) → Rel A x y

data Box {ℓ} (A : Type ℓ) : Type ℓ where
  box : A → Box A

tr {ℓ} : (A : Type ℓ) (x y z : A) → Rel A x y → Rel A y z → Rel A x z
tr A x y z p q = rax x z

rf {ℓ} : (A : Type ℓ) (x : A) → Rel A x x
rf A x = rax x x

box-mono {ℓ} : (A : Type ℓ) (x y : A) → Rel A x y → Rel (Box A) (box x) (box y)
box-mono A x y p = rax (box x) (box y)

h : Rel U u0 u1
h = rax u0 u1

a-constructor : Rel (Box U) (box u0) (box u1)
a-constructor = grw (tr, rf, box-mono, h)

two-deep : (w : U) → Rel U w u1 → Rel (Box (Box U)) (box (box w)) (box (box u1))
two-deep w hw = grw (tr, rf, box-mono, hw)

deep-constructor : Rel (Box (Box U)) (box (box u0)) (box (box u1))
deep-constructor = grw (tr, rf, box-mono, h)

data Fn {ℓ} (A : Type ℓ) : Type ℓ where
  fn : (U → A) → Fn A

fn-mono {ℓ} : (A : Type ℓ) (f g : U → A) → ((z : U) → Rel A (f z) (g z)) → Rel (Fn A) (fn f) (fn g)
fn-mono A f g p = rax (fn f) (fn g)

under-binders : Rel (Fn (Box U)) (fn (λ z. box u0)) (fn (λ z. box u1))
under-binders = grw (tr, rf, fn-mono, box-mono, h)

a-function : Rel (Box (U → U)) (box (λ z. u0)) (box (λ z. u0))
a-function = grw (tr, rf, box-mono, h)

swap {ℓ} : (A : Type ℓ) (x : A) → Rel (Box (Box A)) (box (box x)) (box (box x))
swap A x = rax (box (box x)) (box (box x))

a-rule : Rel (Box (Box U)) (box (box u0)) (box (box u0))
a-rule = grw (tr, rf, swap)
";
    with(src, |c| {
        admitted(
            c,
            &[
                "a-constructor",
                "two-deep",
                "deep-constructor",
                "under-binders",
                "a-rule",
            ],
        );
        // (nothing to rewrite under the λ: but the congruence is used, and goes into the place)
        refused(c, "a-function", EK::RewriteNoOccurrence, "rewrites nothing");
        assert!(!verdict(c, "a-function").2.contains("does not show"));
    });
}

/// The statement wanted shows such a parameter also where a projection stands before the two sides, `(ord (Box A)).le …`;
/// a level also where it stands only among the level arguments of the relation's own name;
/// and either also where only a later stage of unfolding shows it (`W T p q` stands for `Rel (T u0) p q`);
/// or where no stage shows it but under a λ (`W2` is declared, and unfolds to nothing).
#[test]
fn a_parameter_that_the_relation_shows_less_plainly() {
    let src = "data U : Type 0 where
  u0 : U
  u1 : U
  s : U → U

data Box (A : Type 0) : Type 0 where
  box : A → Box A

record Preorder (A : Type 0) : Type 1 where
  le : A → A → Type 0

mod _ (ord : (A : Type 0) → Preorder A)
    (tr : (A : Type 0) (x y z : A) → (ord A).le x y → (ord A).le y z → (ord A).le x z)
    (rf : (A : Type 0) (x : A) → (ord A).le x x)
    (box-mono : (A : Type 0) (x y : A) → (ord A).le x y → (ord (Box A)).le (box x) (box y))
    (h : (ord U).le u0 u1) where

  under-a-projection : (ord (Box U)).le (box u0) (box u1)
  under-a-projection = grw (tr, rf, box-mono, h)

data R {κ} : U → U → Type κ where
  rr : (x y : U) → R x y

r-tr {κ} : (x y z : U) → R {κ} x y → R {κ} y z → R {κ} x z
r-tr x y z p q = rr x z

r-rf {κ} : (x : U) → R {κ} x x
r-rf x = rr x x

s-mono {κ} : (x y : U) → R {κ} x y → R {κ} (s x) (s y)
s-mono x y p = rr (s x) (s y)

a-level : R {0} u0 u1 → R {0} (s u0) (s u1)
a-level h = grw (r-tr, r-rf, s-mono, h)

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

abbrev W : (T : U → Type 0) → T u0 → T u0 → Type 0
W T p q = Rel (T u0) p q

w-tr : (T : U → Type 0) (x y z : T u0) → W T x y → W T y z → W T x z
w-tr T x y z p q = rax x z

w-rf : (T : U → Type 0) (x : T u0) → W T x x
w-rf T x = rax x x

w-mono : (A : Type 0) (x y : A) → Rel A x y → W (λ z. Box A) (box x) (box y)
w-mono A x y p = rax (box x) (box y)

at-a-later-stage : Rel U u0 u1 → W (λ z. Box U) (box u0) (box u1)
at-a-later-stage h = grw (w-tr, w-rf, w-mono, h)

data W2 (T : U → Type 0) : T u0 → T u0 → Type 0 where
  wax : (p q : T u0) → W2 T p q

w2-tr : (T : U → Type 0) (x y z : T u0) → W2 T x y → W2 T y z → W2 T x z
w2-tr T x y z p q = wax x z

w2-rf : (T : U → Type 0) (x : T u0) → W2 T x x
w2-rf T x = wax x x

w2-mono : (A : Type 0) (x y : A) → Rel A x y → W2 (λ z. Box A) (box x) (box y)
w2-mono A x y p = wax (box x) (box y)

only-under-a-binder : Rel U u0 u1 → W2 (λ z. Box U) (box u0) (box u1)
only-under-a-binder h = grw (w2-tr, w2-rf, w2-mono, h)
";
    with(src, |c| {
        admitted(
            c,
            &[
                "under-a-projection",
                "a-level",
                "at-a-later-stage",
                "only-under-a-binder",
            ],
        )
    });
}

/// A congruence whose side fits, and that has an argument which neither the side nor the relation shows, is named as that, and the
/// place is not said to be one that no congruence goes into.
#[test]
fn a_parameter_that_nothing_shows() {
    let src = "data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data Box (A : Type 0) : Type 0 where
  box : A → Box A

tr : (A : Type 0) (x y z : A) → Rel A x y → Rel A y z → Rel A x z
tr A x y z p q = rax x z

rf : (A : Type 0) (x : A) → Rel A x x
rf A x = rax x x

odd-mono : (B : Type 0) (f : B → B) (x y : U) → Rel U x y → Rel (Box U) (box x) (box y)
odd-mono B f x y p = rax (box x) (box y)

h : Rel U u0 u1
h = rax u0 u1

bare : Rel (Box U) (box u0) (box u1)
bare = grw (tr, rf, odd-mono, h)

written : Rel (Box U) (box u0) (box u1)
written = grw (tr, rf, odd-mono U (λ z. z), h)
";
    with(src, |c| {
        refused(
            c,
            "bare",
            EK::RewriteNoOccurrence,
            "fits `box u0`, but does not show its argument `B`, so `grw` did not look inside",
        );
        assert!(
            !verdict(c, "bare")
                .2
                .contains("No listed congruence goes into")
        );
        admitted(c, &["written"]);
    });
}

/// A goal that is only an unknown has no sides to speak of.
#[test]
fn a_goal_that_is_only_an_unknown() {
    let src = format!(
        "{PRE}
  ignore-all : {{T : Type 0}} → T → Pr
  ignore-all x = a

  no-goal : Pr
  no-goal = ignore-all (grw (via, ab) (id⊢ b))
"
    );
    with(&src, |c| {
        refused(
            c,
            "no-goal",
            EK::RewriteUndetermined,
            "none fits the goal as far as it is determined",
        )
    });
}

/// The first congruence may find an instance and then be unable to use it, its premise being of another relation. The second reaches
/// the same part, and the steps must not double with each level, under binders or not.
#[test]
fn a_part_that_the_first_congruence_cannot_use() {
    let nested = |core: &str| (0..20).fold(core.to_string(), |b, n| format!("ex Pr (λ x{n}. {b})"));
    let lefts = |core: &str| (0..20).fold(core.to_string(), |b, _| format!("sep ({b}) d"));
    let src = format!(
        "{PRE}
  deep-eqv : (eqv : Pr → Pr → Type 0)
    → ((A : Type 0) (K K' : A → Pr) → ((x : A) → eqv (K x) (K' x)) → ent (ex A K) (ex A K'))
    → {} ⊢ {}
  deep-eqv eqv ex-eqv = grw (via, id⊢, ex-eqv, ex-mono, ab)

  left-eqv : (eqv : Pr → Pr → Type 0) → ((P P' Q : Pr) → eqv P P' → ent (sep P Q) (sep P' Q))
    → {} ⊢ {}
  left-eqv eqv monoL-eqv = grw (via, id⊢, monoL-eqv, monoL, ab)
",
        nested("a"),
        nested("b"),
        lefts("a"),
        lefts("b")
    );
    with(&src, |c| admitted(c, &["deep-eqv", "left-eqv"]));
}

/// Two congruences reach one part, and each has a premise `q` that nothing proves, which the part's type names and drops.
/// The part is paid for once.
#[test]
fn a_part_whose_type_names_a_premise_that_is_still_open() {
    let src = format!(
        "{PRE}
  abbrev Keep : (T : Type 0) → T → Type 0 → Type 0
  Keep T q X = X

  twice : (T : Type 0)
    → ((q : T) (P P' : Keep T q Pr) (Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q))
    → ((q : T) (P P' : Keep T q Pr) (Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q))
    → a ∗ d ⊢ b ∗ d
  twice T first second = grw (via, id⊢, first, second, monoL, ab)
"
    );
    with(&src, |c| admitted(c, &["twice"]));
}

/// One place may stand at two types in one context, as a constructor with no field in a data type with a parameter does.
/// A place in which nothing was found at the first type is walked at the second.
#[test]
fn one_node_at_two_types() {
    let src = "data Maybe (A : Type 0) : Type 0 where
  nothing : Maybe A
  just : A → Maybe A

data Two (X Y : Type 0) : Type 0 where
  two : X → Y → Two X Y

infix 4 ◌≡◌
abbrev ◌≡◌ {ℓ} : {A : Type ℓ} → A → A → Type ℓ
◌≡◌ {A = A} a b = (i : 𝕀) → A [ i = 0 ↦ a | i = 1 ↦ b ]

mod _ (A B : Type 0) (p : A ≡ B) (b0 : B)
    (R : (X : Type 0) → X → X → Type 0)
    (tr : (X : Type 0) (x y z : X) → R X x y → R X y z → R X x z)
    (rf : (X : Type 0) (x : X) → R X x x)
    (two-mono1 : (x x' : Maybe A) (y : Maybe B) → R (Maybe A) x x' → R (Two (Maybe A) (Maybe B)) (two x y) (two x' y))
    (two-mono2 : (x : Maybe A) (y y' : Maybe B) → R (Maybe B) y y' → R (Two (Maybe A) (Maybe B)) (two x y) (two x y'))
    (h : R (Maybe B) nothing (just b0)) where

  abbrev dup : Maybe A → Two (Maybe A) (Maybe B)
  dup x = two x (coe 0 1 (i. Maybe (p i)) x)

  at-the-second : R (Two (Maybe A) (Maybe B)) (dup nothing) (two nothing (just b0))
  at-the-second = grw (tr, rf, two-mono1, two-mono2, h)
";
    with(src, |c| admitted(c, &["at-the-second"]));
}

/// `A × A` may fit two different types, so that a rule's variable is met again at a value of another type.
/// This text must not make antt panic, through `rw` and `simp` as well.
#[test]
fn a_variable_met_again_at_another_type() {
    let src = "data D : Type 0 where
  d0 : D

record Rr : Type 0 where
  fld : D

mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0)
    (via : (P Q R : Pr) → ent P Q → ent Q R → ent P R)
    (two : (S : Type 0) → S → (T : Type 0) → T → Pr)
    (h : (A : Type 0) (x : A × A) → ent (two (A × A) x (A × A) x) (two (A × A) x (A × A) x))
    (c : Pr) (p : Rr × Rr) (k : ent (two (Rr × Rr) p (Rr × Rr) p) c) where

  x : ent (two (Rr × Rr) p (D × D) (d0 , d0)) c
  x = grw (via, h) k
";
    with(src, |c| {
        refused(c, "x", EK::RewriteNoOccurrence, "rewrites nothing")
    });
}

/// `flip-mono` gives a place back as its own part with the direction turned. What was not found in
/// `conj d a` on a way that led back to it says nothing of another way: where `sep-conj` asks for it forward, it is rewritten.
#[test]
fn an_answer_that_leans_on_the_way_is_not_remembered() {
    let src = format!(
        "{PRE}
  abbrev flip : Pr → Pr
  flip P = P

  lost : ((P Q : Pr) → Q ⊢ P → flip P ⊢ flip Q) → (conj : Pr → Pr → Pr)
    → ((P Q Q' : Pr) → Q ⊢ Q' → P ∗ Q ⊢ conj P Q') → conj d (d ∗ b) ⊢ d → d ∗ conj d a ⊢ d
  lost flip-mono conj sep-conj k = grw (via, flip-mono, sep-conj, mono∗, ab) k

  moved : ((P Q : Pr) → Q ⊢ P → flip P ⊢ flip Q) → (conj : Pr → Pr → Pr)
    → ((P Q Q' : Pr) → Q ⊢ Q' → P ∗ Q ⊢ conj P Q') → conj d (d ∗ b) ⊢ a → d ∗ conj d a ⊢ a
  moved flip-mono conj sep-conj k = grw (via, flip-mono, sep-conj, mono∗, ab) k

  moved-as-it-was : ((P Q : Pr) → Q ⊢ P → flip P ⊢ flip Q) → (conj : Pr → Pr → Pr)
    → ((P Q Q' : Pr) → Q ⊢ Q' → P ∗ Q ⊢ conj P Q') → d ∗ conj d a ⊢ b → d ∗ conj d a ⊢ a
  moved-as-it-was flip-mono conj sep-conj k = grw (via, flip-mono, sep-conj, mono∗, ab) k

  round : ((P Q : Pr) → Q ⊢ P → flip P ⊢ flip Q) → (a ∗ d) ∗ (a ∗ d) ⊢ (b ∗ d) ∗ (a ∗ d)
  round flip-mono = grw (via, id⊢, flip-mono, monoL, monoR, ab)

  round-nothing : ((P Q : Pr) → Q ⊢ P → flip P ⊢ flip Q) → (d ∗ d) ∗ (d ∗ d) ⊢ (d ∗ d) ∗ (d ∗ d)
  round-nothing flip-mono = grw (via, id⊢, flip-mono, monoL, monoR, ab)
"
    );
    with(&src, |c| {
        admitted(c, &["lost", "moved", "round"]);
        // (a last argument written for the right side's rewriting, which was accepted until then)
        assert_eq!(verdict(c, "moved-as-it-was").1, Some(EK::TypeMismatch));
        refused(
            c,
            "round-nothing",
            EK::RewriteNoOccurrence,
            "rewrites nothing",
        );
    });
}

/// The same where the relation is a parameter of the module, and the congruence a hypothesis.
#[test]
fn a_parameter_that_only_a_relation_variable_shows() {
    let src = "data U : Type 0 where
  u0 : U
  u1 : U

data Box (A : Type 0) : Type 0 where
  box : A → Box A

mod _ (R : (X : Type 0) → X → X → Type 0)
    (tr : (X : Type 0) (x y z : X) → R X x y → R X y z → R X x z)
    (rf : (X : Type 0) (x : X) → R X x x)
    (bm : (X : Type 0) (x y : X) → R X x y → R (Box X) (box x) (box y))
    (h : R U u0 u1) where

  x : R (Box U) (box u0) (box u1)
  x = grw (tr, rf, bm, h)
";
    with(src, |c| admitted(c, &["x"]));
}

/// One place may be reached under two relations. `two-by-s`
/// reaches `box u0` wanting `S (Box U) …`, where `box-mono`, which is for `R`, reads that and does not fit: nothing is found. `two-by-r` then
/// reaches the same place wanting `R (Box U) …`: it is walked again, and rewritten.
#[test]
fn an_answer_that_read_what_was_wanted_serves_only_there() {
    let src = "data U : Type 0 where
  u0 : U
  u1 : U

data R {ℓ} (A : Type ℓ) : A → A → Type ℓ where
  rax : (x y : A) → R A x y

data S {ℓ} (A : Type ℓ) : A → A → Type ℓ where
  sax : (x y : A) → S A x y

data Box {ℓ} (A : Type ℓ) : Type ℓ where
  box : A → Box A

data Two : Type 0 where
  two : Box U → Box U → Two

tr {ℓ} : (A : Type ℓ) (x y z : A) → R A x y → R A y z → R A x z
tr A x y z p q = rax x z

rf {ℓ} : (A : Type ℓ) (x : A) → R A x x
rf A x = rax x x

box-mono {ℓ} : (A : Type ℓ) (x y : A) → R A x y → R (Box A) (box x) (box y)
box-mono A x y p = rax (box x) (box y)

two-by-s : (a a' b : Box U) → S (Box U) a a' → R Two (two a b) (two a' b)
two-by-s a a' b p = rax (two a b) (two a' b)

two-by-r : (a a' b : Box U) → R (Box U) a a' → R Two (two a b) (two a' b)
two-by-r a a' b p = rax (two a b) (two a' b)

h : R U u0 u1
h = rax u0 u1

flag : R Two (two (box u0) (box u0)) (two (box u1) (box u0))
flag = grw (tr, rf, box-mono, two-by-s, two-by-r, h)
";
    with(src, |c| admitted(c, &["flag"]));
}

/// A side is not walked while the statement wanted of it holds an unknown in an argument of the relation's.
#[test]
fn an_unknown_among_the_relations_arguments() {
    let src = "data U : Type 0 where
  u0 : U
  u1 : U

data N : Type 0 where
  n0 : N

data R2 (n : N) (A : Type 0) : A → A → Type 0 where
  r2 : (x y : A) → R2 n A x y

data Box (A : Type 0) : Type 0 where
  box : A → Box A

tr2 : (n : N) (A : Type 0) (x y z : A) → R2 n A x y → R2 n A y z → R2 n A x z
tr2 n A x y z p q = r2 x z

box-mono2 : (n : N) (A : Type 0) (x y : A) → R2 n A x y → R2 n (Box A) (box x) (box y)
box-mono2 n A x y p = r2 (box x) (box y)

h2 : (n : N) → R2 n U u0 u1
h2 n = r2 u0 u1

drop : {n : N} → R2 n (Box U) (box u0) (box u1) → U
drop p = u0

t : U
t = drop (grw (tr2, box-mono2, h2) (r2 (box u1) (box u1)))
";
    with(src, |c| {
        assert_eq!(
            verdict(c, "t").1,
            Some(EK::RewriteUndetermined),
            "{}",
            verdict(c, "t").2
        )
    });
}

/// Where the last argument is refused, a note shows what `grw` has left of the goal.
#[test]
fn a_refusal_of_the_last_argument_comes_with_the_goal_that_is_left() {
    let src = format!(
        "{PRE}
  wrong-end : a ∗ d ⊢ b ∗ d
  wrong-end = grw (via, monoL, monoR, ab) (id⊢ (a ∗ d))
"
    );
    with(&src, |c| {
        assert_eq!(verdict(c, "wrong-end").0, Status::Rejected);
        let d = c
            .decls
            .iter()
            .find(|d| d.name == "wrong-end")
            .expect("a report");
        let left = "`grw` rewrote the goal; its last argument is checked against what is left: `";
        assert!(
            d.notes.iter().any(|(_, m)| m.starts_with(left)),
            "{:?}",
            d.notes
        );
    });
}

/// `sep leaf leaf` doubled `n` times by `let`s: some `n` nodes in memory, and a tree of 2 ^ (n + 1) leaves.
fn doubled(n: usize, leaf: &str) -> String {
    let lets: String = (1..=n)
        .map(|i| {
            let half = match i {
                1 => leaf.to_string(),
                _ => format!("z{}", i - 1),
            };
            format!("let z{i} : Pr = sep {half} {half} in ")
        })
        .collect();
    format!("{lets}sep z{n} z{n}")
}

/// A place too large to write out is told as such, and the rule's refusal stays a refusal.
/// No congruence is listed, so the walk stops at the goal's left side.
#[test]
fn a_place_too_large_to_write_out_is_told_as_such() {
    use crate::elab::forms::grw::Finding;
    use crate::matter::{Matter, NotWritten, ShownTerm};
    let src = format!(
        "data D : Type 0 where
  d : D

Pr : Type 0
Pr = D

mod _ (ent : Pr → Pr → Type 0) (sep : Pr → Pr → Pr)
    (via : (P R Q : Pr) → ent P Q → ent Q R → ent P R)
    (a b c : Pr) (bc : ent b c) (kk : (P : Pr) → ent P c) where

  nothing : ent ({}) c
  nothing = grw (via, bc) (kk _)
",
        doubled(30, "a"),
    );
    with(&src, |c| {
        let (s, k, m) = verdict(c, "nothing");
        assert_eq!(
            (s, k),
            (Status::Rejected, Some(EK::RewriteNoOccurrence)),
            "{m}"
        );
        // (the words that stand for such a place are whole)
        assert!(m.contains(crate::elab::NOT_SHOWN), "{m}");
        let d = (c.decls.iter().find(|d| d.name == "nothing")).expect("a report");
        let by = (d.errors[0].message.matter())
            .and_then(Matter::by_a_tactic)
            .expect("a tactic's own finding");
        let Some(Finding::RuleRewritesNothing { stopped_at, .. }) = by.as_a() else {
            panic!("{by:?}")
        };
        assert!(
            stopped_at.contains(&ShownTerm::NotWritten(NotWritten::TooManySteps)),
            "{stopped_at:?}"
        );
    });
}

/// Three refusals that no other text here draws: an entry whose type cannot be inferred; an entry whose two sides are bare variables;
/// a congruence whose RIGHT side fitted a place.
#[test]
fn an_entry_with_no_type_one_that_fits_all_and_a_congruence_tried_from_the_right() {
    use crate::elab::forms::grw::{Finding, NoKind, WhereItFell};
    use crate::matter::Matter;
    fn found<'c>(c: &'c Checked, name: &str) -> &'c Finding {
        let d = (c.decls.iter().find(|d| d.name == name)).expect("a report");
        (d.errors[0].message.matter())
            .and_then(Matter::by_a_tactic)
            .and_then(|by| by.as_a())
            .expect("a finding of grw's")
    }
    let src = format!(
        "data Bit : Type 0 where\n  zero : Bit\n\n{PRE}
  no-type : a ∗ d ⊢ a ∗ d
  no-type = grw (via, monoL, monoR, zero, ab) (id⊢ (a ∗ d))

  fits-all : ((P Q : Pr) → P ⊢ Q) → a ∗ d ⊢ b ∗ d
  fits-all any = grw (via, monoL, monoR, any, ab) (id⊢ (b ∗ d))
"
    );
    with(&src, |c| {
        refused(
            c,
            "no-type",
            EK::TacticRefused,
            "`grw` cannot use `zero` as it stands: the kernel infers no type for it",
        );
        assert!(matches!(
            found(c, "no-type"),
            Finding::EntryHasNoInferredType { entry } if entry.text() == Some("zero")
        ));
        refused(
            c,
            "fits-all",
            EK::TacticRefused,
            "`grw` cannot use `any`: both its sides are bare variables",
        );
        assert!(matches!(
            found(c, "fits-all"),
            Finding::EntryIsOfNoKind { entry, why: NoKind::FitsEverything } if entry.text() == Some("any")
        ));
    });
    let src = "data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data Box (A : Type 0) : Type 0 where
  box : A → Box A

tr : (A : Type 0) (x y z : A) → Rel A x y → Rel A y z → Rel A x z
tr A x y z p q = rax x z

rf : (A : Type 0) (x : A) → Rel A x x
rf A x = rax x x

odd-mono : (B : Type 0) (f : B → B) (x y : U) → Rel U x y → Rel (Box U) (box x) (box y)
odd-mono B f x y p = rax (box x) (box y)

h : Rel U u0 u1
h = rax u0 u1

right : (w : Box U) → Rel (Box U) w (box u0)
right w = grw (tr, rf, odd-mono, h)
";
    with(src, |c| {
        refused(
            c,
            "right",
            EK::RewriteNoOccurrence,
            "The right side of `odd-mono` fits `box u0`, but does not show its argument `B`",
        );
        let Finding::RuleRewritesNothing {
            unfinished: Some(unfinished),
            and_more_stopped,
            ..
        } = found(c, "right")
        else {
            panic!("{:?}", found(c, "right"))
        };
        assert!(unfinished.back && !and_more_stopped);
        assert_eq!(unfinished.congruence.text(), Some("odd-mono"));
        assert!(
            matches!(&unfinished.fell_at, WhereItFell::ArgumentNotShown { argument } if argument.spelled() == "B"),
            "{unfinished:?}"
        );
        // (No text is known to draw this case: its words are pinned on this finding, with that put in.)
        let mut elsewhere = found(c, "right").clone();
        if let Finding::RuleRewritesNothing {
            unfinished: Some(unfinished),
            ..
        } = &mut elsewhere
        {
            unfinished.fell_at = WhereItFell::Elsewhere;
        }
        let said = crate::tactic::At(crate::span::Span::default())
            .found(elsewhere)
            .message
            .finding();
        assert!(
            said.contains(
                "The right side of `odd-mono` fits `box u0`, but `grw` could not use it there, and did not look inside `box u0`"
            ),
            "{said}"
        );
    });
}

/// What is left of the goal is not determined: the ninth refusal, which holds the elaborator's own. The error still names the unknown, so that such a call can wait.
#[test]
fn what_grw_goes_by_is_not_determined_as_data() {
    use crate::elab::forms::grw::{Finding, Needs};
    use crate::elab::forms::{Failure, failure};
    use crate::matter::{Class, Matter};
    let src = format!(
        "{PRE}
  ignore : {{Q : Pr}} → a ∗ d ⊢ Q → Pr
  ignore h = a

  closes-open : Pr
  closes-open = ignore (grw (via, id⊢, monoL, monoR, ab))
"
    );
    with(&src, |c| {
        let d = (c.decls.iter().find(|d| d.name == "closes-open")).expect("a report");
        let error = &d.errors[0];
        assert!(error.undetermined().is_some(), "{}", error.words());
        let by = (error.message.matter())
            .and_then(Matter::by_a_tactic)
            .expect("a tactic's own finding");
        assert_eq!(
            (by.tactic().map(|t| t.spelled()), by.class()),
            (Some("grw"), Class::NotDeterminedYet)
        );
        let Some(Failure::Grw(Finding::GoesByWhatIsNotDetermined {
            refusal,
            needs: Needs::WhatIsLeft,
        })) = failure(by)
        else {
            panic!("{by:?}")
        };
        assert_eq!(*refusal.kind(), EK::CannotInfer);
    });
}

/// A rule is found at its level parameters, however many it has.
#[test]
fn an_entry_may_have_any_number_of_level_parameters() {
    let each = |of: &dyn Fn(u32) -> String| (0..40).map(of).collect::<Vec<_>>().join(" ");
    let (levels, names) = (each(&|i| format!("l{i}")), each(&|i| format!("A{i}")));
    let (types, at) = (
        each(&|i| format!("(A{i} : Type l{i})")),
        each(&|_| "Pr".into()),
    );
    let src = format!(
        "{PRE}
  tagged {{{levels}}} : {types} → Pr
  tagged {names} = a

  many {{{levels}}} : {types} → tagged {names} ⊢ b
  unfolding tagged
  many {names} = ab

  x : tagged {at} ∗ d ⊢ b ∗ d
  x = grw (via, monoL, monoR, many) (id⊢ (b ∗ d))
"
    );
    with(&src, |c| admitted(c, &["x"]));
}

/// A rule that finds nothing says so, however large the goal would be if it were written out. The refusal stays within the call's count of steps.
/// The refusal names the abstract definition that the search was stuck on, and no definition that stands only in the type of a `let`.
#[test]
fn a_rule_that_finds_nothing_in_a_goal_whose_parts_are_shared_says_so() {
    let src = format!(
        "data D : Type 0 where
  d : D

Pr : Type 0
Pr = D

mod _ (ent : Pr → Pr → Type 0) (sep : Pr → Pr → Pr)
    (via : (P R Q : Pr) → ent P Q → ent Q R → ent P R)
    (monoL : (P P' Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q))
    (monoR : (P Q Q' : Pr) → ent Q Q' → ent (sep P Q) (sep P Q'))
    (a b c : Pr) (bc : ent b c) (kk : (P : Pr) → ent P c) where

  hide : Pr → Pr
  hide x = sep b x

  nothing : ent ({}) c
  nothing = grw (via, monoL, monoR, bc) (kk _)

  hidden : ent ({}) c
  hidden = grw (via, monoL, monoR, bc) (kk _)

  -- the goal of the call comes through a blank that is solved by then
  through-a-blank : ent ({}) c
  through-a-blank = via _ c c (grw (via, monoL, monoR, bc) (kk _)) (kk c)

  data Same (x : Pr) : Pr → Type 0 where
    same : Same x x

  lv {{ℓ}} : Pr
  lv = a

  decided : (v w g : Pr) → ent g c → Same v (lv {{0}}) → Same w b → ent a c
  decided v w g x e1 e2 = kk a

  -- the goal of the call holds a blank that nothing solves
  unsolved : ent a c
  unsolved = let g : Pr = {} in let q : Pr = _ in let h : ent g q = grw (via, monoL, monoR, bc) (kk _) in kk a

  -- so too where the call is an argument of an application
  unsolved-as-an-argument : ent a c
  unsolved-as-an-argument = let g : Pr = {} in let h : ent g c = via g c _ (grw (via, monoL, monoR, bc) (kk _)) (kk _) in kk a

  -- the call is an argument, and its goal is written out a second time
  written-twice : ent ({}) c
  written-twice = via ({}) _ c (grw (via, monoL, monoR, bc) (kk _)) (kk _)

  -- a level and a blank are open in the goal, and what follows the call decides both: the call waits
  waits : ent a c
  waits = let p : Pr = _ in let v : Pr = lv in let z : Pr = sep (sep p a) (sep p a) in let g : Pr = sep (sep v a) (sep z z) in decided v p g (grw (via, monoL, monoR, bc) (kk _)) same same
",
        doubled(30, "a"),
        doubled(30, "(hide a)"),
        doubled(30, "(hide a)"),
        doubled(30, "a"),
        doubled(30, "a"),
        doubled(30, "a"),
        doubled(30, "a"),
    );
    with(&src, |c| {
        for (n, waits_for) in [
            ("nothing", None),
            ("hidden", Some("hide")),
            ("through-a-blank", Some("hide")),
            ("written-twice", None),
        ] {
            refused(
                c,
                n,
                EK::RewriteNoOccurrence,
                "this rule rewrites nothing in the goal",
            );
            let d = (c.decls.iter().find(|d| d.name == n)).expect("a report");
            assert!(
                d.steps.elaboration < 200_000,
                "{n}: {} steps",
                d.steps.elaboration
            );
            let abstracts: Vec<&str> = (d.errors[0].related.iter())
                .filter_map(|r| match r {
                    crate::elab::error::Related::Abstract { definition } => {
                        Some(definition.rsplit('.').next().unwrap_or(definition))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(abstracts, waits_for.into_iter().collect::<Vec<_>>(), "{n}");
        }
        // (The refusal for a metavariable also stays within the call's count of steps, at thirty doublings.
        // So does the application of which the call is an argument.)
        for n in ["unsolved", "unsolved-as-an-argument"] {
            refused(c, n, EK::RewriteUndetermined, "is not yet determined");
            let d = (c.decls.iter().find(|d| d.name == n)).expect("a report");
            assert!(
                d.steps.elaboration < 20_000,
                "{n}: {} steps",
                d.steps.elaboration
            );
        }
        admitted(c, &["waits"]);
    });
}

/// A lemma's level may stand only under a binder of an argument of the relation: `κ` of `W {κ + 1} (λ z. B {κ})`. The rule is still found.
/// The copy at fixed levels has no level to find.
#[test]
fn a_level_that_stands_only_under_a_binder_of_the_relations_argument() {
    let src = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

at-any-level {κ} : (x y : U) → Rel U x y → W {κ + 1} (λ z. B {κ}) (bx x) (bx y)
at-any-level x y p = wax (bx x) (bx y)

at-one-level : (x y : U) → Rel U x y → W {1} (λ z. B {0}) (bx x) (bx y)
at-one-level x y p = wax (bx x) (bx y)

by-the-lemma : Rel U u0 u1 → W {1} (λ z. B {0}) (bx u0) (bx u1)
by-the-lemma h = grw (tr, rf, at-any-level, h)

by-its-copy : Rel U u0 u1 → W {1} (λ z. B {0}) (bx u0) (bx u1)
by-its-copy h = grw (tr, rf, at-one-level, h)
";
    with(src, |c| admitted(c, &["by-the-lemma", "by-its-copy"]));
}

/// A level that stands under a binder must agree with the rest of the goal. Three texts:
/// what stands there may make no use of its level (`Ph {5}`), and the type of an argument tells the right one;
/// an entry that misfits under another binder is skipped, and the next is used;
/// and of two possible values for one level, the one that gives the wanted relation is taken.
#[test]
fn a_level_read_under_a_binder_is_only_proposed() {
    let gives_way = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data C {κ} : Type κ where
  cc : C

data E {κ} (c : C {κ}) : Type (κ + 1) where
  ex : U → E c

abbrev Ph {κ} : Type 0
Ph = U

data W {κ} (S : U → Type 0) (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W S T p q

tr {κ} : (S : U → Type 0) (T : U → Type κ) (x y z : T u0) → W S T x y → W S T y z → W S T x z
tr S T x y z p q = wax x z

rf {κ} : (S : U → Type 0) (T : U → Type κ) (x : T u0) → W S T x x
rf S T x = wax x x

cong {κ} : (t : C {κ}) (x y : U) → Rel U x y → W {κ + 1} (λ z. Ph {κ}) (λ z. E {κ} t) (ex x) (ex y)
cong t x y p = wax (ex x) (ex y)

same-level : (c : C {3}) → Rel U u0 u1 → W {4} (λ z. Ph {3}) (λ z. E {3} c) (ex u0) (ex u1)
same-level c h = grw (tr, rf, cong, h)

other-level : (c : C {3}) → Rel U u0 u1 → W {4} (λ z. Ph {5}) (λ z. E {3} c) (ex u0) (ex u1)
other-level c h = grw (tr, rf, cong, h)

by-hand : (c : C {3}) → Rel U u0 u1 → W {4} (λ z. Ph {5}) (λ z. E {3} c) (ex u0) (ex u1)
by-hand c h = cong {3} c u0 u1 h
";
    with(gives_way, |c| {
        admitted(c, &["same-level", "other-level", "by-hand"])
    });
    let the_next_entry = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

data W {κ} (T : U → Type κ) (S : U → Type 0) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T S p q

tr {κ} : (T : U → Type κ) (S : U → Type 0) (x y z : T u0) → W T S x y → W T S y z → W T S x z
tr T S x y z p q = wax x z

rf {κ} : (T : U → Type κ) (S : U → Type 0) (x : T u0) → W T S x x
rf T S x = wax x x

for-plain {κ} : (x y : U) → Rel U x y → W {κ + 1} (λ z. B {κ}) (λ z. U) (bx x) (bx y)
for-plain x y p = wax (bx x) (bx y)

for-rel : (x y : U) → Rel U x y → W {1} (λ z. B {0}) (λ z. Rel U z z) (bx x) (bx y)
for-rel x y p = wax (bx x) (bx y)

goal-rel : Rel U u0 u1 → W {1} (λ z. B {0}) (λ z. Rel U z z) (bx u0) (bx u1)
goal-rel h = grw (tr, rf, for-plain, for-rel, h)

goal-rel-swapped : Rel U u0 u1 → W {1} (λ z. B {0}) (λ z. Rel U z z) (bx u0) (bx u1)
goal-rel-swapped h = grw (tr, rf, for-rel, for-plain, h)

goal-plain : Rel U u0 u1 → W {1} (λ z. B {0}) (λ z. U) (bx u0) (bx u1)
goal-plain h = grw (tr, rf, for-plain, for-rel, h)
";
    with(the_next_entry, |c| {
        admitted(c, &["goal-rel", "goal-rel-swapped", "goal-plain"])
    });
    let two_proposals = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

abbrev Ph {κ} : Type 0
Ph = U

data W {κ} (S : U → Type 0) (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W S T p q

tr {κ} : (S : U → Type 0) (T : U → Type κ) (x y z : T u0) → W S T x y → W S T y z → W S T x z
tr S T x y z p q = wax x z

rf {κ} : (S : U → Type 0) (T : U → Type κ) (x : T u0) → W S T x x
rf S T x = wax x x

for-any {κ} : (x y : U) → Rel U x y → W {κ + 1} (λ z. Ph {κ}) (λ z. B {κ}) (bx x) (bx y)
for-any x y p = wax (bx x) (bx y)

for-fixed : (x y : U) → Rel U x y → W {1} (λ z. Ph {0}) (λ z. B {0}) (bx x) (bx y)
for-fixed x y p = wax (bx x) (bx y)

goal : Rel U u0 u1 → W {1} (λ z. Ph {5}) (λ z. B {0}) (bx u0) (bx u1)
goal h = grw (tr, rf, for-any, for-fixed, h)
";
    with(two_proposals, |c| admitted(c, &["goal"]));
}

/// The side must fit too: `g {κ + 1} x` looks like `g {1} u0` whatever `κ` is.
/// With `κ := 5`, which `Ph {5}` suggests, the relation is the one wanted, but the side would be `g {6} u0`.
/// So `any` is not used, and `fixed` is.
#[test]
fn a_proposed_level_is_held_against_the_side_that_was_matched() {
    let src = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

abbrev Ph {κ} : Type 0
Ph = U

data W (S : U → Type 0) : U → U → Type 0 where
  wax : (p q : U) → W S p q

tr : (S : U → Type 0) (x y z : U) → W S x y → W S y z → W S x z
tr S x y z p q = wax x z

rf : (S : U → Type 0) (x : U) → W S x x
rf S x = wax x x

g {κ} : U → U
g x = x

any {κ} : (x y : U) → Rel U x y → W (λ z. Ph {κ}) (g {κ + 1} x) (g {κ + 1} y)
any x y p = wax (g x) (g y)

fixed : (x y : U) → Rel U x y → W (λ z. Ph {5}) (g {1} x) (g {1} y)
fixed x y p = wax (g x) (g y)

goal : Rel U u0 u1 → W (λ z. Ph {5}) (g {1} u0) (g {1} u1)
goal h = grw (tr, rf, any, fixed, h)

goal-no-idle : Rel U u0 u1 → W (λ z. Ph {5}) (g {1} u0) (g {1} u1)
goal-no-idle h = grw (tr, rf, fixed, h)

goal-swapped : Rel U u0 u1 → W (λ z. Ph {5}) (g {1} u0) (g {1} u1)
goal-swapped h = grw (tr, rf, fixed, any, h)

";
    with(src, |c| {
        admitted(c, &["goal", "goal-no-idle", "goal-swapped"])
    });
}

/// An entry with an argument that is still open, and is neither a premise nor related by one, is not used: here the two notes for `y` disagree.
/// The refusal prints the type of `c` without a panic.
#[test]
fn an_entry_with_an_argument_still_open_is_not_confirmed() {
    let src = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data Q2 {κ} (A C : Type 0) : Type (κ + 1) where
  q2 : U → (C → U) → Q2 A C

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

mod _ (G : U → Type 0) (f : G u0 → U) where
  cong {κ} : (x y : U) → Rel U x y → (c : G y → U) → W {κ + 1} (λ z. Q2 {κ} (G y) (G y)) (q2 x c) (q2 y c)
  cong x y p c = wax (q2 x c) (q2 y c)

  goal-fails-check : Rel U u0 u1 → W {1} (λ z. Q2 {0} (G u1) (G u0)) (q2 u0 (λ q. f q)) (q2 u1 (λ q. f q))
  goal-fails-check h = grw (tr, rf, cong, h)

  goal-passes-check : Rel U u0 u1 → W {1} (λ z. Q2 {0} (G u1) (G u0)) (q2 u0 (λ q. u0)) (q2 u1 (λ q. u0))
  goal-passes-check h = grw (tr, rf, cong, h)

";
    with(src, |c| {
        for n in ["goal-fails-check", "goal-passes-check"] {
            let d = (c.decls.iter().find(|d| d.name.ends_with(n))).expect("reported");
            assert_eq!(d.status, Status::Rejected, "{n}");
            assert_eq!(d.errors[0].kind, EK::RewriteNoOccurrence, "{n}");
        }
    });
}

/// The side is checked at the first stage of unfolding that is an application of a listed relation.
/// `Ge T a b` is `W T b a`, so at the outer stage, which the rule's conclusion and the statement wanted share, the sides stand the other way round.
#[test]
fn the_side_confirmed_is_read_as_the_pattern_was() {
    let src = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

abbrev Ge {κ} : (T : U → Type κ) → T u0 → T u0 → Type κ
Ge T a b = W T b a

data Wrap {κ} : Type (κ + 1) where
  wr : B {κ} → Wrap

wrap-ge {κ} : (x y : B {κ}) → Ge {κ + 1} (λ z. B {κ}) x y → W {κ + 1} (λ z. Wrap {κ}) (wr x) (wr y)
wrap-ge x y p = wax (wr x) (wr y)

rule-ge2 {κ} : (x : U) → Ge {κ + 1} (λ z. B {κ}) (bx x) (bx u1)
rule-ge2 x = wax (bx u1) (bx x)

goal-by-a-level-read : W {1} (λ z. Wrap {0}) (wr (bx u0)) (wr (bx u1))
goal-by-a-level-read = grw (tr, rf, wrap-ge, ← rule-ge2)

goal-by-a-level-written : W {1} (λ z. Wrap {0}) (wr (bx u0)) (wr (bx u1))
goal-by-a-level-written = grw (tr, rf, wrap-ge, ← rule-ge2 {0})

";
    with(src, |c| {
        admitted(c, &["goal-by-a-level-read", "goal-by-a-level-written"])
    });
}

/// Here nothing depends on the premise `p`, but a later type, a side, a constructor's field or a piece before the sides names it,
/// through an abbreviation that makes no use of it. Each text guards against a panic.
#[test]
fn a_premise_that_is_named_in_a_dead_place_is_computed_away() {
    let texts: [(&str, &[&str], &[&str]); 6] = [
        (
            "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

abbrev ig {κ} : (x y : U) → Rel U x y → Type 0 → B {κ} → B {κ}
ig x y p A b = b

cong {κ} : (x y : U) (p : Rel U x y) → W {κ + 1} (λ z. B {κ}) (ig x y p (U → U) (bx x)) (bx y)
cong x y p = wax (bx x) (bx y)

goal-read : Rel U u0 u1 → W {1} (λ z. B {0}) (bx u0) (bx u1)
goal-read h = grw (tr, rf, cong, h)

goal-written : Rel U u0 u1 → W {1} (λ z. B {0}) (bx u0) (bx u1)
goal-written h = grw (tr, rf, cong {0}, h)

",
            &["goal-read", "goal-written"],
            &[],
        ),
        (
            "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B
  bc : B → B

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

abbrev ig {κ} : (x y : U) → Rel U x y → Type 0 → B {κ} → B {κ}
ig x y p A b = b

cong {κ} : (x y : U) (p : Rel U x y) → W {κ + 1} (λ z. B {κ}) (bc (ig x y p (U → U) (bx x))) (bc (bx y))
cong x y p = wax (bc (bx x)) (bc (bx y))

goal-read : Rel U u0 u1 → W {1} (λ z. B {0}) (bc (bx u0)) (bc (bx u1))
goal-read h = grw (tr, rf, cong, h)

goal-written : Rel U u0 u1 → W {1} (λ z. B {0}) (bc (bx u0)) (bc (bx u1))
goal-written h = grw (tr, rf, cong {0}, h)

",
            &["goal-read", "goal-written"],
            &[],
        ),
        (
            "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B


data W {κ} (S : U → Type 0) (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W S T p q

tr {κ} : (S : U → Type 0) (T : U → Type κ) (x y z : T u0) → W S T x y → W S T y z → W S T x z
tr S T x y z p q = wax x z

rf {κ} : (S : U → Type 0) (T : U → Type κ) (x : T u0) → W S T x x
rf S T x = wax x x

abbrev igT : (x y : U) → Rel U x y → Type 0 → Type 0
igT x y p A = U

cong {κ} : (x y : U) (p : Rel U x y) → W {κ + 1} (λ z. igT x y p (U → U)) (λ z. B {κ}) (bx x) (bx y)
cong x y p = wax (bx x) (bx y)

goal-before : Rel U u0 u1 → W {1} (λ z. U) (λ z. B {0}) (bx u0) (bx u1)
goal-before h = grw (tr, rf, cong, h)

goal-before-other : Rel U u0 u1 → W {1} (λ z. Rel U z z) (λ z. B {0}) (bx u0) (bx u1)
goal-before-other h = grw (tr, rf, cong, h)

abbrev igV {κ} : (x y : U) → Rel U x y → Type 0 → B {κ} → B {κ}
igV x y p A b = b

cong2 {κ} : (x y : U) (p : Rel U x y) → W {κ + 1} (λ z. igT x y p (U → U)) (λ z. B {κ}) (igV x y p (U → U) (bx x)) (igV x y p (U → U) (bx y))
cong2 x y p = wax (bx x) (bx y)

goal-both : Rel U u0 u1 → W {1} (λ z. U) (λ z. B {0}) (bx u0) (bx u1)
goal-both h = grw (tr, rf, cong2, h)

",
            &["goal-before", "goal-both"],
            &["goal-before-other"],
        ),
        (
            "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data Q2 (C : Type 0) : Type 0 where
  q2 : U → (C → U) → Q2 C

data W (T : U → Type 0) : T u0 → T u0 → Type 0 where
  wax : (p q : T u0) → W T p q

tr : (T : U → Type 0) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf : (T : U → Type 0) (x : T u0) → W T x x
rf T x = wax x x

mod _ (G : U → Type 0) (f : G u1 → U) where
  abbrev Ph3 : (x y : U) → Rel U x y → Type 0
  Ph3 x y p = G u0

  cong : (x y : U) (p : Rel U x y) (c : Ph3 x y p → U) → W (λ z. Q2 (G u0)) (q2 x c) (q2 y c)
  cong x y p c = wax (q2 x c) (q2 y c)

  goal-phantom : Rel U u0 u1 → W (λ z. Q2 (G u1)) (q2 u0 (λ q. f q)) (q2 u1 (λ q. f q))
  goal-phantom h = grw (tr, rf, cong, h)

",
            &[],
            &["goal-phantom"],
        ),
        (
            "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data Q2 (C : Type 0) : Type 0 where
  q2 : U → (C → U) → Q2 C

data W (T : U → Type 0) : T u0 → T u0 → Type 0 where
  wax : (p q : T u0) → W T p q

tr : (T : U → Type 0) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf : (T : U → Type 0) (x : T u0) → W T x x
rf T x = wax x x


mod _ (G : U → Type 0) (f : G u1 → U) (g : G u0 → U) where
  abbrev Ph3 : (x y : U) → Rel U x y → Type 0
  Ph3 x y p = G u0

  cong : (x y : U) (p : Rel U x y) (c : Ph3 x y p → U) → W (λ z. Q2 (G u0)) (q2 x c) (q2 y c)
  cong x y p c = wax (q2 x c) (q2 y c)

  cong1 : (x y : U) (p : Rel U x y) (c : G u1 → U) → W (λ z. Q2 (G u1)) (q2 x c) (q2 y c)
  cong1 x y p c = wax (q2 x c) (q2 y c)

  -- the same shape, c well typed: a right goal
  goal-right : Rel U u0 u1 → W (λ z. Q2 (G u0)) (q2 u0 (λ q. g q)) (q2 u1 (λ q. g q))
  goal-right h = grw (tr, rf, cong, h)

  -- control: only the good congruence
  goal-good : Rel U u0 u1 → W (λ z. Q2 (G u1)) (q2 u0 (λ q. f q)) (q2 u1 (λ q. f q))
  goal-good h = grw (tr, rf, cong1, h)

  -- a RIGHT goal, a good congruence listed, the phantom one listed FIRST
  goal-both-a : Rel U u0 u1 → W (λ z. Q2 (G u1)) (q2 u0 (λ q. f q)) (q2 u1 (λ q. f q))
  goal-both-a h = grw (tr, rf, cong, cong1, h)

  -- the phantom one listed SECOND
  goal-both-b : Rel U u0 u1 → W (λ z. Q2 (G u1)) (q2 u0 (λ q. f q)) (q2 u1 (λ q. f q))
  goal-both-b h = grw (tr, rf, cong1, cong, h)

after-it : U
after-it = u0
",
            &["goal-right", "goal-good", "goal-both-a", "goal-both-b"],
            &[],
        ),
        (
            "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data Q2 (C : Type 0) : Type 0 where
  q2 : U → (C → U) → Q2 C

data W (T : U → Type 0) : T u0 → T u0 → Type 0 where
  wax : (p q : T u0) → W T p q

tr : (T : U → Type 0) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf : (T : U → Type 0) (x : T u0) → W T x x
rf T x = wax x x


data Pr (A : Type 0) (B : Type 0) : Type 0 where
  pr : A → B → Pr A B

mod _ (G : U → Type 0) (f : G u1 → U) (g : G u0 → U) where
  abbrev Ph3 : (x y : U) → Rel U x y → Type 0
  Ph3 x y p = G u0

  cong : (x y : U) (p : Rel U x y) (c : Ph3 x y p → U) → W (λ z. Q2 (G u0)) (q2 x c) (q2 y c)
  cong x y p c = wax (q2 x c) (q2 y c)

  -- rewrite under a pair: the left part is of Q2 (G u1), the right of Q2 (G u0); only the right is to change
  cl : (a b : Q2 (G u1)) (p : W (λ z. Q2 (G u1)) a b) (r : Q2 (G u0)) → W (λ z. Pr (Q2 (G u1)) (Q2 (G u0))) (pr a r) (pr b r)
  cl a b p r = wax (pr a r) (pr b r)

  cr : (a b : Q2 (G u0)) (p : W (λ z. Q2 (G u0)) a b) (l : Q2 (G u1)) → W (λ z. Pr (Q2 (G u1)) (Q2 (G u0))) (pr l a) (pr l b)
  cr a b p l = wax (pr l a) (pr l b)

  -- a right goal: cong rewrites the right part; the left part holds a q2 at which cong is ill typed
  goal-one-cong-a : Rel U u0 u1 → W (λ z. Pr (Q2 (G u1)) (Q2 (G u0))) (pr (q2 u0 (λ q. f q)) (q2 u0 (λ q. g q))) (pr (q2 u0 (λ q. f q)) (q2 u1 (λ q. g q)))
  goal-one-cong-a h = grw (tr, rf, cl, cr, cong, h)

  goal-one-cong-b : Rel U u0 u1 → W (λ z. Pr (Q2 (G u1)) (Q2 (G u0))) (pr (q2 u0 (λ q. f q)) (q2 u0 (λ q. g q))) (pr (q2 u0 (λ q. f q)) (q2 u1 (λ q. g q)))
  goal-one-cong-b h = grw (tr, rf, cr, cl, cong, h)

  goal-one-cong-c : Rel U u0 u1 → W (λ z. Pr (Q2 (G u1)) (Q2 (G u0))) (pr (q2 u0 (λ q. f q)) (q2 u0 (λ q. g q))) (pr (q2 u0 (λ q. f q)) (q2 u1 (λ q. g q)))
  goal-one-cong-c h = grw (tr, rf, cong, cr, cl, h)

  goal-only-cr : Rel U u0 u1 → W (λ z. Pr (Q2 (G u1)) (Q2 (G u0))) (pr (q2 u0 (λ q. f q)) (q2 u0 (λ q. g q))) (pr (q2 u0 (λ q. f q)) (q2 u1 (λ q. g q)))
  goal-only-cr h = grw (tr, rf, cr, cong, h)

  -- no proof of the premise at hand: nothing is to be admitted
  goal-no-h : W (λ z. Q2 (G u0)) (q2 u0 (λ q. g q)) (q2 u1 (λ q. g q))
  goal-no-h = grw (tr, rf, cong)

after-it : U
after-it = u0
",
            &["goal-one-cong-a", "goal-one-cong-b", "goal-one-cong-c", "goal-only-cr"],
            &["goal-no-h"],
        ),
    ];
    for (src, proved, refused) in texts {
        with(src, move |c| {
            admitted(c, proved);
            for n in refused {
                let (s, k, m) = verdict(c, n);
                assert_eq!(s, Status::Rejected, "{n}");
                assert_ne!(k, Some(EK::Internal), "{n}: {m}");
            }
        });
    }
}

/// An entry is taken as it is written, not computed: `f x` with `f` defined by cases still fits.
/// And an entry that names its premise in a dead place is a congruence like any other, whatever stands beside it in the list.
#[test]
fn an_entry_that_names_a_premise_is_read_as_it_is_written() {
    let by_cases = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

data W2 {κ} (A : Type κ) : A → A → Type κ where
  wax : (p q : A) → W2 A p q

tr {κ} : (A : Type κ) (x y z : A) → W2 A x y → W2 A y z → W2 A x z
tr A x y z p q = wax x z

rf {κ} : (A : Type κ) (x : A) → W2 A x x
rf A x = wax x x

abbrev ig {κ} : (x y : U) → Rel U x y → Type 0 → B {κ} → B {κ}
ig x y p A b = b

abbrev f {κ} : U → B {κ}
f u0 = bx u0
f u1 = bx u1

cong {κ} : (x y : U) (p : Rel U x y) → W2 {κ + 1} (B {κ}) (ig x y p (U → U) (f x)) (f y)
cong x y p = wax (f x) (f y)

goal-var : (w v : U) → Rel U w v → W2 {1} (B {0}) (f w) (f v)
goal-var w v h = grw (tr, rf, cong, h)

goal-closed : Rel U u0 u1 → W2 {1} (B {0}) (f u0) (f u1)
goal-closed h = grw (tr, rf, cong, h)

plain {κ} : (x y : U) (p : Rel U x y) → W2 {κ + 1} (B {κ}) (f x) (f y)
plain x y p = wax (f x) (f y)

goal-plain : (w v : U) → Rel U w v → W2 {1} (B {0}) (f w) (f v)
goal-plain w v h = grw (tr, rf, plain, h)

-- a function whose own argument is a premise's sibling: a dead mention under a case on x
abbrev sel {κ} : U → Rel U u0 u0 → B {κ} → B {κ}
sel u0 p b = b
sel u1 p b = b

cong3 {κ} : (x y : U) (p : Rel U u0 u0) (q : Rel U x y) → W2 {κ + 1} (B {κ}) (sel x p (bx x)) (bx y)
cong3 x y p q = wax (sel x p (bx x)) (bx y)

goal-sel : (w v : U) (r : Rel U u0 u0) → Rel U w v → W2 {1} (B {0}) (sel w r (bx w)) (bx v)
goal-sel w v r h = grw (tr, rf, cong3, h)

";
    with(by_cases, |c| {
        admitted(c, &["goal-var", "goal-closed", "goal-plain", "goal-sel"])
    });
    let beside_another = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B
  bq : U → Type 0 → B

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

abbrev ig : (x y : U) → Rel U x y → Type 0
ig x y p = U

-- names its premise in a dead place: no congruence any more
dead : (x y : U) (p : Rel U x y) → W {1} (λ z. B {0}) (bq x (ig x y p)) (bq y (ig x y p))
dead x y p = wax (bq x U) (bq y U)

good : (x y : U) (A : Type 0) → Rel U x y → W {1} (λ z. B {0}) (bq x A) (bq y A)
good x y A p = wax (bq x A) (bq y A)

goal-with-dead : Rel U u0 u1 → W {1} (λ z. B {0}) (bq u0 U) (bq u1 U)
goal-with-dead h = grw (tr, rf, dead, good, h)

goal-good-first : Rel U u0 u1 → W {1} (λ z. B {0}) (bq u0 U) (bq u1 U)
goal-good-first h = grw (tr, rf, good, dead, h)

goal-alone : Rel U u0 u1 → W {1} (λ z. B {0}) (bq u0 U) (bq u1 U)
goal-alone h = grw (tr, rf, good, h)

-- a transitivity that names a premise in a dead place
abbrev dead2 {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → Type κ
dead2 T x y z p = W T y z

tr2 {κ} : (T : U → Type κ) (x y z : T u0) (p : W T x y) (q : dead2 T x y z p) → W T x z
tr2 T x y z p q = wax x z

goal-tr2 : Rel U u0 u1 → W {1} (λ z. B {0}) (bq u0 U) (bq u1 U)
goal-tr2 h = grw (tr2, rf, good, h)

";
    with(beside_another, |c| {
        admitted(c, &["goal-with-dead", "goal-good-first", "goal-alone"])
    });
    // A dead parameter of the relation that the match settles, `Wi T e p q = W T p q`, is a premise that is named and never open.
    // What is left of the goal keeps `e`, and a listed reflexivity closes it.
    let a_dead_parameter = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

abbrev Wi {κ} : (T : U → Type κ) → (𝕀 → U) → T u0 → T u0 → Type κ
Wi T e p q = W T p q

tre {κ} : (T : U → Type κ) (e : 𝕀 → U) (x y z : T u0) → Wi T e x y → Wi T e y z → Wi T e x z
tre T e x y z p q = wax x z

rfe {κ} : (T : U → Type κ) (e : 𝕀 → U) (x : T u0) → Wi T e x x
rfe T e x = wax x x

leme {κ} : (x y : U) → Rel U x y → Wi {κ + 1} (λ z. B {κ}) (λ i. u0) (bx x) (bx y)
leme x y p = wax (bx x) (bx y)

goal-e : Rel U u0 u1 → Wi {1} (λ z. B {0}) (λ i. u0) (bx u0) (bx u1)
goal-e h = grw (tre, rfe, leme, h)

goal-e-other : Rel U u0 u1 → Wi {1} (λ z. B {0}) (λ i. u1) (bx u0) (bx u1)
goal-e-other h = grw (tre, rfe, leme, h)

data Wpath {κ} (T : U → Type κ) (a : T u0) (e : Path (T u0) a a) : T u0 → T u0 → Type κ where
  wpx : (p q : T u0) → Wpath T a e p q

trp {κ} : (T : U → Type κ) (a : T u0) (e : Path (T u0) a a) (x y z : T u0) → Wpath T a e x y → Wpath T a e y z → Wpath T a e x z
trp T a e x y z p q = wpx x z

rfp {κ} : (T : U → Type κ) (a : T u0) (e : Path (T u0) a a) (x : T u0) → Wpath T a e x x
rfp T a e x = wpx x x

lemp {κ} : (a : B {κ}) (e : Path (B {κ}) a a) (x y : U) → Rel U x y → Wpath {κ + 1} (λ z. B {κ}) a e (bx x) (bx y)
lemp a e x y p = wpx (bx x) (bx y)

goal-p : (e : Path (B {0}) (bx u0) (bx u0)) → Rel U u0 u1 → Wpath {1} (λ z. B {0}) (bx u0) e (bx u0) (bx u1)
goal-p e h = grw (trp, rfp, lemp, h)

goal-refl : Rel U u0 u1 → Wpath {1} (λ z. B {0}) (bx u0) (λ i. bx u0) (bx u0) (bx u1)
goal-refl h = grw (trp, rfp, lemp, h)

lemq {κ} : (x y : U) → Rel U x y → Wpath {κ + 1} (λ z. B {κ}) (bx u0) (λ i. bx u0) (bx x) (bx y)
lemq x y p = wpx (bx x) (bx y)

goal-q : (e : Path (B {0}) (bx u0) (bx u0)) → Rel U u0 u1 → Wpath {1} (λ z. B {0}) (bx u0) e (bx u0) (bx u1)
goal-q e h = grw (trp, rfp, lemq, h)

goal-q-refl : Rel U u0 u1 → Wpath {1} (λ z. B {0}) (bx u0) (λ i. bx u0) (bx u0) (bx u1)
goal-q-refl h = grw (trp, rfp, lemq, h)

leme0 : (x y : U) → Rel U x y → Wi {1} (λ z. B {0}) (λ i. u0) (bx x) (bx y)
leme0 x y p = wax (bx x) (bx y)

goal-e-told : Rel U u0 u1 → Wi {1} (λ z. B {0}) (λ i. u0) (bx u0) (bx u1)
goal-e-told h = grw (tre, rfe, leme0, h)

";
    with(a_dead_parameter, |c| admitted(c, &["goal-e-told"]));
    let under_a_projection = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

record Pre {κ} (T : U → Type κ) : Type (κ + 1) where
  pt : T u0
  le : (p : T u0) → T u0 → T u0 → Type κ

data Lt {κ} (T : U → Type κ) (o : T u0) : T u0 → T u0 → Type κ where
  lax : (x y : T u0) → Lt T o x y

abbrev ord {κ} : (T : U → Type κ) → T u0 → Pre {κ} T
ord T o = record { pt = o; le = Lt T }

tr {κ} : (T : U → Type κ) (o p : T u0) (x y z : T u0) → (ord T o).le p x y → (ord T o).le p y z → (ord T o).le p x z
tr T o p x y z a b = lax x z

rf {κ} : (T : U → Type κ) (o p : T u0) (x : T u0) → (ord T o).le p x x
rf T o p x = lax x x

lem {κ} : (o p : B {κ}) (x y : U) → Rel U x y → (ord {κ + 1} (λ z. B {κ}) o).le p (bx x) (bx y)
lem o p x y q = lax (bx x) (bx y)

goal : Rel U u0 u1 → (ord {1} (λ z. B {0}) (bx u0)).le (bx u1) (bx u0) (bx u1)
goal h = grw (tr, rf, lem, h)

goal-told : Rel U u0 u1 → (ord {1} (λ z. B {0}) (bx u0)).le (bx u1) (bx u0) (bx u1)
goal-told h = grw (tr, rf, lem {0}, h)

";
    with(under_a_projection, |c| admitted(c, &["goal", "goal-told"]));
}

/// What stands for a variable may have a type that is no pattern: `T u0`, a variable applied. That is no misfit:
/// the last reflexivity, `rf : (T : U → Type κ) (x : T u0) → W T x x`, closes a goal whose side is a call.
#[test]
fn a_reflexivity_over_a_family_closes_a_goal_whose_side_is_a_call() {
    let src = "\
data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data B {κ} : Type (κ + 1) where
  bx : U → B

data W {κ} (T : U → Type κ) : T u0 → T u0 → Type κ where
  wax : (p q : T u0) → W T p q

tr {κ} : (T : U → Type κ) (x y z : T u0) → W T x y → W T y z → W T x z
tr T x y z p q = wax x z

rf {κ} : (T : U → Type κ) (x : T u0) → W T x x
rf T x = wax x x

abbrev same {κ} : B {κ} → B {κ}
same b = b

cong : (x y : U) → Rel U x y → W {1} (λ z. B {0}) (same (bx x)) (same (bx y))
cong x y p = wax (bx x) (bx y)

through-an-abbreviation : Rel U u0 u1 → W {1} (λ z. B {0}) (same (bx u0)) (bx u1)
through-an-abbreviation h = grw (tr, rf, cong, h)
";
    with(src, |c| admitted(c, &["through-an-abbreviation"]));
}

/// What `grw` says where it refuses: of each text, every declaration that has an error, with the whole of what that error says.
/// The tests above hold the data and parts of the words; this one holds the sentences whole.
#[test]
fn what_each_refusal_says() {
    use super::matter_decl::hold_said;
    // g-refusals
    hold_said(
        r#"mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0) (sep : Pr → Pr → Pr) (upd : Pr → Pr) (wand : Pr → Pr → Pr)
    (ex : (A : Type 0) → (A → Pr) → Pr)
    (id⊢ : (P : Pr) → ent P P)
    (via : (P R Q : Pr) → ent P Q → ent Q R → ent P R)
    (monoL : (P P' Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q))
    (monoR : (P Q Q' : Pr) → ent Q Q' → ent (sep P Q) (sep P Q'))
    (mono∗ : (P P' Q Q' : Pr) → ent P P' → ent Q Q' → ent (sep P Q) (sep P' Q'))
    (upd-mono : (P Q : Pr) → ent P Q → ent (upd P) (upd Q))
    (wand-mono : (P P' Q Q' : Pr) → ent P' P → ent Q Q' → ent (wand P Q) (wand P' Q'))
    (ex-mono : (A : Type 0) (K K' : A → Pr) → ((x : A) → ent (K x) (K' x)) → ent (ex A K) (ex A K'))
    (assoc : (P Q R : Pr) → ent (sep (sep P Q) R) (sep P (sep Q R)))
    (a b c d : Pr) (ab : ent a b) (bc : ent b c) where

  infix 26 ◌⊢◌
  infixr 35 ◌∗◌
  abbrev ◌⊢◌ : Pr → Pr → Type 0
  P ⊢ Q = ent P Q

  abbrev ◌∗◌ : Pr → Pr → Pr
  P ∗ Q = sep P Q

  x0 : a ∗ d ⊢ a ∗ d
  x0 = grw (via, monoL, monoR) (id⊢ (a ∗ d))

  x1 : a ∗ d ⊢ a ∗ d
  x1 = grw (monoL, monoR, ab) (id⊢ (a ∗ d))

  x2 : a ∗ d ⊢ a ∗ d
  x2 = grw (via, ab) (id⊢ (a ∗ d))

  x3 : a ∗ d ⊢ a ∗ d
  x3 = grw (via, monoL, monoR, bc) (id⊢ (a ∗ d))

  x4 : a ∗ d ⊢ a ∗ d
  x4 = grw (via, monoL, monoR, ← via, ab) (id⊢ (a ∗ d))

  x5 : a ∗ d ⊢ a ∗ d
  x5 = grw (via, monoL, monoR, a) (id⊢ (a ∗ d))

  x6 : a ∗ d ⊢ a ∗ d
  x6 = grw (via, id⊢, monoL, monoR, ← via, ab) (id⊢ (a ∗ d))

  x7 : a ∗ d ⊢ a ∗ d
  x7 = grw (via, id⊢, monoL, monoR, ← monoL, ab) (id⊢ (a ∗ d))

  x8 : a ∗ d ⊢ a ∗ d
  x8 = grw (via, id⊢, monoL, monoR, ← id⊢, ab) (id⊢ (a ∗ d))
"#,
        &[
            (
                "x0",
                "`grw` needs a rule in its list: a lemma that ends in `R a b` and is no congruence, transitivity or reflexivity",
            ),
            (
                "x1",
                "`grw`: no transitivity of the list fits the goal `a ∗ d ⊢ a ∗ d`. List a lemma of the form `R a b → R b c → R a c` for the goal's relation",
            ),
            (
                "x2",
                "`grw`: this rule rewrites nothing in the goal `a ∗ d ⊢ a ∗ d`. It looks for an instance of the left side of `ab`, and only where a listed congruence reaches. No listed congruence goes into `a ∗ d`",
            ),
            (
                "x3",
                "`grw`: this rule rewrites nothing in the goal `a ∗ d ⊢ a ∗ d`. It looks for an instance of the left side of `bc`, and only where a listed congruence reaches",
            ),
            (
                "x4",
                "`grw`: `←` turns a rule round, and `← via` is no rule: drop the `←`. It is used whichever way the walk needs it",
            ),
            (
                "x5",
                "`grw` cannot use `a`: its type ends in no relation applied to two sides, as `R a b` is",
            ),
            (
                "x6",
                "`grw`: `←` turns a rule round, and `← via` is no rule: drop the `←`. It is used whichever way the walk needs it",
            ),
            (
                "x7",
                "`grw`: `←` turns a rule round, and `← monoL` is no rule: drop the `←`. It is used whichever way the walk needs it",
            ),
            (
                "x8",
                "`grw`: `←` turns a rule round, and `← id⊢` is no rule: drop the `←`. It is used whichever way the walk needs it",
            ),
        ],
    );
    // g-more
    hold_said(
        r#"mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0) (sep : Pr → Pr → Pr) (upd : Pr → Pr) (wand : Pr → Pr → Pr)
    (ex : (A : Type 0) → (A → Pr) → Pr)
    (id⊢ : (P : Pr) → ent P P)
    (via : (P R Q : Pr) → ent P Q → ent Q R → ent P R)
    (monoL : (P P' Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q))
    (monoR : (P Q Q' : Pr) → ent Q Q' → ent (sep P Q) (sep P Q'))
    (mono∗ : (P P' Q Q' : Pr) → ent P P' → ent Q Q' → ent (sep P Q) (sep P' Q'))
    (upd-mono : (P Q : Pr) → ent P Q → ent (upd P) (upd Q))
    (wand-mono : (P P' Q Q' : Pr) → ent P' P → ent Q Q' → ent (wand P Q) (wand P' Q'))
    (ex-mono : (A : Type 0) (K K' : A → Pr) → ((x : A) → ent (K x) (K' x)) → ent (ex A K) (ex A K'))
    (assoc : (P Q R : Pr) → ent (sep (sep P Q) R) (sep P (sep Q R)))
    (a b c d : Pr) (ab : ent a b) (bc : ent b c) where

  infix 26 ◌⊢◌
  infixr 35 ◌∗◌
  abbrev ◌⊢◌ : Pr → Pr → Type 0
  P ⊢ Q = ent P Q

  abbrev ◌∗◌ : Pr → Pr → Pr
  P ∗ Q = sep P Q

  ignore : {Q : Pr} → a ∗ d ⊢ Q → Pr
  ignore h = a

  closes-open : Pr
  closes-open = ignore (grw (via, id⊢, monoL, monoR, ab))

  other-way : b ∗ d ⊢ a ∗ d
  other-way = grw (via, id⊢, monoL, monoR, ← ab)

  left-open : ((X : Pr) → a ⊢ X ∗ a) → a ⊢ d ∗ a
  left-open h = grw (via, id⊢, h)

  no-relation : Pr → Pr
  no-relation = grw (via, ab) (id⊢ a)

  under-its-own : ((G : Pr → Pr) (P Q : Pr) → P ⊢ Q → G P ⊢ G Q) → upd a ⊢ upd b
  under-its-own any = grw (via, id⊢, any, ab)

  another-relation : (bi : Pr → Pr → Type 0) → bi a b → a ⊢ b
  another-relation bi h = grw (via, id⊢, h)

  open-right : Pr
  open-right = ignore (grw (via, monoL, monoR, ab) (id⊢ (b ∗ d)))

  nothing-there : Pr
  nothing-there = ignore (grw (via, monoL, monoR, bc) (id⊢ (b ∗ d)))

  ignore-all : {T : Type 0} → T → Pr
  ignore-all x = a

  no-goal : Pr
  no-goal = ignore-all (grw (via, ab) (id⊢ b))

  stops-short : d ∗ a ⊢ d ∗ c
  stops-short = grw (via, id⊢, monoL, monoR, ab)

  no-reflexivity : d ∗ a ⊢ d ∗ b
  no-reflexivity = grw (via, monoL, monoR, ab)
"#,
        &[
            (
                "closes-open",
                "`grw`: what is left of the goal after the last rule is not yet determined — it mentions ?0 (the implicit argument {Q} of `ignore`). `grw L` closes it by a reflexivity only once it is fully determined: give a proof of it as a last argument, `grw L t`",
            ),
            (
                "other-way",
                "`grw`: this rule rewrites nothing in the goal `b ∗ d ⊢ a ∗ d`. It looks for an instance of the right side of `← ab`, and only where a listed congruence reaches. An instance stands where only a lemma that runs the other way would be sound: `grw` uses no symmetry",
            ),
            (
                "left-open",
                "`grw`: this rule rewrites nothing in the goal `a ⊢ d ∗ a`. It looks for an instance of the left side of `h`, and only where a listed congruence reaches. An instance stands there that does not show all of the rule's arguments: write them. No listed congruence goes into `d ∗ a`",
            ),
            (
                "no-relation",
                "`grw`: no transitivity of the list fits the goal `Pr → Pr`. If `via` is meant, write the arguments that the goal does not show, such as the structure that its relation comes from. Otherwise list a lemma of the form `R a b → R b c → R a c` for the goal's relation",
            ),
            (
                "under-its-own",
                "`grw` cannot use `any`: it carries a proof under an argument of its own, as `R (G a) (G b)` does, and an argument applied or eliminated fits no place",
            ),
            (
                "another-relation",
                "`grw`: this rule rewrites nothing in the goal `a ⊢ b`. It looks for an instance of the left side of `h`, and only where a listed congruence reaches",
            ),
            (
                "open-right",
                "`grw`: the goal is not yet determined — it mentions ?0 (the implicit argument {Q} of `ignore`). `grw` goes by that, and waits until it is known",
            ),
            (
                "nothing-there",
                "`grw`: the goal is not yet determined — it mentions ?0 (the implicit argument {Q} of `ignore`). `grw` walks a side of the goal only once that side is fully determined, and this rule rewrites nothing in the other",
            ),
            (
                "no-goal",
                "`grw`: the goal is not yet determined — it mentions ?0 (the implicit argument {T} of `ignore-all`). `grw` reads the goal's two sides by a listed transitivity, and none fits the goal as far as it is determined",
            ),
            (
                "stops-short",
                "`grw`: after the last rule the goal is `ent (sep d b) (d ∗ c)`, which no reflexivity of the list proves. Give a proof of it as a last argument, `grw L t`",
            ),
            (
                "no-reflexivity",
                "`grw`: after the last rule the goal is `ent (sep d b) (d ∗ b)`, which no reflexivity of the list proves. Give a proof of it as a last argument, `grw L t`",
            ),
        ],
    );
    // g-right
    hold_said(
        r#"data U : Type 0 where
  u0 : U
  u1 : U

data Rel (A : Type 0) : A → A → Type 0 where
  rax : (x y : A) → Rel A x y

data Box (A : Type 0) : Type 0 where
  box : A → Box A

tr : (A : Type 0) (x y z : A) → Rel A x y → Rel A y z → Rel A x z
tr A x y z p q = rax x z

rf : (A : Type 0) (x : A) → Rel A x x
rf A x = rax x x

odd-mono : (B : Type 0) (f : B → B) (x y : U) → Rel U x y → Rel (Box U) (box x) (box y)
odd-mono B f x y p = rax (box x) (box y)

h : Rel U u0 u1
h = rax u0 u1

right : (w : Box U) → Rel (Box U) w (box u0)
right w = grw (tr, rf, odd-mono, h)
"#,
        &[(
            "right",
            "`grw`: this rule rewrites nothing in the goal `Rel (Box U) w (box u0)`. It looks for an instance of the left side of `h`, and only where a listed congruence reaches. The right side of `odd-mono` fits `box u0`, but does not show its argument `B`, so `grw` did not look inside `box u0`: give that argument in the list",
        )],
    );
    // g-constructors
    hold_said(
        r#"data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

data Tr : Type 0 where
  lf : Tr
  lf2 : Tr
  nd : Tr → Tr → Tr

data U : Type 0 where
  u : U

data Box (A : Type 0) : Type 0 where
  box : A → Box A

mod _ (le : Tr → Tr → Type 0)
    (le-refl : (x : Tr) → le x x)
    (le-tr : (x y z : Tr) → le x y → le y z → le x z)
    (ndL : (x x' y : Tr) → le x x' → le (nd x y) (nd x' y))
    (ndR : (x y y' : Tr) → le y y' → le (nd x y) (nd x y'))
    (up : le lf lf2) (down : le lf2 lf) where

  abbrev tr : ℕ → Tr
  tr zero = lf
  tr (suc n) = nd (tr n) (tr n)

  the-first : le (tr 2) (nd (nd lf2 lf) (nd lf lf))
  the-first = grw (le-tr, le-refl, ndL, ndR, up)

  nothing : le (tr 40) (tr 40)
  nothing = grw (le-tr, le-refl, ndL, ndR, down)

mod _ (R : (A : Type 0) → A → A → Type 0)
    (r-refl : (A : Type 0) (x : A) → R A x x)
    (r-tr : (A : Type 0) (x y z : A) → R A x y → R A y z → R A x z)
    (only-trees : (x y : Box Tr) → R (Box Tr) x y → R (Box (Box Tr)) (box x) (box y))
    (h : R (Box U) (box u) (box u)) where

  of-another-type : R (Box (Box U)) (box (box u)) (box (box u))
  of-another-type = grw (r-tr, r-refl, only-trees, h)
"#,
        &[
            (
                "nothing",
                "`grw`: this rule rewrites nothing in the goal `le (tr 40) (tr 40)`. It looks for an instance of the left side of `down`, and only where a listed congruence reaches. No listed congruence goes into `lf`",
            ),
            (
                "of-another-type",
                "`grw`: this rule rewrites nothing in the goal `R (Box (Box U)) (box (box u)) (box (box u))`. It looks for an instance of the left side of `h`, and only where a listed congruence reaches. The left side of `only-trees` fits `box (box u)`, but what that gives for its argument `x` is not of the argument's type, so `grw` did not look inside `box (box u)`",
            ),
        ],
    );
    // g-entries
    hold_said(
        r#"data Bit : Type 0 where
  zero : Bit

mod _ (Pr : Type 0) (ent : Pr → Pr → Type 0) (sep : Pr → Pr → Pr) (upd : Pr → Pr) (wand : Pr → Pr → Pr)
    (ex : (A : Type 0) → (A → Pr) → Pr)
    (id⊢ : (P : Pr) → ent P P)
    (via : (P R Q : Pr) → ent P Q → ent Q R → ent P R)
    (monoL : (P P' Q : Pr) → ent P P' → ent (sep P Q) (sep P' Q))
    (monoR : (P Q Q' : Pr) → ent Q Q' → ent (sep P Q) (sep P Q'))
    (mono∗ : (P P' Q Q' : Pr) → ent P P' → ent Q Q' → ent (sep P Q) (sep P' Q'))
    (upd-mono : (P Q : Pr) → ent P Q → ent (upd P) (upd Q))
    (wand-mono : (P P' Q Q' : Pr) → ent P' P → ent Q Q' → ent (wand P Q) (wand P' Q'))
    (ex-mono : (A : Type 0) (K K' : A → Pr) → ((x : A) → ent (K x) (K' x)) → ent (ex A K) (ex A K'))
    (assoc : (P Q R : Pr) → ent (sep (sep P Q) R) (sep P (sep Q R)))
    (a b c d : Pr) (ab : ent a b) (bc : ent b c) where

  infix 26 ◌⊢◌
  infixr 35 ◌∗◌
  abbrev ◌⊢◌ : Pr → Pr → Type 0
  P ⊢ Q = ent P Q

  abbrev ◌∗◌ : Pr → Pr → Pr
  P ∗ Q = sep P Q

  no-type : a ∗ d ⊢ a ∗ d
  no-type = grw (via, monoL, monoR, zero, ab) (id⊢ (a ∗ d))

  fits-all : ((P Q : Pr) → P ⊢ Q) → a ∗ d ⊢ b ∗ d
  fits-all any = grw (via, monoL, monoR, any, ab) (id⊢ (b ∗ d))
"#,
        &[
            (
                "no-type",
                "`grw` cannot use `zero` as it stands: the kernel infers no type for it (a constructor, a λ, a record value and the like are only checked), and `grw` applies its entries to what it finds. Declare a lemma for it, with a signature, and list that",
            ),
            (
                "fits-all",
                "`grw` cannot use `any`: both its sides are bare variables, so it would fit everything, and it is no transitivity `R a b → R b c → R a c`",
            ),
        ],
    );
}

/// `same` is taken to fit, though it does not end in the goal.
#[test]
fn a_transitivity_ends_in_the_goal() {
    let src = r#"data N : Type 0 where
  a b c : N

mod _ (R : Type 0 → N → N → Type 0)
    (same : (x y z : N) → R (N → N) x y → R (N → N) y z → R (N → N) x z)
    (other : (x y z : N) → R (N → N) x y → R (N → N) y z → R (N → N × N) x z)
    (h : R (N → N) a b) (k : R (N → N) b c) where
  it : R (N → N × N) a c
  it = grw (same, other, h) k
"#;
    with(src, |c| admitted(c, &["it"]));
}

/// A congruence with a side condition is named, and the advice serves.
#[test]
fn a_premise_that_is_left_is_told() {
    let src = r#"mod _ (A : Type 0) (R : A → A → Type 0) (Ok : A → Type 0) (f : A → A → A)
    (tr : (a b c : A) → R a b → R b c → R a c)
    (mono : (c a b : A) → Ok c → R a b → R (f c a) (f c b))
    (c x y z : A) (p : Ok c) (h : R x y) (k : R (f c y) z) where
  bare : R (f c x) z
  bare = grw (tr, mono, h) k
  given : R (f c x) z
  given = grw (tr, mono _ _ _ p, h) k
"#;
    with(src, |c| {
        admitted(c, &["given"]);
        let told = verdict(c, "bare").2;
        assert!(
            told.contains("`mono` fits `f c x`, but `grw` does not prove its premise `Ok c`"),
            "{told}"
        );
    });
}

/// A transitivity may name its middle in its conclusion. It serves if that still is the goal at the new middle.
#[test]
fn a_conclusion_that_names_the_middle() {
    let src = r#"data N : Type 0 where
  z : N
  s : N → N

data R (a b : N) : Type 0 where
  r : R a b

abbrev By : N → N → N → Type 0
By z a c = N × R a c
By (s _) a c = N → R a c

abbrev by : (a b c : N) → R a b → R b c → By b a c
by a z c _ _ = (z, r)
by a (s _) c _ _ = λ _. r

turns_on_the_middle : (w : N) → R z (s z) → R (s z) w → By z z w
turns_on_the_middle w h k = grw (by, h) k

abbrev Past : N → N → N → Type 0
Past _ a c = R a c

past : (a b c : N) → R a b → R b c → Past b a c
past a b c _ _ = r

drops_the_middle : (w : N) → R z (s z) → R (s z) w → Past z z w
drops_the_middle w h k = grw (past, h) k
"#;
    with(src, |c| {
        admitted(c, &["drops_the_middle"]);
        let says = "no transitivity of the list fits";
        refused(c, "turns_on_the_middle", EK::TacticRefused, says);
    });
}

/// An instance whose type names what is rewritten is looked up for the new part.
#[test]
fn an_instance_for_the_new_part() {
    let src = "axiom Pr : Type 0
axiom ent : Pr → Pr → Type 0
axiom upd : Pr → Pr
record Ok (p : Pr) : Type 0 where
  why : Pr
axiom a : Pr
axiom b : Pr
axiom c : Pr
instance axiom ok_a : Ok a
instance axiom ok_b : Ok b
axiom via : (x y z : Pr) → ent x y → ent y z → ent x z
axiom via_ok : (x y z : Pr) ⦃o : Ok y⦄ → ent x y → ent y z → ent x z
axiom mono : (x y : Pr) ⦃o : Ok y⦄ → ent x y → ent (upd x) (upd y)

part : ent a b → ent (upd b) c → ent (upd a) c
part h k = grw (via, mono, h) k

middle : ent a b → ent b c → ent a c
middle h k = grw (via_ok, h) k

none : ent a c → ent (upd c) c → ent (upd a) c
none h k = grw (via, mono, h) k
";
    with(src, |c| {
        admitted(c, &["part", "middle"]);
        refused(c, "none", EK::RewriteNoOccurrence, "rewrites nothing");
    });
}

/// A level is guessed at a place whose premise has a type that turns on the new part: `tt` is no `V zero`, and nothing is computed at it.
#[test]
fn a_guess_is_held_against_the_relation_alone() {
    let src = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ
data Bool : Type 0 where
  tt : Bool
  ff : Bool
infix 4 ◌≤◌
axiom ◌≤◌ : ℕ → ℕ → Type 0
axiom le_trans : (a b c : ℕ) → a ≤ b → b ≤ c → a ≤ c
abbrev V : ℕ → Type 0
V zero = ℕ → ℕ
V (suc n) = Bool
abbrev El : ℕ → Type 0
El zero = ℕ
El (suc n) = Bool
abbrev T : (n : ℕ) → V n → Type 0
T zero h = El (h zero)
T (suc n) _ = ℕ
axiom c {ℓ} : ℕ
axiom R : Type 0 → (ℕ → ℕ) → ℕ → ℕ → Type 0
axiom K : ℕ → (F : ℕ → Type 0) → F zero → ℕ
axiom any : (a b : ℕ) → a ≤ b
axiom g : ℕ → ℕ
axiom cong : (a b : ℕ) (w : V b) → R (T b w) (λ _. c {0}) a b → K a (λ _. V b) w ≤ g b
axiom rule {ℓ} : (n : ℕ) → R ℕ (λ _. c {ℓ}) (suc n) zero
k1 : (n : ℕ) → K (suc n) (λ _. V (suc n)) tt ≤ zero
k1 n = grw (le_trans, cong, rule) (any _ _)
";
    with(src, |c| {
        refused(c, "k1", EK::RewriteNoOccurrence, "rewrites nothing")
    });
}

/// Two congruences may lead back to a place through a binder that it does not name.
#[test]
fn a_way_back_through_a_binder_is_seen() {
    let src = "data ℕ : Type 0 where
  zero : ℕ

record W : Type 0 where
  fn : ℕ → ℕ

record Pt : Type 0 where
  x : ℕ
  y : ℕ

axiom le : ℕ → ℕ → Type 0
axiom RW : W → W → Type 0
axiom h : Pt → ℕ
axiom via : (a b c : ℕ) → le a b → le b c → le a c
axiom into : (f g : ℕ → ℕ) → ((x : ℕ) → le (f x) (g x)) → RW (record { fn = f }) (record { fn = g })
axiom out : (v w : W) (a : ℕ) → RW v w → le (v.fn a) (w.fn a)
axiom below : (a b : ℕ) → le a (h (record { x = a; y = b }))

it : (v : W) (n : ℕ) (p : Pt) → le (v.fn n) p.x → le (v.fn n) (h p)
it v n p q = grw (via, into, out, ← below) q
";
    with(src, |c| {
        admitted(c, &["it"]);
        let d = (c.decls.iter().find(|d| d.name == "it")).expect("a report");
        assert!(d.steps.elaboration < 2_000, "{}", d.steps.elaboration);
    });
}

/// A value that is met again under a binder is walked again if another statement is wanted of it.
#[test]
fn a_way_back_under_another_statement_is_no_loop() {
    let src = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

record W : Type 0 where
  fn : ℕ → ℕ

axiom L : ℕ → ℕ → ℕ → Type 0
axiom RI : ℕ → W → W → Type 0
axiom via : (k a b c : ℕ) → L k a b → L k b c → L k a c
axiom same : (k a : ℕ) → L k a a
axiom out : (k : ℕ) (v w : W) (a : ℕ) → RI k v w → L k (v.fn a) (w.fn a)
axiom into : (k : ℕ) (f g : ℕ → ℕ) → ((x : ℕ) → L (suc k) (f x) (g x)) → RI k (record { fn = f }) (record { fn = g })

it : (v w : W) (n : ℕ) → ((m : ℕ) → RI (suc m) v w) → L zero (v.fn n) (w.fn n)
it v w n q = grw (via, same, out, into, q)
";
    with(src, |c| admitted(c, &["it"]));
}

/// A guessed level serves if the wanted relation computes to the rule's at the sides in hand.
#[test]
fn a_guess_at_a_relation_that_computes_at_its_sides() {
    let src = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

axiom cc {ℓ} : ℕ
axiom f : ℕ → ℕ
axiom g : ℕ → ℕ
axiom Px : (ℕ → ℕ) → ℕ → ℕ → Type 0
axiom Ax : (ℕ → ℕ) → ℕ → ℕ → Type 0

abbrev Cs : (ℕ → ℕ) → ℕ → ℕ → Type 0
Cs F zero b = Px F zero b
Cs F (suc a) b = ℕ

axiom via : (F : ℕ → ℕ) (a b c : ℕ) → Ax F a b → Ax F b c → Ax F a c
axiom mono : (F : ℕ → ℕ) (a b : ℕ) → Cs F a b → Ax F (g a) (g b)
axiom rule {ℓ} : Px (λ x. cc {ℓ}) zero (f zero)

it : (n : ℕ) → Ax (λ x. cc {1}) (g (f zero)) n → Ax (λ x. cc {1}) (g zero) n
it n k = grw (via, mono, rule) k
";
    with(src, |c| admitted(c, &["it"]));
}

/// A part that shows only under a binder of the congruence's side is entered, if that side is read for an argument that stays.
#[test]
fn a_part_under_a_type_former_with_binders() {
    let src = "mod _ (R : Type 0 → Type 0 → Type 0) (tr : (A B C : Type 0) → R A B → R B C → R A C) (X Y Z : Type 0) (h : R X Y) where
  pair : ((A B C : Type 0) → R A B → R (A × C) (B × C)) → R (Y × Z) Z → R (X × Z) Z
  pair mono k = grw (tr, mono, h) k
  function : ((A B C : Type 0) → R A B → R (C → A) (C → B)) → R (Z → Y) Z → R (Z → X) Z
  function mono k = grw (tr, mono, h) k
  nothing-stays : ((A B : Type 0) → R A B → R (A × Z) (B × Z)) → R (Y × Z) Z → R (X × Z) Z
  nothing-stays mono k = grw (tr, mono, h) k
";
    with(src, |c| {
        admitted(c, &["pair", "function"]);
        let refused = verdict(c, "nothing-stays").1;
        assert_eq!(refused, Some(EK::RewriteNoOccurrence));
    });
}
