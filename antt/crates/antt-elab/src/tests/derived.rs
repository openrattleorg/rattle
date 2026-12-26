// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! §6.7: the definitions derived per data type (elab/derived.rs), read back through the kernel.

use antt_terms::level::Level;
use antt_terms::syntax::{ConRef, DefId, Ix, SortRef, Terms, Tm, TmId};
use antt_text::names::Made;

use crate::elab::KernelRef;
use crate::session::{Checked, Prim, check_file};

const NAT: &str = "data ℕ : Type 0 where\n  zero : ℕ\n  suc  : ℕ → ℕ\n";

fn check_within(src: &str, steps: Option<u64>) -> Checked {
    let limits = antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED);
    let opts =
        crate::session::CheckOptions::under(steps.map_or(limits, |it| limits.with_max_steps(it)));
    crate::session::check_file_with(src, opts)
}

#[expect(
    clippy::disallowed_methods,
    reason = "a test looks for the rows by their names"
)]
fn derived_row<'c>(c: &'c Checked, sort: &str) -> &'c crate::elab::derived::SortDerived {
    let row = (c.table.rows()).find(|(_, row)| row.name == sort);
    let Some(KernelRef::Sort(SortRef { data, sort })) = row.map(|(_, row)| row.kernel) else {
        panic!("no data type `{sort}`");
    };
    c.table.derived_for_sort((data.0, sort)).expect("its row")
}

fn with_checked(src: &str, f: impl FnOnce(Checked) + Send + 'static) {
    let src = src.to_string();
    antt_terms::with_large_stack(move |_| {
        let c = check_file(&src, antt_terms::StackBudget::UNLIMITED);
        assert!(c.accepted(), "{:?}", c.decls);
        f(c)
    })
}

