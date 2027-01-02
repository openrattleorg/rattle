// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! That the test bites. A strike is a small program that the reading must not justify, read as the
//! trees' texts are: it must find a way round, which is RED as soon as antt admits the function. Most
//! run for ever as they stand. Some hand the call to another definition, and end or not by what that
//! one does with it. A few end, and are marked as cautions. Beside them stand programs that antt
//! admits and simpler readings fail on, which must descend, and programs that this reading cannot see
//! through, which must be counted and not guessed.

use std::collections::BTreeMap;

use std::path::Path;

use antt_elab::session::NoModules;
use antt_elab::span::Span;

use crate::descent::search::{Found, search};
use crate::descent::{FunctionId, Verdict, Why, groups};
use crate::read::Reader;
use crate::{Candidate, Job, Tally};

/// Declarations the strikes share.
pub const DATA: &str = "
data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ
data Bool : Type 0 where
  true false : Bool
data List (A : Type 0) : Type 0 where
  nil : List A
  cons : A → List A → List A
data Vec (A : Type 0) : ℕ → Type 0 where
  vnil : Vec A zero
  vcons : {n : ℕ} → A → Vec A n → Vec A (suc n)
data Susp (A : Type 0) : Type 0 where
  north south : Susp A
  merid : (a : A) (i : 𝕀) → Susp A [ i = 0 ↦ north | i = 1 ↦ south ]
data C : Type 0 where
  c : ℕ → C
data Ord : Type 0 where
  oz : Ord
  olim : (ℕ → Ord) → Ord
data Tr (A : Type 0) : Type 0 where
  inc : A → Tr A
  squash : (x y : Tr A) (i : 𝕀) → Tr A [ i = 0 ↦ x | i = 1 ↦ y ]
data Unary : Type 0 where
  end : Unary
  mk : Unary → Unary
data Boxed : Type 0 where
  mk : ℕ → Boxed
mutual
  data Tree : Type 0 where
    tn : Forest → Tree
  data Forest : Type 0 where
    fnil : Forest
    fcons : Tree → Forest → Forest
abbrev plus : ℕ → ℕ → ℕ
plus zero m = m
plus (suc n) m = suc (plus n m)
abbrev app : (ℕ → ℕ) → ℕ → ℕ
app h x = h x
";

/// The reading's verdict on every function of `DATA` followed by `functions`, by name.
pub fn verdicts(functions: &str) -> BTreeMap<String, Verdict> {
    let mut reader = Reader::new();
    let (module, _) = reader.text("", format!("{DATA}{functions}"), &mut NoModules);
    assert!(
        module.stopped.is_none() && module.unscoped.is_empty(),
        "{functions}\n{:?} {:?}",
        module.stopped,
        module.unscoped
    );
    let mut all = BTreeMap::new();
    for group in groups(&reader.prog, &module.functions) {
        for (f, verdict) in group.decide(&module.functions, &group.calls) {
            all.insert(f.of(&module.functions).spelled().to_string(), verdict);
        }
    }
    all
}

fn loops(functions: &str) {
    let said = &verdicts(functions)["f"];
    assert!(matches!(said, Verdict::Loops(_)), "{functions}\n{said:?}");
}

fn descends(functions: &str) {
    let said = &verdicts(functions)["f"];
    assert_eq!(*said, Verdict::Descends, "{functions}");
}

fn undecided(functions: &str, why: Why) {
    let said = &verdicts(functions)["f"];
    assert_eq!(*said, Verdict::Undecided(why), "{functions}");
}

#[test]
fn a_call_that_ascends_or_stays() {
    // every clause of this text holds by refl of the function that forgets its argument, and of
    // another function too
    loops("abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = f (suc (suc n))\n");
    loops("abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = f (suc n)\n");
    // though the result of the call is thrown away
    loops(
        "abbrev kz : ℕ → ℕ → ℕ\nkz a b = a\nabbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = kz zero (f (suc n))\n",
    );
}

#[test]
fn two_calls_that_each_descend_somewhere_and_loop_together() {
    // f (c 1) 1 → f (c 2) 0 → f (c 1) 1
    loops(
        "abbrev f : C → ℕ → ℕ\nf (c zero) n = n\nf (c (suc a)) zero = f (c a) (suc zero)\nf (c (suc a)) (suc n) = f (c (suc (suc a))) n\n",
    );
    // the same at whole arguments; every clause of it holds by refl of a function that antt admits
    loops(
        "abbrev f : ℕ → ℕ → ℕ\nf zero n = zero\nf (suc m) zero = f m (suc zero)\nf (suc m) (suc n) = f (suc (suc m)) n\n",
    );
    loops(
        "abbrev f : ℕ → ℕ → ℕ\nf zero b = zero\nf (suc a) zero = zero\nf (suc a) (suc b) = f (suc b) (suc a)\n",
    );
}

/// A list's element does not count toward the list's size, so a part of a value that is reached
/// through it is not bounded by the whole. (The text is ill-typed. The reading knows no types, and its
/// arcs have to hold of these values too: `f (cons E t)` with `E = cons e (cons d t)` calls itself.)
const THROUGH_A_FIELD_THAT_DOES_NOT_COUNT: &str = "abbrev mutual\n  f : List ℕ → ℕ\n  f x = g x\n  g : List ℕ → ℕ\n  g nil = zero\n  g (cons nil tl) = zero\n  g (cons (cons e nil) tl) = zero\n  g (cons (cons e (cons d t)) tl) = f (cons (cons e (cons d t)) t)\n";

/// The same by an `elim` expression: `f (cons E t)` with `E = cons d t` calls `g E`, which calls it again.
const THROUGH_SUCH_A_FIELD_OF_A_CASE: &str = "abbrev mutual\n  f : List ℕ → ℕ\n  f x = elim x [ nil ↦ zero | cons a tl ↦ g a ]\n  g : List ℕ → ℕ\n  g nil = zero\n  g (cons d t) = f (cons (cons d t) t)\n";

