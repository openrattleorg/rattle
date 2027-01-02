// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A goal is shown as it is stated and then COMPUTED: a call is opened where something fires, or where that makes a long call much shorter (see
//! `values/simplified.rs`).

use crate::session::{
    Cache, CheckOptions, Checked, DeclReport, Fault, FaultAt, MemoryModules, check_with,
    check_with_fault,
};

/// A small verification condition: a function by cases on the command, in continuation style, that computes a type.
const PRE: &str = "\
data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

infix 4 ◌≡◌
abbrev ◌≡◌ : {A : Type 0} → A → A → Type 0
◌≡◌ {A = A} a b = (i : 𝕀) → A [ i = 0 ↦ a | i = 1 ↦ b ]

data Bool : Type 0 where
  true : Bool
  false : Bool

abbrev not : Bool → Bool
not true = false
not false = true

data L (A : Type 0) : Type 0 where
  nil : L A
  cons : A → L A → L A

abbrev len : {A : Type 0} → L A → ℕ
len nil = zero
len (cons x xs) = suc (len xs)

abbrev T : Bool → Type 0
T true = Unit {0}
T false = ⊥

abbrev ltb : ℕ → ℕ → Bool
ltb n zero = false
ltb zero (suc m) = true
ltb (suc n) (suc m) = ltb n m

infix 4 ◌<◌
abbrev ◌<◌ : ℕ → ℕ → Type 0
a < b = T (ltb a b)

abbrev when : Bool → Type 0 → Type 0
when true X = X
when false X = ⊥

data Cmd : Type 0 where
  skip : Cmd
  seq : Cmd → Cmd → Cmd
  load : ℕ → Cmd
  test : ℕ → Cmd → Cmd → Cmd
  guard : ℕ → Cmd

abbrev branch : Bool → Type 0 → Type 0 → Type 0
branch b X Y = (T b → X) × (T (not b) → Y)

abbrev wp : Cmd → L ℕ → (L ℕ → Type 0) → Type 0
wp skip s Q = Q s
wp (seq a b) s Q = wp a s (λ s'. wp b s' Q)
wp (load i) s Q = (i < len s) × Q (cons i s)
wp (test i a b) s Q = branch (ltb i (len s)) (wp a s Q) (wp b s Q)
wp (guard i) s Q = when (ltb i (suc (suc zero))) (Q s)

abbrev Computes : Cmd → Type 0
Computes c = (s : L ℕ) → wp c s (λ s'. len s' ≡ len s)

";

fn check(text: &str) -> Checked {
    let src = format!("{PRE}{text}");
    antt_terms::with_large_stack(move |stack| {
        let options = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(stack)
        };
        check_with(
            &src,
            "lib.App",
            &mut MemoryModules(Default::default()),
            options,
        )
    })
}

fn decl<'c>(c: &'c Checked, name: &str) -> &'c DeclReport {
    (c.decls.iter().find(|d| d.name == name))
        .unwrap_or_else(|| panic!("no {name}: {:?}", c.stopped))
}

fn goal(c: &Checked, name: &str) -> String {
    crate::report::goal_type_text(&decl(c, name).goals[0])
}

/// The condition of a piece of code is computed: each call of `wp` fires on the code, `Computes` and `branch`, which only stand for a Π and a Σ,
/// are opened where a proof's next step hangs on them, and what is stuck on a variable keeps its name (`len s`, `0 < len s`).
#[test]
fn a_goal_is_computed_where_something_fires() {
    let c = check(
        "a : Computes (seq (load zero) (test (suc zero) skip (load zero)))
a = ?

b : Computes (seq (guard zero) (load zero))
b = ?
",
    );
    // (over one line's room: laid out by shape)
    assert_eq!(
        goal(&c, "a"),
        "(s : L ℕ) →
        0 < len s
      × ( ( T (ltb 0 (len s)) →
              suc (len s) ≡ len s )
      × ( T (not (ltb 0 (len s))) →
              Unit {0}
            × suc (suc (len s)) ≡ len s ))
    (computed from: Computes (seq (load 0) (test 1 skip (load 0))))"
    );
    assert_eq!(
        goal(&c, "b"),
        "Computes (seq (guard 0) (load 0))  (computed: (s : L ℕ) → 0 < len s × suc (len s) ≡ len s)"
    );
    // (the normal form is still in the report)
    let shown = decl(&c, "b").goals[0].goal.as_ref().expect("a type");
    assert_eq!(
        shown.normal.as_deref(),
        Some("(s : L ℕ) → T (ltb 0 (len s)) × Path ℕ (suc (len s)) (len s)")
    );
}

/// The line of a `tcoe` stops at the family's parameters, also before an implicit or an instance index, and the printed goal reads back. The first parameter is a block's, which is not written.
#[test]
fn a_tcoe_before_an_index_that_is_not_written_pastes_back() {
    for indices in ["{X : Type 0} → L X", "⦃u : Unit {0}⦄ → L ⊥"] {
        let text = |body: &str| {
            format!(
                "mod _ (B : Type 0) where\n  data E (A : Type 0) : {indices} → Type 1 where\n\n  t : (xs : L ⊥) (p : E ℕ xs) (P : E ℕ xs → Type 0) → P (coe 0 1 (k. E ℕ xs) p)\n  t xs p P = {body}\n"
            )
        };
        let shown = goal(&check(&text("?")), "t");
        assert!(shown.contains("tcoe 0 1 (k. E ℕ) p"), "{shown}");
        let (stated, _) = shown.split_once("  (").unwrap_or((&shown, ""));
        let pasted = check(&text(&format!("let it : {stated} = ? in it")));
        assert!(decl(&pasted, "t").errors.is_empty(), "{stated}");
    }
}

/// A system under two faces is written under the first, or it would be read against that.
#[test]
fn a_system_under_two_faces_pastes_back() {
    let stated = "G ([ i = 0 ↦ [ j = 0 ↦ a | j = 1 ↦ b ] ])";
    for rest in ["[ j = 0 ∨ j = 1 ] → ℕ", "(([ j = 0 ∨ j = 1 ] → ℕ) [ ])"] {
        let text = format!(
            "t : (i j : 𝕀) (a b : ℕ) (G : ([ i = 0 ] → {rest}) → Type 0) → {stated}\nt i j a b G = ?\n"
        );
        assert_eq!(goal(&check(&text), "t"), stated);
    }
}

/// The line of a `tcoe` keeps its data type's name where a `let` has the line, or its head, for its definition.
#[test]
fn a_tcoe_is_not_shown_along_a_let() {
    for definition in ["ℕ → Type 0 = E a b", "ℕ → ℕ → Type 0 = E a"] {
        let text = |body: &str| {
            format!(
                "data E (a b : ℕ) : ℕ → Type 0 where\n\nt : (a b : ℕ) (p : E a b 0) (P : E a b 0 → Type 0) → P (coe 0 1 (k. E a b 0) p)\nt a b p P = let F : {definition} in {body}\n"
            )
        };
        let shown = goal(&check(&text("?")), "t");
        assert!(shown.contains("tcoe 0 1 (k. E a b) p"), "{shown}");
        let (stated, _) = shown.split_once("  (").unwrap_or((&shown, ""));
        let pasted = check(&text(&format!("let it : {stated} = ? in it")));
        assert!(decl(&pasted, "t").errors.is_empty(), "{stated}");
    }
}

/// A call that comes to a long list stays the call, also as the tail of a list. A short one is computed, and so is what a long one is used for.
#[test]
fn a_call_that_comes_to_a_long_list_stays_the_call() {
    let c = check(
        "abbrev rep : ℕ → ℕ → L ℕ
rep zero x = nil
rep (suc n) x = cons x (rep n x)

abbrev more : L ℕ → L ℕ
more nil = nil
more (cons x xs) = cons x (cons x xs)

a : (f : L ℕ → L ℕ → ℕ) → f (rep 64 0) (rep 2 0) ≡ len (rep 64 0)
a f = ?

b : (f : L ℕ → ℕ) (xs : L ℕ) → f (cons 1 (rep 70 0)) ≡ f (more (cons 1 xs))
b f xs = ?

abbrev pair : ℕ → L (L ℕ)
pair zero = nil
pair (suc n) = cons (go 64) nil
  where
    go : ℕ → L ℕ
    go zero = nil
    go (suc k) = cons n (go k)

c : (f : L (L ℕ) → ℕ) → f (pair 1) ≡ 0
c f = ?
",
    );
    let computed = |name: &str| decl(&c, name).goals[0].computed.clone();
    // (no text here can name `go`)
    let written_out = computed("c").expect("computed");
    assert!(
        written_out.starts_with("f (cons (cons 0 (cons 0 ") && !written_out.contains("go"),
        "{written_out}"
    );
    assert_eq!(
        computed("a").as_deref(),
        Some("f (rep 64 0) (cons 0 (cons 0 nil)) ≡ 64")
    );
    assert_eq!(
        computed("b").as_deref(),
        Some("f (cons 1 (rep 70 0)) ≡ f (cons 1 (cons 1 xs))")
    );
}

/// Of the calls on the way to a long list, a long one gives way to a much shorter one, and one that the place cannot write to the next.
#[test]
fn a_long_call_that_comes_to_a_long_list_gives_way_to_the_call_that_makes_it() {
    let c = check(
        "abbrev rep : ℕ → ℕ → L ℕ
rep zero x = nil
rep (suc n) x = cons x (rep n x)

abbrev get : ℕ → L (L ℕ) → L ℕ
get n nil = nil
get zero (cons x xs) = x
get (suc n) (cons x xs) = get n xs

abbrev onto : ℕ → L ℕ → L ℕ
onto zero xs = xs
onto (suc n) xs = onto n (cons n xs)

abbrev zeros : ℕ → L ℕ
zeros n = rep n 0

abbrev table : L ℕ
table = rep 64 1

abbrev model : ℕ → ℕ → ℕ → ℕ → record { now : L ℕ; then : ℕ }
model a b c d = record { now = table; then = a }

abbrev pair : ℕ → L (L ℕ)
pair zero = nil
pair (suc n) = cons (go n) nil
  where
    go : ℕ → L ℕ
    go k = rep 64 k

row : (f : L ℕ → ℕ) (a b : L ℕ) → f (get 2 (cons a (cons b (cons (rep 64 0) nil)))) ≡ 0
row f a b = ?

grown : (f : L ℕ → ℕ) (a : L ℕ) → f (get 1 (cons a (cons (onto 64 nil) nil))) ≡ 0
grown f a = ?

field : (f : L ℕ → ℕ) (a b : ℕ) → f (model a b a b).now ≡ 0
field f a b = ?

hidden : (f : L (L ℕ) → ℕ) → f (pair 8) ≡ 0
hidden f = ?

short : (f : L ℕ → ℕ) → f (zeros 64) ≡ len (zeros 64)
short f = ?
",
    );
    let computed = |name: &str| decl(&c, name).goals[0].computed.clone();
    for (name, shown) in [
        ("row", "f (rep 64 0) ≡ 0"),
        // (not a later call of `onto`, which holds the list so far)
        ("grown", "f (onto 64 nil) ≡ 0"),
        ("field", "f table ≡ 0"),
        ("hidden", "f (cons (rep 64 7) nil) ≡ 0"),
        ("short", "f (zeros 64) ≡ 64"),
    ] {
        assert_eq!(computed(name).as_deref(), Some(shown), "{name}");
    }
}

/// A name that a match defines as `inr x` is written for that value where it is handed on, and not for the same value at another type.
#[test]
fn a_name_that_a_match_defines_is_not_written_at_another_type() {
    let c = check(
        "data Either (A B : Type 0) : Type 0 where
  inl : A → Either A B
  inr : B → Either A B

abbrev other : (A B C : Type 0) → B → Either A C → Either B C
other A B C b (inl a) = inl b
other A B C b (inr c) = inr c

abbrev kept : (A C : Type 0) → Bool → Either A C → Either A C
kept A C true e = e
kept A C false e = e

elsewhere : (A B C : Type 0) (b : B) (K : Either B C → Type 0) (e : Either A C) → K (other A B C b e)
elsewhere A B C b K (inl a) = ?
elsewhere A B C b K e = ?

here : (A C : Type 0) (K : Either A C → Type 0) (e : Either A C) → K (kept A C true e)
here A C K (inl a) = ?
here A C K e = ?
",
    );
    let computed = |name: &str| decl(&c, name).goals[1].computed.clone();
    assert_eq!(computed("elsewhere").as_deref(), Some("K (inr x)"));
    assert_eq!(computed("here").as_deref(), Some("K e"));
}

/// A case of `dear` has a normal form beyond the display's steps. A stuck call of it is shown without that case.
#[test]
fn a_refusal_shows_its_sides_computed_though_a_stuck_calls_case_is_dear() {
    let big = format!("{}(suc zero){}", "(dbl ".repeat(17), ")".repeat(17));
    let c = check(&format!(
        "abbrev dbl : ℕ → ℕ\ndbl zero = zero\ndbl (suc n) = suc (suc (dbl n))\n\
         abbrev dear : ℕ → ℕ\ndear zero = {big}\ndear (suc n) = suc (dear n)\n\
         t : (n : ℕ) → dear (suc n) ≡ dear n\nt n = λ i. dear n\n\
         g : (n : ℕ) → dear (suc n) ≡ dear n\ng n = ?\n\
         hid : ℕ\nhid = zero\nabbrev add : ℕ → ℕ → ℕ\nadd zero m = m\nadd (suc n) m = suc (add n m)\n\
         abbrev behind : ℕ → ℕ\nbehind zero = add hid {big}\nbehind (suc n) = suc (behind n)\n\
         data Tag : L ℕ → Type 0 where\n  tag : (l : L ℕ) → Tag l\n\
         u : (n : ℕ) → Tag (cons (behind n) nil) → Tag (cons (dear n) nil)\nu n x = x\n"
    ));
    let shown = goal(&c, "g");
    assert!(!shown.contains("not shown"), "{shown}");
    // (what an `unfolding` line could open is still looked for as where there is no normal form)
    let told = format!("{:?}", decl(&c, "u").notes);
    assert!(told.contains("unfolding hid"), "{told}");
    let said = decl(&c, "t").errors[0].words().into_owned();
    assert!(
        said.contains("`suc (dear n)`") && !said.contains("200000 steps"),
        "{said}"
    );
}

/// Where a call comes to a variable's projections, an argument that it never looks at is not computed, however dear it is: the goal is shown to its end.
#[test]
fn an_argument_that_the_call_never_looks_at_is_not_computed() {
    let rounds = format!("{}(suc zero){}", "(dbl ".repeat(22), ")".repeat(22));
    let c = check(&format!(
        "abbrev dbl : ℕ → ℕ\ndbl zero = zero\ndbl (suc n) = suc (suc (dbl n))\n\
         abbrev spin : ℕ → ℕ → ℕ\nspin zero m = m\nspin (suc n) m = spin n m\n\
         abbrev hd : L (ℕ × ℕ) → ℕ × ℕ\nhd nil = (zero, zero)\nhd (cons p ps) = p\n\
         abbrev get : L (ℕ × ℕ) × ℕ → ℕ\nget rows = (hd rows.0).0\n\
         g : (p : ℕ × ℕ) → get (cons p nil, spin {rounds} zero) ≡ len (cons zero nil)\ng p = ?\n"
    ));
    assert_eq!(decl(&c, "g").goals[0].computed.as_deref(), Some("p.0 ≡ 1"));
}

/// A goal lists the projections from variables in scope that its type shows: of the computed form, or else of the normal form.
#[test]
fn a_goal_lists_the_projections_that_it_shows() {
    let c = check(
        "record In : Type 0 where
  a : ℕ
  l : L ℕ

record Out : Type 0 where
  inner : In
  n : ℕ

abbrev first : Bool → Out → ℕ
first true c = c.inner.a
first false c = c.n

abbrev Short : In → Type 0
Short i = len i.l ≡ i.a

data At : In → Type 0 where
  at : (i : In) → At i

computed : (c d : Out) → first true c ≡ first false d
computed c d = ?

unfolded : (c : Out) → Short c.inner
unfolded c = ?

stated : (c : Out) → At c.inner × (c.inner.a ≡ c.inner.a)
stated c = ?

bound : (c : Out) → L ((d : Out) → d.n ≡ c.n)
bound c = ?

none : (c : Out) → ℕ
none c = ?

label : (c : Out) → record {c : Out; y : At c.inner} × (c.n ≡ zero)
label c = ?

abbrev W : Out → Type 0
W o = record {c : Out; y : o.n ≡ zero; w : At c.inner}

hidden : (c : Out) → W c
hidden c = ?

waits : (c : Out) → ℕ
waits c = let x : c.n ≡ ? = ? in zero
",
    );
    let listed = |name, hole: usize| {
        let all = decl(&c, name).goals[hole].projections.as_ref()?;
        let each = all
            .iter()
            .map(|p| format!("{}.{}", p.variable, p.labels.join(".")));
        Some(each.collect::<Vec<_>>().join(" "))
    };
    for (name, shown) in [
        ("computed", "c.inner.a d.n"),
        ("unfolded", "c.inner.l c.inner.a"),
        ("stated", "c.inner c.inner.a"),
        ("bound", "c.n"),
        ("none", ""),
        ("label", "c.n"),
        ("hidden", "c.n"),
    ] {
        assert_eq!(listed(name, 0).as_deref(), Some(shown), "{name}");
    }
    assert_eq!(listed("waits", 1), None);
}

/// A call that is stuck stays a call, and its arguments are computed by the same rule. A call that has fired on one argument and waits on
/// another counts as stuck: `ltb i 2`, not the eliminator that is left of it.
#[test]
fn a_stuck_call_stays_and_its_arguments_are_computed() {
    let c = check(
        "c : (s : L ℕ) (i : ℕ) → wp (seq (guard i) (load zero)) s (λ s'. len s' ≡ len s)
c s i = ?

f : (s : L ℕ) → len (cons zero s) ≡ len s
f s = ?

h : (s : L ℕ) → ltb (suc zero) (suc (len s)) ≡ true
h s = ?
",
    );
    let waits = "(`len s` computes no further: `len` matches on `s`)";
    assert_eq!(
        goal(&c, "c"),
        format!(
            "wp (seq (guard i) (load 0)) s (λ s'. len s' ≡ len s)  (computed: when (ltb i 2) (0 < len s × suc (len s) ≡ len s))  {waits}"
        )
    );
    assert_eq!(
        goal(&c, "f"),
        format!("len (cons 0 s) ≡ len s  (computed: suc (len s) ≡ len s)  {waits}")
    );
    // (a clause of `ltb` has fired, and the recursive call that it left is shown as that call)
    assert_eq!(
        goal(&c, "h"),
        format!("ltb 1 (suc (len s)) ≡ true  (computed: ltb 0 (len s) ≡ true)  {waits}")
    );
}

/// Where nothing fires the computed form reads as the type does, and is not said: the goal shows its normal form, as it did.
#[test]
fn where_nothing_fires_the_normal_form_is_shown() {
    let c = check(
        "d : (s : L ℕ) → zero < len s
d s = ?

e : (s : L ℕ) → zero < len (cons zero s)
e s = ?
",
    );
    assert_eq!(
        goal(&c, "d"),
        "0 < len s  (unfolded: T (ltb 0 (len s)))  (`len s` computes no further: `len` matches on `s`)"
    );
    assert_eq!(decl(&c, "d").goals[0].computed, None);
    assert_eq!(goal(&c, "e"), "0 < len (cons 0 s)  (computed: Unit {0})");
}

/// Where the type alone tells how a proof begins, a definition that stands for a record type is opened, as one that stands for a Π or a Σ is: the unit
/// type is an empty record, and `tt` is all that can be written there. In an argument it stays.
#[test]
fn a_definition_that_stands_for_a_record_type_is_opened_where_a_proof_begins() {
    let c = check(
        "record Both : Type 0 where
  one : ℕ
  two : ℕ

abbrev Nothing : ℕ → Type 0
Nothing n = Unit {0}

abbrev Pair : ℕ → Type 0
Pair n = Both

u : (n : ℕ) → Nothing n × Pair n × T (ltb n zero) × when (ltb n (suc zero)) (Nothing n)
u n = ?
",
    );
    assert_eq!(
        decl(&c, "u").goals[0].computed.as_deref(),
        Some("Unit {0} × Both × ⊥ × when (ltb n 1) (Nothing n)")
    );
}

/// `First` comes to its own argument `A`, which is what a proof has to give. It stays in an argument of a call that stays, behind another definition, and where the argument cannot be written.
#[test]
fn a_definition_that_hands_on_an_argument_gives_way_where_a_proof_begins() {
    let c = check(
        "abbrev itself : (G : Type 0) → G → G
itself G g = g

abbrev First : {A : Type 0} {B : A → Type 0} → ((a : A) × B a → (a : A) × B a) → Type 0
First {A = A} f = A

abbrev Also : (A : Type 0) → (A → Type 0) → Type 0
Also A B = (a : A) × B a

abbrev Small : ℕ → Type 0
Small n = zero < n

closed : ℕ → Type 0
closed n = ℕ

abbrev N : Type 0 → ℕ → Type 0
N X n = record
  { low : First (itself (Also (Small n) (λ low. ℕ)))
  ; shut : First (itself (Also (closed n) (λ low. ℕ)))
  ; any : First (itself (Also X (λ low. ℕ)))
  ; within : L (First (itself (Also X (λ low. ℕ))))
  }

u : (X : Type 0) (n : ℕ) → N X n
u X n = ?

abbrev Behind : ℕ → Type 0
Behind n = First (itself (Also (Small n) (λ low. ℕ)))

abbrev Dom : {A : Type 0} → (A → A) → Type 0
Dom {A = A} f = A

v : {A : Type 0} (f : A → A) (n : ℕ) → Behind n × Dom f × T true
v f n = ?
",
    );
    assert_eq!(
        decl(&c, "u").goals[0].computed.as_deref(),
        Some("record {low : Small n; shut : closed n; any : X; within : L X}")
    );
    assert_eq!(
        decl(&c, "v").goals[0].computed.as_deref(),
        Some("Behind n × Dom f × Unit {0}")
    );
}

/// In an argument of a call that stays: no clause fires under a λ whose body is code, and a bare name stays.
#[test]
fn under_a_lambda_in_an_argument_no_clause_fires_and_a_bare_name_stays() {
    let c = check(
        "abbrev prog : Cmd
prog = seq (load zero) skip

abbrev twice : Bool → (L ℕ → Type 0) → L ℕ → Type 0
twice true K s = K s
twice false K s = K (cons zero s)

abbrev runs : Bool → Cmd → Type 0
runs true c = Unit {0}
runs false c = ⊥

k : (b : Bool) (s : L ℕ) → twice b (λ s'. wp prog s' (λ s''. len s'' ≡ len s)) s
k b s = ?

n : (b : Bool) → runs b prog × runs true prog
n b = ?
",
    );
    assert_eq!(decl(&c, "k").goals[0].computed, None);
    assert_eq!(
        decl(&c, "n").goals[0].computed.as_deref(),
        Some("runs b prog × Unit {0}")
    );
}

/// A λ whose body is written as an equation or a product states something: clauses fire under it.
#[test]
fn under_a_lambda_that_states_something_clauses_fire() {
    let c = check(
        "abbrev made : Bool → (ℕ → Type 0) → Type 0
made true P = P zero
made false P = ⊥

e : (b : Bool) (s : L ℕ) → made b (λ n. len (cons n s) ≡ n)
e b s = ?

p : (b : Bool) (s : L ℕ) → made b (λ n. T (not true) × (n ≡ n))
p b s = ?

abbrev twice : Cmd → Cmd
twice c = seq c c

long : (b : Bool) (s : L ℕ) → made b (λ n. wp (twice (twice (twice (twice (load n))))) s (λ t. len t ≡ n) × (n ≡ n))
long b s = ?

abbrev dbl : ℕ → ℕ
dbl zero = zero
dbl (suc n) = suc (suc (dbl n))

abbrev even : ℕ → Bool
even zero = true
even (suc n) = not (even n)

abbrev dear : ℕ → ℕ
dear n = dbl (dbl (dbl (dbl (dbl (dbl (dbl (dbl n)))))))

beside : (b : Bool) (s : L ℕ) → made b (λ n. T (even (dear (dear (suc zero)))) × (n ≡ n)) × (len (cons zero s) ≡ zero)
beside b s = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("e"), Some("made b (λ n. suc (len s) ≡ n)"));
    assert_eq!(computed("p"), Some("made b (λ n. ⊥ × n ≡ n)"));
    // (it would be many times as long)
    assert_eq!(computed("long"), None);
    // (the steps run out under the λ: the rest is shown as if it had not been tried)
    let beside = computed("beside").expect("computed");
    assert!(beside.ends_with("suc (len s) ≡ 0"), "{beside}");
}

/// A goal whose computed form takes more steps than a normal form may is still shown to its end.
#[test]
fn a_holes_computed_form_has_more_steps_than_a_normal_form() {
    let rounds = format!("{}(suc zero){}", "(dbl ".repeat(16), ")".repeat(16));
    let c = check(&format!(
        "abbrev dbl : ℕ → ℕ\ndbl zero = zero\ndbl (suc n) = suc (suc (dbl n))\n\
         abbrev spin : ℕ → ℕ → ℕ\nspin zero m = m\nspin (suc n) m = spin n m\n\
         g : (n : ℕ) → spin {rounds} n ≡ len (cons zero nil)\ng n = ?\n"
    ));
    let g = &decl(&c, "g").goals[0];
    assert!(g.normal_note.is_some(), "the normal form fits its steps");
    assert_eq!(g.computed.as_deref(), Some("n ≡ 1"));
}