#[test]
fn shapes_of_the_derived_definitions() {
    let src = format!(
        "{NAT}
data List (A : Type 0) : Type 0 where
  nil  : List A
  cons : A → List A → List A

data Sg (A : Type 0) (B : A → Type 0) : Type 0 where
  pair : (a : A) → B a → Sg A B

data Maybe {{ℓ}} (A : Type ℓ) : Type ℓ where
  nothing : Maybe A
  just : A → Maybe A

data T3 (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : Type 0 where
  mk : (a : A) → (b : B a) → C a b → T3 A B C

data W (A : Type 0) (B : A → Type 0) : Type 0 where
  sup : (a : A) → (B a → W A B) → W A B

data Dyn {{ℓ}} : Type (ℓ + 1) where
  dyn : (X : Type ℓ) → X → Dyn

infixr 5 ◌∷◌
data L : Type 0 where
  nl : L
  ◌∷◌ : ℕ → L → L

data Sum {{ℓ₁ ℓ₂}} (A : Type ℓ₁) (B : Type ℓ₂) : Type (ℓ₁ ⊔ ℓ₂) where
  inl : A → Sum A B
  inr : B → Sum A B

data Tr (A : Type 0) (B : A → Type 0) : Type 0 where
  leaf : Tr A B
  node : Tr A B → (a : A) → B a → Tr A B

data Un (A : Type 0) (B : A → Type 0) : Type 0 where
  un : (a : A) → ℕ → ((x : A) → B a) → ℕ → Un A B
"
    );
    with_checked(&src, |c| {
        let ty = |n: &str| c.ty(n).unwrap_or_else(|| panic!("no {n}"));
        // congruences: Eqs is plain Ids over a non-dependent telescope …
        assert_eq!(ty("ℕ.ap_zero"), "Id ℕ zero zero");
        assert_eq!(
            ty("ℕ.ap_suc"),
            "(x : ℕ) → (x' : ℕ) → Id ℕ x x' → Id ℕ (suc x) (suc x')"
        );
        assert_eq!(
            ty("List.ap_cons"),
            "(A : Type 0) → (x : A) → (x' : List A) → (x'' : A) → (x3 : List A) → Id A x x'' → Id (List A) x' x3 → Id (List A) (cons x x') (cons x'' x3)"
        );
        // … and transports the constructor side along the earlier equation over a dependent one
        assert_eq!(
            ty("Sg.ap_pair"),
            "(A : Type 0) → (B : A → Type 0) → (a : A) → (x : B a) → (a' : A) → (x' : B a') → (e : Id A a a') → Id (B a) x (tr A a (λ y. B y) a' e x') → Id (Sg A B) (pair a x) (pair a' x')"
        );
        // a field mentioned only under a binder of a later field's type still counts as mentioned:
        // three fields follow it, so its tail moves through the helper `Un.tail_un_0` (the ℕ
        // between them rides in the helper's record) and every later component is a projection
        assert_eq!(
            ty("Un.tail_un_0"),
            "(A : Type 0) → (B : A → Type 0) → (a : A) → (a' : A) → ℕ → (A → B a') → ℕ → Id A a a' → ℕ × (A → B a) × ℕ"
        );
        assert_eq!(
            ty("Un.ap_un"),
            "(A : Type 0) → (B : A → Type 0) → (a : A) → (x : ℕ) → (x' : A → B a) → (x'' : ℕ) → (a' : A) → (x3 : ℕ) → (x4 : A → B a') → (x5 : ℕ) → (e : Id A a a') → Id ℕ x (Un.tail_un_0 A B a a' x3 x4 x5 e).0 → Id (A → B a) x' (Un.tail_un_0 A B a a' x3 x4 x5 e).1 → Id ℕ x'' (Un.tail_un_0 A B a a' x3 x4 x5 e).2 → Id (Un A B) (un a x x' x'') (un a' x3 x4 x5)"
        );
        // two later dependent fields: the tail moves along e₁ through the helper `T3.tail_mk_0`
        // (its binders: the scrutinee side at the dependent position, the constructor side from
        // it on, the equation; its value the Σ of the later fields moved into `B a`, `C a _`),
        // then its last component along e₂ by a bare `Prim.tr` (one field remains) — T3's
        // admission, its diag, is what checks all of it computes
        assert_eq!(
            ty("T3.tail_mk_0"),
            "(A : Type 0) → (B : A → Type 0) → (C : (a : A) → B a → Type 0) → (a : A) → (a' : A) → (b : B a') → C a' b → Id A a a' → (x : B a) × C a x"
        );
        assert_eq!(
            ty("T3.ap_mk"),
            "(A : Type 0) → (B : A → Type 0) → (C : (a : A) → B a → Type 0) → (a : A) → (b : B a) → (x : C a b) → (a' : A) → (b' : B a') → (x' : C a' b') → (e : Id A a a') → (e' : Id (B a) b (T3.tail_mk_0 A B C a a' b' x' e).0) → Id (C a b) x (tr (B a) b (λ y. C a y) (T3.tail_mk_0 A B C a a' b' x' e).0 e' (T3.tail_mk_0 A B C a a' b' x' e).1) → Id (T3 A B C) (mk a b x) (mk a' b' x')"
        );
        // an infinitary recursive field transported; a field strictly below the type's universe
        assert_eq!(
            ty("W.ap_sup"),
            "(A : Type 0) → (B : A → Type 0) → (a : A) → (x : B a → W A B) → (a' : A) → (x' : B a' → W A B) → (e : Id A a a') → Id (B a → W A B) x (tr A a (λ y. B y → W A B) a' e x') → Id (W A B) (sup a x) (sup a' x')"
        );
        assert_eq!(
            ty("Dyn.ap_dyn"),
            "(X : Type ℓ) → (x : X) → (X' : Type ℓ) → (x' : X') → (e : Id (Type ℓ) X X') → Id X x (tr (Type ℓ) X (λ y. y) X' e x') → Id (Dyn {ℓ}) (dyn X x) (dyn X' x')"
        );
        // an operator constructor's congruence is `L.ap_◌∷◌`
        assert_eq!(
            ty("L.ap_◌∷◌"),
            "(x : ℕ) → (x' : L) → (x'' : ℕ) → (x3 : L) → Id ℕ x x'' → Id L x' x3 → Id L (x ∷ x') (x'' ∷ x3)"
        );
        // two level parameters (Id at the field's own universe, padding at the type's); a
        // hypothesis binder (after the recursive field) before a dependent external pair
        assert_eq!(
            ty("Sum.ap_inl"),
            "(A : Type ℓ₁) → (B : Type ℓ₂) → (x : A) → (x' : A) → Id A x x' → Id (Sum A B) (inl x) (inl x')"
        );
        assert_eq!(
            ty("Tr.ap_node"),
            "(A : Type 0) → (B : A → Type 0) → (x : Tr A B) → (a : A) → (x' : B a) → (x'' : Tr A B) → (a' : A) → (x3 : B a') → Id (Tr A B) x x'' → (e : Id A a a') → Id (B a) x' (tr A a (λ y. B y) a' e x3) → Id (Tr A B) (node x a x') (node x'' a' x3)"
        );
        assert!(
            ty("Sum.NoConfusion")
                .starts_with("(A : Type ℓ₁) → (B : Type ℓ₂) → Type (ℓ₁ ⊔ ℓ₂ ⊔ κ) → "),
            "{}",
            ty("Sum.NoConfusion")
        );
        // the prelude's own data types have them too (`Dec`; `Unit` is a record, not data)
        assert_eq!(
            ty("Prim.Dec.no_confusion"),
            "(A : Type ℓ) → (R : Type (ℓ ⊔ κ)) → (s : Dec A) → (t : Dec A) → (e : Id (Dec A) s t) → Prim.Dec.NoConfusion {ℓ, κ} A R s t e"
        );
        // NoConfusion / diag / no_confusion, with the universe padding κ ⊔ ℓ_Y (= κ at ℓ_Y = 0)
        assert_eq!(
            ty("ℕ.NoConfusion"),
            "Type κ → (s : ℕ) → (t : ℕ) → Id ℕ s t → Type κ"
        );
        assert_eq!(
            ty("ℕ.diag"),
            "(R : Type κ) → (s : ℕ) → ℕ.NoConfusion R s s refl"
        );
        assert_eq!(
            ty("ℕ.no_confusion"),
            "(R : Type κ) → (s : ℕ) → (t : ℕ) → (e : Id ℕ s t) → ℕ.NoConfusion R s t e"
        );
        assert_eq!(
            ty("Maybe.NoConfusion"),
            "(A : Type ℓ) → Type (ℓ ⊔ κ) → (s : Maybe A) → (t : Maybe A) → Id (Maybe A) s t → Type (ℓ ⊔ κ)"
        );
        // the diagonal case hands back the field equations and the coherence with ap_c; the rest R
        let nf = c.normal_form("ℕ.NoConfusion").expect("nf");
        assert!(
            nf.contains("zero ↦ λ e''. (Id (Id ℕ zero zero) e'' refl → R) → R"),
            "{nf}"
        );
        assert!(nf.contains("suc x ↦ λ e''. R"), "{nf}");
        assert!(
            nf.contains("((e3 : Id ℕ x x'') → Id {0} (Id ℕ (suc x) (suc x'')) e''"),
            "{nf}"
        );
    });
}

/// A `mutual` signature gets §6.7's four definitions PER SORT (each by that sort's own
/// eliminator, every other sort at the constant `Unit` motive with `tt` methods, as the spec
/// says), so injectivity and disjointness of an `Even`/`Odd` pair's constructors follow and
/// compute like ℕ's; and the course-of-values memo.
#[test]
fn a_mutual_signature_gets_no_confusion_per_sort() {
    let src = format!(
        "{NAT}
mutual
  data Even : Type 0 where
    ezero : Even
    esuc  : Odd → Even
  data Odd : Type 0 where
    osuc : Even → Odd

abbrev esucInj : (m n : Odd) → Id {{0}} Even (esuc m) (esuc n) → Id {{0}} Odd m n
esucInj m n e = Even.no_confusion {{0}} (Id {{0}} Odd m n) (esuc m) (esuc n) e (λ e₁ α. e₁)

abbrev ezeroNotEsuc : (n : Odd) → Id {{0}} Even ezero (esuc n) → (R : Type 0) → R
ezeroNotEsuc n e R = Even.no_confusion {{0}} R ezero (esuc n) e

abbrev osucInj : (m n : Even) → Id {{0}} Odd (osuc m) (osuc n) → Id {{0}} Even m n
osucInj m n e = Odd.no_confusion {{0}} (Id {{0}} Even m n) (osuc m) (osuc n) e (λ e₁ α. e₁)

-- computes on refl
abbrev c : (m : Odd) → Id {{0}} (Id {{0}} Odd m m) (esucInj m m refl) refl
c m = refl

abbrev apO : (x y : Even) → Id {{0}} Even x y → Id {{0}} Odd (osuc x) (osuc y)
apO = Odd.ap_osuc

abbrev d : (k : Even) → Even.NoConfusion {{0}} ℕ k k refl
d k = Even.diag {{0}} ℕ k
"
    );
    with_checked(&src, |c| {
        for n in [
            "Even.NoConfusion",
            "Even.no_confusion",
            "Even.diag",
            "Even.ap_ezero",
            "Even.ap_esuc",
            "Odd.NoConfusion",
            "Odd.no_confusion",
            "Odd.diag",
            "Odd.ap_osuc",
            "Even.Below",
            "Odd.rec_below",
        ] {
            assert!(c.ty(n).is_some(), "{n} not derived");
        }
        // a congruence belongs to its constructor's own sort
        for n in ["Even.ap_osuc", "Odd.ap_esuc"] {
            assert!(c.ty(n).is_none(), "{n} was derived");
        }
        assert_eq!(
            c.ty("Odd.NoConfusion").as_deref(),
            Some("Type κ → (s : Odd) → (t : Odd) → Id Odd s t → Type κ")
        );
    });
    // a mutual pair whose constructors have DEPENDENT fields with two or more fields after them:
    // each sort's own constructors get their tail helpers (keyed, like the congruences, by the
    // constructor's index in the whole signature — `omk` is its third), the congruence states its
    // equations through them, another sort's helper is not the sort's, and an inversion by the
    // clause compiler through each sort's dependent constructor computes
    let src = format!(
        "{NAT}
mutual
  data Ev (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : Type 0 where
    estop : Ev A B C
    emk : (a : A) → (b : B a) → C a b → Od A B C → Ev A B C
  data Od (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : Type 0 where
    omk : Ev A B C → (a : A) → (b : B a) → (c : C a b) → Od A B C

data QO (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : Od A B C → Type 0 where
  qo : (e : Ev A B C) → (a : A) → (b : B a) → (c : C a b) → QO A B C (omk e a b c)

abbrev unqo : {{A : Type 0}} {{B : A → Type 0}} {{C : (a : A) → B a → Type 0}} → (e : Ev A B C) → (a : A) → (b : B a) → (c : C a b) → QO A B C (omk e a b c) → C a b
unqo e a b c (qo e' a' b' c') = c'

data QE (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : Ev A B C → Type 0 where
  qe : (a : A) → (b : B a) → (c : C a b) → (o : Od A B C) → QE A B C (emk a b c o)

abbrev unqe : {{A : Type 0}} {{B : A → Type 0}} {{C : (a : A) → B a → Type 0}} → (a : A) → (b : B a) → (c : C a b) → (o : Od A B C) → QE A B C (emk a b c o) → C a b
unqe a b c o (qe a' b' c' o') = c'

abbrev movedO : (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) (a : A) (b : B a) (c : C a b) → Id {{0}} (B a) (Od.tail_omk_1 A B C a a b c refl).0 b
movedO A B C a b c = refl

abbrev t : ℕ
t = unqo {{A = ℕ}} {{B = λ _. ℕ}} {{C = λ _ _. ℕ}} estop zero zero (suc zero) (qo estop zero zero (suc zero))

abbrev t2 : ℕ
t2 = unqe {{A = ℕ}} {{B = λ _. ℕ}} {{C = λ _ _. ℕ}} zero zero (suc (suc zero)) (omk estop zero zero zero) (qe zero zero (suc (suc zero)) (omk estop zero zero zero))
"
    );
    with_checked(&src, |c| {
        assert_eq!(
            c.ty("Od.tail_omk_1").as_deref(),
            Some(
                "(A : Type 0) → (B : A → Type 0) → (C : (a : A) → B a → Type 0) → (a : A) → (a' : A) → (b : B a') → C a' b → Id A a a' → (x : B a) × C a x"
            )
        );
        let ap = c.ty("Ev.ap_emk").expect("Ev.ap_emk");
        assert!(
            ap.contains("Ev.tail_emk_0") && ap.contains("Ev.tail_emk_1"),
            "{ap}"
        );
        for n in ["Ev.tail_omk_1", "Od.tail_emk_0", "Od.tail_omk_0"] {
            assert!(c.ty(n).is_none(), "{n} was derived");
        }
        assert_eq!(c.normal_form("t").expect("t normalizes"), "suc zero");
        assert_eq!(
            c.normal_form("t2").expect("t2 normalizes"),
            "suc (suc zero)"
        );
    });
}

#[test]
fn what_is_derived_for_indexed_and_higher_types() {
    let src = format!(
        "{NAT}
data Vec (A : Type 0) : ℕ → Type 0 where
  nil  : Vec A zero
  cons : {{n : ℕ}} → A → Vec A n → Vec A (suc n)

data S¹ : Type 0 where
  base : S¹
  loop : (i : 𝕀) → S¹ [ i = 0 ↦ base | i = 1 ↦ base ]
"
    );
    with_checked(&src, |c| {
        assert!(c.ty("ℕ.no_confusion").is_some());
        for n in ["S¹.NoConfusion", "S¹.Below", "Vec.set_by_fields"] {
            assert!(c.ty(n).is_none(), "{n} was derived");
        }
        // (an indexed family gets the course-of-values equipment, its motive over the indices)
        assert_eq!(
            c.ty("Vec.Below").as_deref(),
            Some("(A : Type 0) → ((x : ℕ) → Vec A x → Type κ) → (x : ℕ) → Vec A x → Type κ")
        );
        assert!(c.ty("Vec.below").is_some() && c.ty("Vec.rec_below").is_some());
        // and no confusion between whole pairs of index and value, with the helpers: `cons`'s `n` is a dependent position with two
        // fields after it
        assert_eq!(
            c.ty("Vec.NoConfusion").as_deref(),
            Some(
                "(A : Type 0) → Type κ → (s : (x : ℕ) × Vec A x) → (t : (x : ℕ) × Vec A x) → Id ((x : ℕ) × Vec A x) s t → Type κ"
            )
        );
        assert_eq!(
            c.ty("Vec.ap_nil").as_deref(),
            Some("(A : Type 0) → Id ((x : ℕ) × Vec A x) (zero, nil) (zero, nil)")
        );
        assert_eq!(
            c.ty("Vec.tail_cons_0").as_deref(),
            Some("(A : Type 0) → (n : ℕ) → (n' : ℕ) → A → Vec A n' → Id ℕ n n' → A × Vec A n")
        );
        assert!(c.ty("Vec.diag").is_some() && c.ty("Vec.no_confusion").is_some());
    });
    // naming the two that ask for more of the index type says why there is none
    let src = format!(
        "{NAT}
data Vec (A : Type 0) : ℕ → Type 0 where
  nil  : Vec A zero
  cons : {{n : ℕ}} → A → Vec A n → Vec A (suc n)
abbrev z : Type 1
z = Vec.set_by_fields
"
    );
    antt_terms::with_large_stack(move |_| {
        let c = check_file(&src, antt_terms::StackBudget::UNLIMITED);
        let z = c.decls.iter().find(|d| d.name == "z").expect("z");
        assert_eq!(z.errors[0].kind.name(), "NotYetSupported", "{:?}", z.errors);
        assert!(
            z.errors[0].message.finding().contains("indexed family")
                && z.errors[0]
                    .message
                    .finding()
                    .contains("premise on the index types"),
            "{:?}",
            z.errors
        );
    });
}

/// An indexed family's `Below` by name computes like the unindexed one: the record of the motive
/// at every structural predecessor, the motive taking the predecessor's indices.
#[test]
fn indexed_below_computes() {
    let src = format!(
        "{NAT}
data Vec (A : Type 0) : ℕ → Type 0 where
  nil  : Vec A zero
  cons : {{n : ℕ}} → A → Vec A n → Vec A (suc n)
abbrev v3 : Vec ℕ (suc (suc (suc zero)))
v3 = cons (suc zero) (cons (suc (suc zero)) (cons zero nil))
-- the step F n v H := n: `.1.0` is F at the tail's tail, i.e. its length
abbrev t : ℕ
t = (Vec.below ℕ (λ n v. ℕ) (λ n v H. n) (suc (suc (suc zero))) v3).1.0
"
    );
    let c = crate::session::check_file(&src, antt_terms::StackBudget::UNLIMITED);
    assert!(
        c.accepted(),
        "{:?}",
        c.decls
            .iter()
            .map(|d| (&d.name, &d.errors))
            .collect::<Vec<_>>()
    );
    assert_eq!(c.normal_form("t").ok().as_deref(), Some("suc zero"));
}

/// closed-term building for the tests below: variables by level under `depth` binders
struct K<'t> {
    ts: &'t Terms,
    prim: Prim,
    nat: SortRef,
}
impl K<'_> {
    fn v(&self, depth: u32, lvl: u32) -> TmId {
        self.ts.add(Tm::Var(Ix(depth - 1 - lvl)))
    }
    fn app(&self, f: TmId, xs: &[TmId]) -> TmId {
        xs.iter().fold(f, |f, x| self.ts.add(Tm::App(f, *x)))
    }
    fn l0(&self) -> antt_terms::syntax::LevelArgs {
        self.ts.level_args(&[self.ts.level(Level::constant(0))])
    }
    fn nat(&self) -> TmId {
        self.ts.add(Tm::DataTy(self.nat, self.ts.level_args(&[])))
    }
    fn id(&self, a: TmId, x: TmId, y: TmId) -> TmId {
        let h = self.ts.add(Tm::DataTy(self.prim.id, self.l0()));
        self.app(h, &[a, x, y])
    }
    fn con(&self, c: ConRef, xs: &[TmId]) -> TmId {
        let a = self.ts.args(xs);
        self.ts.add(Tm::Con(c, a))
    }
    fn refl(&self) -> TmId {
        self.con(self.prim.refl, &[])
    }
    fn def(&self, d: DefId, l0: bool) -> TmId {
        let ls = if l0 {
            self.l0()
        } else {
            self.ts.level_args(&[])
        };
        self.ts.add(Tm::Def(d, ls))
    }
    fn pi(&self, n: &str, a: TmId, b: TmId) -> TmId {
        self.ts.add(Tm::Pi(self.ts.name(n), a, b))
    }
    fn lam(&self, n: &str, b: TmId) -> TmId {
        self.ts.add(Tm::Lam(self.ts.name(n), b))
    }
    fn ty0(&self) -> TmId {
        self.ts.add(Tm::Type(self.ts.level(Level::constant(0))))
    }
}

/// The consequences matches §7.7 draws, written against the kernel directly (the way matches §7.7 itself will
/// apply them): injectivity and disjointness of ℕ's constructors from ℕ.no_confusion, and its
/// computation on refl.
#[test]
fn no_confusion_gives_injectivity_and_disjointness_and_computes() {
    with_checked(NAT, |mut c| {
        let prim = c.prim.expect("prelude");
        let kref = |n: &str| {
            c.table
                .rows()
                .map(|(_, g)| g)
                .find(|g| g.name == n)
                .expect(n)
                .kernel
        };
        let KernelRef::Sort(nat) = kref("ℕ") else {
            panic!()
        };
        let KernelRef::Con(suc) = kref("suc") else {
            panic!()
        };
        let KernelRef::Con(zero) = kref("zero") else {
            panic!()
        };
        let noconf = c
            .table
            .derived
            .get(&(nat.data.0, 0))
            .expect("derived for ℕ")
            .no_confusion_fn
            .expect("ℕ is unindexed");
        // sucInj : (m n : ℕ) → Id ℕ (suc m) (suc n) → Id ℕ m n
        //        = λ m n e. ℕ.no_confusion {0} (Id ℕ m n) (suc m) (suc n) e (λ e₁ α. e₁)
        let (ty, body) = {
            let k = K {
                ts: c.globals.terms(),
                prim,
                nat,
            };
            let cod = k.id(k.nat(), k.v(3, 0), k.v(3, 1));
            let e_ty = k.id(k.nat(), k.con(suc, &[k.v(2, 0)]), k.con(suc, &[k.v(2, 1)]));
            let ty = k.pi("m", k.nat(), k.pi("n", k.nat(), k.pi("e", e_ty, cod)));
            let kk = k.lam("e₁", k.lam("α", k.v(5, 3)));
            let r = k.id(k.nat(), k.v(3, 0), k.v(3, 1));
            let b = k.app(
                k.def(noconf, true),
                &[
                    r,
                    k.con(suc, &[k.v(3, 0)]),
                    k.con(suc, &[k.v(3, 1)]),
                    k.v(3, 2),
                    kk,
                ],
            );
            (ty, k.lam("m", k.lam("n", k.lam("e", b))))
        };
        let suc_inj = c
            .globals
            .add_definition("sucInj", &[], ty, body)
            .expect("sucInj: NoConfusion computes on suc/suc");
        // zeroNotSuc : (n : ℕ) → Id ℕ zero (suc n) → (R : Type 0) → R
        //            = λ n e R. ℕ.no_confusion {0} R zero (suc n) e
        let (ty, body) = {
            let k = K {
                ts: c.globals.terms(),
                prim,
                nat,
            };
            let e_ty = k.id(k.nat(), k.con(zero, &[]), k.con(suc, &[k.v(1, 0)]));
            let ty = k.pi("n", k.nat(), k.pi("e", e_ty, k.pi("R", k.ty0(), k.v(3, 2))));
            let b = k.app(
                k.def(noconf, true),
                &[
                    k.v(3, 2),
                    k.con(zero, &[]),
                    k.con(suc, &[k.v(3, 0)]),
                    k.v(3, 1),
                ],
            );
            (ty, k.lam("n", k.lam("e", k.lam("R", b))))
        };
        c.globals
            .add_definition("zeroNotSuc", &[], ty, body)
            .expect("zeroNotSuc: NoConfusion is R off the diagonal");
        // computation: sucInj m m refl ≡ refl, so  refl : Id (Id ℕ m m) (sucInj m m refl) refl
        let (ty, body) = {
            let k = K {
                ts: c.globals.terms(),
                prim,
                nat,
            };
            let inner = k.id(k.nat(), k.v(1, 0), k.v(1, 0));
            let lhs = k.app(k.def(suc_inj, false), &[k.v(1, 0), k.v(1, 0), k.refl()]);
            (
                k.pi("m", k.nat(), k.id(inner, lhs, k.refl())),
                k.lam("m", k.refl()),
            )
        };
        c.globals
            .add_definition("sucInjComputes", &[], ty, body)
            .expect("sucInj m m refl ≡ refl by computation");
    });
}

/// A constructor's congruence costs the square of its field count — one goal-sized `J` motive
/// per field — and no more.
/// The ratio of processor times is a loose guard against the generator regressing (its time is in no step count).
#[test]
fn wide_constructors_cost_the_square_of_their_fields() {
    fn decl(n: usize) -> String {
        format!("{NAT}data D : Type 0 where\n  c : {}D\n", "ℕ → ".repeat(n))
    }
    fn run(n: usize) -> std::time::Duration {
        antt_terms::with_large_stack(move |_| {
            let started = super::OnCpu::start();
            let c = check_within(&decl(n), None);
            let took = started.elapsed();
            assert!(c.accepted(), "{n} fields: {:?}", c.decls);
            took
        })
    }
    let (n, large_n) = (100, 400);
    let small_t = (0..3).map(|_| run(n)).min().expect("runs");
    let large_t = (0..3).map(|_| run(large_n)).min().expect("runs");
    assert!(
        large_t < small_t * 40,
        "[needs a calm machine] {n} fields took {small_t:?} but {large_n} took {large_t:?} — more than 40×"
    );
    // and past the step limit the declaration is REFUSED at its congruence, type and constructor admitted
    let refused = |max_steps: u64, n: usize, at_most: usize| {
        antt_terms::with_large_stack(move |_| {
            let src = format!("{}abbrev x : D → D\nx y = y\n", decl(n));
            let c = check_within(&src, Some(max_steps));
            let d = c.decls.iter().find(|d| d.name == "D").expect("D");
            assert_eq!(d.status, crate::session::Status::Rejected, "{d:?}");
            assert_eq!(d.errors.len(), 1, "{:?}", d.errors);
            assert_eq!(d.errors[0].kind.name(), "ResourceLimit");
            assert_eq!(d.errors[0].limit, Some(crate::elab::error::Limit::Steps));
            assert!(
                d.errors[0].message.finding().contains("`D.ap_c`"),
                "{}",
                d.errors[0].message.finding()
            );
            let x = c.decls.iter().find(|d| d.name == "x").expect("x");
            assert_eq!(x.status, crate::session::Status::Admitted, "{x:?}");
            // and what the arena holds afterward: the prelude, the declaration, its constructors
            // and `x`; and, where the KERNEL refused the congruence, the one copy of its fifty
            // thousand nodes that was submitted, which stays as any refused candidate's does. What
            // the generator built and did not submit went with the arena's scratch region.
            assert!(
                c.globals.terms().len() < at_most,
                "{} nodes are left in the arena (the refused congruence's term alone is ≈50,000)",
                c.globals.terms().len()
            );
            d.errors[0].message.finding()
        })
    };
    let whole = check_within(&decl(200), None)
        .decls
        .last()
        .expect("D")
        .steps;
    let said = refused(whole.generated.min(whole.elaboration) / 2, 200, 90_000);
    assert!(said.contains("steps"), "{said}");
}

/// What is derived for 2,000 constructors fits the default limit.
#[test]
fn many_constructors_fit_the_default_limit() {
    let cons: String = (0..2_000)
        .map(|k| format!("  c{k} : ℕ → D → D\n"))
        .collect();
    with_checked(&format!("{NAT}data D : Type 0 where\n{cons}"), |_| ());
}

/// The kernel's steps for a recursive function with a clause for each constructor grow as their number does.
#[test]
fn a_recursion_over_many_constructors_costs_their_number() {
    fn checked(n: usize) -> u64 {
        let cons: String = (0..n).map(|k| format!("  c{k} : D → D\n")).collect();
        let clauses: String = (0..n).map(|k| format!("f (c{k} x) = f x\n")).collect();
        let src = format!(
            "{NAT}data D : Type 0 where\n  nil : D\n{cons}\nf : D → ℕ\nf nil = zero\n{clauses}"
        );
        antt_terms::with_large_stack(move |_| {
            let c = check_file(&src, antt_terms::StackBudget::UNLIMITED);
            assert!(c.accepted(), "{n} constructors: {:?}", c.decls);
            let f = c.decls.iter().find(|d| d.name == "f").expect("f");
            f.steps.kernel
        })
    }
    let (small, large) = (checked(100), checked(400));
    assert!(large < small * 5, "{small} steps at 100, {large} at 400");
}

/// The steps of a proof that unfolds `NoConfusion` grow far more slowly than the number of constructors.
#[test]
fn a_use_of_no_confusion_costs_little_more_at_a_wide_type() {
    fn checked(n: usize) -> u64 {
        let cons: String = (0..n).map(|k| format!("  c{k} : ℕ → D\n")).collect();
        let src = format!(
            "{NAT}data D : Type 0 where
{cons}
inj : (a b : ℕ) → Id D (c0 a) (c0 b) → Id ℕ a b
inj a b refl = refl
"
        );
        antt_terms::with_large_stack(move |_| {
            let c = check_file(&src, antt_terms::StackBudget::UNLIMITED);
            assert!(c.accepted(), "{n} constructors: {:?}", c.decls);
            let inj = c.decls.iter().find(|d| d.name == "inj").expect("inj");
            inj.steps.kernel
        })
    }
    let (narrow, wide) = (checked(2), checked(256));
    assert!(
        wide < narrow + 128,
        "{narrow} kernel steps at 2 constructors, {wide} at 256"
    );
}

/// `NoConfusion` converts, at variables, with the definition that has a case for each pair of constructors.
#[test]
fn no_confusion_converts_with_a_case_for_each_pair() {
    for n in 0..=7 {
        let con = |k, fields| format!("c{k}{}", if k == 0 { "" } else { fields });
        let case = |j, k| match j == k {
            true if j == 0 => "(Id (Id (D A) c0 c0) e refl → R) → R".to_string(),
            true => format!(
                "((p : Id A a b) (q : Id (D A) x y) → Id (Id (D A) (c{j} a x) (c{j} b y)) e (D.ap_c{j} A a x b y p q) → R) → R"
            ),
            false => "R".to_string(),
        };
        let cases = |of: &dyn Fn(usize) -> String| (0..n).map(of).collect::<Vec<_>>().join(" | ");
        let outer = cases(&|j| {
            let s = con(j, " a x");
            let inner = cases(&|k| format!("{} ↦ λ e. {}", con(k, " b y"), case(j, k)));
            format!("{s} ↦ λ t. elim t as (λ t'. Id (D A) ({s}) t' → Type 0) [ {inner} ]")
        });
        let cons: String = (0..n)
            .map(|k| format!("  c{k} : {}D A\n", if k == 0 { "" } else { "A → D A → " }))
            .collect();
        let src = format!(
            "data D (A : Type 0) : Type 0 where
{cons}
abbrev Pairs : (A R : Type 0) (s t : D A) → Id (D A) s t → Type 0
Pairs A R s = elim s as (λ s'. (t : D A) → Id (D A) s' t → Type 0) [ {outer} ]

same : (A R : Type 0) (s t : D A) (e : Id (D A) s t) → Id (Type 0) (D.NoConfusion {{0}} A R s t e) (Pairs A R s t e)
same A R s t e = refl
"
        );
        with_checked(&src, |_| ());
    }
}

/// An implicit argument that only a stuck `NoConfusion` names is determined by it.
#[test]
fn an_implicit_argument_is_determined_through_a_stuck_no_confusion() {
    let src = format!(
        "{NAT}
f : {{R : Type 0}} → ((s t : ℕ) (e : Id ℕ s t) → ℕ.NoConfusion {{0}} R s t e) → ℕ
f k = zero

g : ℕ
g = f (ℕ.no_confusion ℕ)
"
    );
    with_checked(&src, |_| ());
}

/// A derived definition whose terms do not fit the session's term arena is its declaration's refusal,
/// in the arena's words, and the file goes on. The error names the arena as the limit that was met,
/// as a kernel task's would, so the file's verdict is that the run had too little memory and not
/// that the text is at fault. The congruence of a constructor with 300 fields does not fit the
/// arena of 65,536 nodes that the test sets, and the generator builds it in no kernel task.
#[test]
fn a_derived_definition_too_large_for_the_arena_is_its_declarations_refusal() {
    let src = format!(
        "{NAT}data D : Type 0 where\n  c : {}D\n\nabbrev x : D → D\nx y = y\n",
        "ℕ → ".repeat(300)
    );
    antt_terms::with_large_stack(move |_| {
        let c = crate::session::check_file_with(
            &src,
            crate::session::CheckOptions::under(
                antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED)
                    .with_arena(antt_terms::syntax::ArenaCapacity::with_nodes(1 << 16)),
            ),
        );
        let d = c.decls.iter().find(|d| d.name == "D").expect("D");
        assert_eq!(d.status, crate::session::Status::Rejected, "{d:?}");
        assert_eq!(d.errors.len(), 1, "{:?}", d.errors);
        assert_eq!(d.errors[0].kind.name(), "ResourceLimit");
        assert_eq!(d.errors[0].limit, Some(crate::elab::error::Limit::Arena));
        let said = d.errors[0].message.finding();
        assert!(
            said.contains("`D.ap_c`") && said.contains("term arena is full"),
            "{said}"
        );
        let x = c.decls.iter().find(|d| d.name == "x").expect("x");
        assert_eq!(x.status, crate::session::Status::Admitted, "{x:?}");
        assert_eq!(c.verdict(), crate::session::Verdict::OutOfMemory);
    });
}

/// An indexed family is not refused for the size of its no confusion: where that meets a limit, the family stands with the
/// course-of-values equipment, and naming what is missing says so. The constructor is that of the test above, and `Below` fits.
#[test]
fn no_confusion_too_large_for_the_arena_leaves_an_indexed_family_as_it_was() {
    let src = format!(
        "{NAT}data D : ℕ → Type 0 where\n  c : {}D zero\n\nabbrev x : D zero → D zero\nx y = y\n\nabbrev z : Type 1\nz = D.no_confusion\n",
        "ℕ → ".repeat(300)
    );
    antt_terms::with_large_stack(move |_| {
        let c = crate::session::check_file_with(
            &src,
            crate::session::CheckOptions::under(
                antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED)
                    .with_arena(antt_terms::syntax::ArenaCapacity::with_nodes(1 << 16)),
            ),
        );
        for name in ["D", "x"] {
            let d = c.decls.iter().find(|d| d.name == name).expect(name);
            assert_eq!(d.status, crate::session::Status::Admitted, "{d:?}");
        }
        let derived = |n: &str| c.ty(n).is_some();
        assert!(derived("D.Below") && derived("D.rec_below"));
        for n in ["D.ap_c", "D.NoConfusion", "D.diag", "D.no_confusion"] {
            assert!(!derived(n), "{n}");
        }
        let z = c.decls.iter().find(|d| d.name == "z").expect("z");
        assert_eq!(z.errors[0].kind.name(), "NotYetSupported", "{:?}", z.errors);
    });
}

/// In a `mutual` block it is there for every sort or for none: what was made for the first sort goes again when the second one's
/// meets the limit, of steps here. With more room there is all of it.
#[test]
fn no_confusion_of_a_block_with_an_index_is_made_whole_or_not_at_all() {
    let src = format!(
        "{NAT}mutual\n  data Few : ℕ → Type 0 where\n    few : (n : ℕ) → Few n\n  data Many : ℕ → Type 0 where\n    many : {}Many zero\n\nabbrev x : Few zero → Few zero\nx y = y\n",
        "ℕ → ".repeat(60)
    );
    antt_terms::with_large_stack(move |_| {
        // (each name, and whether the definition is there)
        let there = |steps: Option<u64>| {
            let c = check_within(&src, steps);
            c.accepted().then(|| {
                // (a row names no definition that was withdrawn)
                for name in ["Few", "Many"] {
                    let there = c.ty(&format!("{name}.no_confusion")).is_some();
                    let row = derived_row(&c, name);
                    let named = [row.no_confusion, row.diag, row.no_confusion_fn];
                    assert_eq!(named.map(|it| it.is_some()), [there; 3], "{name}: {row:?}");
                    assert_eq!(row.ap.len(), usize::from(there), "{name}: {row:?}");
                    assert_eq!(row.tails.len(), row.ap.len(), "{name}: {row:?}");
                }
                [
                    "Few.ap_few",
                    "Few.no_confusion",
                    "Many.ap_many",
                    "Many.NoConfusion",
                    "Many.no_confusion",
                ]
                .map(|n| c.ty(n).is_some())
            })
        };
        assert_eq!(there(None), Some([true; 5]));
        let ladder = (0..14).map(|k| there(Some(1_000 << k)));
        let accepted: Vec<_> = ladder.skip_while(|it| it.is_none()).collect();
        for it in &accepted {
            assert!(
                [[false; 5], [true; 5]].map(Some).contains(it),
                "{accepted:?}"
            );
        }
        assert_eq!(accepted.first(), Some(&Some([false; 5])), "{accepted:?}");
        assert_eq!(accepted.last(), Some(&Some([true; 5])), "{accepted:?}");
    });
}

/// Which fields a constructor's later fields depend on is decided by conversion. `F n`, which computes to `ℕ`, mentions `n` and
/// does not depend on it, so `T.ap_mk` and `T.NoConfusion` have the normal forms that they have with `ℕ` written there.
#[test]
fn the_shape_of_a_derived_definition_does_not_turn_on_how_a_field_type_is_spelled() {
    let with_field_type = |ty: &str| {
        format!(
            "{NAT}abbrev F : ℕ → Type 0\nF n = ℕ\ndata T : Type 0 where\n  mk : (n : ℕ) → {ty} → ℕ → T\n"
        )
    };
    let forms = |src: String| {
        antt_terms::with_large_stack(move |_| {
            let c = check_file(&src, antt_terms::StackBudget::UNLIMITED);
            assert!(c.accepted(), "{:?}", c.decls);
            ["T.ap_mk", "T.NoConfusion"].map(|name| c.normal_form(name).expect(name))
        })
    };
    let plain = forms(with_field_type("ℕ"));
    assert!(!plain[0].contains("tail_mk"), "{}", plain[0]);
    assert_eq!(plain, forms(with_field_type("F n")));
}

/// A limit that stops the comparisons is the data declaration's refusal, which names the two fields of the one under way. The answer does not
/// fall back to the type as written: at no limit are the definitions derived by another rule. A name for the type that does not unfold is a way
/// round.
#[test]
#[ignore = "a minute or more: devloop.sh runs it without --landing"]
fn a_limit_met_while_deciding_what_a_field_depends_on_names_the_two_fields() {
    let src = |mark: &str| {
        format!(
            "{NAT}data P : ℕ → Type 0 where\n  p : (n : ℕ) → P n\n\
             abbrev add : ℕ → ℕ → ℕ\nadd zero n = n\nadd (suc m) n = suc (add m n)\n\
             abbrev dbl : ℕ → ℕ\ndbl zero = zero\ndbl (suc n) = suc (suc (dbl n))\n\
             abbrev big : ℕ\nbig = dbl (dbl (dbl (dbl (dbl (dbl (dbl (dbl (dbl (dbl (dbl (suc zero)))))))))))\n\
             {mark}Q : ℕ → Type 0\nQ n = P (add big n)\n\
             data D : Type 0 where\n  c : (n : ℕ) → Q n → D\n"
        )
    };
    let d_under = |src: String, max_steps: u64| {
        antt_terms::with_large_stack(move |_| {
            let c = crate::session::check_file_with(
                &src,
                crate::session::CheckOptions::under(
                    antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED)
                        .with_max_steps(max_steps),
                ),
            );
            let d = c.decls.iter().find(|d| d.name == "D").expect("D");
            (
                d.status,
                d.errors
                    .first()
                    .map(|e| e.message.finding())
                    .unwrap_or_default(),
            )
        })
    };
    let (status, said) = d_under(src("abbrev "), 3_000);
    assert_eq!(status, crate::session::Status::Rejected, "{said}");
    assert!(
        said.contains("whether the type of field 2 of constructor `c` depends on field 1 (`n`)"),
        "{said}"
    );
    assert_eq!(
        d_under(src("abbrev "), 10_000_000).0,
        crate::session::Status::Admitted
    );
    assert_eq!(d_under(src(""), 3_000).0, crate::session::Status::Admitted);
    // Every constructor's field levels are read before any comparison. So with a second constructor after the costly one, a limit that
    // stops the task that decides what depends on what stops it among the comparisons, and the refusal names one, whatever the limit.
    let two = src("abbrev ").replace(
        "  c : (n : ℕ) → Q n → D\n",
        "  c : (n : ℕ) → Q n → D\n  c2 : (a b e : ℕ) → P a → P b → P e → P (add a (add b e)) → D\n",
    );
    assert_ne!(two, src("abbrev "));
    let stopped_here: Vec<(u64, String)> = (500..6_000)
        .step_by(47)
        .map(|max_steps| (max_steps, d_under(two.clone(), max_steps).1))
        .filter(|(_, said)| said.contains("were refused before any was built"))
        .collect();
    assert!(!stopped_here.is_empty(), "no sampled limit stops that task");
    for (max_steps, said) in &stopped_here {
        assert!(
            said.contains("the comparison under way asked"),
            "{max_steps}: {said}"
        );
    }
}