#[test]
fn a_part_reached_through_a_field_that_does_not_count() {
    loops(THROUGH_A_FIELD_THAT_DOES_NOT_COUNT);
    loops(THROUGH_SUCH_A_FIELD_OF_A_CASE);
}

#[test]
fn the_function_passed_on_bare_or_short_of_the_argument_that_descends() {
    loops(
        "abbrev ap2 : (ℕ → ℕ → ℕ) → ℕ → ℕ\nap2 h x = h x x\nabbrev f : ℕ → ℕ → ℕ\nf zero m = m\nf (suc n) m = ap2 f n\n",
    );
    loops("abbrev f : ℕ → ℕ → ℕ\nf m zero = m\nf m (suc n) = app (f m) n\n");
    descends("abbrev f : ℕ → ℕ → ℕ\nf zero m = m\nf (suc n) m = app (f n) m\n");
}

#[test]
fn what_one_decreasing_argument_or_an_order_on_whole_arguments_does_not_justify() {
    // Ackermann
    descends(
        "abbrev f : ℕ → ℕ → ℕ\nf zero n = suc n\nf (suc m) zero = f m (suc zero)\nf (suc m) (suc n) = f m (f (suc m) n)\n",
    );
    // the spine of argument 1 is kept while its element grows
    descends(
        "abbrev f : List ℕ → ℕ → ℕ\nf nil n = n\nf (cons a tl) zero = f tl (suc a)\nf (cons a tl) (suc n) = f (cons (suc a) tl) n\n",
    );
    // the order differs by branch
    descends(
        "abbrev f : Bool → ℕ → ℕ → ℕ\nf true zero b = b\nf true (suc a) zero = f true a (suc (suc a))\nf true (suc a) (suc b) = f true (suc a) b\nf false a zero = a\nf false zero (suc b) = f false (suc (suc b)) b\nf false (suc a) (suc b) = f false a (suc b)\n",
    );
    // descent inside a field that does not count toward its constructor's size
    descends("abbrev f : C → ℕ\nf (c zero) = zero\nf (c (suc a)) = suc (f (c a))\n");
    descends(
        "abbrev f : List ℕ → ℕ → ℕ\nf nil n = n\nf (cons a tl) zero = a\nf (cons zero tl) (suc n) = f (cons (suc (suc n)) tl) n\nf (cons (suc a) tl) (suc n) = f (cons a tl) (suc n)\n",
    );
    // two down, another argument up
    descends(
        "abbrev f : ℕ → ℕ → ℕ\nf zero b = b\nf (suc zero) b = b\nf (suc (suc a)) b = f a (suc (suc (suc b)))\n",
    );
    descends(
        "abbrev f : ℕ → ℕ\nf zero = zero\nf (suc zero) = suc zero\nf (suc (suc n)) = plus (f (suc n)) (f n)\n",
    );
}

#[test]
fn what_antt_refuses_and_size_change_justifies() {
    descends("f : ℕ → ℕ → ℕ\nf zero b = b\nf (suc a) b = f b a\n");
}

#[test]
fn calls_in_elim_expressions_under_binders_and_through_let() {
    descends(
        "abbrev f : ℕ → ℕ → ℕ\nf zero = elim [ zero ↦ zero | suc m ↦ m ]\nf (suc n) = elim [ zero ↦ f n zero | suc m ↦ f n (suc (suc m)) ]\n",
    );
    descends("abbrev f : ℕ → ℕ → ℕ\nf m = elim [ zero ↦ m | suc n ↦ f (suc m) n ]\n");
    loops("abbrev f : ℕ → ℕ → ℕ\nf m = elim [ zero ↦ m | suc n ↦ f m (suc n) ]\n");
    descends(
        "abbrev f : List ℕ → ℕ → ℕ\nf nil n = n\nf (cons a tl) zero = a\nf (cons a tl) (suc n) = elim a [ zero ↦ f (cons a tl) n | suc b ↦ f (cons b tl) n ]\n",
    );
    descends("abbrev f : ℕ → ℕ\nf n = elim n [ zero ↦ zero | suc m ↦ f m ]\n");
    loops("abbrev f : ℕ → ℕ\nf n = elim n [ zero ↦ zero | suc m ↦ f (suc m) ]\n");
    loops("abbrev f : List ℕ → ℕ\nf l = elim l [ nil ↦ zero | cons a tl ↦ f (cons a nil) ]\n");
    loops(
        "abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = elim (suc n) [ zero ↦ zero | suc k ↦ f (suc k) ]\n",
    );
    descends("abbrev f : ℕ → ℕ → ℕ\nf n m = elim m [ zero ↦ n | suc k ↦ f k n ]\n");
    descends("abbrev f : Tr ℕ → ℕ\nf (inc n) = zero\nf (squash x y i) = f x\n");
    descends("abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = let m : ℕ = n in f m\n");
    loops("abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = let m : ℕ = suc n in f m\n");
    descends("abbrev f : Ord → ℕ → ℕ\nf oz m = m\nf (olim g) m = app (λ k. f (g k) (suc k)) m\n");
    loops("abbrev f : Ord → ℕ → ℕ\nf oz m = m\nf (olim g) m = app (λ k. f (olim g) k) m\n");
    loops("abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = app (λ k. f k) n\n");
}

#[test]
fn arguments_by_name_left_out_and_left_open() {
    descends("abbrev f : {n : ℕ} → ℕ\nf {n = zero} = zero\nf {n = suc k} = f {n = k}\n");
    loops("abbrev f : {n : ℕ} → ℕ\nf {n = zero} = zero\nf {n = suc k} = f {n = suc k}\n");
    loops("abbrev f : {n : ℕ} → ℕ\nf {n = zero} = zero\nf {n = suc k} = f\n");
    // (an implicit argument left out where the written types show it or may decide it: [`an_implicit_argument_left_out_is_read_off_the_written_types`])
    // a section of the function: the hole left open is an argument left out
    let plus = |call: &str| {
        let text =
            format!("infixl 6 ◌+◌\nabbrev ◌+◌ : ℕ → ℕ → ℕ\nzero + m = m\nsuc n + m = {call}\n");
        verdicts(&text)["◌+◌"].clone()
    };
    assert_eq!(plus("app (n +◌) (suc m)"), Verdict::Descends);
    assert!(matches!(plus("app (◌+ m) n"), Verdict::Loops(_)));
    // fewer patterns than arguments
    descends("abbrev f : ℕ → ℕ → ℕ\nf zero = λ m. m\nf (suc n) = λ m. f n (suc m)\n");
    loops("abbrev f : ℕ → ℕ\nf = λ n. f n\n");
    loops("abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = let g : ℕ → ℕ = f in g n\n");
}