/// What the display's steps do not reach is left out, and the rest is shown: the first things that a long condition asks come first.
#[test]
fn a_long_condition_is_shown_as_far_as_the_steps_reach() {
    let c = check(
        "abbrev many : ℕ → Cmd
many zero = skip
many (suc n) = seq (load zero) (many n)

abbrev ten : ℕ → ℕ
ten n = suc (suc (suc (suc (suc (suc (suc (suc (suc (suc n)))))))))

abbrev times : ℕ → ℕ → ℕ
times zero m = zero
times (suc n) m = plus' m (times n m)
  where
    plus' : ℕ → ℕ → ℕ
    plus' zero k = k
    plus' (suc j) k = suc (plus' j k)

l : Computes (many (times (ten zero) (times (ten zero) (times (ten zero) (ten zero)))))
l = ?

abbrev even : ℕ → Bool
even zero = true
even (suc zero) = false
even (suc (suc n)) = even n

abbrev Row : ℕ → Type 0
Row zero = ⊥
Row (suc n) = T (even (times (suc n) (times (ten zero) (ten (ten zero))))) × Row n

r : Row (times (ten zero) (ten zero))
r = ?

abbrev ARowUnderANameThatIsLongEnoughToHaveTheGoalLaidOutInLinesAndNotOnOneLineOfAHundredAndSixtyBytes : Type 0
ARowUnderANameThatIsLongEnoughToHaveTheGoalLaidOutInLinesAndNotOnOneLineOfAHundredAndSixtyBytes = Row (times (ten zero) (ten zero))

r' : ARowUnderANameThatIsLongEnoughToHaveTheGoalLaidOutInLinesAndNotOnOneLineOfAHundredAndSixtyBytes
r' = ?
",
    );
    let g = &decl(&c, "l").goals[0];
    // (the normal form takes more steps than a display has, and until now nothing was shown of such a goal)
    let note = g.normal_note.as_deref().expect("no normal form");
    assert!(
        note.starts_with("computing it took more than 200000 steps"),
        "{note}"
    );
    let computed = g.computed.as_deref().expect("shown in part");
    // (what a cut text shows whole reads as usual)
    assert!(
        computed.starts_with("(s : L ℕ) → 0 < len s × (Unit {0} × "),
        "{computed}"
    );
    assert!(computed.len() > crate::report::WHOLE_IN_TEXT, "{computed}");
    // (It is laid out by shape, though the form is longer than what is printed of it. That there is no normal form is not said
    // under a computed form that is shown; the record keeps it.)
    let text = crate::report::goal_type_text(g);
    assert!(
        text.starts_with("(s : L ℕ) →\n        0 < len s\n      × ( Unit {0}\n"),
        "{text}"
    );
    assert!(
        text.contains("\n    (computed from: Computes (many (times (ten 0) ")
            && text.contains("does not paste back")
            && !text.contains("normal form not shown"),
        "{text}"
    );
    // (each component takes some thousands of steps: those that the steps reach are shown, and the rest is said not to be reached)
    let g = &decl(&c, "r").goals[0];
    let computed = g.computed.as_deref().expect("shown in part");
    assert!(
        computed.starts_with("Unit {0} × (Unit {0} × ("),
        "{computed}"
    );
    assert!(computed.contains(" × …[not reached])"), "{computed}");
    // (Such a form is short, and yet not whole: a display that leaves something out does not give way to it.)
    let g = &decl(&c, "r'").goals[0];
    let computed = g.computed.as_deref().expect("shown in part");
    assert!(computed.contains(antt_text::show::NOT_REACHED) && computed.len() < 1_000);
    let text = crate::report::goal_type_text(g);
    assert!(
        !g.by_shape.as_ref().expect("a display").whole
            && text.contains("\n    × ")
            && text.contains("does not paste back"),
        "{text}"
    );
}

const MORE: &str = "\
dbl : ℕ → ℕ
dbl zero = zero
dbl (suc n) = suc (suc (dbl n))

abbrev ite : Bool → ℕ → ℕ → ℕ
ite true a b = a
ite false a b = b

abbrev even : ℕ → Bool
even zero = true
even (suc zero) = false
even (suc (suc n)) = even n

";

/// A clause has fired: of a function that is abstract and unfolds here by the `unfolding` line; where what it leaves is a bare variable, or a variable
/// applied, on which nothing waits. A call that a fired clause leaves is shown under the function's own name, not under that of the definition
/// that holds its body.
#[test]
fn what_counts_as_a_clause_that_has_fired() {
    let c = check(&format!(
        "{MORE}sealed : (n : ℕ) (s : L ℕ) → len (cons zero s) ≡ dbl (suc n)
unfolding dbl
sealed n s = ?

bare : (x y : ℕ) (s : L ℕ) → len (cons zero s) ≡ ite true x y
bare x y s = ?

applied : (Q : L ℕ → Type 0) (s : L ℕ) → (zero < len (cons zero s)) × wp skip s Q
applied Q s = ?

abbrev uses : ℕ → Bool → ℕ
uses n true = dbl n
uses n false = n

left : (n : ℕ) (s : L ℕ) → len (cons zero s) ≡ uses n true
unfolding dbl
left n s = ?
"
    ));
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("sealed"), Some("suc (len s) ≡ suc (suc (dbl n))"));
    assert_eq!(computed("bare"), Some("suc (len s) ≡ x"));
    assert_eq!(computed("applied"), Some("Unit {0} × Q s"));
    assert_eq!(computed("left"), Some("suc (len s) ≡ dbl n"));
}

/// A case that takes a tuple apart is made a definition of its own, under a name that no text can write. A clause that fires through one has fired, and the
/// name is not shown.
#[test]
fn a_clause_fires_through_a_case_that_antt_made_a_definition() {
    let c = check(
        "abbrev pick : ℕ → ℕ × ℕ → ℕ
pick zero (a , b) = a
pick (suc n) (a , b) = b

pair : (x y : ℕ) → pick zero (x , y) ≡ y
pair x y = ?

variable : (p : ℕ × ℕ) → pick (suc zero) p ≡ zero
variable p = ?

stuck : (n : ℕ) (p : ℕ × ℕ) → pick n p ≡ zero
stuck n p = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("pair"), Some("x ≡ y"));
    assert_eq!(computed("variable"), Some("p.1 ≡ 0"));
    assert_eq!(computed("stuck"), None);
}

/// No clause has fired: where the outer of two nested patterns has matched and the inner waits; where a pattern has only taken a tuple apart; where a
/// coercion is stuck. The call stays, and if nothing else fires there is no computed form.
#[test]
fn what_counts_as_stuck() {
    let c = check(&format!(
        "{MORE}nested : (n : ℕ) → T (even (suc n))
nested n = ?

abbrev z : ℕ × ℕ → Bool
z (zero , m) = true
z (suc n , m) = false

tuple : (x y : ℕ) → T (z (x , y))
tuple x y = ?

abbrev carry : (A : 𝕀 → Type 0) → A 0 → A 1
carry A a = coe 0 1 (i. A i) a

coercion : (A : 𝕀 → Type 0) (a : A 0) (P : A 1 → Type 0) (s : L ℕ) → P (carry A a) × (zero < len (cons zero s))
coercion A a P s = ?
"
    ));
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("nested"), None);
    assert_eq!(computed("tuple"), None);
    assert_eq!(computed("coercion"), Some("P (carry A a) × Unit {0}"));
}

/// A projection that waits on a call. It has not fired where the call only stands for something stuck: the call stays as it was written. It has fired where
/// the call is a record.
#[test]
fn a_projection_of_a_call() {
    let c = check(
        "record Mag : Type 0 where
  mul : ℕ → ℕ → ℕ

hidden : Mag → Mag
hidden m = m

abbrev stands : Mag → Mag
stands m = hidden m

abbrev made : Mag → Mag
made m = record { mul = λ a b. suc (m.mul b a) }

p : (m : Mag) (a b : ℕ) (s : L ℕ) → (stands m).mul a b ≡ len (cons zero s)
p m a b s = ?

q : (m : Mag) (a b : ℕ) → (made m).mul a b ≡ zero
q m a b = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("p"), Some("(stands m).mul a b ≡ suc (len s)"));
    assert_eq!(computed("q"), Some("suc (m.mul b a) ≡ 0"));
}