/// One declaration whose terms do not fit the session's term arena is refused alone. The copy out of
/// the task's scratch region (`crate::evacuate`) asks for the room before it writes anything, so the
/// final tables are left as they were and the declarations that follow are admitted.
#[test]
fn a_declaration_too_large_for_the_arena_leaves_the_room_to_those_after_it() {
    /// (no two of its parts are alike, which would be one node)
    fn nest(head: &str, leaf: &str, depth: usize) -> String {
        format!(
            "{}{leaf}{}",
            format!("({head} ").repeat(depth),
            format!(" {leaf})").repeat(depth)
        )
    }
    /// Each declaration's name, status and first message; the final tables' lengths at the end.
    type Outcome = (Vec<(String, crate::session::Status, String)>, [usize; 4]);
    fn check(big: &str) -> Outcome {
        let src = format!(
            "{NAT}data T : Type 0 where\n  leaf : T\n  node : T → T → T\n\n\
             abbrev g : ℕ → ℕ → ℕ\ng a b = a\n\n{big}abbrev s : ℕ\ns = g (suc zero) zero\n\nabbrev t : T\nt = node leaf leaf\n"
        );
        antt_terms::with_large_stack(move |_| {
            let c = crate::session::check_file_with(
                &src,
                crate::session::CheckOptions::under(
                    // 65,536 nodes, and 8,192 entries in each table of runs (`with_nodes` alone would give 65,536, and a tree cannot fill those before the nodes)
                    antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED).with_arena(
                        antt_terms::syntax::ArenaCapacity {
                            runs: 1 << 13,
                            ..antt_terms::syntax::ArenaCapacity::with_nodes(1 << 16)
                        },
                    ),
                ),
            );
            let decls = (c.decls.iter())
                .map(|d| {
                    let said = d.errors.first().map(|e| e.message.finding());
                    (d.name.clone(), d.status, said.unwrap_or_default())
                })
                .collect();
            (decls, c.globals.terms().final_lengths())
        })
    }
    let (without, left_without) = check("");
    assert!(
        (without.iter()).all(|d| d.1 == crate::session::Status::Admitted),
        "{without:?}"
    );
    for (big, table) in [
        // 66,000 nodes and no entry of a run
        (
            format!("abbrev big : ℕ\nbig = {}\n\n", nest("g", "zero", 33_000)),
            "table of term nodes",
        ),
        // 4,100 nodes and 8,200 arguments
        (
            format!("abbrev big : T\nbig = {}\n\n", nest("node", "leaf", 4_100)),
            "table of arguments",
        ),
    ] {
        let (with, left_with) = check(&big);
        for (name, status, said) in &with {
            if name == "big" {
                assert_eq!(*status, crate::session::Status::Rejected, "{said}");
                assert!(
                    said.contains("term arena is full") && said.contains(table),
                    "{said}"
                );
            } else {
                assert_eq!(*status, crate::session::Status::Admitted, "{name}: {said}");
            }
        }
        assert_eq!(with.len(), without.len() + 1);
        assert_eq!(
            left_with, left_without,
            "the refused declaration left something in the final tables ({table})"
        );
    }
}