/// An implicit argument that a call leaves out is what the written types show it to be (the header of main.rs). In each text the
/// function matches on `{n}` alone, so that the verdict hangs on what is read there.
#[test]
fn an_implicit_argument_left_out_is_read_off_the_written_types() {
    let pre = "data Px : ℕ → Type 0 where\n  px : (n : ℕ) → Px n\n  pw : {n : ℕ} → Px n → Px (suc n)\n\
               abbrev down : (k : ℕ) → Px (suc k) → Px k\ndown k p = px k\n\
               abbrev same : {k : ℕ} → Px k → Px k\nsame p = p\n\
               abbrev T : ℕ → Type 0\nT k = Px k\n\
               abbrev f : {n : ℕ} → Px n → ℕ\nf {n = zero} p = zero\n";
    let with = |clause: &str| format!("{pre}{clause}\n");
    // off a constructor's declared result, at what the call writes for its field
    descends(&with("f {n = suc k} p = f (px k)"));
    loops(&with("f {n = suc k} p = f (px (suc k))"));
    loops(&with("f {n = suc k} p = f (px (suc (suc k)))"));
    // off the result type of a function's written signature, though what the function gives is not read
    descends(&with("f {n = suc k} p = f (down k p)"));
    // off the declared type of a pattern's variable: of an argument of the function (`p : Px n`, so `{n}` is the clause's own `suc k`); of a
    // constructor's field
    loops(&with("f {n = suc k} p = f p"));
    descends(&with("f {n = suc k} (pw {n = j} q) = f q"));
    // (that one descends at the explicit argument too. Here nothing does: `q` is a field of another data type's constructor, declared at
    // `Px j`, and `j` has nothing to do with `suc k`. Were the field's type not read, this would be undecided)
    let beside = "data Px : ℕ → Type 0 where\n  px : (n : ℕ) → Px n\ndata Wr : Type 0 where\n  wr : (j : ℕ) → Px j → Wr\n\
                  abbrev f : {n : ℕ} → Px n → Wr → ℕ\nf {n = zero} p x = zero\nf {n = suc k} p (wr j q) = f q (wr j q)\n";
    loops(beside);
    // Which of two constructors of one name is meant: in a term, by the data type at which the function called declares the argument; in a
    // pattern, by the data type matched. Read by the other one's declaration, each of these would descend.
    let two_of_one_name = "data Px : ℕ → Type 0 where\n  px : (n : ℕ) → Px n\ndata Qx : ℕ → Type 0 where\n  px : (n : ℕ) → Qx (suc n)\n";
    loops(&format!(
        "{two_of_one_name}abbrev f : {{n : ℕ}} → Qx n → ℕ\nf {{n = zero}} p = zero\nf {{n = suc k}} p = f (px k)\n"
    ));
    descends(&format!(
        "{two_of_one_name}abbrev f : {{n : ℕ}} → Px n → ℕ\nf {{n = zero}} p = zero\nf {{n = suc k}} p = f (px k)\n"
    ));
    let in_a_pattern = "data Px : ℕ → Type 0 where\n  px : (n : ℕ) → Px n\n\
                        data Hx : ℕ → Type 0 where\n  hw : (j : ℕ) → Px (suc j) → Hx (suc j)\n\
                        data Gx : ℕ → Type 0 where\n  hw : (j : ℕ) → Px j → Gx j\n\
                        abbrev f : {n : ℕ} → Px n → Hx n → ℕ\nf {n = zero} p x = zero\nf {n = suc k} p (hw j q) = f q (hw j q)\n";
    loops(in_a_pattern);
    // a function of a `where` block, by its own signature
    descends(&with(
        "f {n = suc k} p = f (g k)\n  where\n  g : (j : ℕ) → Px j\n  g j = px j",
    ));
    // an argument written `_` likewise
    let explicit = |clause: &str| {
        let taken = pre.replace(
            "abbrev f : {n : ℕ} → Px n → ℕ\nf {n = zero} p",
            "abbrev f : (n : ℕ) → Px n → ℕ\nf zero p",
        );
        format!("{taken}{clause}\n")
    };
    descends(&explicit("f (suc k) p = f _ (px k)"));
    loops(&explicit("f (suc k) p = f _ (px (suc k))"));
    undecided(&explicit("f (suc k) p = f _ (same p)"), Why::Blank);
    // NOT SHOWN, and so not read. The constructor's index hangs on an implicit field that the term leaves out;
    undecided(
        &with("f {n = suc k} (pw q) = f (pw q)"),
        Why::ImplicitLeftOut,
    );
    // the function's result type hangs on an implicit argument that the term leaves out;
    undecided(&with("f {n = suc k} p = f (same p)"), Why::Conversion);
    // the field's type hangs on an implicit field for which the pattern writes nothing
    // (the index equations make it `k`, and the field is smaller than the pattern besides: it descends by that)
    descends(&with("f {n = suc k} (pw q) = f q"));
    // the function called declares the argument at a definition applied, which is not unfolded
    let at_a_definition = pre.replace(
        "abbrev f : {n : ℕ} → Px n → ℕ",
        "abbrev f : {n : ℕ} → T n → ℕ",
    );
    undecided(
        &format!("{at_a_definition}f {{n = suc k}} p = f (px k)\n"),
        Why::ImplicitLeftOut,
    );
    // or at the data type with more than the bare name there
    let at_a_successor = "data Px : ℕ → Type 0 where\n  px : (n : ℕ) → Px n\n\
                          abbrev f : {n : ℕ} → Px (suc n) → ℕ\nf {n = zero} p = zero\nf {n = suc k} p = f (px (suc k))\n";
    undecided(at_a_successor, Why::ImplicitLeftOut);
    // The function's name alone. The explicit argument that it does not write stands in the type of the call itself, which so names `n`.
    let the_name_alone = "data Px : ℕ → Type 0 where\n  px : (n : ℕ) → Px n\n\
                          abbrev at : {k : ℕ} → (Px k → ℕ) → Px k → ℕ\nat g q = g q\n\
                          abbrev f : {n : ℕ} → Px n → ℕ\nf {n = zero} p = zero\nf {n = suc k} p = at f (px k)\n";
    undecided(the_name_alone, Why::ImplicitLeftOut);
}