/// What an opened name computes to is printed by that name again, and a definition over it stays unless a clause fires.
#[test]
fn a_computed_form_keeps_the_opened_names() {
    let c = check(
        "record P (s : L ℕ) (n : ℕ) : Type 0 where

record Ops : Type 1 where
  ◌∗◌ : L ℕ → L ℕ → L ℕ
  size : L ℕ → ℕ
  ◌⊨◌ : L ℕ → ℕ → Type 0
  Word : Type 0
  ◌≈◌ : ℕ → ℕ → Type 0
  infixr 35 ◌∗◌
  infix 20 ◌⊨◌ ◌≈◌

join : ℕ → L ℕ → L ℕ → L ℕ
join k s t = s

abbrev ops : ℕ → Ops
ops k = record { ◌∗◌ = join k; size = len; ◌⊨◌ = λ (s : L ℕ) n. P s n; Word = L ℕ; ◌≈◌ = ◌≡◌ }

mod _ (k : ℕ) where
  open ops k use ◌∗◌, size, ◌⊨◌, Word, ◌≈◌

  stays : (s t : L ℕ) → s ∗ t ⊨ size s → ℕ
  stays = ?

  an_operator : (n : ℕ) → n ≈ n
  an_operator n = ?

  begins : (s t : L ℕ) → s ∗ t ⊨ size s
  begins s t = ?

  in_a_field : (s : L ℕ) → record { it : s ⊨ size s }
  in_a_field s = ?

  with_a_binder : (s : L ℕ) → record { s as x : ℕ; so : s ⊨ x }
  with_a_binder s = ?

  abbrev twice : L ℕ → L ℕ
  twice s = s ∗ s

  abbrev one_more : L ℕ → ℕ
  one_more s = size (cons zero s)

  over_it : (s : L ℕ) → twice s ⊨ one_more s → ℕ
  over_it s = ?

  fires : (s : L ℕ) → s ∗ s ⊨ size (cons zero s) → ℕ
  fires s = ?

  at_another : (j : ℕ) (s : L ℕ) → (ops j).◌∗◌ s s ⊨ zero → ℕ
  at_another j s = ?

  a_whole_type : (Word → ℕ) → ℕ
  a_whole_type = ?

outside : (k : ℕ) (s : L ℕ) → P ((ops k).◌∗◌ s s) zero
outside k s = ?

over_it_outside : (k : ℕ) (s : L ℕ) → P (twice k s) zero
over_it_outside k s = ?

record One : Type 1 where
  on : L ℕ → L ℕ
  Ty : Type 0

abbrev pick : ℕ → ℕ → Type 0 → One
pick zero k A = record { on = cons k; Ty = A }
pick (suc n) k A = record { on = join k nil; Ty = A }

same : L ℕ → L ℕ
same s = s

nil' : L ℕ
nil' = nil

abbrev plain : Type 0 → One
plain A = record { on = same; Ty = A }

mod _ (k : ℕ) where
  open pick zero k ℕ use on
  open plain ℕ use Ty

  abbrev through : L ℕ → L ℕ
  through s = on s

  abbrev Named : Type 0
  Named = Ty

  by_cases : (s : L ℕ) → P (through s) zero
  by_cases s = ?

  a_parameter : Named
  a_parameter = ?

abbrev second : ℕ → ℕ → ℕ → ℕ → L ℕ → L ℕ
second a b c d s = cons d s

abbrev long : ℕ → ℕ → ℕ → ℕ → One
long a b c d = record { on = second a b c d; Ty = ℕ }

mod _ (a b c d : ℕ) where
  open long a b c d use on as o

  gives_way : (s : L ℕ) → P (cons a (o s)) zero → P (cons a (o s)) zero
  gives_way s h = ?

record Boxed : Type 0 where
  it : ℕ

abbrev boxed : ℕ → Boxed
boxed k = record { it = k }

abbrev joins : ℕ → One
joins k = record { on = join k nil'; Ty = ℕ }

mod _ (k : ℕ) where
  open joins (boxed k).it use on as early
  open joins k use on as late

  as_it_stands : (s : L ℕ) → P (join k nil' s) zero
  as_it_stands s = ?

open plain ℕ use on as upon

with_no_block : (s : L ℕ) → P (upon s) zero
with_no_block s = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    let stated = |name| &decl(&c, name).goals[0].goal.as_ref().expect("a goal").glued;
    assert_eq!(computed("stays"), None);
    assert_eq!(computed("begins"), Some("P (s ∗ t) (size s)"));
    assert_eq!(computed("in_a_field"), Some("record {it : P s (size s)}"));
    assert_eq!(
        computed("with_a_binder"),
        Some("record {s as s' : ℕ; so : P s s'}")
    );
    assert_eq!(computed("by_cases"), Some("P (cons k s) 0"));
    assert_eq!(computed("a_parameter"), Some("ℕ"));
    assert_eq!(stated("as_it_stands"), "P (late s) 0");
    assert_eq!(computed("gives_way"), Some("P (cons a (cons d s)) 0"));
    let context = decl(&c, "gives_way").goals[0].context_text();
    assert!(
        context.contains("(computed: P (cons a (cons d s)) 0)"),
        "{context}"
    );
    assert_eq!(computed("an_operator"), Some("n ≡ n"));
    assert_eq!(computed("with_no_block"), None);
    assert_eq!(computed("over_it"), Some("twice s ⊨ suc (len s) → ℕ"));
    assert_eq!(computed("over_it_outside"), None);
    assert_eq!(computed("fires"), Some("s ∗ s ⊨ suc (len s) → ℕ"));
    assert_eq!(computed("at_another"), Some("join j s s ⊨ 0 → ℕ"));
    assert_eq!(computed("a_whole_type"), Some("(L ℕ → ℕ) → ℕ"));
    assert_eq!(computed("outside"), Some("P (join k s s) 0"));
}

/// A function whose recursion goes two below is compiled through `ℕ.Below`. The recursive call that a fired clause leaves is its eliminator applied to the
/// memo too, and is displayed as the call.
#[test]
fn a_recursion_that_goes_two_below_shows_its_call_once_a_clause_has_fired() {
    let c = check(&format!(
        "{MORE}two : (n : ℕ) → T (even (suc (suc n)))
two n = ?
"
    ));
    let computed = decl(&c, "two").goals[0]
        .computed
        .as_deref()
        .expect("a clause has fired");
    assert_eq!(computed, "T (even n)");
}

/// A case of a match at an indexed family takes the index equations by `Prim.J'`, and what that comes to is applied to the memo. At `Prim.refl` such a call has fired. It is not the
/// stuck call, though something in the memo is waited on: `Prim.J'` matches on its proof alone (a call that carries an equation waits on its proof alone;
/// a known fault, where this goal was 4 KB of raw eliminators).
#[test]
fn a_call_that_carries_an_equation_has_fired_at_refl_whatever_it_is_then_applied_to() {
    let c = check(
        "data Vec (A : Type 0) : ℕ → Type 0 where
  vnil : Vec A zero
  vcons : {n : ℕ} → A → Vec A n → Vec A (suc n)

mutual
  fa : {n : ℕ} → Vec ℕ n → ℕ
  fa vnil = zero
  fa (vcons x vnil) = zero
  fa (vcons x (vcons y v)) = fb v
  fb : {n : ℕ} → Vec ℕ n → ℕ
  fb vnil = zero
  fb (vcons x vnil) = zero
  fb (vcons x (vcons y v)) = fa v

g : (P : ℕ → Type 0) {m : ℕ} (v : Vec ℕ m) → P (fb (vcons zero (vcons zero v)))
unfolding fa
g P v = ?
",
    );
    let computed = decl(&c, "g").goals[0].computed.as_deref();
    assert_eq!(computed, Some("P (fa v)"));
}

/// The same where the variable that is waited on stands in an EARLIER argument of `Prim.J`: its endpoints.
#[test]
fn a_call_that_carries_an_equation_has_fired_at_refl_whatever_its_case_waits_on() {
    let c = check(
        "abbrev wf : ℕ → ℕ
wf n = J ℕ n (λ y _. ℕ) (elim n [ zero ↦ zero | suc k ↦ k ]) n Prim.refl

g : (P : ℕ → Type 0) (n : ℕ) → P (wf n)
g P n = ?
",
    );
    let computed = decl(&c, "g").goals[0].computed.as_deref();
    assert_eq!(
        computed,
        Some("P (elim n as (λ x. ℕ) [ zero ↦ 0 | suc k ↦ k ])")
    );
}

/// A hole at a type of `rows` rows. Each row takes some thousands of steps to compute, and computes to `Unit`.
fn rows(rows: &str) -> String {
    format!(
        "{PRE}abbrev ten : ℕ → ℕ
ten n = suc (suc (suc (suc (suc (suc (suc (suc (suc (suc n)))))))))

abbrev plus : ℕ → ℕ → ℕ
plus zero k = k
plus (suc j) k = suc (plus j k)

abbrev times : ℕ → ℕ → ℕ
times zero m = zero
times (suc n) m = plus m (times n m)

abbrev odd : ℕ → Bool → Bool
odd zero b = b
odd (suc n) false = odd n true
odd (suc n) true = odd n false

-- (`none f n` gives each row, each time that it is read, a call of its own: with `zero` the rows would share their sums)
abbrev none : (ℕ → ℕ) → ℕ → ℕ
none f n = zero

abbrev Row : (ℕ → ℕ) → ℕ → Type 0
Row f zero = ⊥
Row f (suc n) = T (odd (times (suc n) (ten (ten (none f n)))) true) × Row (λ x. f x) n

r : Row (λ n. n) ({rows})
r = ?h
"
    )
}

/// What one run says of `r`.
struct Seen {
    goal: crate::report::Goal,
    /// its group met a limit of this run's, and gets no record
    felt: bool,
    /// it came from a record
    reused: bool,
}

impl Seen {
    /// The computed form stops short.
    fn cut(&self) -> bool {
        let computed = self.goal.computed.as_deref();
        computed.is_some_and(|t| t.contains("…[not reached]"))
    }

    /// All that the goal shows: its text, and the normal form, which the text leaves out beside a computed form that is whole.
    fn shown(&self) -> (String, Option<String>) {
        let normal = self.goal.goal.as_ref().and_then(|g| g.normal.clone());
        (crate::report::goal_type_text(&self.goal), normal)
    }
}

/// One run over `src` and the cache at `dir`, under the step limit `steps` if one is given. Under `plain` no eliminator is shown as a call, so
/// the task that makes the goal's normal form ends with the normal form.
fn run_over(src: &str, dir: &std::path::Path, steps: Option<u64>, plain: bool) -> Seen {
    let (src, dir) = (src.to_string(), dir.to_path_buf());
    antt_terms::with_large_stack(move |stack| {
        let on = CheckOptions::on(stack);
        let options = CheckOptions {
            allow_holes: true,
            cache: Some(Cache { dir, threads: 0 }),
            limits: steps.map_or(on.limits, |n| on.limits.with_max_steps(n)),
            ..on
        };
        let fault = Fault {
            declaration: String::new(),
            at: FaultAt::NoCallShown,
        };
        let modules = &mut MemoryModules(Default::default());
        let c = match plain {
            true => check_with_fault(&src, "lib.App", modules, options, fault),
            false => check_with(&src, "lib.App", modules, options),
        };
        let record = c.group_records.iter().find(|g| g.name == "r");
        let r = decl(&c, "r");
        Seen {
            goal: r.goals[0].clone(),
            felt: record.is_some_and(|g| g.felt_the_limit),
            reused: r.reused,
        }
    })
}

/// [`run_over`] an empty cache.
fn run_once(src: &str, steps: u64, plain: bool) -> Seen {
    let dir = scratch(&format!("{steps}-{plain}"));
    let seen = run_over(src, &dir, Some(steps), plain);
    let _ = std::fs::remove_dir_all(&dir);
    seen
}

/// A folder that no other call has: the tests of this file run side by side in one process.
fn scratch(tag: &str) -> std::path::PathBuf {
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let name = format!("antt-computed-{tag}-{}-{call}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Two runs over one cache, at the default limits: the first records `r`, and the second takes it from the record and shows the same.
fn recorded_and_shown_alike(src: &str, tag: &str) -> Seen {
    let dir = scratch(tag);
    let cold = run_over(src, &dir, None, false);
    assert!(!cold.reused, "the cache was not empty");
    assert!(!cold.felt, "the first run made no record of `r`");
    let warm = run_over(src, &dir, None, false);
    assert!(warm.reused, "the second run elaborated `r` again");
    assert_eq!(warm.shown(), cold.shown());
    let _ = std::fs::remove_dir_all(&dir);
    cold
}

/// The greatest step limit of a run that is below the display's own budget.
const BELOW: u64 = crate::elab::NF_GOAL_STEPS - 1;

/// The display's own steps are the same in every run. So a goal whose computed form they cut short is recorded like any other.
#[test]
fn a_goal_that_is_shown_in_part_reads_the_same_from_the_cache() {
    let thousand = "times (ten zero) (times (ten zero) (ten zero))";
    let cold = recorded_and_shown_alike(&rows(thousand), "in-part");
    assert!(cold.cut(), "shown whole: {:?}", cold.goal.computed);
}

/// A goal whose normal form takes nearly all of the display's own steps is recorded too. The number of rows is searched for: the last that fits just below the display's budget.
#[test]
fn a_normal_form_that_nearly_fills_the_displays_own_steps_is_recorded() {
    let src = (1..16)
        .map(|n| rows(&(8 * n).to_string()))
        .take_while(|src| !run_once(src, BELOW, false).felt)
        .last()
        .expect("eight rows fit");
    let cold = recorded_and_shown_alike(&src, "plain");
    assert_eq!(cold.goal.normal_note, None);
}

/// A run's own step limit, where it is below the display's budget, is another matter: what a goal then shows holds for that limit only. A
/// computed form that it cuts short is not recorded.
///
/// The limit is searched for: the greatest at which the computed form is cut. The normal form drops what is dear, so at that limit it is
/// still made whole. So the computed form alone meets a limit.
#[test]
fn a_computed_form_that_the_runs_own_limit_cuts_short_is_not_recorded() {
    let row = a_row_that_is_not_reached("Boxed ℕ");
    let src = format!("{PRE}{row}\nr : (s : L ℕ) → Row s 6\nr = ?h\n");
    let top = run_once(&src, BELOW, true);
    assert!(
        !top.cut() && top.goal.normal_note.is_none() && !top.felt,
        "at {BELOW} steps all should fit: cut {}, felt {}, {:?}",
        top.cut(),
        top.felt,
        top.goal.normal_note
    );
    let (steps, seen) = (1..BELOW / 1_000)
        .rev()
        .map(|k| (k * 1_000, run_once(&src, k * 1_000, true)))
        .find(|(_, seen)| seen.cut())
        .expect("no step limit cuts the computed form short");
    assert_eq!(
        seen.goal.normal_note, None,
        "at {steps} steps the normal form ran out too"
    );
    assert!(seen.felt, "cut short at {steps} steps, and recorded");
}

// ------------------------------------------------------------------ by shape

/// The lines of the display by shape of `name`'s one goal.
fn by_shape<'c>(c: &'c Checked, name: &str) -> &'c [String] {
    let d = decl(c, name);
    let laid = d
        .goals
        .first()
        .unwrap_or_else(|| panic!("{name} has no goal: {:?}", d.errors));
    &(laid.by_shape.as_ref())
        .unwrap_or_else(|| panic!("{name} is on one line: {}", goal(c, name)))
        .lines
}

fn is_whole(c: &Checked, name: &str) -> bool {
    decl(c, name).goals[0]
        .by_shape
        .as_ref()
        .is_some_and(|laid| laid.whole)
}

/// As many brackets are closed as are opened, of each kind.
fn balanced(lines: &[String]) -> bool {
    let count = |c: char| lines.iter().map(|l| l.matches(c).count()).sum::<usize>();
    count('(') == count(')') && count('{') == count('}') && count('[') == count(']')
}

/// A goal that does not fit on a line is laid out by the shape of its proofs. A λ's hypothesis has a line, and what follows stands further in. Each part of a
/// tuple has a line. A pair that is the last part of a pair goes on in the same column behind `× ( `, so a chain of pairs, which is what a run
/// of statements owes, does not drift. A tuple of five and four nested pairs are different types, and are shown differently.
#[test]
fn a_long_goal_is_laid_out_by_the_shape_of_its_proofs() {
    let c = check(
        "a : Computes (seq (load zero) (seq (load (suc zero)) (seq (load (suc (suc zero))) (test (suc zero) skip (load zero)))))
a = ?

abbrev Flat : L ℕ → Type 0
Flat s = (zero < len s) × (suc zero < len s) × (suc (suc zero) < len s) × (suc (suc (suc zero)) < len s) × (len s ≡ len s)

abbrev Nest : L ℕ → Type 0
Nest s = (zero < len s) × ((suc zero < len s) × ((suc (suc zero) < len s) × ((suc (suc (suc zero)) < len s) × (len s ≡ len s))))

b : (s : L ℕ) → Flat (cons zero (cons zero s)) × Nest (cons zero (cons zero s))
b = ?
",
    );
    assert_eq!(
        crate::report::goal_text(&decl(&c, "a").goals[0]),
        "  ⊢ (s : L ℕ) →
        0 < len s
      × ( 1 < suc (len s)
      × ( 2 < suc (suc (len s))
      × ( ( Unit {0} →
              suc (suc (suc (len s))) ≡ len s )
      × ( ⊥ →
              Unit {0}
            × suc (suc (suc (suc (len s)))) ≡ len s ))))
    (computed from: Computes (seq (load 0) (seq (load 1) (seq (load 2) (test 1 skip (load 0))))))
"
    );
    assert_eq!(
        goal(&c, "b"),
        "(s : L ℕ) →
        (   Unit {0}
          × Unit {0}
          × 2 < suc (suc (len s))
          × 3 < suc (suc (len s))
          × suc (suc (len s)) ≡ suc (suc (len s)) )
      × ( Unit {0}
      × ( Unit {0}
      × ( 2 < suc (suc (len s))
      × ( 3 < suc (suc (len s))
      × suc (suc (len s)) ≡ suc (suc (len s)) ))))
    (computed from: (s : L ℕ) → Flat (cons 0 (cons 0 s)) × Nest (cons 0 (cons 0 s)))"
    );
    // (the report on one line is as it was)
    let computed = decl(&c, "b").goals[0].computed.as_deref();
    assert!(
        computed.is_some_and(|text| !text.contains('\n')),
        "{computed:?}"
    );
}

/// A display by shape that leaves nothing out is the type's text with line breaks in it: pasted where a type is written, lines and all, it is read as
/// the type of the goal. Among the parts: named ones, one of them a function; a part in brackets before another part; a product with named
/// parts that is no last part.
#[test]
fn what_is_laid_out_whole_reads_back() {
    let holes = "a : Computes (seq (load zero) (seq (load (suc zero)) (seq (load (suc (suc zero))) (test (suc zero) skip (load zero)))))
a = ?

d : Computes (test zero (test (suc zero) (test zero (load zero) (load zero)) (test zero (load zero) (load zero))) (test (suc zero) (test zero (load zero) (load zero)) (test zero (load zero) (load zero))))
d = ?

infixr 1 ◌⊎◌
data ◌⊎◌ (A B : Type 0) : Type 0 where
  inl : A → A ⊎ B
  inr : B → A ⊎ B

abbrev Dep : L ℕ → Type 0
Dep s = (x : ℕ) × (f : ℕ → ℕ) × (T (ltb x (len s)) ⊎ T (ltb (f x) (len s))) × ((y : ℕ) × (f y < len s) × (len s ≡ len s)) × (len s ≡ len s)

n : (s : L ℕ) → Dep (cons zero s)
n = ?
";
    let c = check(holes);
    let named = by_shape(&c, "n");
    let has = |text: &str| named.iter().any(|l| l.trim_start() == text);
    assert!(has("(x : ℕ)") && has("× (x' : ℕ → ℕ)"), "{named:#?}");
    assert!(
        has("× (T (ltb x (suc (len s))) ⊎ T (ltb (x' x) (suc (len s))))"),
        "{named:#?}"
    );
    let mut pasted = holes.to_string();
    for name in ["a", "d", "n"] {
        let lines = by_shape(&c, name);
        assert!(lines.len() > 5 && balanced(lines), "{lines:#?}");
        assert!(
            is_whole(&c, name) && !lines.iter().any(|l| l.contains('…')),
            "{lines:#?}"
        );
        assert!(!goal(&c, name).contains("paste back"));
        // (as `antt check` prints them: four columns in)
        pasted += &format!(
            "\n{name}' :\n    {}\n{name}' = {name}\n",
            lines.join("\n    ")
        );
    }
    let c = check(&pasted);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    for name in ["a'", "d'", "n'"] {
        let d = decl(&c, name);
        assert_eq!(
            d.status,
            crate::session::Status::Admitted,
            "{name}: {:?}",
            d.errors
        );
    }
}

/// A part that is too wide for a line, and takes more than the display's room even filled, loses what stands in its innermost brackets, and the display is not
/// whole.
#[test]
fn a_wide_part_is_cut_by_its_brackets() {
    let nest = (0..2_400).fold("s".to_string(), |inner, _| format!("(app s {inner})"));
    let c = check(&format!(
        "abbrev app : L ℕ → L ℕ → L ℕ
app nil t = t
app (cons x xs) t = cons x (app xs t)

abbrev Wide : L ℕ → Type 0
Wide s = (zero < len {nest}) × (len s ≡ len s)

e : (s : L ℕ) → Wide s
e = ?

data Kept (A : Type 0) (a : A) : Type 0 where
  kept : Kept A a

abbrev Named : L ℕ → Type 0
Named s = (p : L (L (zero < len {nest}))) × Kept (L ℕ) s × Kept (L (L (zero < len s))) nil × Kept (L (L (zero < len {nest}))) p

m : (s : L ℕ) → Named s
m = ?
"
    ));
    // (a part with a name keeps the name)
    let named = by_shape(&c, "m")[1].trim_start();
    assert!(
        named.starts_with("(x : L (L (0 < len (app s (")
            && named.contains("(…)")
            && named.ends_with(')'),
        "{named}"
    );
    assert!(balanced(by_shape(&c, "m")), "{:#?}", by_shape(&c, "m"));
    let lines = by_shape(&c, "e");
    assert_eq!(lines.len(), 3, "{lines:#?}");
    assert!(balanced(lines), "{lines:#?}");
    let wide = &lines[1];
    assert!(
        wide.trim_start().starts_with("0 < len (app s (app s (") && wide.contains("(…)"),
        "{wide}"
    );
    assert!(
        wide.len() <= crate::report::BY_SHAPE.width,
        "{}",
        wide.len()
    );
    assert!(
        wide.len() > crate::report::BY_SHAPE.width - 16,
        "as much as fits: {wide}"
    );
    assert_eq!(lines[2].trim_start(), "× len s ≡ len s");
    assert!(!is_whole(&c, "e"));
}

/// `three s (three s …) (three s …)`, so many calls deep: stuck on `s`, so it is shown as it stands.
fn tree(deep: usize) -> String {
    match deep {
        0 => "s".to_string(),
        _ => format!("(three s {0} {0})", tree(deep - 1)),
    }
}

const THREE: &str = "abbrev three : L ℕ → L ℕ → L ℕ → L ℕ
three nil a b = a
three (cons x xs) a b = b
";

#[test]
fn a_wide_record_type_is_broken_between_its_fields() {
    let fact =
        |n: usize| ["a-long-name-for-a-number ≡ a-long-name-for-a-number"; 2][..n].join(" → ");
    let (one, two) = (fact(1), fact(2));
    let c = check(&format!(
        "e : (a-long-name-for-a-number : ℕ) → record {{ p : {two}; q : {one}; r : {two} }}\ne a-long-name-for-a-number = ?\n"
    ));
    let lines = [
        format!("record {{p : {two};"),
        format!("  q : {one};"),
        format!("  r : {two}}}"),
    ];
    assert_eq!(by_shape(&c, "e"), lines);
}

#[test]
fn a_row_of_short_pieces_fills_its_lines() {
    let row = "a ∷ b ∷ ".repeat(40);
    let c = check(&format!(
        "infixr 5 ◌∷◌\ndata R : Type 0 where\n  end : R\n  ◌∷◌ : ℕ → R → R\n\ne : (a b : ℕ) → Id R ({row}end) end\ne a b = ?\n"
    ));
    let lines = by_shape(&c, "e");
    assert!(lines.len() < 9 && is_whole(&c, "e"), "{lines:#?}");
}

/// A part that is too wide for a line is broken over lines, if the display has room for them. Nothing is left out then, and the display
/// pastes back.
#[test]
fn a_wide_part_is_broken_over_lines_where_there_is_room() {
    let src = format!(
        "{THREE}
abbrev Wide : L ℕ → Type 0
Wide s = (zero < len {}) × (len s ≡ len s)

e : (s : L ℕ) → Wide s
e = ?
",
        tree(5)
    );
    let c = check(&src);
    let (lines, room) = (by_shape(&c, "e"), crate::report::BY_SHAPE);
    assert!(lines.len() > 3 && lines.len() <= room.lines, "{lines:#?}");
    assert!(
        is_whole(&c, "e") && balanced(lines) && !lines.iter().any(|l| l.contains('…')),
        "{lines:#?}"
    );
    assert!(lines.iter().all(|l| l.len() <= room.width), "{lines:#?}");
    assert!(!goal(&c, "e").contains("paste back"));
    assert_eq!(
        lines.last().map(|l| l.trim_start()),
        Some("× len s ≡ len s")
    );
    // (as `antt check` prints them: four columns in)
    let pasted = format!("{src}\ne' :\n    {}\ne' = e\n", lines.join("\n    "));
    let c = check(&pasted);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    let d = decl(&c, "e'");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
}

/// A goal's stated and computed forms do not stand TOGETHER on a line that is wider than the display, and a type in which nothing computes does not stand on one, if it can be
/// helped: a reader's tool may cut a check's lines, with no mark where one goes on. A goal with nothing to compute, whose type as it is stated is too wide for a line, has a display too: by its shape, or filled. And a display that
/// would leave something out gives way to the whole type filled over lines, and not to the whole on one line.
#[test]
fn a_goals_stated_and_computed_forms_are_not_left_on_one_wide_line() {
    let list = |items: usize| {
        (0..items).rev().fold("nil".to_string(), |tail, n| {
            let number = (0..n % 3).fold("zero".to_string(), |m, _| format!("(suc {m})"));
            format!("(cons {number} {tail})")
        })
    };
    // (a hypothesis for each number, so that by its shape the display has more lines than its room)
    let many = |n: usize| {
        (0..n)
            .map(|k| {
                format!(
                    "Holds (cons {} nil) → ",
                    "(suc ".repeat(k % 5) + "zero" + &")".repeat(k % 5)
                )
            })
            .collect::<String>()
    };
    let src = format!(
        "data Holds : L ℕ → Type 0 where

n : Holds {}
n = ?

a : (s : L ℕ) → {}Holds s
a = ?

abbrev Many : L ℕ → Type 0
Many s = {}Holds s

m : (s : L ℕ) → Many s
m = ?

abbrev Named : L ℕ → Type 0
Named nil = zero < zero
Named (cons x s) = Holds s

t : (s : L ℕ) → Named (cons zero {})
t s = ?

abbrev Gone : L ℕ → Type 0
Gone nil = Holds nil
Gone (cons x s) = Holds nil

r : Gone {}
r = ?

abbrev Same : L ℕ → L ℕ
Same s = s

u : (s : L ℕ) → Holds (Same {})
u s = ?

data {} : Type 0 where

w : (s : L ℕ) → {} → Holds s
w = ?

k : Holds {}
k = ?
",
        list(64),
        "Holds (cons zero (cons (suc zero) s)) → ".repeat(8),
        many(420),
        list(16),
        list(64),
        list(64),
        "Z".repeat(200),
        "Z".repeat(200),
        list(40)
    );
    let c = check(&src);
    let room = crate::report::BY_SHAPE;
    for name in ["n", "a", "m"] {
        let lines = by_shape(&c, name);
        assert!(is_whole(&c, name) && balanced(lines), "{name}: {lines:#?}");
        assert!(
            lines.len() > 1 && lines.iter().all(|l| l.len() <= room.width),
            "{name}: {lines:#?}"
        );
        assert!(!goal(&c, name).contains("paste back"), "{name}");
    }
    // nothing computes in the first two: the display is the stated type's own, and no line under it says what it was computed from
    for name in ["n", "a"] {
        assert_eq!(decl(&c, name).goals[0].computed, None, "{name}");
        assert!(
            !goal(&c, name).contains("computed"),
            "{name}: {}",
            goal(&c, name)
        );
    }
    // (a chain of arrows by its shape: a line for the binder, one for each of the eight hypotheses, one for the conclusion)
    assert_eq!(by_shape(&c, "a").len(), 10, "{:#?}", by_shape(&c, "a"));
    // (420 hypotheses take more lines by their shape than the room has: filled they take few)
    assert!(by_shape(&c, "m").len() < 120, "{}", by_shape(&c, "m").len());
    // Two forms that each fit a line, and do not fit one together, have a line each: the computed form first.
    let two = &decl(&c, "t").goals[0];
    let (stated, computed) = (
        &two.goal.as_ref().expect("a goal").glued,
        two.computed.as_ref().expect("computed"),
    );
    assert!(two.by_shape.is_none() && stated.len() <= room.width && computed.len() <= room.width);
    assert!(
        stated.len() + computed.len() > room.width,
        "{stated}\n{computed}"
    );
    let shown = goal(&c, "t");
    // (the stated type stands whole under it, not cut short as under a display: nothing that stood on the one line is left out)
    assert!(
        shown.starts_with(&format!("{computed}\n    (computed from: {stated})"))
            && !shown.contains('…'),
        "{shown}"
    );
    // (so also where the stated type is wider than a line, which is then filled over lines: the cut under a display would take most of it)
    let wide_stated = &decl(&c, "r").goals[0];
    let (stated, computed) = (
        &wide_stated.goal.as_ref().expect("a goal").glued,
        wide_stated.computed.as_ref().expect("computed"),
    );
    assert!(wide_stated.by_shape.is_none() && stated.len() > room.width);
    let lines = wide_stated.stated_lines.as_ref().expect("filled");
    assert_eq!(
        goal(&c, "r"),
        format!(
            "{computed}\n    (computed from:\n      {})",
            lines.join("\n      ")
        )
    );
    // Under a display of the stated type stands its normal form, as it stood behind the type on one line.
    let under = goal(&c, "u");
    assert!(
        decl(&c, "u").goals[0].computed.is_none() && is_whole(&c, "u"),
        "{under}"
    );
    assert!(
        under.contains("\n    (unfolded:\n      Holds (cons 0 ") && !under.contains("computed"),
        "{under}"
    );
    // A word that is wider than a line cannot be helped: the display leaves something out, and the whole type stands in for it on one line, as before.
    let wide = goal(&c, "w");
    assert!(!is_whole(&c, "w") && !wide.contains('…'), "{wide}");
    assert!(
        wide.lines()
            .next()
            .is_some_and(|l| l.len() > room.width && l.ends_with("→ Holds s")),
        "{wide}"
    );
    // A nest that would fit by its shape, each item further in, and would be mostly blanks so, is filled.
    let nest = by_shape(&c, "k");
    assert!(
        is_whole(&c, "k") && (2..=4).contains(&nest.len()),
        "{nest:#?}"
    );
    let pasted = format!(
        "{src}\nn' :\n    {}\nn' = n\n\na' :\n    {}\na' = a\n\nm' :\n    {}\nm' = m\n",
        by_shape(&c, "n").join("\n    "),
        by_shape(&c, "a").join("\n    "),
        by_shape(&c, "m").join("\n    ")
    );
    let c = check(&pasted);
    for name in ["n'", "a'", "m'"] {
        let d = decl(&c, name);
        assert_eq!(
            d.status,
            crate::session::Status::Admitted,
            "{name}: {:?}",
            d.errors
        );
    }
}

/// A long list written as a nest, `cons a (cons b …)`. Broken by its shape, each nest stands further in, and the closing brackets, all on the last line, pass the
/// width. So the display's wide lines are filled: as many words on a line as fit, every line but the first at one margin. Nothing is left
/// out, the parts round them keep their lines, and the display pastes back.
#[test]
fn a_deep_nest_is_filled_and_the_goal_keeps_its_lines() {
    let list = |items: usize| {
        (0..items).rev().fold("nil".to_string(), |tail, n| {
            let number = (0..n % 3).fold("zero".to_string(), |m, _| format!("(suc {m})"));
            format!("(cons {number} {tail})")
        })
    };
    // (The shorter list would fit by its shape, an item to a line and each further in. It is filled with the longer, which would not.)
    let src = format!(
        "data Holds : L ℕ → Type 0 where

abbrev Wide : L ℕ → Type 0
Wide s = (len s ≡ len s) × (Holds {} → Holds {} → (zero < len s) × (len s ≡ len s))

e : (s : L ℕ) → Wide s
e = ?

abbrev Rel : L ℕ → Type 0
Rel nil = zero < zero
Rel (cons x s) = Holds {}

q : (s : L ℕ) → Rel (cons zero s)
q s = ?

abbrev Long : L ℕ → Type 0
Long s = (len s ≡ len s) × Holds {}

l : (s : L ℕ) → Long s
l = ?
",
        list(64),
        list(57),
        list(64),
        list(400)
    );
    let c = check(&src);
    let (lines, room) = (by_shape(&c, "e"), crate::report::BY_SHAPE);
    assert!(
        is_whole(&c, "e") && balanced(lines) && !lines.iter().any(|l| l.contains('…')),
        "{lines:#?}"
    );
    assert!(lines.iter().all(|l| l.len() <= room.width), "{lines:#?}");
    // (the two lists take few lines, none far in)
    let of_the_lists: Vec<&String> = lines.iter().filter(|l| l.contains("cons")).collect();
    assert!((4..=16).contains(&of_the_lists.len()), "{lines:#?}");
    let margin = |l: &String| l.len() - l.trim_start().len();
    assert!(lines.iter().all(|l| margin(l) <= 16), "{lines:#?}");
    assert!(goal(&c, "e").starts_with(lines[0].as_str()) && !goal(&c, "e").contains("paste back"));
    assert_eq!(
        lines.last().map(|l| l.trim_start()),
        Some("× len s ≡ len s )")
    );
    // (A nest ends in as many closing brackets as it is deep. Where they are more than a line holds, a line is broken among them.)
    let long = by_shape(&c, "l");
    assert!(is_whole(&c, "l") && balanced(long), "{long:#?}");
    assert!(long.iter().all(|l| l.len() <= room.width), "{long:#?}");
    assert!(
        long.iter().any(|l| l.trim_start().starts_with(")))")),
        "{long:#?}"
    );
    // (a goal that has no shape is filled likewise, where it stood on one line)
    let alone = by_shape(&c, "q");
    assert!(
        is_whole(&c, "q") && (2..=8).contains(&alone.len()) && alone[0].starts_with("Holds (cons"),
        "{alone:#?}"
    );
    assert!(alone.iter().all(|l| l.len() <= room.width), "{alone:#?}");
    let pasted = format!(
        "{src}\ne' :\n    {}\ne' = e\n\nl' :\n    {}\nl' = l\n",
        lines.join("\n    "),
        long.join("\n    ")
    );
    let c = check(&pasted);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    for name in ["e'", "l'"] {
        let d = decl(&c, name);
        assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
    }
}

/// A goal that is no function type and no product has nothing to lay out by shape. If its computed form is too wide for a line, it is broken over lines all the
/// same.
#[test]
fn a_wide_goal_that_has_no_shape_is_broken_over_lines() {
    // (165 bytes with what stands before it: too long for the goal's one line, and not too wide for a line of the display)
    let small = format!("(three s {} (three s {} {}))", tree(3), tree(2), tree(1));
    let c = check(&format!(
        "{THREE}
abbrev Rel : L ℕ → Type 0
Rel nil = zero < zero
Rel (cons x s) = zero < len {}

abbrev Small : L ℕ → Type 0
Small nil = zero < zero
Small (cons x s) = zero < len {}

q : (s : L ℕ) → Rel (cons zero s)
q s = ?

r : (s : L ℕ) → Small (cons zero s)
r s = ?
",
        tree(5),
        small
    ));
    let (lines, room) = (by_shape(&c, "q"), crate::report::BY_SHAPE);
    assert!(
        lines.len() > 1 && is_whole(&c, "q") && balanced(lines),
        "{lines:#?}"
    );
    assert!(lines.iter().all(|l| l.len() <= room.width), "{lines:#?}");
    assert!(lines[0].starts_with("0 <"), "{lines:#?}");
    assert!(decl(&c, "r").goals[0].by_shape.is_none());
}

/// Such a goal has a display only if that leaves nothing out. One line that is cut for width would show less than the form on one line does.
#[test]
fn a_goal_that_has_no_shape_and_cannot_be_shown_whole_stays_on_one_line() {
    // (too many lines for the room; and longer than all that is printed to be laid out)
    for deep in [11, 14] {
        let c = check(&format!(
            "{THREE}
abbrev Rel : L ℕ → Type 0
Rel nil = zero < zero
Rel (cons x s) = zero < len {}

q : (s : L ℕ) → Rel (cons zero s)
q s = ?
",
            tree(deep)
        ));
        let g = &decl(&c, "q").goals[0];
        assert!(g.by_shape.is_none() && g.computed.is_some(), "{deep}");
        assert!(goal(&c, "q").len() > 4_000, "{}", goal(&c, "q").len());
    }
}

/// Several lines are broken. Each keeps what the layout wrote behind it, and the display pastes back.
#[test]
fn each_broken_line_keeps_what_follows_it() {
    let t = tree(5);
    let src = format!(
        "{THREE}
abbrev Three : L ℕ → Type 0
Three s = (zero < len {t}) → (zero < len {t}) → (zero < len {t})

e : (s : L ℕ) → Three s
e = ?
"
    );
    let c = check(&src);
    let lines = by_shape(&c, "e");
    assert!(is_whole(&c, "e") && balanced(lines), "{lines:#?}");
    assert_eq!(
        lines.iter().filter(|l| l.ends_with('→')).count(),
        3,
        "{lines:#?}"
    );
    let pasted = format!("{src}\ne' :\n    {}\ne' = e\n", lines.join("\n    "));
    let c = check(&pasted);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    let d = decl(&c, "e'");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
}

/// Where the room does not do for every line that is too wide, the last line is broken first, which is the conclusion; then the others from the top. A line
/// that cannot be broken within what is left, by its shape or filled, is cut by its brackets, as before.
#[test]
fn the_conclusion_is_broken_first() {
    let two = |hypothesis: usize, conclusion: usize| {
        check(&format!(
            "{THREE}
abbrev Two : L ℕ → Type 0
Two s = (zero < len {}) → (zero < len {})

e : (s : L ℕ) → Two s
e = ?
",
            tree(hypothesis),
            tree(conclusion)
        ))
    };
    let marked = |c: &Checked| -> Vec<usize> {
        let lines = by_shape(c, "e");
        assert!(
            lines.len() <= crate::report::BY_SHAPE.lines && balanced(lines),
            "{lines:#?}"
        );
        (0..lines.len())
            .filter(|k| lines[*k].contains('…'))
            .collect()
    };
    // (there is room for both)
    let c = two(8, 8);
    assert!(
        marked(&c).is_empty() && is_whole(&c, "e"),
        "{:?} of {}",
        marked(&c),
        by_shape(&c, "e").len()
    );
    // (for both still, filled: by their shapes there is room for the conclusion alone)
    let c = two(9, 9);
    assert!(
        marked(&c).is_empty() && is_whole(&c, "e") && by_shape(&c, "e").len() < 100,
        "{:?} of {}",
        marked(&c),
        by_shape(&c, "e").len()
    );
    // (for one: the hypothesis, which is the second line, stays cut)
    let c = two(10, 10);
    assert!(
        marked(&c) == [1] && !is_whole(&c, "e"),
        "{:?} of {}",
        marked(&c),
        by_shape(&c, "e").len()
    );
    // (the conclusion is too long for all the room: then the hypothesis has it)
    let c = two(9, 11);
    assert_eq!(marked(&c), [by_shape(&c, "e").len() - 1]);
    assert!(by_shape(&c, "e").len() > 20);
}

/// Where there are too many lines, every branch is shown equally far: as many lines down from the first line, counted along its own way, as fit the
/// room. Beyond that a function type shows its hypothesis and `→ …`, and a product `× …`.
#[test]
fn too_many_lines_are_cut_equally_far_down_each_branch() {
    let mut code = "(load zero)".to_string();
    for _ in 0..9 {
        code = format!("(test zero {code} {code})");
    }
    let c = check(&format!("f : Computes {code}\nf = ?\n"));
    let lines = by_shape(&c, "f");
    let room = crate::report::BY_SHAPE;
    assert!(
        lines.len() <= room.lines && lines.len() > room.lines / 2,
        "{lines:#?}"
    );
    assert!(balanced(lines) && !is_whole(&c, "f"), "{lines:#?}");
    let at_column = |n: usize, text: &str| {
        (lines.iter())
            .filter(|l| l.len() - l.trim_start().len() == n && l.trim_start() == text)
            .count()
    };
    assert_eq!(at_column(4, "( T (ltb 0 (len s)) →"), 1, "{lines:#?}");
    assert_eq!(
        at_column(2, "× ( T (not (ltb 0 (len s))) →"),
        1,
        "{lines:#?}"
    );
    // (marks in the first branch and in the second)
    let second = (lines
        .iter()
        .position(|l| *l == "  × ( T (not (ltb 0 (len s))) →"))
    .expect("the second");
    let marks = |lines: &[String]| lines.iter().filter(|l| l.contains('…')).count();
    assert!(
        marks(&lines[..second]) >= 3 && marks(&lines[second..]) >= 3,
        "{lines:#?}"
    );
}

/// A first branch that is a long chain does not hide the second: a part's distance is counted from its own product's first line, and not
/// through the lines of the parts before it.
#[test]
fn a_long_first_branch_leaves_the_second_in_sight() {
    // (so long that the whole text does not fit the room filled either)
    let mut first = "skip".to_string();
    for _ in 0..1_200 {
        first = format!("(seq (load zero) {first})");
    }
    let c = check(&format!(
        "g : Computes (test zero {first} (seq (load zero) (load zero)))\ng = ?\n"
    ));
    let lines = by_shape(&c, "g");
    assert!(
        lines.len() <= crate::report::BY_SHAPE.lines && balanced(lines),
        "{lines:#?}"
    );
    let at = |text: &str| lines.iter().position(|l| l.contains(text));
    let second = at("T (not (ltb 0 (len s))) →").unwrap_or_else(|| panic!("{lines:#?}"));
    assert!(
        second > 200 && second + 4 == lines.len(),
        "the second branch whole, after most of the room: {lines:#?}"
    );
    // (between them stand the first branch's closing brackets, on lines of their own)
    let mark = (lines[..second].iter()).rposition(|l| !l.bytes().all(|b| b == b')'));
    assert!(
        mark.is_some_and(|mark| lines[mark].trim_start().starts_with("× …")),
        "{lines:#?}"
    );
}

/// A chain of pairs that is too long for the room ends in `× …`, and its brackets are closed. No line passes the width: the closing brackets go on over
/// lines of their own.
#[test]
fn a_chain_that_is_too_long_ends_in_a_mark() {
    // (so long that the whole text does not fit the room filled either)
    let mut code = "skip".to_string();
    for _ in 0..1_200 {
        code = format!("(seq (load zero) {code})");
    }
    let c = check(&format!("h : Computes {code}\nh = ?\n"));
    let lines = by_shape(&c, "h");
    let room = crate::report::BY_SHAPE;
    assert!(
        lines.len() <= room.lines && lines.len() + 4 > room.lines,
        "{lines:#?}"
    );
    assert!(balanced(lines), "{lines:#?}");
    assert!(lines.iter().all(|l| l.len() <= room.width), "{lines:#?}");
    // (the brackets that do not fit behind the mark stand on lines of their own)
    let mark = (lines
        .iter()
        .rposition(|l| l.trim_start().starts_with("× …")))
    .expect("a mark");
    assert!(
        mark + 1 < lines.len()
            && lines[mark + 1..]
                .iter()
                .all(|l| l.bytes().all(|b| b == b')')),
        "{:#?}",
        &lines[mark..]
    );
    assert_eq!(lines[1].trim_start(), "0 < len s");
}

/// A chain that the room holds whole closes more brackets than a line has room for. They stand on lines of their own, and the display pastes back.
#[test]
fn closing_brackets_on_lines_of_their_own_paste_back() {
    let src = format!(
        "abbrev Chain : ℕ → L ℕ → Type 0
Chain zero s = len s ≡ len s
Chain (suc n) s = (zero < len s) × Chain n s

h : (s : L ℕ) → Chain {}zero{} s
h = ?
",
        "(suc ".repeat(250),
        ")".repeat(250)
    );
    let c = check(&src);
    let (lines, room) = (by_shape(&c, "h"), crate::report::BY_SHAPE);
    assert!(is_whole(&c, "h") && balanced(lines), "{lines:#?}");
    assert!(lines.iter().all(|l| l.len() <= room.width), "{lines:#?}");
    let last = lines.last().expect("lines");
    assert!(last.bytes().all(|b| b == b')'), "{last}");
    let pasted = format!("{src}\nh' :\n    {}\nh' = h\n", lines.join("\n    "));
    let c = check(&pasted);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    let d = decl(&c, "h'");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
}

/// A type whose display would take more bytes than `antt check` shows of one text is shown equally far down each branch, as one with too many lines is. So a long first
/// branch leaves the second in sight in what the check prints.
#[test]
fn a_display_is_made_to_fit_what_a_check_shows() {
    let s = "s".repeat(60);
    let c = check(&format!(
        "abbrev Chain : ℕ → L ℕ → Type 0
Chain zero s = len s ≡ len s
Chain (suc n) s = (zero < len s) × Chain n s

h : ({s} : L ℕ) → Chain {}zero{} {s} × (ℕ → Chain (suc zero) {s})
h {s} = ?
",
        "(suc ".repeat(300),
        ")".repeat(300)
    ));
    let (lines, room) = (by_shape(&c, "h"), crate::report::BY_SHAPE);
    let bytes: usize = lines.iter().map(|l| l.len() + 5).sum();
    assert!(
        !is_whole(&c, "h") && balanced(lines) && lines.len() < room.lines,
        "{lines:#?}"
    );
    assert!(bytes <= room.bytes && bytes > room.bytes / 2, "{bytes}");
    assert!(
        lines.iter().any(|l| l.contains("× …")) && lines.iter().any(|l| l.contains("ℕ →")),
        "{lines:#?}"
    );
    let shown = goal(&c, "h");
    assert!(
        shown.contains(&lines.join("\n    ")) && !shown.contains("[cut"),
        "{shown}"
    );
}

/// A run of arrows stands in one column, as a chain of pairs does, and what follows its last arrow two columns further in. So a row of hypotheses takes
/// little more than on one line: a break and a margin for each. The display pastes back.
#[test]
fn a_run_of_arrows_stands_in_one_column() {
    let src = format!(
        "abbrev Arrows : ℕ → L ℕ → Type 0
Arrows zero s = len s ≡ len s
Arrows (suc n) s = (zero < len s) → Arrows n s

h : (s : L ℕ) → Arrows {}zero{} s
h = ?
",
        "(suc ".repeat(150),
        ")".repeat(150)
    );
    let c = check(&src);
    let (lines, room) = (by_shape(&c, "h"), crate::report::BY_SHAPE);
    assert!(is_whole(&c, "h") && lines.len() == 152, "{lines:#?}");
    assert!(lines.iter().all(|l| l.len() <= room.width), "{lines:#?}");
    assert_eq!(lines[0], "(s : L ℕ) →");
    assert!(
        lines[1..151].iter().all(|l| l == "0 < len s →"),
        "{lines:#?}"
    );
    assert_eq!(lines[151], "  len s ≡ len s");
    let on_one_line = decl(&c, "h").goals[0].computed.as_ref().expect("computed");
    // (the lines hold no more bytes than the one line: two blanks before the conclusion, and no blank behind an arrow)
    let bytes: usize = lines.iter().map(String::len).sum();
    assert!(bytes <= on_one_line.len(), "{bytes}");
    assert!(
        goal(&c, "h").starts_with(&lines.join("\n    ")),
        "{}",
        goal(&c, "h")
    );
    // (in a host's room too small for the lines, the form on one line stands in their place)
    let small = crate::report::TextRoom {
        whole: on_one_line.len(),
        ..Default::default()
    };
    let shown = crate::report::goal_type_text_in(&decl(&c, "h").goals[0], 4, &small);
    assert!(
        shown.starts_with(&format!("{on_one_line}\n    (computed from: ")),
        "{shown}"
    );
    let pasted = format!("{src}\nh' :\n    {}\nh' = h\n", lines.join("\n    "));
    let c = check(&pasted);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    let d = decl(&c, "h'");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
}

/// Arrows and products that nest in one another step in at each nesting, and a run of arrows inside a part stands in that part's column.
#[test]
fn a_run_of_arrows_inside_a_part_stands_in_the_parts_column() {
    let c = check(
        "abbrev Both : L ℕ → Type 0
Both s = ((zero < len s) → (suc zero < len s) → (suc (suc zero) < len s) → (len s ≡ len s) × (len s ≡ len s)) × ((zero < len s) → (suc zero < len s) → len s ≡ len s)

h : (s : L ℕ) → (t : L ℕ) → Both s
h = ?
",
    );
    assert!(is_whole(&c, "h"));
    assert_eq!(
        by_shape(&c, "h").join("\n"),
        "(s : L ℕ) →
L ℕ →
    ( 0 < len s →
      1 < len s →
      2 < len s →
          len s ≡ len s
        × len s ≡ len s )
  × ( 0 < len s →
      1 < len s →
        len s ≡ len s )"
    );
}

/// A display that would leave something out gives way to the whole computed form FILLED over lines, where that leaves nothing out and fits the display's room.
/// The stated type stands cut short under it. Where that form is too long, the
/// display by shape stays. (So it does where the form was not reached to its end, or the record cuts it: `a_long_condition_is_shown_as_far_as_the_steps_reach`,
/// `a_host_chooses_how_much_of_a_goal_is_shown`.)
#[test]
fn a_display_that_leaves_something_out_gives_way_to_the_whole_filled() {
    // (more hypotheses than the display has lines)
    let rows = |n: usize| "(zero < len s) → ".repeat(n);
    let src = |n: usize| {
        format!(
            "abbrev Wide : L ℕ → Type 0\nWide s = {}(len s ≡ len s)\n\ne : (s : L ℕ) → Wide s\ne = ?\n",
            rows(n)
        )
    };
    let c = check(&src(450));
    let g = &decl(&c, "e").goals[0];
    let line = g.computed.as_ref().expect("computed");
    let (lines, room) = (by_shape(&c, "e"), crate::report::BY_SHAPE);
    assert!(is_whole(&c, "e") && line.len() < crate::report::WHOLE_IN_TEXT);
    // (the words of the one line, on far fewer lines than there are hypotheses, none too wide)
    let words = |text: &str| {
        text.split_whitespace()
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(words(&lines.join(" ")), words(line));
    assert!(
        lines.len() < 60 && lines.iter().all(|l| l.len() <= room.width),
        "{lines:#?}"
    );
    assert_eq!(
        goal(&c, "e"),
        format!(
            "{}\n    (computed from: (s : L ℕ) → Wide s)",
            lines.join("\n    ")
        )
    );
    let c = check(&format!(
        "{}\ne' :\n    {}\ne' = e\n",
        src(450),
        lines.join("\n    ")
    ));
    let d = decl(&c, "e'");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
    // (too long to be shown whole: the display, with what it leaves out marked)
    let c = check(&src(2_500));
    let line = decl(&c, "e").goals[0].computed.as_ref().expect("computed");
    assert!(!is_whole(&c, "e") && line.len() > crate::report::WHOLE_IN_TEXT);
    let shown = goal(&c, "e");
    assert!(
        shown.contains("→ …") && shown.contains("so a form that holds it does not paste back"),
        "{shown}"
    );
    // (a long stated type costs no more than under a display)
    let stated = format!("{}T (not false)", rows(450));
    let c = check(&format!("{}\nw : (s : L ℕ) → {stated}\nw = ?\n", src(1)));
    let line = decl(&c, "w").goals[0].computed.as_ref().expect("computed");
    assert!(is_whole(&c, "w") && stated.len() > 3_000);
    let shown = goal(&c, "w");
    // (six bytes more for each line but the first, and the stated type cut short)
    assert!(
        shown.starts_with(by_shape(&c, "w")[0].as_str())
            && shown.len() < line.len() + 300 + 6 * by_shape(&c, "w").len(),
        "{shown}"
    );
    // (what the line shows and cannot be written at the hole is said under it, once)
    let c = check(&format!(
        "{}\ndata Tag (s : L ℕ) : Type 0 where\n  tag : Tag s\n\nu : {{s : L ℕ}} → Tag s → Wide s\nu t = ?\n",
        src(450)
    ));
    let shown = goal(&c, "u");
    assert!(is_whole(&c, "u") && !shown.contains('…'), "{shown}");
    assert_eq!(
        shown
            .matches("is not in scope at this hole, so this text does not paste back")
            .count(),
        1,
        "{shown}"
    );
}

/// A chain of projections that is longer than a line is broken before a dot, so a goal that holds one has a display that leaves nothing out, and it pastes back
/// (Rattle's goals hold such chains, `c.before.before …`).
#[test]
fn a_chain_of_projections_longer_than_a_line_is_broken() {
    let (depth, room) = (40, crate::report::BY_SHAPE);
    let deep = format!("Deep {}zero{}", "(suc ".repeat(depth), ")".repeat(depth));
    let src = format!(
        "record Box (A : Type 0) : Type 0 where
  before : A
  here : ℕ

abbrev Deep : ℕ → Type 0
Deep zero = ℕ
Deep (suc n) = Box (Deep n)

data Holds : ℕ → Type 0 where
  holds : (n : ℕ) → Holds n

h : (c : {deep}) → Holds (c{}).here
h c = ?
",
        ".before".repeat(depth - 1)
    );
    let c = check(&src);
    let lines = by_shape(&c, "h");
    assert!(is_whole(&c, "h"), "{lines:#?}");
    assert!(
        lines.len() > 1 && lines.iter().all(|l| l.len() <= room.width),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|l| l.trim_start().starts_with(").")),
        "{lines:#?}"
    );
    let c = check(&format!(
        "{src}\nk : (c : {deep}) →\n    {}\nk = h\n",
        lines.join("\n    ")
    ));
    let d = decl(&c, "k");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
}

/// A normal form, a line's value and a face's value that are too wide for a line are filled over lines, and those lines paste back. A normal form that
/// fits a line, but not behind the stated type, has a line of its own; so have a line's type under its value, and each face.
#[test]
fn a_wide_normal_form_value_and_face_are_filled_over_lines() {
    let long = |n: usize| format!("{}nil{}", "(cons k ".repeat(n), ")".repeat(n));
    let pre = "data Of (s : L ℕ) : Type 0 where\n  of : Of s\n\n";
    let text = |name: &str, c: &Checked| crate::report::goal_text(&decl(c, name).goals[0]);
    let admitted = |src: String, name: &str| {
        let c = check(&format!("{pre}{src}"));
        let d = decl(&c, name);
        assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
    };
    let (wide, half) = (long(40), long(16));
    let c = check(&format!(
        "{pre}abbrev W : ℕ → Type 0\nW k = Of {wide}\n\nabbrev H : L ℕ → ℕ → Type 0\nH s k = Of {half}\n\n\
         p : (k : ℕ) → W k\np k = ?\n\nq : (k : ℕ) → H {half} k\nq k = ?\n\n\
         data At (k : ℕ) : L ℕ → Type 0 where\n  at : At k {wide}\n\n\
         v : (k : ℕ) (s : L ℕ) → At k s → ℕ\nv k s at = let t : Of {wide} = of in ?\n\n\
         f : (k : ℕ) (i : 𝕀) → L ℕ [ i = 0 ↦ {wide} | i = 1 ↦ nil ]\nf k i = ?\n"
    ));
    for name in ["p", "q", "v", "f"] {
        let text = text(name, &c);
        assert!(text.lines().all(|line| line.len() <= 190), "{text}");
    }
    // (of a longer one the text has the beginning, and a host's larger room all: its lines would push the next goals away)
    let longer = check(&format!(
        "{pre}abbrev W : ℕ → Type 0\nW k = Of {0}\n\ndata At (k : ℕ) : L ℕ → Type 0 where\n  at : At k {0}\n\n\
         p : (k : ℕ) (s : L ℕ) → At k s → W k\np k s at = ?\n",
        long(600)
    ));
    let g = &decl(&longer, "p").goals[0];
    assert!(g.unfolded_lines.is_none() && g.context[1].value_lines.is_none());
    let cut = text("p", &longer);
    assert!(cut.lines().all(|line| line.len() <= 190), "{cut}");
    assert_eq!(cut.matches("…[cut: the first 150 of ").count(), 2, "{cut}");
    let larger = crate::report::TextRoom {
        whole: crate::report::GOAL_CAP,
        elsewhere: None,
    };
    assert!(!crate::report::goal_text_in(g, &larger).contains("…[cut"));
    // (not where the stated type names what the text cannot: there the normal form may be the one that pastes back)
    let unnamed = check(&format!(
        "{pre}abbrev W : ℕ → Type 0\nW j = Of {}\n\np : {{k : ℕ}} → Of (cons k nil) → W k\np x = ?\n",
        long(600).replace('k', "zero")
    ));
    assert!(!text("p", &unnamed).contains("…[cut"));
    let lines = (decl(&c, "p").goals[0].unfolded_lines.as_ref()).expect("filled");
    let under = format!("W k\n    (unfolded:\n      {})", lines.join("\n      "));
    assert_eq!(goal(&c, "p"), under);
    let pasted = lines.join("\n    ");
    admitted(
        format!("p' : (k : ℕ) → Of {wide} →\n    {pasted}\np' k x = x\n"),
        "p'",
    );
    assert_eq!(
        goal(&c, "q"),
        format!("H {half} k\n    (unfolded: Of {half})")
    );
    let context = &decl(&c, "v").goals[0].context;
    let (value, ty) = (
        context[1].value_lines.as_ref().expect("filled"),
        context[2].ty_lines.as_ref().expect("filled"),
    );
    let shown = format!(
        "    s ≔ {}\n      : L ℕ\n    t ≔ of\n      : {}\n",
        value.join("\n    "),
        ty.join("\n      ")
    );
    assert!(text("v", &c).contains(&shown), "{}", text("v", &c));
    let pasted = value.join("\n    ");
    admitted(
        format!("v' : (k : ℕ) → Of {wide} → Of (\n    {pasted})\nv' k x = x\n"),
        "v'",
    );
    let face = (decl(&c, "f").goals[0].boundary[0].lines.as_ref()).expect("filled");
    let shown = format!(
        "    boundary i = 0 ↦ {}\n      | i = 1 ↦ nil\n",
        face.join("\n      ")
    );
    assert!(text("f", &c).contains(&shown), "{}", text("f", &c));
    let pasted = face.join("\n    ");
    admitted(
        format!("f' : (k : ℕ) → Of {wide} → Of (\n    {pasted})\nf' k x = x\n"),
        "f'",
    );
}

/// A `let`'s value that is too wide for a line is left out, since the source has it. Not one that a type of the goal names, nor one that shows a hole or an open level; and the record keeps it.
#[test]
fn a_wide_value_of_a_let_is_left_out() {
    let long = |end: &str| format!("{}{end}{}", "(cons k ".repeat(40), ")".repeat(40));
    let (wide, open, level) = (long("nil"), long("?"), long("(lv k)"));
    let pre = "data Of (s : L ℕ) : Type 0 where\n  of : Of s\n\nkeep : {A : Type 0} → A → L ℕ → A\nkeep a s = a\n\nlv {ℓ} : ℕ → L ℕ\nlv k = nil\n\n";
    let doubling: String = (1..=17)
        .map(|n| format!("let T{n} : Type 0 = T{0} × T{0} in ", n - 1))
        .collect();
    let c = check(&format!(
        "{pre}p : (k : ℕ) → ℕ\np k = let s : L ℕ = {wide} in let t : Of {wide} = of in let (a, b) : L ℕ × Of {wide} = ({wide}, keep of {wide}) in ?\n\n\
         q : (k : ℕ) → ℕ\nq k = let s : L ℕ = {open} in ?\n\n\
         h : (k : ℕ) → ℕ\nh k = let (a, b) : L ℕ × L ℕ = keep ({wide}, {wide}) (keep {wide} {wide}) in ?\n\n\
         l : (k : ℕ) → ℕ\nl k = let s : L ℕ = {level} in ?\n\n\
         r : (k : ℕ) → ℕ\nr k = let T0 : Type 0 = ℕ in {doubling}let U : Type 0 = T17 × Of {wide} in let u : U → ℕ = λ _. k in ?\n"
    ));
    let last = |name: &str| decl(&c, name).goals.last().expect("a goal");
    let text = |name: &str| crate::report::goal_text(last(name));
    let p = text("p");
    assert!(
        p.contains("    s ≔ … : L ℕ\n    t ≔ of\n      : Of "),
        "{p}"
    );
    assert!(p.contains("    a ≔ … : L ℕ\n    b ≔ …\n      : Of "), "{p}");
    let kept = last("p").context[1].value.as_ref().expect("a value");
    assert_eq!(format!("({})", kept.glued), wide);
    let larger = crate::report::TextRoom {
        whole: crate::report::GOAL_CAP,
        elsewhere: None,
    };
    assert!(!crate::report::goal_text_in(last("p"), &larger).contains('…'));
    // (the tuple has a line, since it is too large to be written out in the lines of its parts)
    assert!(
        text("h").contains("x ≔ … : L ℕ × L ℕ  (not in scope)"),
        "{}",
        text("h")
    );
    for name in ["q", "l", "r"] {
        assert!(!text(name).contains("≔ …"), "{}", text(name));
    }
    assert!(text("r").contains("k : U → ℕ"), "{}", text("r"));
}

/// A stated type that is too wide for a line is filled over lines under the computed form, whole, and those lines paste back. One that fits a
/// line stays on it.
#[test]
fn a_wide_stated_type_is_filled_over_lines_under_the_computed_form() {
    let list = |n: usize| format!("{}nil{}", "(cons zero ".repeat(n), ")".repeat(n));
    let src = |n: usize| {
        format!(
            "abbrev Pick : L ℕ → Type 0 → Type 0\nPick s X = X\n\np : Pick {} (zero < suc zero)\np = ?\n",
            list(n)
        )
    };
    let c = check(&src(100));
    let g = &decl(&c, "p").goals[0];
    let stated = &g.goal.as_ref().expect("a type").glued;
    let (computed, lines) = (
        g.computed.as_ref().expect("computed"),
        g.stated_lines.as_ref().expect("filled"),
    );
    let room = crate::report::UNDER_A_COMPUTED_FORM;
    assert!(
        stated.len() > 600 && lines.len() > 3 && lines.iter().all(|l| l.len() <= room.width),
        "{lines:#?}"
    );
    // (the same text, but for where its lines end: one may end between two closing brackets)
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    assert_eq!(squeezed(&lines.join(" ")), squeezed(stated));
    assert_eq!(
        goal(&c, "p"),
        format!(
            "{computed}\n    (computed from:\n      {})",
            lines.join("\n      ")
        )
    );
    let c = check(&format!(
        "{}\np' :\n    {}\np' = p\n",
        src(100),
        lines.join("\n    ")
    ));
    let d = decl(&c, "p'");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
    // (under a display by shape it is cut short, as before)
    let c = check(&format!(
        "{}\nq : Pick {} (Computes (seq (load zero) (test (suc zero) skip (load zero))))\nq = ?\n",
        src(1),
        list(100)
    ));
    assert!(by_shape(&c, "q").len() > 2 && decl(&c, "q").goals[0].stated_lines.is_none());
    let last = goal(&c, "q");
    let last = last.lines().last().expect("a line");
    assert!(
        last.starts_with("    (computed from: Pick (") && last.contains('…') && last.len() < 200,
        "{last}"
    );
    // (one that fits a line is not filled)
    let c = check(&src(13));
    assert_eq!(decl(&c, "p").goals[0].stated_lines, None);
    assert_eq!(goal(&c, "p").lines().count(), 1, "{}", goal(&c, "p"));
}

/// Definitions for a row of 100 conditions, `Row s hundred`. Each is `Asked s b`, which stands for `asks`, and its `b` takes thousands of steps to compute. The computed form keeps
/// `Asked` and computes `b`, so the display's steps end within the row. The normal form opens `Asked`, never looks at `b`, and is whole.
fn a_row_that_is_not_reached(asks: &str) -> String {
    format!(
        "abbrev ten : ℕ → ℕ
ten n = suc (suc (suc (suc (suc (suc (suc (suc (suc (suc n)))))))))

abbrev plus : ℕ → ℕ → ℕ
plus zero k = k
plus (suc j) k = suc (plus j k)

abbrev times : ℕ → ℕ → ℕ
times zero m = zero
times (suc n) m = plus m (times n m)

abbrev hundred : ℕ
hundred = times (ten zero) (ten zero)

abbrev even : ℕ → Bool
even zero = true
even (suc zero) = false
even (suc (suc n)) = even n

data Boxed (A : Type 0) : Type 0 where
  boxed : A → Boxed A

abbrev Asked : L ℕ → Bool → Type 0
Asked s b = {asks}

-- (`none n` gives each row a call of its own: with `zero` the rows would share their sums)
abbrev none : ℕ → ℕ
none n = zero

abbrev Row : L ℕ → ℕ → Type 0
Row s zero = ⊥
Row s (suc n) = Asked s (even (times (suc n) (times (ten zero) (ten (ten (none n)))))) × Row s n

abbrev Pick : L ℕ → Type 0 → Type 0
Pick s X = X
"
    )
}

/// A computed form that is not shown whole does not paste back. So it takes the place of neither of the goal's other forms: the stated type stands whole under it, and
/// the normal form too, and both paste back.
#[test]
fn under_a_computed_form_that_is_not_whole_the_other_forms_stand_whole() {
    use crate::report::{GOAL_CAP, TextRoom, goal_type_text_in};
    let list = |n: usize| format!("{}nil{}", "(cons zero ".repeat(n), ")".repeat(n));
    let row = a_row_that_is_not_reached("zero < len s");
    let src = |n: usize| {
        let list = list(n);
        format!("{row}\np : (s : L ℕ) → Pick {list} (Row s hundred)\np s = ?\n")
    };
    let c = check(&src(30));
    let g = &decl(&c, "p").goals[0];
    let t = g.goal.as_ref().expect("a type");
    let (stated, normal) = (&t.glued, t.normal.as_ref().expect("a normal form"));
    let computed = g.computed.as_ref().expect("computed");
    assert!(computed.contains(antt_text::show::NOT_REACHED) && !is_whole(&c, "p"));
    let (display, lines) = (by_shape(&c, "p"), g.stated_lines.as_ref().expect("filled"));
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    assert_eq!(squeezed(&lines.join(" ")), squeezed(stated));
    let last = |whole: &str| {
        format!(
            "(`…` marks what is left out, so a form that holds it does not paste back. A hole further in shows more; `antt report` has the stated and the computed type, up to {GOAL_CAP} bytes each)
    (what follows {whole} leaves nothing out)"
        )
    };
    let display = display.join("\n    ");
    let stated_in_lines = format!("(computed from:\n      {})", lines.join("\n      "));
    let unfolded = g.unfolded_lines.as_ref().expect("filled").join("\n      ");
    assert_eq!(squeezed(&unfolded), squeezed(normal));
    assert_eq!(
        goal(&c, "p"),
        format!(
            "{display}\n    {stated_in_lines}\n    (unfolded:\n      {unfolded})\n    {}",
            last("`computed from:` and `unfolded:`")
        )
    );
    let pasted = check(&format!(
        "{}\np' : (s : L ℕ) →\n    {}\np' = p\n\np'' : (s : L ℕ) → {normal}\np'' = p\n",
        src(30),
        lines.join("\n    ")
    ));
    for name in ["p'", "p''"] {
        let d = decl(&pasted, name);
        assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
    }
    // (the two together take no more than one text may: the normal form is left out first)
    let both = stated.len() + normal.len();
    assert!(display.len() + 5 < both);
    let in_room = |whole: usize| {
        let room = TextRoom {
            whole,
            ..TextRoom::default()
        };
        goal_type_text_in(g, 4, &room)
    };
    assert_eq!(in_room(both), goal(&c, "p"));
    assert_eq!(
        in_room(both - 1),
        format!(
            "{display}\n    {stated_in_lines}\n    {}",
            last("`computed from:`")
        )
    );
    // (The display's marks are told of by name. One in a form under it is told of too.)
    let mut marked = g.clone();
    let laid = marked.by_shape.as_mut().expect("a display");
    laid.in_marks.push("‹private lib.M.f›".into());
    let told = |g: &crate::report::Goal| {
        crate::report::goal_type_text(g).contains(crate::report::AN_ITEM_IN_A_MARK)
    };
    assert!(!told(&marked));
    marked.goal.as_mut().expect("a type").normal = Some("‹private lib.M.g› 0".into());
    marked.unfolded_lines = None;
    assert!(told(&marked));
    // (a stated type that fits its line stands there as it did)
    let c = check(&src(5));
    let shown = goal(&c, "p");
    assert!(
        decl(&c, "p").goals[0].stated_lines.is_none()
            && shown.contains(" (cons 0 nil))))) (Row s hundred))\n    (unfolded:\n"),
        "{shown}"
    );
    // (one with a word that is wider than a line cannot be filled, and stands on one line)
    let wide = "w".repeat(200);
    let c = check(&format!(
        "{row}\nabbrev {wide} : L ℕ\n{wide} = nil\n\np : (s : L ℕ) → Pick {wide} (Row s hundred)\np s = ?\n"
    ));
    let shown = goal(&c, "p");
    assert!(
        shown.contains(&format!(
            "\n    (computed from: Pick {wide} (Row s hundred))\n    (unfolded:\n"
        )),
        "{shown}"
    );
    // (one that is too long to be shown whole is cut short, as under any display)
    let c = check(&src(2_500));
    let shown = goal(&c, "p");
    assert!(
        shown.contains(" (…))")
            && shown.contains(") (Row s hundred))\n    (unfolded:\n")
            && shown.ends_with(&last("`unfolded:`")),
        "{shown}"
    );
}

/// Where the steps go into measuring calls, the goal is read again without, and a statement under a λ is still computed.
#[test]
fn a_goal_that_measuring_would_cut_is_read_again_without() {
    let row = a_row_that_is_not_reached("Boxed (record { ℓ : ℕ })").replace(
        "(times (suc n) (times (ten zero)",
        "(times hundred (times (ten zero)",
    );
    let c = check(&format!(
        "{row}
data With (P : ℕ → Type 0) : Type 0 where

p : (s : L ℕ) → With (λ x. len (cons x nil) ≡ x) × Row s 4
p s = ?
"
    ));
    let computed = decl(&c, "p").goals[0].computed.as_deref();
    assert!(
        computed.is_some_and(|it| it.starts_with("With (λ x. 1 ≡ x) × ")
            && !it.contains(antt_text::show::NOT_REACHED)),
        "{computed:?}"
    );
}

/// An inferred argument that a definition's body shares is computed as if it were written out there.
#[test]
fn a_shared_argument_is_computed_where_it_stands() {
    let list = format!("{}nil{}", "cons zero (".repeat(70), ")".repeat(70));
    let c = check(&format!(
        "record R : Type 1 where
  F : L ℕ → Type 0

abbrev r : R
r = record {{ F = λ xs. Bool }}

abbrev Same : Type 0 → Type 0 → Type 1
Same A B = (i : 𝕀) → Type 0 [ i = 0 ↦ A | i = 1 ↦ B ]

abbrev same : {{A : Type 0}} → Same A A
same {{A}} = λ i. A

abbrev After : {{A B : Type 0}} (N : Type 0) → Same N (A × B) → Type 0
After N _ = N

abbrev Tail : {{A B : Type 0}} (N : Type 0) → Same N (A × B) → Type 0
Tail {{B = B}} N _ = L B × L B

abbrev Need : {{n : ℕ}} → n ≡ zero → Type 0
Need {{n}} _ = ℕ × r.F (cons n ({list}))

abbrev at_zero : zero ≡ zero
at_zero = λ i. zero

abbrev G : Type 0
G = After (Tail (Need at_zero) same) same

p : G
p = ?
"
    ));
    assert_eq!(goal(&c, "p"), "G  (computed: L Bool × L Bool)");
}

/// The computed form of the goal of `p`, and the steps that it took.
fn computed_and_its_steps(text: &str) -> (String, u64) {
    let src = format!("{PRE}{}{text}", a_row_that_is_not_reached("⊥"));
    antt_terms::with_large_stack(move |stack| {
        let options = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(stack)
        };
        let modules = &mut MemoryModules(Default::default());
        let c = check_with(&src, "lib.App", modules, options);
        let computed = decl(&c, "p").goals[0].computed.clone();
        let took = crate::session::COMPUTED_FORMS_TOOK.get();
        assert!(took > 0);
        (computed.expect("a computed form"), took)
    })
}

/// A call that stands at many places is followed to its end once.
#[test]
fn a_call_at_many_places_is_weighed_once() {
    let (computed, took) = computed_and_its_steps(
        "abbrev down : ℕ → ℕ → ℕ
down zero k = k
down (suc n) k = down n k

abbrev Many : ℕ → ℕ → Type 0
Many zero x = ⊥
Many (suc n) x = (x ≡ x) × Many n x

p : (k : ℕ) → Many hundred (down (times hundred hundred) k)
p k = ?
",
    );
    assert_eq!(computed.matches("k ≡ k").count(), 100, "{computed}");
    assert!(took < 800_000, "{took}");
}

/// Beside a short form the one with its long calls left alone is not read to its end.
#[test]
fn a_long_form_is_not_read_whole_beside_a_short_one() {
    let (computed, took) = computed_and_its_steps(
        "abbrev Many : ℕ → ℕ → Type 0
Many zero k = ⊥
Many (suc n) k = (k ≡ n) × Many n k

abbrev Drops : ℕ → ℕ → ℕ → ℕ → Type 0 → Type 0
Drops a b c d A = a ≡ b

p : (k : ℕ) → L (Drops k k k k (Many (times hundred (ten zero)) k))
p k = ?
",
    );
    assert_eq!(computed, "L (k ≡ k)");
    assert!(took < 50_000, "{took}");
}

/// A normal form that leaves too few steps to tell its calls is shown by them all the same. (From about 120 rows on one task's steps don't hold both the normal form and what is shown, from about 240 on neither.)
#[test]
fn a_normal_form_that_takes_most_of_the_steps_shows_its_calls() {
    let c = check(&format!(
        "abbrev far : L ℕ → ℕ
far nil = zero
far (cons x xs) = {}far xs{}

data Is (n : ℕ) : Type 0 where

abbrev Many : ℕ → L ℕ → Type 0
Many zero s = ⊥
Many (suc n) s = Is (far s) × Many n s

p : (s : L ℕ) → Many 160 s
p s = ?
",
        "suc (".repeat(400),
        ")".repeat(400)
    ));
    let shown = decl(&c, "p").goals[0].goal.as_ref().expect("a type");
    let normal = shown.normal.as_deref().expect("a normal form");
    assert_eq!(normal.matches("Is (far s)").count(), 160, "{normal:.200}");
}

/// The note on what a form's calls are stuck on is made by one copier: one for each of the thousands of calls here takes far longer than this test allows.
#[test]
fn a_form_with_thousands_of_stuck_calls_is_shown_in_good_time() {
    let began = std::time::Instant::now();
    let c = check(
        "abbrev add : ℕ → ℕ → ℕ
add zero m = m
add (suc n) m = suc (add n m)

abbrev cnt : ℕ → ℕ → ℕ
cnt zero x = x
cnt (suc n) x = add (cnt n x) (cnt n (suc x))

p : (P : ℕ → Type 0) (k : ℕ) → P (add (cnt 10 k) (cnt 10 (suc k)))
p P k = ?
",
    );
    let shown = decl(&c, "p").goals[0].goal.as_ref().expect("a type");
    assert!(shown.normal.is_some());
    let took = began.elapsed();
    assert!(
        took.as_secs() < 60,
        "[needs a calm machine] the goal took {took:?}; 60 s are allowed"
    );
}

/// A goal with no display shows its normal form too, on a line under a computed form that is not whole, if the room holds it.
#[test]
fn a_normal_form_is_shown_under_a_computed_one_that_is_not_whole() {
    let row = a_row_that_is_not_reached("Boxed (record { ℓ : ℕ })").replace(
        "(times (suc n) (times (ten zero)",
        "(times (suc n) (times (ten (ten (ten (ten zero))))",
    );
    let c = check(&format!(
        "{row}\np {{ℓ}} : (A : Type ℓ) (s : L ℕ) → Row s hundred\np A s = ?\n"
    ));
    let shown = goal(&c, "p");
    assert!(
        shown.starts_with("Row s hundred  (computed: Asked s true × (")
            && shown.contains(antt_text::show::NOT_REACHED)
            && shown.contains(")\n    (unfolded:\n      Boxed record {ℓ : ℕ} × "),
        "{shown}"
    );
    // (in a room that does not hold the normal form nothing that is shown has the label)
    let g = &decl(&c, "p").goals[0];
    let normal = (g.goal.as_ref().and_then(|t| t.normal.as_ref())).expect("a normal form");
    let room = crate::report::TextRoom {
        whole: normal.len() - 1,
        ..Default::default()
    };
    let shown = crate::report::goal_type_text_in(g, 4, &room);
    assert!(!shown.contains('ℓ'), "{shown}");
}

/// A computed form that has no shape and is broken over lines is still that form's one line. So the stated type stands whole under it, as under the form on one line, and
/// is not cut short as under a display by shape. (Until a chain of projections could be broken, such a goal stood on one line, with its stated type whole.)
#[test]
fn under_a_broken_line_the_stated_type_stands_whole() {
    let depth = 40;
    let src = |items: usize| {
        format!(
            "record Box (A : Type 0) : Type 0 where
  before : A
  here : ℕ

abbrev Deep : ℕ → Type 0
Deep zero = ℕ
Deep (suc n) = Box (Deep n)

data Holds : ℕ → Type 0 where
  holds : (n : ℕ) → Holds n

abbrev Pick : L ℕ → Type 0 → Type 0
Pick s X = X

p : (c : Deep {}zero{}) → Pick {}nil{} (when true (Holds (c{}).here))
p c = ?
",
            "(suc ".repeat(depth),
            ")".repeat(depth),
            "(cons zero ".repeat(items),
            ")".repeat(items),
            ".before".repeat(depth - 1)
        )
    };
    for items in [30, 1] {
        let c = check(&src(items));
        let g = &decl(&c, "p").goals[0];
        let (stated, lines) = (
            &g.goal.as_ref().expect("a type").glued,
            (g.stated_lines.as_ref()).unwrap_or_else(|| panic!("{items}: {}", goal(&c, "p"))),
        );
        assert!(is_whole(&c, "p") && by_shape(&c, "p").len() > 1);
        let squeezed = |text: &str| text.split_whitespace().collect::<String>();
        assert_eq!(squeezed(&lines.join(" ")), squeezed(stated));
        let shown = goal(&c, "p");
        assert!(
            shown.ends_with(&format!(
                "\n    (computed from:\n      {})",
                lines.join("\n      ")
            )) && !shown.contains('…'),
            "{shown}"
        );
    }
}

/// A hypothesis whose line would be too wide has its type filled over lines behind its name, whether or not the goal's type names it. The lines are
/// the type's text with line breaks in it. One that fits its line stays on it.
#[test]
fn a_wide_hypothesis_is_filled_over_lines() {
    let list = |n: usize| format!("{}nil{}", "(cons zero ".repeat(n), ")".repeat(n));
    let src = |n: usize| {
        format!(
            "data Holds : L ℕ → Type 0 where
  holds : (s : L ℕ) → Holds s

data Of : (s : L ℕ) → Holds s → Type 0 where
  of : (s : L ℕ) (h : Holds s) → Of s h

w : (k : ℕ) (h : Holds {0}) (u : Holds {0}) → Of nil (holds nil) → Of _ h
w k h u o = ?
",
            list(n)
        )
    };
    let c = check(&src(70));
    let g = &decl(&c, "w").goals[0];
    let entry = |name: &str| (g.context.iter().find(|e| e.name == name)).expect("a line");
    let (stated, lines) = (
        &entry("h").ty.as_ref().expect("a type").glued,
        entry("h").ty_lines.as_ref().expect("filled"),
    );
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    assert!(stated.len() > 400 && lines.len() > 2, "{lines:#?}");
    assert_eq!(squeezed(&lines.join(" ")), squeezed(stated));
    assert_eq!(entry("u").ty_lines.as_ref(), Some(lines));
    assert!(entry("k").ty_lines.is_none() && entry("o").ty_lines.is_none());
    let shown = crate::report::context_lines(g);
    assert!(
        shown
            .iter()
            .all(|l| l.len() <= crate::report::BY_SHAPE.width),
        "{shown:#?}"
    );
    assert_eq!(shown[1], format!("h : {}", lines[0]), "{shown:#?}");
    assert_eq!(shown.len(), 2 + 2 * lines.len(), "{shown:#?}");
    let c = check(&format!(
        "{}\nh' : Type 0\nh' =\n    {}\n",
        src(70),
        lines.join("\n    ")
    ));
    let d = decl(&c, "h'");
    assert_eq!(d.status, crate::session::Status::Admitted, "{:?}", d.errors);
    let c = check(&src(5));
    assert!(
        decl(&c, "w").goals[0]
            .context
            .iter()
            .all(|e| e.ty_lines.is_none())
    );
}

/// So is a hypothesis whose type is decided only after the hole is met, and is short until then: its line is printed again when the declaration has ended, and is
/// filled from the term that it is printed from. And one in whose type a blank stands twice, which is then bound once by a `let` or written out, whichever text stands.
#[test]
fn a_hypothesis_that_is_printed_again_is_filled_over_lines() {
    let list = format!("{}nil{}", "(cons zero ".repeat(50), ")".repeat(50));
    let c = check(&format!(
        "data Holds : L ℕ → Type 0 where
  holds : (s : L ℕ) → Holds s

later : (k : ℕ) → ℕ
later k = let f : (P : Holds _ → Type 0) (h : Holds _) → P h = λ P h. ? in let r = f (λ _. ℕ) (holds {list}) in k

abbrev G : ℕ → Type 0
G n = (h : Holds (cons n (cons n {list}))) → ℕ

twice : ℕ
twice = let t : G _ = λ h. ? in zero
"
    ));
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    for (name, wide) in [("later", &["P", "h"][..]), ("twice", &["h"][..])] {
        let g = &decl(&c, name).goals[0];
        for x in wide {
            let e = (g.context.iter().find(|e| e.name == *x)).expect("a line");
            let stands = &e.ty.as_ref().expect("a type").glued;
            let lines = (e.ty_lines.as_ref())
                .unwrap_or_else(|| panic!("{name}, {x}: {}", g.context_text()));
            assert!(
                stands.len() > 300 && lines.len() > 1,
                "{name}, {x}: {lines:#?}"
            );
            assert_eq!(squeezed(&lines.join(" ")), squeezed(stands), "{name}, {x}");
        }
        let shown = crate::report::context_lines(g);
        let width = crate::report::BY_SHAPE.width;
        assert!(shown.iter().all(|l| l.len() <= width), "{name}: {shown:#?}");
    }
}

/// A goal whose computed form is not to be had, since computing it takes more steps than a goal's small task has, still has its stated type laid out over lines where
/// that is too wide for one. (It stood on one line.) What such a layout shows and the hole cannot write is told under it, as under any other.
#[test]
fn a_wide_stated_type_is_laid_out_where_the_computing_runs_out() {
    let c = check(&format!(
        "abbrev add : ℕ → ℕ → ℕ
add zero m = m
add (suc n) m = suc (add n m)

abbrev mul : ℕ → ℕ → ℕ
mul zero m = zero
mul (suc n) m = add m (mul n m)

abbrev even : ℕ → Bool
even zero = true
even (suc zero) = false
even (suc (suc n)) = even n

data Both : L ℕ → Bool → Type 0 where
  both : (s : L ℕ) (b : Bool) → Both s b

z : (s : L ℕ) → Both {0}s{1} (even (mul 900 900))
z s = ?

y : {{t : L ℕ}} → Both {0}t{1} (even (mul 900 900))
y = ?
",
        "(cons zero ".repeat(50),
        ")".repeat(50)
    ));
    let g = &decl(&c, "z").goals[0];
    let stated = &g.goal.as_ref().expect("a type").glued;
    assert!(
        g.computed.is_none() && stated.len() > 400,
        "{:?}",
        g.computed
    );
    let (lines, room) = (by_shape(&c, "z"), crate::report::BY_SHAPE);
    assert!(is_whole(&c, "z") && lines.len() > 1, "{lines:#?}");
    assert!(lines.iter().all(|l| l.len() <= room.width), "{lines:#?}");
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    assert_eq!(squeezed(&lines.join(" ")), squeezed(stated));
    let out_of_scope = |name: &str| {
        let laid = decl(&c, name).goals[0].by_shape.as_ref().expect("laid out");
        laid.out_of_scope.clone()
    };
    assert_eq!(
        (out_of_scope("z").len(), out_of_scope("y")),
        (0, vec!["t".to_string()])
    );
}

/// Past column 96 an arrow adds no margin: what follows the last arrow of a run stands in the run's own column. A product still adds four columns at each nesting.
#[test]
fn past_a_column_an_arrow_adds_no_margin() {
    let c = check(&format!(
        "abbrev Deep : ℕ → L ℕ → Type 0
Deep zero s = len s ≡ len s
Deep (suc n) s = (zero < len s) → (len s ≡ len s) × Deep n s

h : (s : L ℕ) → Deep {}zero{} s
h = ?
",
        "(suc ".repeat(17),
        ")".repeat(17)
    ));
    assert!(is_whole(&c, "h"));
    let columns: Vec<usize> = (by_shape(&c, "h").iter())
        .filter(|l| l.trim_start().starts_with('×'))
        .map(|l| l.len() - l.trim_start().len())
        .collect();
    // (six columns a level, and at the last only four)
    assert_eq!(columns[..3], [2, 8, 14], "{columns:?}");
    assert_eq!(columns[columns.len() - 2..], [92, 96], "{columns:?}");
}

/// A computed form that is longer than what is printed of it is laid out as far as it is printed.
#[test]
fn a_form_past_the_cap_is_still_laid_out() {
    let mut code = "(load zero)".to_string();
    for _ in 0..10 {
        code = format!("(test zero {code} {code})");
    }
    let c = check(&format!("f : Computes {code}\nf = ?\n"));
    let lines = by_shape(&c, "f");
    assert!(
        lines.len() > 20 && balanced(lines) && !is_whole(&c, "f"),
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("T (not (ltb 0 (len s))) →")),
        "{lines:#?}"
    );
}

/// A name may hold `…`. A display that holds such a name and leaves nothing out does not say that it leaves something out.
#[test]
fn a_name_with_the_mark_in_it_is_no_mark() {
    let c = check(
        "a…b : ℕ
a…b = zero

abbrev Long : L ℕ → Type 0
Long s = (a…b < len s) × (suc a…b < len s) × (suc (suc a…b) < len s) × (suc (suc (suc a…b)) < len s) × (suc (suc (suc (suc a…b))) < len s)

k : (s : L ℕ) → Long s
k = ?
",
    );
    let lines = by_shape(&c, "k");
    assert!(
        lines.iter().any(|l| l.contains("a…b")) && is_whole(&c, "k"),
        "{lines:#?}"
    );
    assert!(!goal(&c, "k").contains("paste back"));
}

const LONG: &str = "base : ℕ
base = zero

abbrev Long : {X : Type 0} → L X → Type 0
Long s = (base < len s) × (suc base < len s) × (suc (suc base) < len s) × (suc (suc (suc base)) < len s) × (suc (suc (suc (suc base))) < len s) × (suc (suc (suc (suc (suc base)))) < len s) × (suc (suc (suc (suc (suc (suc base))))) < len s)

data Tag {X : Type 0} (s : L X) : Type 0 where
  tag : Tag s

";

fn laid(c: &Checked, name: &str) -> crate::report::ByShape {
    // (this says why, if there is no goal or no display)
    let _ = by_shape(c, name);
    decl(c, name).goals[0].by_shape.clone().expect("laid out")
}

/// "It reads back, or says that it does not". A display can leave nothing out and still not read back: here it shows a variable that the
/// clause does not name. A line under it says so, and the record names the variable.
#[test]
fn a_whole_display_that_shows_a_variable_out_of_scope_says_so() {
    let c = check(&format!(
        "{LONG}u : {{s : L ℕ}} → Tag s → Long s
u t = ?

v : {{s : L ℕ}} → Tag s → Long s
v {{s = s}} t = ?
"
    ));
    let u = laid(&c, "u");
    assert!(u.whole && !u.pastes_back(), "{u:#?}");
    assert_eq!(u.out_of_scope, ["s"]);
    assert!(
        goal(&c, "u").ends_with(
            "\n    (`s` is not in scope at this hole, so this text does not paste back. An implicit argument can be bound in the clause first)"
        ),
        "{}",
        goal(&c, "u")
    );
    // (where the clause names it, nothing is said)
    assert!(laid(&c, "v").pastes_back(), "{:#?}", laid(&c, "v"));
    assert!(!goal(&c, "v").contains("paste back"), "{}", goal(&c, "v"));
}

/// The line does not cry wolf. `X` is out of scope at the hole, and stands in the term, but only in `len`'s implicit argument, which the text leaves out. The display
/// shows no `X`, and pastes back. This is the common case: an author seldom binds an implicit argument.
#[test]
fn a_variable_that_stands_only_in_an_argument_that_is_left_out_is_not_named() {
    let c = check(&format!(
        "{LONG}u : {{X : Type 0}} → (xs : L X) → Long xs\nu xs = ?\n"
    ));
    let u = laid(&c, "u");
    assert!(!u.lines.iter().any(|l| l.contains('X')), "{u:#?}");
    assert!(u.pastes_back(), "{u:#?}");
    assert!(!goal(&c, "u").contains("paste back"), "{}", goal(&c, "u"));
}

/// Nor where the type binds a variable of its own by the name of a variable of the context that it does not mention.
#[test]
fn a_binder_of_the_types_own_is_not_taken_for_a_variable_of_the_context() {
    let c = check(&format!(
        "{LONG}w : {{s : L ℕ}} → Tag s → (s : L ℕ) → Long s\nw t = ?\n"
    ));
    let w = laid(&c, "w");
    assert!(
        w.out_of_scope.is_empty() && w.pastes_back(),
        "{w:#?}\n{}",
        goal(&c, "w")
    );
}

/// Nor of the function's own call, unless a nearer binder hides the function.
#[test]
fn the_functions_own_call_is_in_scope() {
    let text = |body: &str| {
        format!(
            "{LONG}r : ℕ → L ℕ\nr zero = nil\nr (suc n) = let p : ℕ → Long (r n) = {body} in nil\n"
        )
    };
    let c = check(&text("λ k. ?"));
    let r = laid(&c, "r");
    assert!(r.lines.iter().any(|l| l.contains("(r n)")), "{r:#?}");
    assert!(r.pastes_back(), "{r:#?}");
    let c = check(&text("λ r. ?"));
    assert_eq!(laid(&c, "r").out_of_scope, ["r'"]);
}

/// A part that the display's bytes end within carries a mark, though no bracket is open where they end. Without one, `× R x 0 0` of a longer call would read as the whole
/// part. (With 3,445 parts before it, the 65,486 bytes end within `R`'s call of 31 arguments. If that shifts, the first assertion says so.)
#[test]
#[ignore = "a minute or more: devloop.sh runs it without --landing"]
fn a_part_that_the_bytes_end_within_carries_a_mark() {
    let (arrows, zeros) = ("ℕ → ".repeat(30), " zero".repeat(30));
    let wide = vec!["Q (suc (len s))"; 3445].join(" × ");
    let c = check(&format!(
        "abbrev W : (ℕ → Type 0) → L ℕ → Type 0
W Q s = {wide}

abbrev Big : (Q : ℕ → Type 0) (s : L ℕ) → (W Q s → {arrows}Type 0) → Type 0
Big Q s R = (p : {wide}) × R p{zeros}

b : (Q : ℕ → Type 0) (s : L ℕ) (R : W Q s → {arrows}Type 0) → Big Q s R
b Q s R = ?
"
    ));
    let lines = by_shape(&c, "b");
    let last = lines.last().expect("a line").trim();
    let whole = format!("× R x{}", " 0".repeat(30));
    assert!(
        last.starts_with("× R x 0") && last.len() < whole.len(),
        "the bytes no longer end within the call: {last}"
    );
    assert!(last.ends_with(" …"), "{last}");
    assert!(balanced(lines) && !is_whole(&c, "b"), "{lines:#?}");
}

/// A first part that has a name and is longer than all that is printed of the form still shows how it begins, its binder kept and its brackets closed. It was the
/// one line `…`, which showed less than the goal on one line had.
#[test]
fn a_first_part_that_is_cut_short_shows_how_it_begins() {
    // (700 parts of some 110 bytes, by a long name: more than is printed of a goal's form)
    let (wide, s) = (vec!["(zero < len s)"; 700].join(" × "), "s".repeat(100));
    let c = check(&format!(
        "data Kept {{A : Type 0}} (a : A) : Type 0 where
  kept : Kept a

abbrev Big : L ℕ → Type 0
Big s = (p : {wide}) × Kept p

b : ({s} : L ℕ) → Big {s}
b {s} = ?
"
    ));
    let lines = by_shape(&c, "b");
    assert!(!is_whole(&c, "b") && balanced(lines), "{lines:#?}");
    // (the text does not come to the second part)
    assert_eq!(lines.len(), 1, "{lines:#?}");
    let first = lines[0].trim_start();
    assert!(
        first.starts_with("(x : ") && first.contains('…') && first.len() > 60,
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .all(|l| l.len() <= crate::report::BY_SHAPE.width),
        "{lines:#?}"
    );
}

// ------------------------------------------------------------------ a firing under a name

/// A tuple whose components' types are listed, its n-th component, and a relation that is stated of such a tuple through functions that choose
/// from it.
const TUPLES: &str = "\
infixr 5 ◌∷◌
data Ts : Type 1 where
  [] : Ts
  ◌∷◌ : Type 0 → Ts → Ts

abbrev Tys : Ts → Type 0
Tys [] = Unit {0}
Tys (A ∷ K) = A × Tys K

abbrev nth : ℕ → Ts → Type 0
nth n [] = Unit {0}
nth zero (A ∷ K) = A
nth (suc n) (A ∷ K) = nth n K

abbrev get : (n : ℕ) (K : Ts) → Tys K → nth n K
get n [] u = tt
get zero (A ∷ K) u = u.0
get (suc n) (A ∷ K) u = get n K u.1

abbrev In : (K : Ts) (n : ℕ) → (Tys K → ℕ) → (nth n K → L ℕ) → Tys K → Type 0
In K n idx h u = idx u < len (h (get n K u))

";

/// Each of `names` is a hole's name, the binders that it stands under and their variables. Its computed form must read back: it is pasted as the type of
/// `name'`, which is defined as `name` at those variables.
fn computed_forms_read_back(holes: &str, names: &[(&str, &str, &str)]) {
    let c = check(holes);
    let mut pasted = holes.to_string();
    for (name, binders, variables) in names {
        let computed = decl(&c, name).goals[0].computed.as_deref();
        let computed = computed.unwrap_or_else(|| panic!("{name} has no computed form"));
        pasted += &format!(
            "\n{name}' : {binders} → {computed}\n{name}' {variables} = {name} {variables}\n"
        );
    }
    let c = check(&pasted);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    for (name, ..) in names {
        let d = decl(&c, &format!("{name}'"));
        let admitted = crate::session::Status::Admitted;
        assert_eq!(d.status, admitted, "{name}': {:?}", d.errors);
    }
}

/// A definition that stands for a call of a relation gives way to that call where a clause then fires among the call's arguments, though nothing fires at the
/// head. It goes no further: `◌<◌` stays. With variables for arguments nothing fires, and the definition stays.
#[test]
fn a_later_call_is_shown_where_a_clause_fires_among_its_arguments() {
    let holes = format!(
        "{TUPLES}control : (l : L ℕ) (i : ℕ) → i < len (get (suc zero) (ℕ ∷ L ℕ ∷ []) (i , (l , tt)))
control l i = ?

a : (l : L ℕ) (i : ℕ) → In (ℕ ∷ L ℕ ∷ []) (suc zero) (λ u. u.0) (λ x. x) (i , (l , tt))
a l i = ?

kept : (K : Ts) (n : ℕ) (idx : Tys K → ℕ) (h : nth n K → L ℕ) (u : Tys K) → In K n idx h u
kept K n idx h u = ?
"
    );
    let c = check(&holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("control"), Some("i < len l"));
    assert_eq!(
        goal(&c, "a"),
        "In (ℕ ∷ L ℕ ∷ []) 1 (λ u. u.0) (λ x. x) (i, (l, tt {0}))  (computed: i < len l)"
    );
    assert_eq!(computed("kept"), None);
    computed_forms_read_back(&holes, &[("a", "(l : L ℕ) (i : ℕ)", "l i")]);
}

/// What fires inside one of the definition's own arguments is no reason to open it: it fires under the name too. That holds of a part of an argument that is a
/// tuple as well, to which a projection comes.
#[test]
fn what_fires_in_an_argument_of_its_own_opens_no_definition() {
    let holes = "abbrev Same : ℕ → ℕ → Type 0
Same a b = a ≡ b

own : (s : L ℕ) (b : Bool) → when b (Same (len (cons zero s)) (len s))
own s b = ?

abbrev twice : ℕ → ℕ
twice zero = zero
twice (suc n) = suc (suc (twice n))

abbrev Fits : ℕ → ℕ → Type 0
Fits w n = n ≡ twice w

argument : (w : ℕ) → Fits w (twice (suc zero))
argument w = ?

body : (n : ℕ) → Fits (suc (suc zero)) n
body n = ?

neither : (w n : ℕ) → Fits w n
neither w n = ?

abbrev First : ℕ × ℕ → Type 0
First p = p.0 ≡ zero

part : (b : Bool) (m : ℕ) (s : L ℕ) → when b (First (len (cons zero s) , m))
part b m s = ?

abbrev fst : ℕ × ℕ → ℕ
fst p = p.0

abbrev Through : ℕ × ℕ → Type 0
Through p = fst p ≡ zero

through : (b : Bool) (m : ℕ) (s : L ℕ) → when b (Through (len (cons zero s) , m))
through b m s = ?

abbrev hold : ℕ → ℕ
hold x = x

abbrev Held : ℕ → Type 0
Held x = hold x ≡ zero

held : (b : Bool) (s : L ℕ) → when b (Held (len (cons zero s)))
held b s = ?

abbrev pair : ℕ → ℕ → ℕ × ℕ
pair a c = (a , c)

made : (b : Bool) (m : ℕ) (s : L ℕ) → when b (First (pair (len (cons zero s)) m))
made b m s = ?

abbrev plus : ℕ → ℕ → ℕ
plus zero k = k
plus (suc j) k = suc (plus j k)

abbrev f : ℕ → L ℕ → ℕ
f zero s = zero
f (suc k) s = plus k (len (cons zero s))

beyond : (b : Bool) (k : ℕ) (s : L ℕ) → when b (Held (f (suc k) s))
beyond b k s = ?

abbrev makes : L ℕ → ℕ × ℕ
makes s = (len (cons zero s) , zero)

within : (b : Bool) (s : L ℕ) → when b (First (makes s))
within b s = ?
";
    let c = check(holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("own"), Some("when b (Same (suc (len s)) (len s))"));
    assert_eq!(computed("argument"), Some("Fits w 2"));
    // (the control: the same call of `twice` fires in what `Fits` stands for)
    assert_eq!(computed("body"), Some("n ≡ 4"));
    assert_eq!(computed("neither"), None);
    assert_eq!(computed("part"), Some("when b (First (suc (len s), m))"));
    // (a call in what the definition stands for comes to the argument, or to a part of it: what fires from there on is the argument's)
    assert_eq!(
        computed("through"),
        Some("when b (Through (suc (len s), m))")
    );
    assert_eq!(computed("held"), Some("when b (Held (suc (len s)))"));
    // (so is what fires beyond the argument's first firing)
    assert_eq!(
        computed("beyond"),
        Some("when b (Held (plus k (suc (len s))))")
    );
    // (The control: the clause fires in what the argument's definition makes, and `makes s` stays under the name. So it does not fire there.)
    assert_eq!(computed("within"), Some("when b (suc (len s) ≡ 0)"));
    // (the argument is a call that makes the tuple)
    assert_eq!(
        computed("made"),
        Some("when b (First (pair (suc (len s)) m))")
    );
    computed_forms_read_back(
        holes,
        &[
            ("own", "(s : L ℕ) (b : Bool)", "s b"),
            ("argument", "(w : ℕ)", "w"),
            ("body", "(n : ℕ)", "n"),
            ("part", "(b : Bool) (m : ℕ) (s : L ℕ)", "b m s"),
            ("through", "(b : Bool) (m : ℕ) (s : L ℕ)", "b m s"),
            ("held", "(b : Bool) (s : L ℕ)", "b s"),
            ("beyond", "(b : Bool) (k : ℕ) (s : L ℕ)", "b k s"),
            ("within", "(b : Bool) (s : L ℕ)", "b s"),
            ("made", "(b : Bool) (m : ℕ) (s : L ℕ)", "b m s"),
        ],
    );
}

/// A β step and a projection are no reason to open a definition: they move what is there, and compute nothing. So a definition that applies an argument that is
/// a λ or a path, or projects one that is a tuple, stays. And a name gives way to another name alone: a definition that stands for a product stays, though
/// a clause would fire in a part of it, while one that stands for a call of `◌<◌` is opened.
#[test]
fn a_beta_step_or_a_projection_opens_no_definition() {
    let holes = "abbrev Twice : (ℕ → ℕ) → ℕ → Type 0
Twice f n = f n ≡ f (suc n)

abbrev First : ℕ × ℕ → Type 0
First p = p.0 ≡ zero

abbrev At : zero ≡ zero → 𝕀 → Type 0
At p i = p i ≡ zero

abbrev Pair : L ℕ → Type 0
Pair s = (len (cons zero s) ≡ len s) × ℕ

applied : (b : Bool) (n : ℕ) → when b (Twice (λ k. k) n)
applied b n = ?

projected : (b : Bool) (n m : ℕ) → when b (First (n , m))
projected b n m = ?

path : (b : Bool) (i : 𝕀) → when b (At (λ j. zero) i)
path b i = ?

product : (b : Bool) (s : L ℕ) → when b (Pair s)
product b s = ?

abbrev Longer : L ℕ → L ℕ → Type 0
Longer s t = len t < len (cons zero s)

longer : (s t : L ℕ) → Longer s t
longer s t = ?
";
    let c = check(holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("applied"), None);
    assert_eq!(computed("projected"), None);
    assert_eq!(computed("path"), None);
    assert_eq!(computed("product"), None);
    // (the primer's example)
    assert_eq!(computed("longer"), Some("len t < suc (len s)"));
    computed_forms_read_back(holes, &[("longer", "(s t : L ℕ)", "s t")]);
}

/// This rule opens only a definition that stands for a type. One that makes a term stays, though a clause would fire among the arguments of the call that it
/// stands for. So does one that makes a record, under a projection to a field that is a type.
#[test]
fn a_definition_that_makes_a_term_stays() {
    let holes = "abbrev same : ℕ → ℕ → ℕ
same a b = a

abbrev more : ℕ → L ℕ → ℕ
more n s = same n (len (cons zero s))

term : (n : ℕ) (s : L ℕ) → more n s ≡ n
term n s = ?

abbrev Same : ℕ → ℕ → Type 0
Same a b = a ≡ b

abbrev More : ℕ → L ℕ → Type 0
More n s = Same n (len (cons zero s))

type : (n : ℕ) (s : L ℕ) → More n s
type n s = ?

record Carried : Type 1 where
  carrier : Type 0

made : ℕ → Carried
made n = record { carrier = ℕ }

abbrev makes : L ℕ → Carried
makes s = made (len (cons zero s))

projected : (b : Bool) (s : L ℕ) → when b (makes s).carrier
projected b s = ?
";
    let c = check(holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("term"), None);
    // (the control: the same two definitions, of types)
    assert_eq!(computed("type"), Some("Same n (suc (len s))"));
    assert_eq!(computed("projected"), None);
    computed_forms_read_back(holes, &[("type", "(n : ℕ) (s : L ℕ)", "n s")]);
}

/// An eliminator that a definition's text writes over a stuck call is stuck too, and is no clause that has fired: not even where the call under it has come to a
/// variable by a projection.
#[test]
fn a_written_eliminator_that_is_stuck_opens_no_definition() {
    let c = check(
        "abbrev E : L ℕ → Type 0
E s = (elim (len s) [ zero ↦ true | suc k ↦ false ]) ≡ true

e : (b : Bool) (s : L ℕ) → when b (E s)
e b s = ?

abbrev fst : ℕ × ℕ → ℕ
fst p = p.0

abbrev P : ℕ × ℕ → Type 0
P p = (elim (fst p) [ zero ↦ true | suc k ↦ false ]) ≡ true

p : (b : Bool) (n m : ℕ) → when b (P (n , m))
p b n m = ?
",
    );
    assert_eq!(decl(&c, "e").goals[0].computed, None);
    assert_eq!(decl(&c, "p").goals[0].computed, None);
}

/// To see whether a clause fires has steps of its own. Here it reads a tuple of 2¹³ parts before it would come to the clause that fires, and they run out: nothing was found, and the
/// definition stays. With a small tuple the clause is found.
#[test]
fn a_look_ahead_that_runs_out_of_steps_has_found_nothing() {
    let text = |depth: usize| {
        let mut types = "abbrev T0 : Type 0\nT0 = ℕ × ℕ\n\n".to_string();
        let mut lets = "let a0 : T0 = (n , n) in ".to_string();
        for k in 1..=depth {
            let below = k - 1;
            types += &format!("abbrev T{k} : Type 0\nT{k} = T{below} × T{below}\n\n");
            lets += &format!("let a{k} : T{k} = (a{below} , a{below}) in ");
        }
        format!(
            "{types}abbrev Keep : {{A : Type 0}} → A → ℕ → Type 0
Keep x k = k ≡ k

abbrev Far : ℕ → L ℕ → Type 0
Far n s = {lets}Keep a{depth} (len (cons zero s))

far : (b : Bool) (n : ℕ) (s : L ℕ) → when b (Far n s)
far b n s = ?
"
        )
    };
    let computed = |depth| decl(&check(&text(depth)), "far").goals[0].computed.clone();
    assert_eq!(computed(12), None);
    assert_eq!(
        computed(0).as_deref(),
        Some("when b (Keep {A = T0} (n, n) (suc (len s)))")
    );
}

/// The stuck call of `len` takes those steps in computing what it waits on. A second reading finds the clause of `walk` that fires in its argument.
#[test]
fn a_look_ahead_gets_beyond_one_long_computation() {
    let far = "suc (".repeat(1500) + "zero" + &")".repeat(1500);
    let c = check(&format!(
        "abbrev walk : ℕ → L ℕ → L ℕ
walk zero s = s
walk (suc n) s = walk n s

abbrev far : ℕ
far = {far}

abbrev Is : ℕ → L ℕ → Type 0
Is k s = zero ≡ len (walk k s)

is : (s : L ℕ) → Is far s
is s = ?
"
    ));
    let computed = decl(&c, "is").goals[0].computed.as_deref();
    assert_eq!(computed, Some("0 ≡ len s"));
}

/// A long call gives way to what it unfolds to, if that is much shorter: a type, a term inside one, a field's type, and a type that a refusal quotes. What it gives way to does so in its turn.
/// A short call stays, whatever its implicit arguments, numerals and block are. So does one whose body says or prints no less, and a call by cases that is stuck.
#[test]
fn a_long_call_gives_way_to_what_is_much_shorter() {
    let c = check(
        "abbrev Within : (ℕ × ℕ × ℕ → ℕ) → ℕ → ℕ × ℕ × ℕ → Type 0
Within at k u = at u < k

abbrev second : ℕ → ℕ → ℕ → ℕ → ℕ
second a b c d = b

abbrev first : ℕ → ℕ → ℕ
first a b = a

abbrev All : ℕ → ℕ → ℕ → ℕ → Type 0
All a b c d = L (a ≡ b × c ≡ d)

type : (p : ℕ × ℕ × ℕ) (k : ℕ) → Within (λ u. u.1) k (p.2, p.0, p.1)
type p k = ?

term : (p : ℕ × ℕ × ℕ) (k : ℕ) → second p.2 p.0 p.1 p.1 < k
term p k = ?

refused : (p : ℕ × ℕ × ℕ) (k : ℕ) → Within (λ u. u.1) k (p.2, p.0, p.1)
refused p k = assumption

short : (p : ℕ × ℕ) → first p.0 p.1 < p.1
short p = ?

long : (p : ℕ × ℕ) → All p.0 p.1 p.1 p.0
long p = ?

abbrev Wide : {A : Type 0} → A → Type 0
Wide a = ⊥ × ⊥

implicit : (p : ℕ × ℕ × ℕ × ℕ × ℕ × ℕ) → L (Wide p)
implicit p = ?

numeral : (n : ℕ) → first n 40 < n
numeral n = ?

abbrev stuck : ℕ → ℕ → ℕ → ℕ → ℕ
stuck zero b c d = b
stuck (suc a) b c d = c

cases : (n : ℕ) → stuck n n n n < n
cases n = ?

abbrev via : ℕ → ℕ → ℕ → ℕ → ℕ → ℕ
via a b c d e = first a b

further : (n : ℕ) → via n n n n n < n
further n = ?

record Fn : Type 1 where
  pre : ℕ → ℕ → Type 0

abbrev Asked : Fn → ℕ × ℕ × ℕ → Type 0
Asked g a = g.pre a.0 a.2

projected : (g : Fn) (n m k : ℕ) → Asked g (n, m, k)
projected g n m k = ?

abbrev pick : ℕ → ℕ → ℕ × ℕ × ℕ
pick zero n = (n, n, n)
pick (suc k) n = (k, k, k)

picked : (g : Fn) (n : ℕ) → Asked g (pick zero n)
picked g n = ?

abbrev Named : ℕ → ℕ → Fn → ℕ → ℕ → Type 0
Named a b g c d = g.pre c d

whole : (g : Fn) (n m : ℕ) → Named n n g n m
whole g n m = ?

data Is {A : Type 0} (a : A) : Type 0 where

abbrev Told : ℕ → ℕ → ℕ → ℕ → Type 0
Told a b c d = Is {A = ℕ × ℕ × ℕ × ℕ × ℕ × ℕ → ℕ} (λ x. a)

printed : (n : ℕ) → L (Told n n n n)
printed n = ?

record Both (n : ℕ) : Type 0 where
  shrinks : via n n n n n < n
  stays : L (Told n n n n)

fields : (n : ℕ) (r : Both n) → ℕ
fields n r = ?

of_an_instance : (n : ℕ) ⦃r : Both n⦄ → ℕ
of_an_instance n ⦃r⦄ = ?

mod _ (A B C D : Type 0) where
  abbrev Only : Type 0 → Type 0
  Only X = X

  passed : L (Only A)
  passed = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(
        ["type", "term", "short", "long"].map(computed),
        [Some("p.0 < k"), Some("p.0 < k"), None, None]
    );
    assert_eq!(computed("further"), Some("n < n"));
    assert_eq!(
        ["projected", "picked", "whole"].map(computed),
        [Some("g.pre n k"), Some("g.pre n n"), None]
    );
    let fields = decl(&c, "fields").goals[0].records[0].fields.iter();
    let fields: Vec<&str> = fields.map(|field| &*field.ty.glued).collect();
    assert_eq!(fields, ["L (Told n n n n)", "n < n"]);
    let instance = &decl(&c, "of_an_instance").goals[0].records[0];
    assert_eq!((instance.fields.len(), instance.paths.len()), (0, 2));
    let said = decl(&c, "refused").errors[0].words();
    assert!(said.contains("reads `p.0 < k`"), "{said}");
    let stay = ["implicit", "numeral", "cases", "printed", "passed"];
    assert_eq!(stay.map(computed), [None; 5]);
}

/// A long call stays if the hole cannot write the shorter form: a private name, a private field, a record with one, a type out of reach, a variable that the clause does not name.
#[test]
fn a_long_call_stays_if_the_shorter_form_cannot_be_written() {
    let made = "mod Inner
from lib.Made.Inner use D

pub data N : Type 0 where
  z : N

abbrev pub Reach : N → N → N → N → N → N → N → N → N → N → Type 0
Reach a b c d e f g h i j = D

pub record R : Type 0 where
  pub a : N
  b : N

pub data P : N → Type 0 where

pub data Box (A : Type 0) : Type 0 where

abbrev Own : N → Type 0
Own n = P n × P n × P n

abbrev pub Name : N → N → N → N → Type 0
Name a b c d = Own a

abbrev pub Shown : R → N → N → N → N → Type 0
Shown r a b c d = P r.a

abbrev pub Field : R → N → N → N → N → Type 0
Field r a b c d = P r.b

abbrev pub made : N → N → N → N → N → N → R
made a b c d e f = record { a = a; b = a }

pub data On : R → Type 0 where

abbrev pub Literal : N → N → N → N → N → N → N → N → Type 0
Literal a b c d e f g h = On (record { a = a; b = a })

abbrev pub Index : {n : N} → P n → N → N → N → N → Type 0
Index {n = n} p a b c d = P n
";
    let app = "from lib.Made use N, R, P, Box, Name, Shown, Field, Index, On, made, Literal, Reach

name : (r : R) → Box (Name r.a r.a r.a r.a)
name r = ?

shown : (r : R) → Box (Shown r r.a r.a r.a r.a)
shown r = ?

field : (r : R) → Box (Field r r.a r.a r.a r.a)
field r = ?

makes : (r : R) → On (made r.a r.a r.a r.a r.a r.a)
makes r = ?

literal : (r : R) → Box (Literal r.a r.a r.a r.a r.a r.a r.a r.a)
literal r = ?

reach : (r : R) → Box (Reach r.a r.a r.a r.a r.a r.a r.a r.a r.a r.a)
reach r = ?

unnamed : {n : N} (p : P n) (r : R) → Box (Index p r.a r.a r.a r.a)
unnamed p r = ?

named : {n : N} (p : P n) (r : R) → Box (Index p r.a r.a r.a r.a)
named {n = n} p r = ?
";
    let c = antt_terms::with_large_stack(move |stack| {
        let files = [
            ("lib.Made", made),
            ("lib.Made.Inner", "pub data D : Type 0 where\n"),
        ];
        let mut below = MemoryModules(
            files
                .map(|(m, t)| (m.into(), t.into()))
                .into_iter()
                .collect(),
        );
        check_with(app, "lib.App", &mut below, CheckOptions::on(stack))
    });
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(
        ["name", "shown", "field", "unnamed", "named"].map(computed),
        [None, Some("Box (P r.a)"), None, None, Some("Box (P n)")]
    );
    assert_eq!(["makes", "literal", "reach"].map(computed), [None; 3]);
}

/// What is not done: these stay as they are written, though a clause of `len` would fire.
#[test]
fn what_the_look_ahead_does_not_reach() {
    let c = check(
        "abbrev evenT : ℕ → ℕ → Type 0
evenT zero k = k ≡ zero
evenT (suc zero) k = ⊥
evenT (suc (suc n)) k = evenT n k

abbrev Ev : ℕ → L ℕ → Type 0
Ev n s = evenT n (len (cons zero s))

below : (b : Bool) (n : ℕ) (s : L ℕ) → when b (Ev n s)
below b n s = ?

abbrev Inner : L ℕ → Type 0
Inner s = len (cons zero s) ≡ zero

abbrev Hold : Type 0 → ℕ → Type 0
Hold X k = k ≡ k

abbrev Outer : L ℕ → Type 0
Outer s = Hold (Inner s) zero

further : (b : Bool) (s : L ℕ) → when b (Outer s)
further b s = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    // (a function through `Below`, which has no call by cases to stop at)
    assert_eq!(computed("below"), None);
    // (the clause would fire only under a further name among the next call's arguments)
    assert_eq!(computed("further"), None);
}

/// Of a chain of definitions, all are opened down to the last whose opening lets a clause fire: also where the first one's own step lets none fire.
#[test]
fn a_chain_is_opened_down_to_the_last_link_whose_opening_lets_a_clause_fire() {
    let holes = "abbrev One : ℕ → L ℕ → Type 0
One m s = len s ≡ m

abbrev Both : L ℕ → Type 0
Both s = One (len (cons zero s)) (cons (suc zero) s)

abbrev Second : L ℕ → Type 0
Second s = One zero (cons zero s)

both : (b : Bool) (s : L ℕ) → when b (Both s)
both b s = ?

second : (b : Bool) (s : L ℕ) → when b (Second s)
second b s = ?

abbrev Last : ℕ → L ℕ → Type 0
Last m s = m ≡ zero

abbrev Mid : L ℕ → Type 0
Mid s = Last (len (cons zero s)) s

middle : (b : Bool) (s : L ℕ) → when b (Mid s)
middle b s = ?
";
    let c = check(holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("both"), Some("when b (suc (len s) ≡ suc (len s))"));
    assert_eq!(computed("second"), Some("when b (suc (len s) ≡ 0)"));
    // (nothing more fires among the arguments of `◌≡◌`, so `Last` stays)
    assert_eq!(computed("middle"), Some("when b (Last (suc (len s)) s)"));
    computed_forms_read_back(
        holes,
        &[
            ("both", "(b : Bool) (s : L ℕ)", "b s"),
            ("second", "(b : Bool) (s : L ℕ)", "b s"),
            ("middle", "(b : Bool) (s : L ℕ)", "b s"),
        ],
    );
}

/// A definition that is abstract and does not unfold here is where the opening ends: a definition that stands for its call is opened down to that call. What the
/// abstract definition's own body would do with its arguments is not asked, nor whether it is one by cases. Where it unfolds, it is a definition like any other.
#[test]
fn the_call_of_an_abstract_definition_stays_and_its_body_is_not_asked() {
    let holes = format!(
        "{TUPLES}within : ℕ → L ℕ → Type 0
within i l = i < len l

abbrev Within : (K : Ts) (n : ℕ) → (Tys K → ℕ) → (nth n K → L ℕ) → Tys K → Type 0
Within K n idx h u = within (idx u) (h (get n K u))

down : (l : L ℕ) (i : ℕ) → Within (ℕ ∷ L ℕ ∷ []) (suc zero) (λ u. u.0) (λ x. x) (i , (l , tt))
down l i = ?

empty : L ℕ → Type 0
empty s = len s ≡ zero

itself : (b : Bool) (s : L ℕ) → when b (empty (cons zero s))
itself b s = ?

unfolds : (b : Bool) (s : L ℕ) → when b (empty (cons zero s))
unfolding empty
unfolds b s = ?

cases : ℕ → Type 0
cases zero = ℕ
cases (suc k) = ℕ

abbrev Cases : L ℕ → Type 0
Cases s = cases (len (cons zero s))

by-cases : (b : Bool) (s : L ℕ) → when b (Cases s)
by-cases b s = ?
"
    );
    let c = check(&holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("down"), Some("within i l"));
    assert_eq!(computed("itself"), None);
    assert_eq!(computed("unfolds"), Some("when b (suc (len s) ≡ 0)"));
    assert_eq!(computed("by-cases"), Some("when b (cases (suc (len s)))"));
    computed_forms_read_back(
        &holes,
        &[
            ("down", "(l : L ℕ) (i : ℕ)", "l i"),
            ("by-cases", "(b : Bool) (s : L ℕ)", "b s"),
        ],
    );
}

/// A definition that stands for a call by cases is that call under another name. Where the call is stuck it stays as it was written, whatever has fired on the way:
/// here a clause of `ltb`, on which `T` waits. Written in the open, the stuck call's arguments are computed.
#[test]
fn a_definition_that_stands_for_a_stuck_call_by_cases_stays() {
    let c = check(
        "w : (s : L ℕ) → suc zero < suc (len s)
w s = ?

written : (s : L ℕ) → T (ltb (suc zero) (suc (len s)))
written s = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("w"), None);
    assert_eq!(computed("written"), Some("T (ltb 0 (len s))"));
}

/// The search for a call that a fired clause has left computes nothing where it cannot find one: no eliminator waits in what the chain of calls has come to (`none`), or no more
/// frames wait there than stand on the call (`bare`). Here an argument of `put` is needed by nothing, and takes more steps than a goal has. A call that is left stuck is shown (`left`).
#[test]
fn no_argument_is_computed_for_a_call_in_which_nothing_can_wait() {
    let table = "(ℕ ∷ ℕ ∷ Bool ∷ ℕ ∷ [])";
    let read = |last: &str| {
        format!(
            "get 3 {table} (put 2 {table} (even (mul 900 900)) (zero , (zero , (true , ({last} , tt))))) ≡ zero"
        )
    };
    let holes = format!(
        "{TUPLES}abbrev put : (n : ℕ) (K : Ts) → nth n K → Tys K → Tys K
put n [] x u = tt
put zero (A ∷ K) x u = (x , u.1)
put (suc n) (A ∷ K) x u = (u.0 , put n K x u.1)

abbrev add : ℕ → ℕ → ℕ
add zero m = m
add (suc n) m = suc (add n m)

abbrev mul : ℕ → ℕ → ℕ
mul zero m = zero
mul (suc n) m = add m (mul n m)

abbrev even : ℕ → Bool
even zero = true
even (suc n) = not (even n)

abbrev both : ℕ → ℕ × ℕ
both zero = (zero , zero)
both (suc n) = (n , n)

none : (p : ℕ × ℕ) → {}
none p = ?

bare : (n : ℕ) → {}
bare n = ?

left : (n : ℕ) → {}
left n = ?
",
        read("p.0"),
        read("elim n as (λ _. ℕ) [ zero ↦ zero | suc k ↦ k ]"),
        read("(both n).1"),
    );
    let c = check(&holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("none"), Some("p.0 ≡ 0"));
    assert_eq!(
        computed("bare"),
        Some("(elim n as (λ x. ℕ) [ zero ↦ 0 | suc k ↦ k ]) ≡ 0")
    );
    assert_eq!(computed("left"), Some("(both n).1 ≡ 0"));
    computed_forms_read_back(
        &holes,
        &[
            ("none", "(p : ℕ × ℕ)", "p"),
            ("bare", "(n : ℕ)", "n"),
            ("left", "(n : ℕ)", "n"),
        ],
    );
}

/// A projection that stands on a call is no part of the call. A call by cases that has fired, to a variable, has fired though the projection now waits on that
/// variable. One that is stuck stays, with the projection on it. On a call that makes a tuple the projection itself has fired.
#[test]
fn a_call_under_a_projection_has_fired_if_it_has_come_to_a_variable() {
    let holes = format!(
        "{TUPLES}abbrev snd : ℕ × L ℕ → L ℕ
snd p = p.1

b : (p : ℕ × L ℕ) (i : ℕ) → i < len (get (suc zero) (ℕ ∷ (ℕ × L ℕ) ∷ []) (i , (p , tt))).1
b p i = ?

named : (p : ℕ × L ℕ) (i : ℕ) → i < len (snd (get (suc zero) (ℕ ∷ (ℕ × L ℕ) ∷ []) (i , (p , tt))))
named p i = ?

abbrev either : Bool → ℕ × L ℕ → ℕ × L ℕ
either true p = p
either false p = (zero , nil)

stuck : (c : Bool) (p : ℕ × L ℕ) (i : ℕ) → i < len (either c p).1
stuck c p i = ?

abbrev upd : ℕ × L ℕ → ℕ → ℕ × L ℕ
upd q v = (v , q.1)

made : (q : ℕ × L ℕ) (v i : ℕ) → i < len (upd q v).1
made q v i = ?

abbrev mk : ℕ → ℕ × Bool
mk i = (i , ltb i (suc (suc zero)))

goes-on : (i : ℕ) → T (mk i).1
goes-on i = ?

abbrev less : ℕ → ℕ → ℕ × Type 0
less x y = (x , x < y)

stands-for : (x y : ℕ) → (less x y).1
stands-for x y = ?

abbrev wrap : ℕ × L ℕ → (ℕ × L ℕ) × ℕ
wrap p = (get zero ((ℕ × L ℕ) ∷ []) (p , tt) , zero)

again : (p : ℕ × L ℕ) (i : ℕ) → i < len (wrap p).0.1
again p i = ?

abbrev pair : ℕ × L ℕ → ℕ × (ℕ × L ℕ)
pair q = (zero , q)

abbrev inner : ℕ × L ℕ → ℕ × L ℕ
inner q = (pair q).1

goes-in : (q : ℕ × L ℕ) (i : ℕ) → i < len (inner q).1
goes-in q i = ?

abbrev same : ℕ × L ℕ → ℕ × L ℕ
same q = q

abbrev pick : ℕ × L ℕ → ℕ × ℕ
pick q = (zero , (same q).0)

mid : (q : ℕ × L ℕ) (i : ℕ) → i < (pick q).1
mid q i = ?

record Args : Type 0 where
  d : ℕ × (ℕ × L ℕ)

record Call : Type 0 where
  args : Args

twice : (c : Call) (i : ℕ) → i < len (get (suc zero) (ℕ ∷ (ℕ × (ℕ × L ℕ)) ∷ []) (i , (c.args.d , tt))).1.1
twice c i = ?

hidden : ℕ × L ℕ → ℕ → ℕ × L ℕ
hidden q v = (v , q.1)

abstract : (q : ℕ × L ℕ) (v i : ℕ) → i < len (hidden q v).1
abstract q v i = ?
"
    );
    let c = check(&holes);
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("b"), Some("i < len p.1"));
    assert_eq!(computed("named"), Some("i < len (snd p)"));
    assert_eq!(computed("stuck"), None);
    // (the call makes a tuple, so the projection has fired, though the component is again a `.1` of a variable)
    assert_eq!(computed("made"), Some("i < len q.1"));
    // (where the projection has fired and the chain goes on to a call, that call is judged as any other: a stuck one stays, and so does one that only stands for
    // something)
    assert_eq!(computed("goes-on"), Some("T (ltb i 2)"));
    assert_eq!(computed("stands-for"), Some("x < y"));
    assert_eq!(computed("again"), Some("i < len p.1"));
    // (a projection that a definition's body makes has fired, under the one that stands on the call)
    assert_eq!(computed("goes-in"), Some("i < len q.1"));
    // (as many projections wait after the firing as before it)
    assert_eq!(computed("mid"), Some("i < (same q).0"));
    assert_eq!(computed("twice"), Some("i < len c.args.d.1.1"));
    // (an abstract definition does not unfold here, and what its body makes is not asked)
    assert_eq!(computed("abstract"), None);
    computed_forms_read_back(
        &holes,
        &[
            ("b", "(p : ℕ × L ℕ) (i : ℕ)", "p i"),
            ("named", "(p : ℕ × L ℕ) (i : ℕ)", "p i"),
            ("made", "(q : ℕ × L ℕ) (v i : ℕ)", "q v i"),
            ("twice", "(c : Call) (i : ℕ)", "c i"),
        ],
    );
}

/// A side that names no variable shows what it computes to, also where that takes more than the display's own steps. A side that names one does not.
#[test]
fn a_closed_refusal_shows_a_value_that_is_dear_to_compute() {
    let over = "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\ndata Bool : Type 0 where\n  true false : Bool\n\nabbrev not : Bool → Bool\nnot true = false\nnot false = true\n\nabbrev flips : ℕ → Bool → Bool\nflips zero b = b\nflips (suc n) b = not (flips n b)\n\nabbrev often : ℕ → Bool → Bool\noften zero b = b\noften (suc n) b = flips 300 (often n b)\n\nabbrev P : Bool → Bool → Type 0\nP a b = (i : 𝕀) → Bool [ i = 0 ↦ a | i = 1 ↦ b ]\n\nabbrev refl : {a : Bool} → P a a\nrefl {a = a} = λ i. a\n\n";
    let said = |text: &str| {
        let src = format!("{over}{text}");
        antt_terms::with_large_stack(move |stack| {
            let c = crate::session::check_file(&src, stack);
            let d = c.decls.iter().find(|d| d.name == "t").expect("t");
            d.errors[0].message.to_string()
        })
    };
    let closed = said("t : P (often 300 true) false\nt = refl\n");
    assert!(closed.contains("Path Bool true false"), "{closed}");
    let open = said("t : (b : Bool) → P (often 300 true) b\nt b = refl\n");
    assert!(open.contains("took more than 200000 steps"), "{open}");
    // (so too in a trial run)
    let src = format!(
        "{over}abbrev T : Bool → Type 0\nT true = Unit {{0}}\nT false = ⊥\n\nshut : ℕ → Bool\nshut n = not (often n true)\n\nt : T (shut 300)\nt = tt\n"
    );
    let notes = antt_terms::with_large_stack(move |stack| {
        let c = crate::session::check_file(&src, stack);
        format!("{:?}", c.decls.last().expect("t").notes)
    });
    assert!(notes.contains("`⊥` (expected)"), "{notes}");
}

/// A refusal about the fields of a record type with no name lists them, whatever call states the type. A long call is shown computed, and a short one as it is stated, with what it computes to behind a dash.
#[test]
fn a_refusal_about_a_records_fields_lists_them_and_shows_a_long_type_computed() {
    let table = format!("{}nil{}", "(cons a ".repeat(24), ")".repeat(24));
    let c = check(&format!(
        "abbrev Both : L ℕ → Type 0
Both nil = Unit {{0}}
Both (cons x xs) = record {{ low : x ≡ x ; high : x < suc x }}

mod _ (a b : ℕ) (r : Both {table}) where
  tuple : Both {table}
  tuple = (r.low , r.high)

  pattern : Both {table} → ℕ
  pattern = λ (p , q). a

  numbered : a ≡ a
  numbered = r.0

  named : a ≡ a
  named = r.lo

  stray : Both {table}
  stray = record {{ low = r.low ; hi = r.high }}

  missing : Both {table}
  missing = record {{ high = r.high }}

  left-out : Both {table} → ℕ
  left-out = λ record {{ low = p }}. a

  short : Both (cons a nil)
  short = (r.low , r.high)

none : record {{}}
none = (zero , zero)
"
    ));
    let said = |name: &str| decl(&c, name).errors[0].words().into_owned();
    let computed = "`record {low : a ≡ a; high : a < suc a}`";
    let written = "is built with `record { low = …; high = … }`, not as a tuple";
    let listed = " — its fields are `low`, `high`";
    for (name, fields) in [
        ("tuple", written),
        ("pattern", listed),
        ("numbered", listed),
        ("named", listed),
        ("stray", listed),
        ("missing", listed),
        ("left-out", listed),
    ] {
        let said = said(name);
        assert!(
            said.contains(computed)
                && said.contains(fields)
                && said.contains("\nlong terms are shown computed here"),
            "{name}: {said}"
        );
    }
    let short = said("short");
    assert!(
        short.contains("a value of `Both (cons a nil)`")
            && short.contains(written)
            && short.ends_with(&format!(
                " — computed, `Both (cons a nil)` reads {computed}"
            )),
        "{short}"
    );
    assert!(
        said("none").contains("is built with `record {}`, not as a tuple"),
        "{}",
        said("none")
    );
}

/// A refusal that names a field a record type does not have cuts a type of kilobytes before the field list, so the list is reached without scrolling.
#[test]
fn a_refusal_about_a_missing_field_cuts_a_monster_record_type() {
    let fields: Vec<String> = (0..150).map(|i| format!("f{i} : ℕ")).collect();
    let record = format!("record {{{}}}", fields.join(" ; "));
    let c = check(&format!(
        "mod _ (r : {record}) where\n  bad : ℕ\n  bad = r.zzz\n"
    ));
    let said = decl(&c, "bad").errors[0].words().into_owned();
    assert!(said.contains("has no field `zzz`"), "{said}");
    assert!(
        said.contains("its fields are `f0`, `f1`, `f2`") && said.contains("and 110 more"),
        "{said}"
    );
    assert!(said.len() < 1200, "{}: {said}", said.len());
}

/// A refusal that quotes one long type shows it computed, whichever rule refuses, the compiler of matches among them. Of two wrong parts the first keeps its own type. A short type stays, and
/// what it computes to is told after it.
#[test]
fn a_refusal_that_quotes_a_long_type_shows_it_computed() {
    let table = format!("{}nil{}", "(cons a ".repeat(24), ")".repeat(24));
    let c = check(&format!(
        "abbrev One : L ℕ → Type 0
One nil = Unit {{0}}
One (cons x xs) = x < suc x

abbrev Two : L ℕ → Type 0
Two nil = Unit {{0}}
Two (cons x xs) = (x ≡ x) × ((x ≡ x) × (x < suc x))

mod _ (a : ℕ) (one : One {table}) (two : Two {table}) where
  projected : ℕ
  projected = one.0

  applied : ℕ
  applied = one a

  tuple : One {table}
  tuple = (one , one)

  matched : One {table} → ℕ
  matched (p , q) = a

  too-long : Two {table}
  too-long = (two.0 , two.0 , one)

  beyond : ℕ
  beyond = two.2

  named : ℕ
  named = two.low

  first-of-two : ℕ × ℕ
  first-of-two = (one.0 , two.2)

  short : One (cons a nil) → ℕ
  short it = it.0

  plain : ℕ
  plain = a.0
"
    ));
    let said = |name: &str| decl(&c, name).errors[0].words().into_owned();
    let short = said("short");
    let told = "has type `One (cons a nil)` — computed, `One (cons a nil)` reads `a < suc a`";
    assert!(short.ends_with(told), "{short}");
    assert!(said("plain").ends_with("has type `ℕ`"));
    let (one, two) = ("`a < suc a`", "`a ≡ a × (a ≡ a × a < suc a)`");
    for (name, computed) in [
        ("projected", one),
        ("applied", one),
        ("tuple", one),
        ("matched", one),
        ("too-long", two),
        ("beyond", two),
        ("named", two),
        ("first-of-two", one),
    ] {
        let said = said(name);
        assert!(
            said.contains(computed) && said.contains("\nlong terms are shown computed here"),
            "{name}: {said}"
        );
    }
}

/// A clause has fired if what it left is one field applied to another of the same variable: that does not wait on the argument.
#[test]
fn a_call_that_leaves_a_field_applied_to_another_has_fired() {
    let c = check(
        "abbrev after : L (ℕ → ℕ) → ℕ → ℕ
after nil w = w
after (cons f fs) w = f w

abbrev down : ℕ × ((ℕ → ℕ) × ℕ) → (ℕ → ℕ) × ℕ
down c = (c.1.0, c.0)

t : (P : ℕ → Type 0) (c : ℕ × ((ℕ → ℕ) × ℕ)) → P (after (cons (down c).0 nil) c.0)
t P c = ?

abbrev f : (ℕ → ℕ) → ℕ → ℕ
f g m = elim (g zero) as (λ _. ℕ) [ zero ↦ m | suc k ↦ k ]

u : (P : ℕ → Type 0) (c : ℕ × ℕ) → P (f (λ y. c.1) c.0)
u P c = ?
",
    );
    let computed = |name| decl(&c, name).goals[0].computed.as_deref();
    assert_eq!(computed("t"), Some("P (c.1.0 c.0)"));
    // (an eliminator still waits)
    assert_eq!(computed("u"), None);
}

/// Of several wrong parts, each refusal shows its long terms computed.
#[test]
fn each_wrong_part_shows_its_long_terms_computed() {
    let table = format!("{}nil{}", "(cons a (cons b ".repeat(30), "))".repeat(30));
    let c = check(&format!(
        "abbrev get : ℕ → L ℕ → ℕ
get n nil = zero
get zero (cons x xs) = x
get (suc n) (cons x xs) = get n xs

t : (a b c : ℕ) → get 0 {table} ≡ a → get 1 {table} ≡ a → (get 1 {table} ≡ a) × ((get 0 {table} ≡ a) × ℕ) × (get 0 {table} ≡ c)
t a b c h k = (h, (k, nil), search)

record Two (a b : ℕ) : Type 0 where
  n : ℕ
  q : get (suc n) {table} ≡ a
  s : get (suc n) {table} ≡ a

kept : (a b : ℕ) → Two a b → ℕ × Two a b
kept a b r = (nil, record r {{ n = 0 }})

data Lt : ℕ → ℕ → Type 0 where

data Fits : ℕ → Type 0 where
  fits : Fits 0

lit : {{m n : ℕ}} → Fits (get m (cons n nil)) → Lt m n
lit e = ?

waited : (a b : ℕ) → get 0 {table} ≡ a → Lt 0 1 × (get 1 {table} ≡ a)
waited a b h = (lit fits, h)
"
    ));
    let said: Vec<_> = (decl(&c, "t").errors.iter())
        .map(|e| e.words().into_owned())
        .collect();
    let parts = [
        "expected type `b ≡ a`, but this has type `a ≡ a`",
        "expected type `a ≡ a`, but this has type `b ≡ a`",
        "`nil` is not a constructor of `ℕ`",
        "`search`: no proof of `a ≡ c`",
    ];
    let as_told = said.iter().zip(parts).all(|(it, so)| it.contains(so));
    assert!(said.len() == 4 && as_told, "{said:#?}");
    // (two refusals at one place, and a comparison that waited and is told first)
    for (name, computed) in [
        ("kept", &[false, true, true][..]),
        ("waited", &[false, true]),
    ] {
        let said: Vec<_> = decl(&c, name).errors.iter().map(|e| e.words()).collect();
        let so = (said.iter()).map(|it| it.contains("`b ≡ a`") && !it.contains("searched"));
        assert!(so.eq(computed.iter().copied()), "{said:#?}");
    }
}

/// Beside the two indices of a constructor that lands at another index, the long type that was expected is shown computed too.
#[test]
fn the_long_type_beside_two_indices_is_shown_computed() {
    let table = format!("{}nil{}", "(cons a (cons b ".repeat(30), "))".repeat(30));
    let c = check(&format!(
        "abbrev get : ℕ → L ℕ → ℕ
get n nil = zero
get zero (cons x xs) = x
get (suc n) (cons x xs) = get n xs

t : (a b : ℕ) → Id ℕ (get 0 {table}) (get 1 {table})
t a b = Prim.refl

data P (n : ℕ) : ℕ → Type 0 where
  p : P n zero

u : (a b : ℕ) → P (get 0 {table}) b
u a b = p
"
    ));
    let said = |name| decl(&c, name).errors[0].words().into_owned();
    assert_eq!(
        said("t"),
        "this `Prim.refl` lands at index `a` (position 1) but the expected type `Id ℕ a b` has `b` there — long terms are shown computed, as a hole's goal is"
    );
    let u = said("u");
    assert!(
        u.contains("the expected type `P a b` has `b` there") && !u.contains("get"),
        "{u}"
    );
}

/// The long sides of a mismatch are shown computed in their places, one that holds an open blank too. Where they differ is said of what is shown, and their normal forms are not quoted again.
/// The plain reading has them as stated. Where the message speaks of a variable or a blank that computing drops, the sides stay, and are told computed in front.
#[test]
fn long_sides_of_a_mismatch_are_shown_computed() {
    let table = format!("{}nil{}", "(cons a (cons b ".repeat(30), "))".repeat(30));
    let c = check(&format!(
        "abbrev get : ℕ → L ℕ → ℕ
get n nil = zero
get zero (cons x xs) = x
get (suc n) (cons x xs) = get n xs

use-it : {{A : Type 0}} (x y : A) → x ≡ y → ℕ
use-it x y e = zero

t : (a b : ℕ) → (get 1 {table} ≡ a) × ℕ → ℕ
t a b h = use-it (get 0 {table}) _ h

data P : ℕ → ℕ → ℕ → Type 0 where

u : (a b a-rather-long-name-for-a-number-that-stands-twice-in-a-type : ℕ) → P a-rather-long-name-for-a-number-that-stands-twice-in-a-type a-rather-long-name-for-a-number-that-stands-twice-in-a-type (get 1 {table}) → P a-rather-long-name-for-a-number-that-stands-twice-in-a-type a-rather-long-name-for-a-number-that-stands-twice-in-a-type (get 0 {table})
u a b a-rather-long-name-for-a-number-that-stands-twice-in-a-type h = h

data Q {{ℓ}} (n : ℕ) : Type 0 where

v : (a b : ℕ) → Q {{0}} (get 0 {table}) → Q {{1}} (get 0 {table})
v a b h = h

abbrev second : ℕ → ℕ → ℕ → ℕ
second zero x y = y
second (suc k) x y = x

data V : ℕ → Type 0 where

w : {{n : ℕ}} (a b : ℕ) → V n → second 0 n (get 1 {table}) ≡ a → second 0 n (get 0 {table}) ≡ a
w a b v h = h

x : (a b : ℕ) → get 1 {table} ≡ a → ℕ
x a b h = use-it (second 0 _ (get 0 {table})) a h
"
    ));
    const LINE: &str = " — both types are shown computed, as a hole's goal is";
    let said = |name| decl(&c, name).errors[0].words().into_owned();
    let t = said("t");
    assert!(
        t.starts_with("expected type `a ≡ ?0 a b h`, but this has type `b ≡ a × ℕ`")
            && t.ends_with(LINE),
        "{t}"
    );
    let u = said("u");
    assert!(
        u.starts_with("as printed, the two types differ only where one has `a` (expected)")
            && !u.contains("get"),
        "{u}"
    );
    let plain = decl(&c, "u").errors[0].plain_words();
    assert!(
        plain.contains("(get 0 (cons a") && !plain.contains(LINE),
        "{plain}"
    );
    for said in [said("w"), said("x")] {
        let first = "computed as a goal is, one side reads `a ≡ a` (expected); computed as a goal is, one side reads `b ≡ a` (found); ";
        assert!(said.starts_with(first) && !said.contains(LINE), "{said}");
    }
    let v = said("v");
    assert!(
        v.starts_with("expected type `Q {1} a`, but this has type `Q {0} a` — "),
        "{v}"
    );
}

/// A refusal holds the part that a host wants of the innermost goal around it: at a comparison that waited, inside a step's argument, and at each of two steps that do not fit. A part of which a
/// part is wanted gives way to it. Outside such a goal, and with no host's wish, it holds none.
#[test]
fn a_refusal_holds_the_wanted_part_of_the_goal_around_it() {
    const WALK: &str = "record Seq (n : ℕ) (c : L Cmd) : Type 0 where
  holds : n ≡ n

abbrev rest : {A : Type 0} → L A → L A
rest nil = nil
rest (cons c cs) = cs

abbrev code : L Cmd
code = cons skip (cons (load 1) (cons (guard 2) nil))

step : {n : ℕ} {c : L Cmd} (k : ℕ) → k ≡ n → Seq (suc n) (rest c) → Seq n c
step {n = n} k e s = record { holds = λ i. n }

done : {n : ℕ} → Seq n nil
done {n = n} = record { holds = λ i. n }

waited : Seq 0 code
waited = step 0 (λ i. 0) done

inside : Seq 0 code
inside = step 0 (λ i. 0) (step 1 (λ i. 0) (step 2 (λ i. 2) done))

within : Seq 0 (cons (seq skip (load 1)) nil)
within = done

two : Seq 0 code × Seq 1 (rest code)
two = (done, done)

outside : ℕ
outside = nil
";
    use crate::session::ArgumentPlace::{self, FromTheEnd, FromTheStart};
    let told = |wanted: &[(&str, ArgumentPlace)]| {
        let row = |&(of, place): &(&str, _)| crate::session::WantedArgument {
            of: format!("lib.App.{of}"),
            place,
        };
        let wanted = wanted.iter().map(row).collect();
        antt_terms::with_large_stack(move |stack| {
            let options = CheckOptions {
                parts_of_the_goal: wanted,
                ..CheckOptions::on(stack)
            };
            let (src, mut none) = (format!("{PRE}{WALK}"), MemoryModules(Default::default()));
            let c = check_with(&src, "lib.App", &mut none, options);
            ["waited", "inside", "two", "within", "outside"].map(|name| {
                let related = decl(&c, name).errors.iter().flat_map(|e| &e.related);
                let parts = related.filter_map(|it| match it {
                    crate::elab::error::Related::PartOfTheGoal(part) => Some(format!(
                        "{} {} at `{}`: {} | {}",
                        part.of,
                        part.place,
                        &part.at.text(&src)[..6.min(part.at.text(&src).len())],
                        &*part.stated.print(),
                        (part.computed.as_ref()).map_or("-".into(), |it| it.print().into_text()),
                    )),
                    _ => None,
                });
                parts.collect::<Vec<_>>().join("; ")
            })
        })
    };
    const REST: &str = "lib.App.Seq 1 at `done`: rest code | cons (load 1) (cons (guard 2) nil)";
    assert_eq!(
        told(&[("Seq", FromTheEnd(0))]),
        [
            REST,
            "lib.App.Seq 1 at `step 1`: rest {A = Cmd} ?0 | -",
            &format!(
                "lib.App.Seq 1 at `done`: code | cons skip (cons (load 1) (cons (guard 2) nil)); {REST}"
            ),
            "lib.App.Seq 1 at `done`: cons (seq skip (load 1)) nil | -",
            "",
        ]
    );
    let deeper = [("Seq", 1), ("cons", 0), ("seq", 1)].map(|(of, k)| (of, FromTheStart(k)));
    assert_eq!(told(&deeper)[3], "lib.App.seq 1 at `done`: load 1 | -");
    assert_eq!(told(&[]), [""; 5]);
}

#[test]
fn a_refusal_holds_the_call_that_a_type_unfolds_to() {
    use crate::elab::error::{Call, ElabError, Then};
    use antt_text::wire::{bytes_of, value_of};
    const TYPES: &str = "record Row : Type 1 where
  Ty : Type 0

record Slot : Type 1 where
  row : Row

record Sig : Type 1 where
  result : Slot

abbrev plain : Row → Slot
plain r = record { row = r }

abbrev ref : Slot → Slot
ref s = plain (record { Ty = L s.row.Ty })

abbrev on : Slot → Row
on s = s.row

abbrev nat : Row
nat = record { Ty = ℕ }

abbrev sig : Sig
sig = record { result = ref (plain nat) }

abbrev Res : Sig → Type 0
Res s = (on s.result).Ty

abbrev Mine : Type 0
Mine = Res sig

abbrev Pick : Bool → Type 0
Pick true = Mine
Pick false = ℕ

abbrev twice : ℕ → ℕ
twice zero = zero
twice (suc n) = suc (suc (twice n))

abbrev Down : ℕ → Type 0
Down zero = Mine
Down (suc n) = Down n

Shut : Type 0
Shut = ℕ

abbrev ToShut : Type 0
ToShut = Shut

eat : {r : Row} → (on (plain r)).Ty → r.Ty → ℕ
eat x y = zero

stated : (on (plain nat)).Ty → Bool
stated x = x

hidden : Mine → Bool
hidden x = x

matched : Pick (not false) → ℕ
matched x = x.now

stuck : (b : Bool) → Pick b → ℕ
stuck b x = x

near : Down 8 → ℕ
near x = x

far : Down (twice (twice (twice (twice (twice (twice (twice (twice 8)))))))) → ℕ
far x = x

sealed : ToShut → ℕ
sealed x = x

product : (on (plain (record { Ty = ℕ × ℕ }))).Ty → ℕ
product x = x.now

blank : ℕ
blank = eat ℕ zero

two : Mine → ToShut → ℕ × ℕ
two x y = (x, y)

abbrev Many : Type 0
Many = L Mine

listed : Unit {0} → Many
listed x = x

many : Mine → ℕ × ℕ × ℕ × ℕ × ℕ × ℕ × ℕ × ℕ × ℕ × ℕ
many x = (x, x, x, x, x, x, x, x, x, x)

passed : Up → ℕ
passed x = x

data ANameThatFillsAPrintWithinAHundredLayersOfItsOwnApplication (A : Type 0) : Type 0 where

abbrev After : Type 0 → Bool → Type 0
After A b = Pick b

mod _ (b : Bool) (A : Type 0) where
  abbrev Loc : Type 0
  Loc = L A

  inside : Loc → ℕ
  inside x = x
";
    fn said(call: &Call) -> String {
        let step = |it: &Then| match it {
            Then::Argument { term, call } => {
                let call = call
                    .as_ref()
                    .map_or(String::new(), |it| format!(" = {}", said(it)));
                let term = term
                    .as_ref()
                    .map_or("_".into(), |it| it.print().into_text());
                format!(" ({term}{call})")
            }
            Then::Field(label) => format!(" .{label}"),
        };
        let then: String = call.then.iter().map(step).collect();
        let (item, levels) = call.item();
        let item = item.map_or("Type", |it| it.trim_start_matches("lib.App."));
        format!("{item}{}{then}", levels.concat())
    }
    let told = |heads: Option<fn(&str) -> bool>| {
        antt_terms::with_large_stack(move |stack| {
            let options = CheckOptions {
                heads,
                ..CheckOptions::on(stack)
            };
            // (two types whose prints are cut before they differ)
            let long = "(ANameThatFillsAPrintWithinAHundredLayersOfItsOwnApplication ".repeat(100);
            let long = format!("{long}ℕ{}", ")".repeat(100));
            let cut = format!("cut : After {long} true → After {long} false\ncut x = x\n");
            let of_w = Vec::from_iter((0..64).map(|k| format!("A{k}"))).join(" ");
            let wide = format!(
                "data W ({of_w} : Type 0) : Type 0 where\n\nwide : W{} → ℕ\nwide x = x\n",
                " ℕ".repeat(64)
            );
            let src = format!("from lib.Own {{1}} use Up\n\n{PRE}{TYPES}\n{cut}\n{wide}");
            let own = "mod Own {ℓ} where\n\npub data Up : Type ℓ where\n";
            let mut own = MemoryModules([("lib.Own".into(), own.into())].into_iter().collect());
            let c = check_with(&src, "lib.App", &mut own, options);
            let names = "stated hidden matched stuck near far sealed product blank two listed inside passed cut wide many";
            let of = |e: &ElabError| {
                // (as a record keeps it)
                let e: ElabError = (bytes_of(e).and_then(|it| value_of(&it))).expect("kept");
                let sides = (e.sides.iter()).flat_map(|it| it.expected.iter().chain(&it.actual));
                let found = e.message.found().iter().filter(|_| e.sides.is_none());
                let calls = sides.chain(found).filter_map(|part| match part {
                    crate::message::Part::Term(it) => Some(e.head_of(it).map_or("-".into(), said)),
                    _ => None,
                });
                (e.words().into_owned(), Vec::from_iter(calls).join(" | "))
            };
            let of_each = (names.split(' ')).flat_map(|name| decl(&c, name).errors.iter().map(of));
            of_each.unzip::<_, _, Vec<_>, Vec<_>>()
        })
    };
    let (words, mut calls) = told(Some(|name| {
        ["on", "plain", "ref", "Shut", "Loc"].contains(&name.trim_start_matches("lib.App."))
    }));
    const REFERENCE: &str = "on (sig.result = ref (plain nat)) .Ty";
    let many = calls.split_off(calls.len() - 10);
    let wide = calls.pop().expect("a refusal");
    assert!(
        wide.starts_with("ℕ | W (ℕ = ℕ)") && wide.ends_with("(_ = ℕ)"),
        "{wide}"
    );
    assert_eq!([&many[0], &many[9]], [&format!("ℕ | {REFERENCE}"); 2]);
    assert_eq!(
        calls,
        [
            "Bool | on (plain nat = plain (nat)) .Ty",
            &format!("Bool | {REFERENCE}"),
            REFERENCE,
            "ℕ | -",
            &format!("ℕ | {REFERENCE}"),
            "ℕ | -",
            "ℕ | Shut",
            "on (plain record {Ty = ℕ × ℕ} = plain (record {Ty = ℕ × ℕ})) .Ty",
            "on (plain record {Ty = ?1} = plain (record {Ty = ?1})) .Ty | Type0",
            &format!("ℕ | {REFERENCE}"),
            "ℕ | Shut",
            "L (Mine = on (sig.result) .Ty) | Prim.Unit0",
            "ℕ | Loc (_) (A)",
            "ℕ | lib.Own.Up1",
            "ℕ | on (sig.result = ref (plain nat)) .Ty",
        ]
    );
    let (plain_words, none) = told(None);
    assert_eq!(words, plain_words);
    assert!(
        none.iter().all(|it| ["-", "- | -"].contains(&&**it)),
        "{none:?}"
    );
}

/// A tactic that has found nothing quotes the type as it is stated. If that is long, and much shorter when computed, a line shows it computed.
#[test]
fn a_tactics_refusal_shows_a_long_type_computed() {
    let table = "(cons a (cons b (cons a (cons b (cons a (cons b (cons a (cons b (cons a (cons b nil))))))))))";
    let nine = "(suc (suc (suc b))) ".repeat(9);
    let c = check(&format!(
        "abbrev get : ℕ → L ℕ → ℕ
get n nil = zero
get zero (cons x xs) = x
get (suc n) (cons x xs) = get n xs

long : (a b : ℕ) → get 0 {table} ≡ get 1 {table}
long a b = search

by-cc : (a b : ℕ) → get (get 0 (cons 0 {table})) (cons a {table}) ≡ b
by-cc a b = cc

by-rw : (a b : ℕ) → suc a ≡ b → get 0 {table} ≡ get 1 {table}
by-rw a b h = rw h

shows-it : (a b : ℕ) → suc a ≡ b → get 1 (cons (suc a) {table}) ≡ get 1 {table}
shows-it a b h = rw h

shut : ℕ → ℕ
shut n = n

pick : ℕ → ℕ → ℕ
pick a zero = shut a
pick a (suc k) = k

abbrev same : ℕ → ℕ
same n = n

a-call-hides-it : (a b : ℕ) → shut (same a) ≡ zero → get 0 (cons (pick a b) {table}) ≡ get 0 {table}
unfolding pick
a-call-hides-it a b h = rw h

short : (a b : ℕ) → get 0 (cons a nil) ≡ b
short a b = search

stuck : (a b n : ℕ) → get n {table} ≡ get (suc n) {table}
stuck a b n = search

by_where : (a b : ℕ) → suc a ≡ b → ℕ
by_where a b h = let e : get 0 (cons (w a) {table}) ≡ get 1 {table} = rw h in a
  where
    w : ℕ → ℕ
    w n = get n (cons n nil)

by_wide : (a b : ℕ) → suc a ≡ b → ℕ
by_wide a b h = let e : get 0 (cons (w {nine}) {table}) ≡ get 1 {table} = rw h in a
  where
    w : ℕ → ℕ → ℕ → ℕ → ℕ → ℕ → ℕ → ℕ → ℕ → ℕ
    w c d e f g i j k l = get 1 nil
"
    ));
    let said = |name: &str| decl(&c, name).errors[0].words().into_owned();
    // (where no proof was found, the computed form stands in the quote's place)
    assert!(
        said("long").contains("no proof of `a ≡ b`")
            && said("long").contains("\nlong terms are shown computed here"),
        "{}",
        said("long")
    );
    // (a host tells one piece of advice once, so the line is no part of it)
    let advice = decl(&c, "long").errors[0].message.advice();
    let advice = crate::message::antt_syntax::parts(advice.expect("advice"));
    assert!(!advice.contains("shown computed"), "{advice}");
    // (so it does where `rw` found no occurrence, unless either form shows the endpoint or a call hides it)
    assert!(
        said("by-rw").contains("Looked for `suc a` in the goal `a ≡ b`"),
        "{}",
        said("by-rw")
    );
    assert!(
        said("shows-it").contains("\ncomputed, the type that was searched reads `a ≡ b`"),
        "{}",
        said("shows-it")
    );
    let hides = said("a-call-hides-it");
    assert!(
        hides.contains("in the goal `get 0 (cons (pick a b)") && !hides.contains("as printed"),
        "{hides}"
    );
    // (a note that quotes the refusal goes by its plain reading)
    let plain = decl(&c, "long").errors[0].plain_words();
    assert!(
        !plain.contains("computed") && plain.contains("no proof of `get 0 (cons a"),
        "{plain}"
    );
    assert!(
        said("by-cc").contains("was searched reads `a ≡ b`"),
        "{}",
        said("by-cc")
    );
    assert!(
        said("by_where").contains("in the goal `get a (cons a nil) ≡ b`"),
        "{}",
        said("by_where")
    );
    // (`by_wide` may be too large with `w` written out)
    for name in ["short", "stuck", "by_wide"] {
        assert!(
            !said(name).contains("computed, the type") && !said(name).contains("shown computed"),
            "{}",
            said(name)
        );
    }
}

/// A goal longer than a message shows, one whose large parts repeat, a part of a goal, a premise that an equation waits for and what `rw` leaves with no last term are shown computed too, once. The equations that `cc` took stay as written, and so does a goal that names a variable bound as `_`, whose computed form a line under the refusal gives.
#[test]
fn a_searchs_other_long_terms_are_shown_computed() {
    let table = |n: usize| format!("{}nil{}", "(cons a (cons b ".repeat(n), "))".repeat(n));
    let (long, longer) = (table(14), table(300));
    // (`another` differs from `longer`, so the goal `longer` has no `let`; `repeats` and `part-repeats`, whose large parts are the same, are searched with a `let` for each)
    let another = longer.replace("nil", "(cons b nil)");
    let c = check(&format!(
        "abbrev get : ℕ → L ℕ → ℕ
get n nil = zero
get zero (cons x xs) = x
get (suc n) (cons x xs) = get n xs

longer : (a b : ℕ) → get 0 {longer} ≡ get 1 {another}
longer a b = search

repeats : (a b : ℕ) → get 0 {longer} ≡ get 1 {longer}
repeats a b = search

part-repeats : (a b : ℕ) → (a ≡ a) × (get 0 {longer} ≡ get 1 {longer})
part-repeats a b = search

part : (a b : ℕ) → (get 0 {long} ≡ a) × (get 0 {long} ≡ get 1 {long})
part a b = search

premise : (f : ℕ → ℕ) (a b : ℕ) → (get 0 {long} ≡ get 1 {long} → f a ≡ b) → f (f a) ≡ a
premise f a b e = search e

unnamed : (n : ℕ) (f : ℕ → ℕ) (a b : ℕ) → (get 0 (cons (f a) {long}) ≡ get 2 (cons (f a) {long}) → f a ≡ b) → get 1 (cons n (cons (f a) {long})) ≡ get 3 (cons n (cons (f a) {long}))
unnamed _ f a b e = search e

left : (f : ℕ → ℕ) (a b : ℕ) → f a ≡ b → f (get 0 {long}) ≡ f (get 1 {long})
left f a b h = rw h

taken : (f : ℕ → ℕ) (a b : ℕ) → ((n : ℕ) → f n ≡ n) → f (get 0 {long}) ≡ b
taken f a b lem = cc (lem _)
"
    ));
    for (name, stated) in [
        ("taken", "`lem (get 0 (cons a"),
        ("unnamed", "its premise `f a ≡ b`"),
        ("unnamed", "was searched reads `f a ≡ b`"),
    ] {
        let said = decl(&c, name).errors[0].words();
        assert!(said.contains(stated), "{name}: {said}");
    }
    for (name, computed) in [
        ("left", "`Path ℕ b (f b)` is none"),
        ("longer", "no proof of `a ≡ b`"),
        ("repeats", "no proof of `a ≡ b`"),
        ("part-repeats", "is `.1`, `a ≡ b`"),
        ("part", "no proof of `a ≡ a × a ≡ b`"),
        ("part", "is `.1`, `a ≡ b`"),
        ("premise", "its premise `a ≡ b`"),
    ] {
        let said = decl(&c, name).errors[0].words();
        assert!(
            said.contains(computed) && !said.contains("cons a") && !said.contains("was searched"),
            "{name}: {said}"
        );
    }
}

/// Under a host's option, what is passed on to its generated items is one mark, in a goal and in a refusal, and the goal says that it does not paste back. An instance, a short run,
/// fields of two variables, an item that the host does not name and two types that differ inside a mark stay as they are, and so does everything without the option.
#[test]
fn what_is_passed_on_to_a_hosts_items_is_shown_as_one_mark() {
    let made =
        "pub record Over : Type 1 where\n  pub A : Type 0\n  pub B : Type 0\n  pub C : Type 0\n  pub D : Type 0 × (Type 0 × Type 0)\n
mod _ (A B C : Type 0) where\n  pub Pre : Type 0\n  Pre = A\n
  mod _ (P : Type 0) where\n    pub Step : {X : Type 1} → X → Type 0\n    Step x = P\n
pub Two : Type 0 → Type 0 → Type 0\nTwo A B = A\n\npub K : Type 0\nK = ⊥\n
pub data E : Type 0 where\n  none : E\n  more : E → E\n  other : E\n
pub data N : Type 0 where\n  z : N\n  s : N → N\n
pub Num : E → E → N → Type 0\nNum a b c = ⊥\n
pub At : E × E → E → Dec E → Type 0\nAt a b c = ⊥\n\npub On : E × E → E → E → Type 0\nOn a b c = ⊥\n
abbrev pub By : (A B C : Type 0) → Dec A → Type 0\nBy A B C (yes a) = B\nBy A B C (no n) = C\n
abbrev pub Of : (A B C : Type 0) → Dec A → Type 0\nOf A B C d = By A B C d\n";
    let own = "pub Mine : (A B C : Type 0) → Type 0\nMine A B C = A\n";
    let shown = |ty: &'static str, folds: Option<fn(&str) -> bool>| {
        antt_terms::with_large_stack(move |stack| {
            let files = [("lib.Made", made), ("lib.Own", own)];
            let mut below = MemoryModules(
                files
                    .map(|(m, t)| (m.into(), t.into()))
                    .into_iter()
                    .collect(),
            );
            let long = "Pre g.A g.B g.C × ".repeat(200);
            let app = format!(
                "from lib.Made use Over, Pre, Step, Two, K, By, Of, At, On, Num, none, more, z\nfrom lib.Own use Mine\n\nt : (g h : Over) → {ty}\nt g h = ?\n\nu : (g h : Over) → {ty} → Unit {{0}}\nu g h x = x.0\n\nw : (g : Over) → Pre g.A g.B g.C → Pre g.A g.A g.C\nw g x = x\n\nv : (g : Over) → {long}Pre g.A g.B g.C → ⊥ → {long}Pre g.A g.A g.C\nv g x e = x\n"
            );
            let options = CheckOptions {
                folds,
                ..CheckOptions::on(stack)
            };
            let c = check_with(&app, "lib.App", &mut below, options);
            let goal = crate::report::goal_text(&decl(&c, "t").goals[0]);
            let apart = decl(&c, "w").errors[0].words();
            assert!(apart.contains("`Pre g.A g.A g.C`"), "{apart}");
            let far_apart = decl(&c, "v").errors[0].words();
            assert!(!far_apart.contains("are identical"), "{far_apart}");
            (goal, decl(&c, "u").errors[0].words().into_owned())
        })
    };
    let folds: fn(&str) -> bool = |name| name.starts_with("lib.Made.") || name == "g";
    let step = "Step g.A g.B g.C (Pre g.A g.B g.C) h";
    for (ty, folded) in [
        (step, "Step ‹g..› h"),
        ("Step g.A g.B g.C ⊥ g", "Step ‹g..› ⊥ g"),
        ("Mine (Pre h.A h.B h.C) g.A g.B", "Mine (Pre ‹h..›) g.A g.B"),
        (
            "record { a : Pre g.A g.B g.C; b : ⊥ }",
            "record {a : Pre ‹g..›; b : ⊥}",
        ),
        (
            "(let k = g in record { g : Type 0; c : Pre k.A k.B k.C })",
            "record {g as g' : Type 0; c : Pre ‹g..›}",
        ),
        ("Pre g.A h.B g.C", "Pre g.A h.B g.C"),
        ("Pre g.A g.D.0 g.D.1.0", "Pre ‹g..›"),
        ("Pre h.A h.D.0 K", "Pre h.A h.D.0 K"),
        ("Step K K K ⊥ g", "Step ‹..› ⊥ g"),
        ("On (none, none) (more none) none", "On ‹..›"),
        (
            "At (none, none) none (yes none)",
            "At (none, none) none (yes none)",
        ),
        ("Num none none z", "Num none none 0"),
        ("Two g.A g.B", "Two g.A g.B"),
        ("Mine g.A g.B g.C", "Mine g.A g.B g.C"),
    ] {
        let (goal, refusal) = shown(ty, Some(folds));
        assert!(goal.contains(&format!("⊢ {folded}\n")), "{goal}");
        assert_eq!(goal.contains("does not paste back"), folded.contains('‹'));
        assert!(refusal.contains(&format!("`{folded}`")), "{refusal}");
    }
    let (goal, _) = shown("(d : Dec g.A) → Of g.A g.B g.C d", Some(folds));
    assert!(
        goal.contains("By ‹g..› d") && !goal.contains("g.B"),
        "{goal}"
    );
    let (goal, refusal) = shown(step, None);
    assert!(goal.contains(step) && refusal.contains(step), "{goal}");
}

/// A line that fits has its computed form beside it, be that shorter or not, and it may name a variable that is out of scope if the stated type does.
#[test]
fn a_fact_that_computes_is_shown_computed() {
    let c = check(
        "abbrev All : (ℕ → Type 0) → L ℕ → Type 0
All P nil = Unit {0}
All P (cons x xs) = P x × All P xs

a : (P : ℕ → Type 0) (x : ℕ) (xs : L ℕ) → All P (cons x xs) → All P xs → P x
a P x xs h t = ?

b : (P : ℕ → Type 0) {x : ℕ} (xs : L ℕ) → All P (cons x xs) → ℕ
b P xs h = ?
",
    );
    let line = "h : All P (cons x xs)  (computed: P x × All P xs)";
    let context = |name| decl(&c, name).goals[0].context_text();
    assert!(context("a").ends_with(&format!("{line}\nt : All P xs")));
    assert!(context("b").ends_with(line), "{}", context("b"));
}

/// What a goal waits for is told also of a call that waits on a definition that does not unfold, of a test in the computed form, and of a call that only the unfolded form
/// shows; not of the recursive call that a clause has left.
#[test]
fn a_goal_tells_the_test_or_the_shut_call_that_it_waits_for() {
    let c = check(
        "shut : ℕ → ℕ
shut n = n

abbrev all : (ℕ → Bool) → L ℕ → Type 0
all p nil = ℕ
all p (cons x xs) = when (p x) (all p xs)

abbrev unless : Bool → Type 0
unless b = when b ℕ

a : (k : ℕ) → T (ltb 0 (shut k))
a k = ?

b : (p : ℕ → Bool) (x : ℕ) (xs : L ℕ) → all p (cons x xs)
b p x xs = ?

c : (x : Bool) → unless x
c x = ?

d : (x : ℕ) (xs : L ℕ) → len (cons x xs) ≡ x
d x xs = ?

e : (j k m : ℕ) → T (ltb 0 (shut j)) × T (ltb 0 (shut k)) × T (ltb 0 m)
e j k m = ?
",
    );
    for (name, said) in [
        (
            "a",
            Some("`ltb 0 (shut k)` computes no further: `ltb` matches on `shut k`"),
        ),
        (
            "b",
            Some("`when (p x) (all p xs)` computes no further: `when` matches on `p x`"),
        ),
        (
            "c",
            Some("`when x ℕ` computes no further: `when` matches on `x`"),
        ),
        ("d", None),
        (
            "e",
            Some(
                "`ltb 0 (shut j)` computes no further: `ltb` matches on `shut j`; `ltb 0 m` computes no further: `ltb` matches on `m`",
            ),
        ),
    ] {
        let note = decl(&c, name).goals[0].normal_note.as_deref();
        let note = note.map(|it| it.trim_start_matches(crate::report::READS_THE_SAME));
        assert_eq!(note, said, "{name}");
    }
}

/// A blank that waits for a hole is listed with the equation that it is to solve.
#[test]
fn a_blank_under_a_hole_is_listed_with_its_equation() {
    let c = check(
        "abbrev ap : {A B : Type 0} (f : A → B) {a b : A} → a ≡ b → f a ≡ f b
ap f p = λ i. f (p i)

abbrev pred : ℕ → ℕ
pred zero = zero
pred (suc n) = n

g : (x y : ℕ) → pred x ≡ pred y
g x y = ap pred ?

k : {a : ℕ} → pred a ≡ pred a → (ℕ → a ≡ a) → ℕ
k p f = 0

under : (x : ℕ) → pred x ≡ pred x → ℕ
under x p = k p (λ x. ?)
",
    );
    // (under a binder that the comparison does not stand under, a name may mean another variable)
    let lines = crate::report::blanks_that_wait(&decl(&c, "under").goals[0]);
    assert!(lines[0].ends_with("that compares them)"), "{lines:?}");
    let lines = crate::report::blanks_that_wait(&decl(&c, "g").goals[0]);
    assert!(
        lines[0].ends_with("), for `pred (?1 x y)` to be `pred x`"),
        "{lines:?}"
    );
}

/// A part of the tuple that a λ takes apart is shown by the name that the pattern gives it, in a refusal and in what its sides compute to; not by a name that a nearer binder hides.
#[test]
fn a_part_of_a_tuple_is_shown_by_its_patterns_name() {
    let c = check(
        "a : (s : ℕ) → (p : (ℕ × L ℕ) × ℕ) × len (cons 0 p.0.1) ≡ p.1 → s ≡ 3
a s = λ (((x, xs), n), e). e

b : (s : ℕ) → (m : ℕ) × m ≡ s → ℕ → s ≡ 3
b s = λ (m, e). λ m. e

abbrev ap : {A B : Type 0} (f : A → B) {a b : A} → a ≡ b → f a ≡ f b
ap f p = λ i. f (p i)

abbrev pred : ℕ → ℕ
pred zero = zero
pred (suc n) = n

waits : (p : ℕ × ℕ) → pred p.0 ≡ pred p.1
waits = λ (m, k). ap pred ?

both : {a : ℕ} → pred a ≡ pred a → a ≡ 3 → ℕ
both p e = 0

late : (p : ℕ × ℕ) → p.1 ≡ 3 → ℕ
late = λ (m, k) e. both (λ i. pred m) e

unnamed : (V : ℕ → Type 0) (f : (n : ℕ) → V n → ℕ) (p : (n : ℕ) × V n) (k : ℕ) → k ≡ 3 → ℕ
unnamed V f = λ (_, v) k e. both (λ i. pred (f _ v)) e

blank : (ℕ × ℕ) × ℕ → ℕ
blank = λ ((a, _), c). let y : a ≡ c = _ in c

hidden : ℕ × ℕ → ℕ → ℕ
hidden = λ (a, c). let f : a ≡ c → ℕ = λ _. c in λ a. f _
",
    );
    let said = |name| decl(&c, name).errors[0].words().into_owned();
    for shown in ["(cons 0 xs) ≡ n`", "`Path ℕ (suc (len xs)) n`"] {
        assert!(said("a").contains(shown), "{}", said("a"));
    }
    assert!(!said("a").contains("not in scope"), "{}", said("a"));
    assert!(said("b").contains("x.0"), "{}", said("b"));
    // (also in a comparison that waits)
    let lines = crate::report::blanks_that_wait(&decl(&c, "waits").goals[0]);
    assert!(lines[0].ends_with("to be `pred m`"), "{lines:?}");
    let late = "body is `pred m`, but the extension (path) type requires `pred k`";
    assert!(said("late").contains(late), "{}", said("late"));
    assert!(
        said("unnamed").contains("`p` is not in scope here"),
        "{}",
        said("unnamed")
    );
    // (and in the type of a blank that stays open)
    let open = |name| {
        let blank = &decl(&c, name).obligations[0];
        (&*blank.decided_by[0].slot_type.glued, blank.note.is_some())
    };
    assert_eq!(open("blank"), ("a ≡ c", false));
    assert_eq!(open("hidden"), ("x.0 ≡ c", true));
}

/// Fueled code computes to more than can be shown: the goal is shown as it is stated.
#[test]
fn a_computed_form_that_is_stopped_and_has_no_shape_gives_way_to_the_stated_type() {
    let f = "abbrev pick : Bool → ℕ → ℕ → ℕ\npick true a b = a\npick false a b = b\n\n\
             data At : ℕ → Type 0 where\n\nl : ℕ → ℕ\nl n = n\n\nr : ℕ → ℕ\nr n = n\n\nabbrev f : ℕ → ℕ → ℕ\nf zero n = n\n\
             f (suc k) n = pick (ltb n 2) (f k (l n)) (f k (r n))\n\n";
    for (fuel, computed) in [(2, true), (24, false), (40, false)] {
        let c = check(&format!("{f}g : (n : ℕ) → At (f {fuel} n)\ng n = ?\n"));
        let goal = &decl(&c, "g").goals[0];
        assert_eq!(goal.computed.is_some(), computed, "{fuel}");
        assert!(goal.by_shape.is_none(), "{fuel}");
    }
}