/// §6.7's course-of-values equipment (GMM §4.2): `Y.Below` is the memo type — at `c z̄` the record
/// of `P y` and `Y.Below P y` per recursive field `y` (flat across one constructor's fields,
/// nested along the recursion; `Unit` at a constructor without recursive fields; an infinitary
/// field's components under its binders), `Y.below` builds it from a step function and `Y.rec_below`
/// recurses through it; all three take the declaration's level parameters and the motive's κ, then
/// its parameters, and the memo type lands in `Type (κ ⊔ ℓ_Y)`.
#[test]
fn below_is_the_course_of_values_memo() {
    let src = format!(
        "{NAT}
data List {{ℓ}} (A : Type ℓ) : Type ℓ where
  nil  : List A
  cons : A → List A → List A

data W (A : Type 0) (B : A → Type 0) : Type 0 where
  sup : (a : A) → (B a → W A B) → W A B

data Tree : Type 0 where
  leaf : Tree
  node : Tree → ℕ → Tree → Tree

abbrev two : ℕ
two = suc (suc zero)

-- the memo type unfolds along the recursion: P at one, then the memo at one
abbrev M : (ℕ → Type 0) → Type 0
M P = ℕ.Below {{0}} P two

abbrev atTwo : (P : ℕ → Type 0) → P (suc zero) → P zero → M P
atTwo P p1 p0 = (p1 , (p0 , tt))

abbrev atZero : (P : ℕ → Type 0) → ℕ.Below {{0}} P zero
atZero P = tt

-- two recursive fields: four components, the non-recursive field contributes nothing
abbrev treeMemo : (P : Tree → Type 0) (l r : Tree) → P l → Tree.Below {{0}} P l → P r → Tree.Below {{0}} P r → Tree.Below {{0}} P (node l zero r)
treeMemo P l r pl bl pr br = (pl , bl , pr , br)

-- an infinitary field: both components under its binder
abbrev wMemo : (A : Type 0) (B : A → Type 0) (P : W A B → Type 0) (a : A) (f : B a → W A B) → ((b : B a) → P (f b)) → ((b : B a) → W.Below {{0}} A B P (f b)) → W.Below {{0}} A B P (sup a f)
wMemo A B P a f h t = (h , t)

-- the levels: κ ⊔ ℓ_Y does not collapse (List at ℓ = 1, motive into Type 0: the memo is in Type 1)
abbrev LB : (A : Type 1) → (List A → Type 0) → List A → Type 1
LB A = List.Below {{1, 0}} A

-- below's head component at suc n is the recursion at n; rec is the step at the value and its memo
abbrev belowHead : (n : ℕ) → Id {{0}} ℕ (ℕ.below {{0}} (λ _. ℕ) (λ m _. m) (suc n)).0 n
belowHead n = refl

abbrev double : ℕ → ℕ
double = ℕ.rec_below {{0}} (λ _. ℕ) (elim [ zero ↦ λ _. zero | suc k ↦ λ b. suc (suc b.0) ])

abbrev four : ℕ
four = double two
"
    );
    with_checked(&src, |c| {
        assert_eq!(
            c.normal_form("four").expect("four"),
            "suc (suc (suc (suc zero)))"
        );
        // the three definitions exist for every qualifying type here, in the table by id
        for ty in ["ℕ", "List", "W", "Tree"] {
            let g = c
                .table
                .rows()
                .map(|(_, g)| g)
                .find(|g| g.name == ty)
                .unwrap_or_else(|| panic!("{ty}"));
            let KernelRef::Sort(s) = g.kernel else {
                panic!("{ty}")
            };
            let dv = c
                .table
                .derived
                .get(&(s.data.0, s.sort))
                .unwrap_or_else(|| panic!("{ty} derived"));
            for id in [dv.below_ty, dv.below, dv.rec] {
                assert!(id.is_some(), "{ty}");
            }
        }
    });
}