#[test]
fn two_implicit_arguments_of_one_name() {
    // The call gives the first `n`, which stands before `ys`; the second is `suc b` again, as the type of `vcons {n = b} y ys` shows, and
    // the call is made for ever. The pattern `{n = suc b}` is at the second.
    let sig = "abbrev f : {n : ℕ} → Vec ℕ n → {n : ℕ} → Vec ℕ n → ℕ\n";
    loops(&format!(
        "{sig}f {{n = a}} v {{n = zero}} w = zero\nf {{n = a}} v {{n = suc b}} (vcons y ys) = f {{n = b}} ys (vcons {{n = b}} y ys)\n"
    ));
    loops(&format!(
        "{sig}f v {{n = zero}} w = zero\nf v {{n = suc b}} (vcons y ys) = f {{n = b}} ys (vcons {{n = b}} y ys)\n"
    ));
    // (where the term leaves `vcons`'s own implicit field out, the written types do not show the second `n`, and antt works it out)
    undecided(
        &format!(
            "{sig}f v {{n = zero}} w = zero\nf v {{n = suc b}} (vcons y ys) = f {{n = b}} ys (vcons y ys)\n"
        ),
        Why::ImplicitLeftOut,
    );
    // given where the second stands, it descends, and by that alone (antt refuses the signature, whose
    // implicits nothing determines)
    descends(
        "abbrev f : {n : ℕ} → ℕ → {n : ℕ} → ℕ → ℕ\nf v {n = zero} k = zero\nf v {n = suc b} k = f v {n = b} (suc k)\n",
    );
    // Between the same two explicit arguments, `{n = …}` alone is the first `n` and `{m = …} {n = …}` the
    // second: neither is laid against anything. The pattern at the first and the call at the second;
    let sig = "abbrev f : {n : ℕ} → {m : ℕ} → {n : ℕ} → ℕ → ℕ\n";
    let apart = Why::ImplicitNotToldApart;
    undecided(
        &format!(
            "{sig}f {{n = zero}} x = zero\nf {{n = suc b}} {{m = k}} x = f {{m = k}} {{n = b}} x\n"
        ),
        apart,
    );
    // a constructor at the first that would seem to clash with the pattern at the second;
    undecided(
        &format!(
            "{sig}f {{m = k}} {{n = zero}} x = f {{n = suc zero}} x\nf {{m = k}} {{n = suc b}} x = zero\n"
        ),
        apart,
    );
    // the same of a constructor's fields;
    undecided(
        "data D : Type 0 where\n  d : {n : ℕ} → {m : ℕ} → {n : ℕ} → ℕ → D\nabbrev f : D → ℕ\nf (d {m = k} {n = zero} x) = zero\nf (d {m = k} {n = suc b} x) = f (d {n = b} x)\n",
        apart,
    );
    // and one that ends, both being at the second.
    undecided(
        &format!(
            "{sig}f {{m = k}} {{n = zero}} x = zero\nf {{m = k}} {{n = suc b}} x = f {{m = k}} {{n = b}} x\n"
        ),
        apart,
    );
}

#[test]
fn a_blank_at_the_place_of_a_proof() {
    // A call may write `_` where the signature has `[φ]`, and a pattern never does: here the call's `y`
    // is the argument matched by `x`, and `suc y` the same again. From such a `_` on nothing is laid.
    undecided(
        "abbrev f : (φ : 𝔽) → [ φ ] → ℕ → ℕ → ℕ\nf φ x zero = zero\nf φ x (suc y) = f φ _ y (suc y)\n",
        Why::Blank,
    );
    // the same with the `_` in an operator's hole
    let operator = "infixl 6 ◌⊕◌\nabbrev ◌⊕◌ : (φ : 𝔽) → [ φ ] → ℕ → ℕ → ℕ\n(φ ⊕ x) zero = zero\n(φ ⊕ x) (suc y) = (φ ⊕ _) y (suc y)\n";
    assert_eq!(verdicts(operator)["◌⊕◌"], Verdict::Undecided(Why::Blank));
    // where no `[φ]` stands, a `_` is an argument like another
    descends("abbrev f : ℕ → ℕ → ℕ\nf x zero = zero\nf x (suc y) = f _ y\n");
}

#[test]
fn functions_as_fields_and_as_arguments() {
    // A caution: this one ends. An argument that is a function would bound what it is applied to as
    // a field that counts does; the reading says so of fields only.
    loops("abbrev f : (ℕ → Ord) → Ord → ℕ\nf g oz = zero\nf g (olim h) = f h (g zero)\n");
    loops("abbrev f : Ord → (Ord → Ord) → ℕ\nf oz h = zero\nf (olim g) h = f (h (g zero)) h\n");
    undecided(
        "abbrev f : Ord → ℕ\nf oz = zero\nf (olim g) = f (olim (λ k. g k))\n",
        Why::OtherTerm,
    );
}

#[test]
fn tuples() {
    descends(
        "abbrev f : ℕ × ℕ → ℕ\nf (zero , b) = b\nf (suc a , b) = let (p , q) = (a , suc b) in f (p , q)\n",
    );
    loops(
        "abbrev f : ℕ × ℕ → ℕ\nf (zero , b) = b\nf (suc a , b) = let (p , q) = (suc a , b) in f (p , q)\n",
    );
    loops(
        "abbrev f : ℕ × ℕ → ℕ\nf (zero , zero) = zero\nf (zero , suc b) = f (suc b , b)\nf (suc a , b) = f (a , suc b)\n",
    );
}

#[test]
fn a_hypothesis_of_an_elim_taken_apart_is_a_call() {
    descends(
        "abbrev f : ℕ → ℕ → ℕ\nf m = elim [ zero ↦ m | suc (n → h) ↦ plus h (f (suc m) n) ]\n",
    );
    // by the hypothesis to argument 2 one smaller, and from there back up
    loops("abbrev f : ℕ → ℕ → ℕ\nf m = elim [ zero ↦ f m (suc zero) | suc (n → h) ↦ h ]\n");
    // it keeps the arguments before the one matched: Ackermann by eliminators alone, and half by clauses
    descends(
        "abbrev f : ℕ → ℕ → ℕ\nf = elim [ zero ↦ λ m. suc m | suc (n → h) ↦ elim [ zero ↦ h (suc zero) | suc (m → k) ↦ h k ] ]\n",
    );
    descends(
        "abbrev f : ℕ → ℕ → ℕ\nf zero = λ m. m\nf (suc n) = elim [ zero ↦ f n (suc zero) | suc (m → h) ↦ suc h ]\n",
    );
    // At an indexed data type an earlier argument may be the index, which the hypothesis does not
    // keep. Here the index rises: f (suc n) d0 calls f n (ds d0), whose hypothesis is f (suc n) d0.
    undecided(
        "data D : ℕ → Type 0 where\n  d0 : {n : ℕ} → D n\n  ds : {n : ℕ} → D (suc n) → D n\nabbrev f : (n : ℕ) → D n → ℕ\nf zero = elim [ d0 ↦ zero | ds (x → h) ↦ h ]\nf (suc n) = elim [ d0 ↦ f n (ds d0) | ds (x → h) ↦ h ]\n",
        Why::HypothesisAtAnIndexedType,
    );
    // … and so where the constructor's name is shared and only one of the data types is indexed
    undecided(
        "data P : Type 0 where\n  pz : P\n  ps : P → P\ndata Q : ℕ → Type 0 where\n  pz : Q zero\n  ps : {n : ℕ} → Q n → Q (suc n)\nabbrev f : ℕ → P → ℕ\nf zero = elim [ pz ↦ zero | ps x ↦ zero ]\nf (suc n) = elim [ pz ↦ f n (ps pz) | ps (x → h) ↦ h ]\n",
        Why::HypothesisAtAnIndexedType,
    );
}

#[test]
fn functions_declared_together() {
    let block = |last: &str| {
        format!(
            "abbrev mutual\n  f : Tree → ℕ → ℕ\n  f (tn fs) a = g fs (suc a)\n  g : Forest → ℕ → ℕ\n  g fnil a = a\n  g (fcons t fs) a = {last}\n"
        )
    };
    descends(&block("f t (g fs a)"));
    loops(&block("f (tn (fcons t fs)) a"));
}

#[test]
fn calls_handed_to_a_function_of_a_where_block() {
    // Such a function sees neither the function that its block belongs to nor those declared with it:
    // a recursive call is written in the clause's own body and handed in.
    let handed = |call: &str| {
        format!(
            "abbrev f : ℕ → ℕ → ℕ\nf zero k = k\nf (suc n) k = go ({call}) k\n  where\n  go : (ℕ → ℕ) → ℕ → ℕ\n  go r zero = r zero\n  go r (suc j) = suc (go r j)\n"
        )
    };
    descends(&handed("λ j. f n j"));
    descends(&handed("f n"));
    loops(&handed("λ j. f (suc n) j"));
    loops(&handed("f (suc n)"));
    // (whether this one ends hangs on what `go` does with what it is handed)
    loops(&handed("λ j. f j k"));
    descends(
        "abbrev mutual\n  f : Tree → ℕ → ℕ\n  f (tn fs) a = go (λ v. g fs v) (suc a)\n    where\n    go : (ℕ → ℕ) → ℕ → ℕ\n    go r v = r v\n  g : Forest → ℕ → ℕ\n  g fnil a = a\n  g (fcons t fs) a = f t (g fs a)\n",
    );
    // its own recursion is read like any other, a variable of the clause around it being any value
    let own = |call: &str| {
        let text = format!(
            "abbrev f : ℕ → ℕ → ℕ\nf n k = go k\n  where\n  go : ℕ → ℕ\n  go zero = n\n  go (suc j) = {call}\n"
        );
        verdicts(&text)["go"].clone()
    };
    assert_eq!(own("go j"), Verdict::Descends);
    assert!(matches!(own("go n"), Verdict::Loops(_)));
    // that it sees neither is the scope checker's word, and no way round leads through such a function
    for text in [
        "abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = go n\n  where\n  go : ℕ → ℕ\n  go m = f m\n",
        "abbrev mutual\n  f : ℕ → ℕ\n  f zero = zero\n  f (suc n) = go n\n    where\n    go : ℕ → ℕ\n    go m = g m\n  g : ℕ → ℕ\n  g x = f x\n",
    ] {
        let mut reader = Reader::new();
        let (module, _) = reader.text("", format!("{DATA}{text}"), &mut NoModules);
        let refused =
            |(name, _, why): &(String, Span, String)| name == "f" && why.contains("not in scope");
        assert!(
            module.unscoped.iter().any(refused),
            "{text}\n{:?}",
            module.unscoped
        );
    }
}