/// A constructor whose fields form a DEPENDENCY CHAIN (each type depends on the previous field) once
/// cost a product over the chain: matches §7's telescopic equality wrote every transported tail out,
/// each mentioning the previous once per remaining field, and eight such fields were refused at
/// the default step limit. Stated through the tail helpers
/// the chain is polynomial: eight fields are a few tens of thousands of steps,
/// and doubling the chain multiplies the cost by a bounded factor, not by a factorial.
#[test]
fn a_dependent_field_chain_is_polynomial_not_a_product() {
    fn decl(n: usize) -> String {
        // `out x` is stuck on the variable `x`, so every field's type depends on the field before it. (A chain
        // `(x{k} : F x{k-1})` with `abbrev F x = ℕ` only mentions it: such fields are independent.)
        let mut s = format!(
            "{NAT}data El (a : ℕ) : Type 0 where\n  el : El a\n\nabbrev out : {{a : ℕ}} → El a → ℕ\nout el = zero\n\n\
             data D : Type 0 where\n  c : (x0 : ℕ) → (x1 : El x0) →"
        );
        for k in 2..n {
            s.push_str(&format!(" (x{k} : El (out x{})) →", k - 1));
        }
        s.push_str(" D\n");
        s
    }
    fn generated(n: usize) -> u64 {
        antt_terms::with_large_stack(move |_| {
            let c = check_file(&decl(n), antt_terms::StackBudget::UNLIMITED);
            assert!(c.accepted(), "{n} chained fields: {:?}", c.decls);
            c.decls
                .iter()
                .find(|d| d.name == "D")
                .expect("D")
                .steps
                .generated
        })
    }
    let (eight, sixteen) = (generated(8), generated(16));
    assert!(eight < 200_000, "8 chained fields generated {eight} steps");
    // at a small limit a generated definition is refused (named, a resource limit), the type and constructor admitted (the one
    // copy of it that was submitted stays in the arena, as a refused congruence's does; it is small,
    // so the bound below is a sanity check)
    antt_terms::with_large_stack(move |_| {
        let names_one = |c: &Checked| {
            let first = c.decls.last().and_then(|d| d.errors.first());
            first.is_some_and(|e| {
                e.message
                    .finding()
                    .contains("generated from this declaration was refused")
            })
        };
        let limits = std::iter::successors(Some(sixteen), |it| Some(it * 4 / 5)).take(40);
        let c = (limits.map(|it| check_within(&decl(16), Some(it)))).find(names_one);
        let c = c.expect("at some limit one is refused");
        let d = c.decls.iter().find(|d| d.name == "D").expect("D");
        assert_eq!(d.errors[0].kind.name(), "ResourceLimit", "{:?}", d.errors);
        assert!(
            d.errors[0].message.finding().contains("steps"),
            "{}",
            d.errors[0].message.finding()
        );
        assert!(
            c.globals.terms().len() < 40_000,
            "{} nodes are left in the arena",
            c.globals.terms().len()
        );
    });
    // measured: 113,918 → 1,772,109, 15.6 times, the growth of the field types with their
    // place in the chain included (the chain that only mentioned: 65 k → 707 k); a product would be tens of thousands of times
    assert!(
        sixteen < eight * 24,
        "8 chained fields generated {eight} steps but 16 generated {sixteen} — more than 24×"
    );
}