#[test]
fn an_implicit_lambda_at_the_head_of_a_body() {
    descends(
        "abbrev f : {n : ℕ} → Vec ℕ n → ℕ → ℕ\nf = λ {n}. elim [ vnil ↦ λ k. k | vcons x xs ↦ λ k. f xs (suc k) ]\n",
    );
    loops(
        "abbrev f : {n : ℕ} → Vec ℕ n → ℕ\nf = λ {n}. elim [ vnil ↦ zero | vcons x xs ↦ f (vcons x xs) ]\n",
    );
    // renamed; two in one λ; one λ after another; one passed over
    descends(
        "abbrev f : {n : ℕ} → Vec ℕ n → ℕ\nf = λ {n = k}. elim [ vnil ↦ k | vcons x xs ↦ f xs ]\n",
    );
    for binders in ["λ {A} {n}.", "λ {A}. λ {n}.", "λ {n}."] {
        descends(&format!(
            "abbrev f : {{A : Type 0}} → {{n : ℕ}} → Vec A n → ℕ\nf = {binders} elim [ vnil ↦ zero | vcons x xs ↦ suc (f xs) ]\n"
        ));
    }
    // again inside a case, before the `elim` that matches the argument after
    let twice = |call: &str| {
        format!(
            "abbrev f : {{n : ℕ}} → Vec ℕ n → {{m : ℕ}} → Vec ℕ m → ℕ\nf = λ {{n}}. elim [ vnil ↦ λ {{m}}. elim [ vnil ↦ zero | vcons y ys ↦ zero ] | vcons x xs ↦ λ {{m}}. elim [ vnil ↦ zero | vcons y ys ↦ {call} ] ]\n"
        )
    };
    descends(&twice("f xs (vcons y (vcons y ys))"));
    loops(&twice("f (vcons x xs) (vcons y ys)"));
    // One name in two gaps. The inner `λ {n}.` is the second `n`, so the `elim` beneath it is taken apart
    // too, and `ys` descends; antt admits this one.
    let gaps = |binder: &str, call: &str| {
        format!(
            "abbrev f : {{n : ℕ}} → Vec ℕ n → {{n : ℕ}} → Vec ℕ n → ℕ\nf = λ {{n}}. elim [ vnil ↦ λ {{n}}. elim [ vnil ↦ zero | vcons y ys ↦ zero ] | vcons x xs ↦ λ {binder}. elim [ vnil ↦ zero | vcons y ys ↦ {call} ] ]\n"
        )
    };
    descends(&gaps("{n}", "f (vcons x xs) ys"));
    loops(&gaps("{n = k}", "f {n = k} (vcons y ys) (vcons y ys)"));
    // the λ in the case binds the second, and the call gives the first
    loops(
        "abbrev f : {n : ℕ} → ℕ → {n : ℕ} → ℕ → ℕ\nf = λ {n}. elim [ zero ↦ λ {n = k}. λ y. zero | suc x ↦ λ {n = k}. λ y. elim k [ zero ↦ zero | suc b ↦ f {n = b} (suc x) y ] ]\n",
    );
    // One name twice in one gap: the λ binds the second and the call gives the first. Not told apart.
    let sig = "abbrev f : {n : ℕ} → {m : ℕ} → {n : ℕ} → ℕ → ℕ\n";
    undecided(
        &format!("{sig}f = λ {{m}} {{n}}. λ x. elim n [ zero ↦ zero | suc b ↦ f {{n = b}} x ]\n"),
        Why::ImplicitNotToldApart,
    );
    undecided(
        &format!(
            "{sig}f {{n = a}} = λ {{n = k}}. λ x. elim k [ zero ↦ zero | suc b ↦ f {{n = b}} x ]\n"
        ),
        Why::ImplicitNotToldApart,
    );
    // a name that is told apart, twice in one λ: the rule does not apply, and `k` is any value
    loops(
        "abbrev f : {n : ℕ} → Vec ℕ n → {n : ℕ} → Vec ℕ n → ℕ\nf = λ {n = a} {n = k}. elim [ vnil ↦ λ w. zero | vcons x xs ↦ λ w. elim k [ zero ↦ zero | suc b ↦ f {n = b} (vcons x xs) w ] ]\n",
    );
    // A caution: this one ends. An explicit λ ends the position, for antt too, which refuses it: what
    // the `elim` beneath it matches is read as no argument of `f`.
    loops("abbrev f : ℕ → ℕ → ℕ\nf = λ a. elim [ zero ↦ a | suc m ↦ f a m ]\n");
}

#[test]
fn what_cannot_be_seen_is_counted_and_not_guessed() {
    // argument 1 is kept up to conversion only
    undecided(
        "abbrev f : ℕ → ℕ → ℕ\nf zero n = suc n\nf (suc m) zero = f m (suc zero)\nf (suc m) (suc n) = f m (f (plus (suc zero) m) n)\n",
        Why::Conversion,
    );
    undecided(
        "abbrev f : ℕ → ℕ\nf zero = zero\nf (suc (n → h)) = h\n",
        Why::NamesAHypothesis,
    );
    // … and so is a function that calls one whose clause names a hypothesis
    undecided(
        "abbrev mutual\n  g : ℕ → ℕ\n  g zero = zero\n  g (suc (n → h)) = f n\n  f : ℕ → ℕ\n  f zero = zero\n  f (suc n) = g n\n",
        Why::NamesAHypothesis,
    );
    undecided(
        "abbrev f : Susp ℕ → ℕ\nf north = zero\nf south = zero\nf (merid zero i) = zero\nf (merid (suc m) i) = f (merid m i)\n",
        Why::PathConstructor,
    );
    undecided(
        "abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = f _\n",
        Why::Blank,
    );
    // `mk` is a constructor of two data types, and its field counts in one of them only
    undecided(
        "abbrev f : Boxed → ℕ\nf (mk n) = f (mk (suc n))\n",
        Why::ConstructorNotRead,
    );
    undecided(
        "abbrev f : Tr ℕ → ℕ\nf (inc n) = n\nf (squash x y i) = f (squash x y i)\n",
        Why::PathConstructor,
    );
    undecided(
        "abbrev f : ℕ × ℕ → ℕ\nf p = f (p.2 , p.1)\n",
        Why::OtherTerm,
    );
    // a path constructor at a dimension that may be an end of it: f 0 north calls f 0 north
    undecided(
        "abbrev f : 𝕀 → Susp ℕ → ℕ\nf i north = f i (merid zero i)\nf i south = zero\nf i (merid a j) = zero\n",
        Why::PathConstructor,
    );
    // … but a loop among calls that are read whole is a loop, whatever else is not read
    loops("abbrev f : ℕ → ℕ → ℕ\nf zero n = f zero n\nf (suc m) n = f (plus m zero) n\n");
}