/// matches §7.7's injectivity step at a constructor with DEPENDENT fields, end to end through the clause
/// compiler: the continuation handed to `Y.no_confusion` binds the field equations at the types the
/// tail helpers state, `J'` on the coherence rewrites through `Y.ap_c`, and the match computes —
/// the consumer of the derived definitions' shape, which no other test drives past a plain Σ.
#[test]
fn injectivity_at_a_dependent_constructor_elaborates_and_computes() {
    let src = format!(
        "{NAT}
data Vec (A : Type 0) : ℕ → Type 0 where
  nil : Vec A zero
  cons : {{n : ℕ}} → A → Vec A n → Vec A (suc n)

data Sg (A : Type 0) : Type 0 where
  sg : (n : ℕ) → Vec A n → Sg A

data P (A : Type 0) : Sg A → Type 0 where
  p : (n : ℕ) → (v : Vec A n) → P A (sg n v)

abbrev unp : {{A : Type 0}} → (n : ℕ) → (v : Vec A n) → P A (sg n v) → Vec A n
unp n v (p m w) = w

data T3 (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : Type 0 where
  mk : (a : A) → (b : B a) → C a b → T3 A B C

data Q (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : T3 A B C → Type 0 where
  q : (a : A) → (b : B a) → (c : C a b) → Q A B C (mk a b c)

abbrev unq : {{A : Type 0}} {{B : A → Type 0}} {{C : (a : A) → B a → Type 0}} → (a : A) → (b : B a) → (c : C a b) → Q A B C (mk a b c) → C a b
unq a b c (q a' b' c') = c'

abbrev t : ℕ
t = unq {{A = ℕ}} {{B = λ _. ℕ}} {{C = λ _ _. ℕ}} zero zero (suc zero) (q zero zero (suc zero))
"
    );
    with_checked(&src, |c| {
        assert_eq!(c.normal_form("t").expect("t normalizes"), "suc zero");
    });
}

/// The same consequences written in the surface language, where the derived definitions are
/// referable as `Y.no_confusion` etc. (read-only, like a record's projection functions).
#[test]
fn derived_names_are_referable() {
    let src = format!(
        "{NAT}
abbrev sucInj : (m n : ℕ) → Id {{0}} ℕ (suc m) (suc n) → Id {{0}} ℕ m n
sucInj m n e = ℕ.no_confusion {{0}} (Id {{0}} ℕ m n) (suc m) (suc n) e (λ e₁ α. e₁)

abbrev zeroNotSuc : (n : ℕ) → Id {{0}} ℕ zero (suc n) → (R : Type 0) → R
zeroNotSuc n e R = ℕ.no_confusion {{0}} R zero (suc n) e

-- computes on refl
abbrev c : (m : ℕ) → Id {{0}} (Id {{0}} ℕ m m) (sucInj m m refl) refl
c m = refl

abbrev apS : (x y : ℕ) → Id {{0}} ℕ x y → Id {{0}} ℕ (suc x) (suc y)
apS = ℕ.ap_suc

abbrev d : (k : ℕ) → ℕ.NoConfusion {{0}} ℕ k k refl
d k = ℕ.diag {{0}} ℕ k

abbrev u : (R : Type 0) → Dec.NoConfusion {{0, 0}} ℕ R (yes zero) (yes zero) refl
u R = Dec.diag {{0, 0}} ℕ R (yes zero)

infixr 5 ◌∷◌
data L : Type 0 where
  nl : L
  ◌∷◌ : ℕ → L → L
abbrev consCong : (x y : ℕ) → (l : L) → Id {{0}} ℕ x y → Id {{0}} L (x ∷ l) (y ∷ l)
consCong x y l e = L.ap_◌∷◌ x l y l e refl

-- a tail helper by name: its application is what the equation types past a dependent field say
data T3 (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) : Type 0 where
  mk : (a : A) → (b : B a) → C a b → T3 A B C
abbrev moved : (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) (a a' : A) (b' : B a') (c' : C a' b') (e : Id {{0}} A a a') → B a
moved A B C a a' b' c' e = (T3.tail_mk_0 A B C a a' b' c' e).0
-- and it computes on refl to the constructor side's own component
abbrev movedRefl : (A : Type 0) (B : A → Type 0) (C : (a : A) → B a → Type 0) (a : A) (b : B a) (c : C a b) → Id {{0}} (B a) (moved A B C a a b c refl) b
movedRefl A B C a b c = refl
"
    );
    with_checked(&src, |_| {});
    // a position that is not a dependent one with two or more fields after it has no helper
    antt_terms::with_large_stack(move |_| {
        let c = check_file(
            &format!(
                "{NAT}data Sg (A : Type 0) (B : A → Type 0) : Type 0 where
  pair : (a : A) → B a → Sg A B
abbrev z : Type 1
z = Sg.tail_pair_0
"
            ),
            antt_terms::StackBudget::UNLIMITED,
        );
        let z = c.decls.iter().find(|d| d.name == "z").expect("z");
        assert_eq!(z.errors[0].kind.name(), "Scope", "{:?}", z.errors);
        assert!(
            z.errors[0].message.finding().contains("tail helper"),
            "{:?}",
            z.errors
        );
    });
    // what is not there says so
    let src = format!(
        "{NAT}
data Vec (A : Type 0) : ℕ → Type 0 where
  nil  : Vec A zero
  cons : {{n : ℕ}} → A → Vec A n → Vec A (suc n)
abbrev x : Type 1
x = Vec.set_by_fields
"
    );
    antt_terms::with_large_stack(move |_| {
        let c = check_file(&src, antt_terms::StackBudget::UNLIMITED);
        let x = c.decls.iter().find(|d| d.name == "x").expect("x");
        assert_eq!(x.errors[0].kind.name(), "NotYetSupported", "{:?}", x.errors);
        let c = check_file(
            &format!(
                "{NAT}abbrev y : ℕ
y = ℕ.nope
"
            ),
            antt_terms::StackBudget::UNLIMITED,
        );
        let y = c.decls.iter().find(|d| d.name == "y").expect("y");
        assert_eq!(y.errors[0].kind.name(), "Scope", "{:?}", y.errors);
    });
}

/// No two loaded items hold one root, one node directly under a binder or one field's type, and a declaration's nodes are its own. So too of items that were made together,
/// but for a sealed constant and the item that holds its body.
fn each_item_has_its_own_nodes(globals: &antt_terms::Globals) {
    let (ts, mut held, mut own) = (globals.terms(), crate::hash::Map::new(), Vec::new());
    let mut item = |name: &std::sync::Arc<str>, roots: Vec<TmId>, declared: bool| {
        own.extend(roots.iter().map(|root| (*root, name.clone())));
        ts.for_each_reachable(&roots, |t, node| {
            let is_own = |it: &(TmId, u32)| it.1 > 0 || declared || matches!(node, Tm::RecTy(_));
            let under = ts.children_under(t).into_iter().filter(is_own);
            own.extend(under.map(|it| (it.0, name.clone())));
            held.entry(t).or_insert(Vec::new()).push(name.clone());
        });
    };
    for d in globals.defs().iter().flatten() {
        let holder = globals.lookup(&Made::Unfolding.below(&d.name));
        let one = holder.and_then(|it| globals.def(it)).unwrap_or(d);
        let terms = [Some(d.ty), d.body.term()].into_iter().flatten();
        item(&one.name, terms.collect(), false);
    }
    for d in globals.datas().iter().flatten() {
        let types = (d.sorts.iter().map(|s| s.elim_ty)).chain(d.cons.iter().map(|c| c.ctor_ty));
        item(&d.sorts[0].name, types.collect(), true);
    }
    for r in globals.records().iter().flatten() {
        let fields = (0..r.fields.len()).map(|k| ts.field(r.fields, k).1);
        item(&r.name, fields.chain([r.formation_ty]).collect(), true);
    }
    for (node, name) in own {
        assert!(
            held[&node].iter().all(|it| *it == name),
            "{:?}",
            held[&node]
        );
    }
}

#[test]
fn the_items_of_the_fixtures_have_their_own_nodes() {
    use crate::session::{CheckOptions, MemoryModules, check_modules};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/surface");
    let folders = std::fs::read_dir(root.join("accept")).expect("the fixtures");
    let check = |folder: std::fs::DirEntry| {
        let files = std::fs::read_dir(folder.path()).into_iter().flatten();
        let texts = files.flat_map(|it| std::fs::read_to_string(it.expect("a file").path()));
        let named = |(k, text)| (format!("lib.M{k}"), text);
        let texts: Vec<(String, String)> = texts.enumerate().map(named).collect();
        antt_terms::with_large_stack(move |stack| {
            let roots: Vec<String> = texts.iter().map(|it| it.0.clone()).collect();
            let opts = CheckOptions {
                allow_holes: true,
                ..CheckOptions::on(stack)
            };
            let mut modules = MemoryModules(texts.into_iter().collect());
            let checked = check_modules(&roots, &mut modules, opts).expect("it opens");
            each_item_has_its_own_nodes(&checked.globals)
        })
    };
    std::thread::scope(|s| {
        for folder in folders.flatten() {
            s.spawn(|| check(folder));
        }
    });
}

#[test]
fn definitions_that_are_made_together_share_no_node_under_a_binder() {
    let src = format!(
        "{NAT}
mod _ (h : (n : ℕ) → (ℕ → ℕ) → ℕ) where
  abbrev mutual
    f : ℕ → ℕ
    f zero = h zero (λ x. x)
    f (suc n) = g n
    g : ℕ → ℕ
    g zero = zero
    g (suc n) = f n

record R (h : (n : ℕ) → (ℕ → ℕ) → ℕ) : Type 0 where
  x : (ℕ → ℕ) → ℕ
  y : (ℕ → ℕ) → ℕ

record Two (a : ℕ → ℕ) (b : ℕ → ℕ) : Type 0 where
  z : ℕ

data D (h : (n : ℕ) → (ℕ → ℕ) → ℕ) : Type 0 where
  a : ((ℕ → ℕ) → ℕ) → D h
  b : D h → D h

abbrev helpers : (ℕ → ℕ) × (ℕ → ℕ)
helpers = (k1, k2)
  where
    M : Type 0
    M = ℕ
    k1 : ℕ → ℕ
    k1 x = elim x as (λ _. M) [ zero ↦ zero | suc n ↦ n ]
    k2 : ℕ → ℕ
    k2 x = elim x as (λ _. M) [ zero ↦ zero | suc n ↦ n ]
"
    );
    with_checked(&src, |c| {
        let ts = c.globals.terms();
        each_item_has_its_own_nodes(&c.globals);
        // (within an item two equal terms are one node)
        let z = c.globals.lookup(&c.kernel_name("Two.z")).expect("Two.z");
        let (z, mut binders) = (c.globals.def(z).expect("admitted").ty, 0);
        ts.for_each_reachable(&[z], |_, node| {
            binders += u32::from(matches!(node, Tm::Pi(..)))
        });
        assert_eq!(binders, 4);
    });
}