/// The search for a counterexample ([`crate::descent::search`]), by which the test checks this reading
/// on every function that descends, does find the way round in programs that have one among small
/// values, and finds none in programs that end.
#[test]
fn the_search_finds_a_way_round_where_there_is_one() {
    let found = |functions: &str| {
        let mut reader = Reader::new();
        let (module, _) = reader.text("", format!("{DATA}{functions}"), &mut NoModules);
        let all = groups(&reader.prog, &module.functions);
        let is_f = |k: &FunctionId| k.of(&module.functions).spelled() == "f";
        let group = all
            .iter()
            .find(|g| g.functions.iter().any(is_f))
            .expect("it declares f");
        matches!(search(group, &group.calls), Found::WayRound(_))
    };
    assert!(found(
        "abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = f (suc n)\n"
    ));
    assert!(found(
        "abbrev f : C → ℕ → ℕ\nf (c zero) n = n\nf (c (suc a)) zero = f (c a) (suc zero)\nf (c (suc a)) (suc n) = f (c (suc (suc a))) n\n"
    ));
    assert!(found(
        "abbrev f : ℕ → ℕ → ℕ\nf zero n = zero\nf (suc m) zero = f m (suc zero)\nf (suc m) (suc n) = f (suc (suc m)) n\n"
    ));
    assert!(found(
        "abbrev f : ℕ → ℕ → ℕ\nf zero b = zero\nf (suc a) zero = zero\nf (suc a) (suc b) = f (suc b) (suc a)\n"
    ));
    assert!(found(
        "abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = app (λ k. f k) n\n"
    ));
    assert!(found(
        "abbrev f : List ℕ → ℕ\nf nil = zero\nf (cons a tl) = f (cons zero tl)\n"
    ));
    assert!(found(
        "abbrev f : ℕ × ℕ → ℕ\nf (zero , zero) = zero\nf (zero , suc b) = f (suc b , b)\nf (suc a , b) = f (a , suc b)\n"
    ));
    assert!(!found(
        "abbrev f : ℕ → ℕ → ℕ\nf zero n = suc n\nf (suc m) zero = f m (suc zero)\nf (suc m) (suc n) = f m (f (suc m) n)\n"
    ));
    assert!(!found(
        "abbrev f : List ℕ → ℕ → ℕ\nf nil n = n\nf (cons a tl) zero = f tl (suc a)\nf (cons a tl) (suc n) = f (cons (suc a) tl) n\n"
    ));
    assert!(!found(
        "abbrev f : ℕ → ℕ → ℕ\nf zero b = b\nf (suc a) b = f b a\n"
    ));
}

/// Where antt refuses: every reject fixture pinned `-- expect: reject [NotStructural] f`. The two need
/// not agree. antt refuses many a call that descends as written: one that no induction hypothesis
/// expresses, one that it cannot compile yet, one that is ill-typed. Each fixture counted under
/// `descend` below was read, one by one, when it was entered here: its calls do end.
#[test]
fn the_fixtures_pinned_not_structural() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/surface/reject");
    let mut files = Vec::new();
    crate::walk(&root, &mut files);
    let (mut loops, mut undecided, mut descends, mut not_read) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for path in files
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "antt"))
    {
        let src = std::fs::read_to_string(path).unwrap();
        let pin = src
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("-- expect: reject [NotStructural] "));
        let Some(name) = pin.map(|name| name.trim().to_string()) else {
            continue;
        };
        let file = path.file_stem().unwrap().to_string_lossy().to_string();
        let mut reader = Reader::new();
        let (module, _) = reader.text("", src, &mut NoModules);
        // the function pinned, or a function of one of its `where` blocks
        let mut worst = None;
        for group in groups(&reader.prog, &module.functions) {
            for (f, verdict) in group.decide(&module.functions, &group.calls) {
                let f = f.of(&module.functions);
                if module.text.spelled(f.owner) != name {
                    continue;
                }
                let rank = match verdict {
                    Verdict::Loops(_) => 0,
                    Verdict::Undecided(_) => 1,
                    Verdict::Descends | Verdict::NoCalls => 2,
                };
                worst = Some(worst.map_or(rank, |w: u8| w.min(rank)));
            }
        }
        match worst {
            Some(0) => loops.push(file),
            Some(1) => undecided.push(file),
            Some(_) => descends.push(file),
            None => not_read.push(file),
        }
    }
    eprintln!(
        "DESCENT fixtures pinned NotStructural: {} loop: {loops:?}; {} undecided: {undecided:?}; {} descend: {descends:?}; {} not read: {not_read:?}",
        loops.len(),
        undecided.len(),
        descends.len(),
        not_read.len()
    );
    let moved = "the fixtures pinned NotStructural have changed. Read the new one: if its calls do not end, it belongs in the first list below; if they end as written, raise the count of those that descend";
    assert_eq!(
        loops,
        [
            "ABlankWhoseShapeAnInstanceCanMoveIsNotRead",
            "ACallAtTheValueThatWasTakenApart",
            "ACallBehindALetOfTheArgument",
            "ACallInABindersAnnotationDoesNotDescend",
            "ACallInATypeThatAMotiveAbstractsDoesNotDescend",
            "ACallThatChangesARecursiveFieldDoesNotKeepIt",
            "ACallThatShrinksOneArgumentAndGrowsTheOther",
            "ACallThatSwapsItsTwoArguments",
            "ACallWritesItsPatternAbbrevAgain",
            "ALaterFunctionOfABlockCallsOnNoPartOfItsPatterns",
            "ASectionOfTheFunctionThatDoesNotDescend",
            "MutualSiblingNotField",
            "MutualSiblingOnVariable",
            "NotStructural",
            "TwoFunctionsThatCallEachOtherWithoutShrinking",
            "WhereNotStructural"
        ],
        "{moved}"
    );
    assert_eq!(
        undecided,
        [
            "ABlankOfARecursiveCallIsAVariableThatThePatternLeavesUnnamed",
            "ASectionThatDoesNotDescendInATubeThatCannotHold",
            "InfinitaryRewrapped",
            "TheNameAloneOfAFunctionIsACallThatDoesNotDescend",
            "AMemberOfAMutualBlockThatMatchesOnNothingCallsItself"
        ],
        "{moved}"
    );
    assert_eq!(
        (descends.len(), not_read.len()),
        (38, 0),
        "{moved}: {descends:?} {not_read:?}"
    );
}

/// What the whole test does with a loop: RED if antt admits the function. (No text of that kind is to
/// be had from antt, so here it is not asked: a text that comes from no file counts as admitted.)
#[test]
fn a_loop_in_a_function_that_antt_admits_is_red() {
    // (`DATA`'s own functions descend, so there is something to probe)
    let text = format!("{DATA}abbrev f : ℕ → ℕ\nf zero = zero\nf (suc n) = f (suc (suc n))\n");
    let mut descend = Vec::new();
    for probed in [true, false] {
        let text = text.clone();
        let tally = antt_terms::with_large_stack(move |stack| {
            let mut reader = Reader::new();
            let (module, _) = reader.text("", text, &mut NoModules);
            let mut tally = Tally::default();
            crate::read_text(&mut tally, &reader, "a text", None, &module, false, probed);
            crate::ask_antt(&mut tally, stack);
            tally
        });
        assert_eq!(tally.red.len(), 1, "{:?}", tally.red);
        assert!(
            tally.red[0]
                .starts_with("a text: f: clause 2 of f enters clause 2 of f by the call in line ")
        );
        // the reading is the same; its own probes are made only where asked for
        descend.push(tally.descends);
        assert_eq!(
            (tally.searched > 0, !tally.mutants.is_empty()),
            (probed, probed)
        );
    }
    assert!(descend[0] > 0 && descend[0] == descend[1], "{descend:?}");
}

/// The look by spelling ([`crate::spelled_in_its_bodies`]) finds an operator by its first name part, bare or escaped, or by its whole
/// name. The atom `a-b_c` is another name than the operator `a-b◌c`, and has no parts.
#[test]
fn an_atom_has_no_parts_and_an_escaped_part_is_a_part() {
    let found = |functions: &str, f: &str| {
        let mut reader = Reader::new();
        let (module, _) = reader.text("", format!("{DATA}{functions}"), &mut NoModules);
        assert!(
            module.stopped.is_none() && module.unscoped.is_empty(),
            "{functions}\n{:?} {:?}",
            module.stopped,
            module.unscoped
        );
        let f = module.functions.iter().find(|g| g.spelled() == f);
        crate::spelled_in_its_bodies(&module, f.expect("the function is read"))
    };
    let other = "abbrev «a-b» : ℕ\n«a-b» = zero\n";
    assert_eq!(
        found(
            &format!("{other}abbrev a-b_c : ℕ\na-b_c = suc «a-b»\n"),
            "a-b_c"
        ),
        None
    );
    for first in ["a-b", "«a-b»"] {
        let part =
            format!("abbrev a-b◌c : ℕ → ℕ\na-b zero c = zero\na-b (suc n) c = {first} n c\n");
        assert_eq!(found(&part, "a-b◌c").as_deref(), Some("a-b"), "{first}");
    }
    let whole = "abbrev a-b◌c : ℕ → ℕ\na-b zero c = zero\na-b (suc n) c = a-b◌c n\n";
    assert_eq!(found(whole, "a-b◌c").as_deref(), Some("a-b◌c"));
    // (a field's label is no mention, though its value may be)
    let record =
        "record R : Type 0 where\n  a : ℕ\n  f : ℕ\n\nabbrev f : ℕ → R\nf n = record { a = n; f = ";
    assert_eq!(found(&format!("{record}n }}\n"), "f"), None);
    assert_eq!(
        found(&format!("{record}(f n).a }}\n"), "f").as_deref(),
        Some("f")
    );
}

/// antt's word on a function is found, for a file on its own and for a module of a library: the first
/// function of each tree that descends is taken for one that loops, and antt, asked, admits it.
#[test]
fn antt_is_asked_about_a_file_and_about_a_module_of_a_library() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for tree in ["fixtures/surface/accept/clauses", "lib"] {
        let mut tally = Tally::default();
        for job in crate::jobs(&repo.join(tree)) {
            crate::texts(job, |reader, path, module| {
                let Some(module) = module.filter(|_| tally.loops.is_empty()) else {
                    return;
                };
                for group in groups(&reader.prog, &module.functions) {
                    let verdicts = group.decide(&module.functions, &group.calls);
                    let descends = verdicts.iter().find(|(_, v)| **v == Verdict::Descends);
                    tally.loops.extend(descends.map(|(f, _)| Candidate {
                        place: f.of(&module.functions).spelled().to_string(),
                        path: Some(path.to_path_buf()),
                        owner: module.text.toks.span(f.of(&module.functions).owner),
                        way: String::new(),
                    }));
                }
                tally.loops.truncate(1);
            });
        }
        assert_eq!(tally.loops.len(), 1, "{tree}");
        let tally = antt_terms::with_large_stack(move |stack| {
            crate::ask_antt(&mut tally, stack);
            tally
        });
        assert_eq!(
            tally.red.len(),
            1,
            "{tree}: {:?} {:?}",
            tally.refused_by_antt_too,
            tally.no_report
        );
    }
}

/// A job that panics is named and fails the test, and the other workers do not wait for it.
#[test]
fn a_job_that_panics_is_named() {
    let no_such_file = Path::new("/no/such/file.antt").to_path_buf();
    let queue = [(0, Job::File(no_such_file))].into_iter().collect();
    let counted = crate::work(&[Path::new("/no/such").to_path_buf()], queue, false, 1);
    assert_eq!(counted[0].panicked, ["/no/such/file.antt"]);
}
