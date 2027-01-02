// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A file's `mod … where` line, and `use` lines that apply a module.

use super::nm;
use crate::build::{Level, Lhs, Node};
use crate::fmt::FmtScope;
use crate::hash::Map;
use crate::names::NameTable;
use crate::plugin::{
    Bracket, BuiltModule, Filling, Plugin, PluginModule, Plugins, Refusal, Scope, Stretch,
    WithPlugins,
};
use crate::session::entry::{GuestScope, GuestUse, LeafForm, UseLine};
use crate::session::{
    CheckOptions, Checked, Child, MemoryModules, Status, check_with, print_modules,
};
use crate::span::Span;
use std::sync::Arc;

const BASE: &str = "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\ninfix 4 ◌≡◌\nabbrev pub ◌≡◌ {a} : {A : Type a} → A → A → Type a\n◌≡◌ {A = A} x y = Path A x y\n\nabbrev pub refl {a} : {A : Type a} → {x : A} → x ≡ x\nrefl {x = x} = λ i. x\n\npub record Some : Type 0 where\n  pub n : ℕ\n";
/// `Holds` and `holds` show their level nowhere. `count` is shut, and `count-zero` is all that is known of it.
const OWN: &str = "mod Own {ℓ} where\nfrom lib.Base use ℕ, zero, ◌≡◌, refl, Some\n\ninstance pub some : Some\nsome = record { n = zero }\n\npub data Fml : Type (ℓ + 1) where\n  emp : Fml\n  all : (A : Type ℓ) → (A → Fml) → Fml\n  sep : Fml → Fml → Fml\n\ninfixl 6 ◌∗◌\nabbrev pub ◌∗◌ : Fml → Fml → Fml\na ∗ b = sep a b\n\nabbrev pub at {κ} : Type κ → Fml → Type κ\nat A f = A\n\npub record Box : Type (ℓ + 1) where\n  pub it : Fml\n\npub Holds : Type 0\nHolds = ℕ\n\npub holds : Holds\nunfolding Holds\nholds = zero\n\npub count : ℕ\ncount = zero\n\npub count-zero : count ≡ zero\nunfolding count\ncount-zero = refl\n\npub ruleset counts = count-zero\n";
const FACE: &str = "mod Face {κ} where\npub from lib.Own {κ} use Fml, Holds, holds\npub from lib.Own {κ + 1} use Holds as HoldsUp, count, counts\npub use lib.Own {κ + 1} as Up\n";
const FAR: &str =
    "mod Far {κ} where\npub use lib.Face {κ + 1} as Up\npub use lib.Face {κ} as Same\n";
const PATHS: &str = "mod Paths {k} where\n\nabbrev pub P : {A : Type k} → A → A → Type k\nP {A = A} x y = Path A x y\n";
const MON: &str = "from lib.Base use ℕ, zero, ◌≡◌, refl\n\npub record Mon {ℓ} (A : Type ℓ) : Type ℓ where\n  pub e : A\n  pub op : A → A → A\n  pub left : (x : A) → op e x ≡ x\n\nabbrev pub nat : Mon ℕ\nnat = record { e = zero; op = λ a b. b; left = λ x. refl }\n\npub other {ℓ} : {A : Type ℓ} → Mon A → Mon A\nother m = m\n";
const PROPS: &str = "from lib.Base use ◌≡◌, Some, zero\nfrom lib.Mon use Mon\nmod Props {ℓ} {A : Type ℓ} (M : Mon A) where\n\ninfixl 7 ◌·◌\npub ◌·◌ : A → A → A\nx · y = M.op x y\n\npub ε : A\nε = M.e\n\npub ε-left : (x : A) → ε · x ≡ x\nunfolding ◌·◌ ε\nε-left x = M.left x\n\npub data W : Type ℓ where\n  w : A → W\n\npub record R : Type ℓ where\n  pub it : A\n\nabbrev pub twice {κ} : {B : Type κ} → B → A → A\ntwice b x = x · x\n\ninstance pub any : Some\nany = record { n = zero }\n\npub ruleset laws = ε-left\n";
const NOTE: &str = "from lib.Mon use Mon, other\nmod Note {k} {Y : Type k} (T : Mon Y) where\npub from lib.Props (other T) use ε, ε-left, laws, ◌·◌ as ◌⋆◌\npub use lib.Props T as P\n\ninfixr 3 ◌⋆◌\n";
const SETS: &str = "mod Sets {κ} where\nfrom lib.Own {κ + 1} use count-zero\nuse lib.Own {3} as T\n\npub ruleset up = count-zero\n\npub ruleset three = T.count-zero\n";

fn run(entry: &str) -> Checked {
    run_for(entry, false)
}

fn modules() -> Vec<(&'static str, &'static str)> {
    vec![
        ("lib.Base", BASE),
        (
            "lib.False",
            "from lib.Base use ℕ\nmod False (j : ℕ) where\n\nabbrev pub ⊥ : Type 0\n⊥ = ℕ\n",
        ),
        ("lib.Own", OWN),
        ("lib.Face", FACE),
        ("lib.Far", FAR),
        ("lib.Paths", PATHS),
        ("lib.Sets", SETS),
        (
            "lib.Inst",
            "from lib.Base use Some\nmod Inst ⦃c : Some⦄ (A : Type 0) where\n\npub T : Type 0\nT = A\n",
        ),
        (
            "lib.App.Over",
            "from lib.Base use ℕ\npub use lib.Base as N\nmod Over (j : ℕ) where\npub from lib.First j j use first\n\npub f : ℕ\nf = j\n\npub data D : Type 0 where\n  d : D\n",
        ),
        (
            "lib.Zero",
            "from lib.Base use zero\npub from lib.First zero zero use first\n",
        ),
        (
            "lib.Both",
            "from lib.Base use ℕ\nmod Both (j : ℕ) where\npub from lib.First j j use first\npub use lib.First j j as Q\n",
        ),
        (
            "lib.Shut",
            "from lib.Base use ℕ\nmod In\nmod Shut (j : ℕ) where\npub from In j use T, t, U\nunfoldable pub from In j use v\n",
        ),
        (
            "lib.Shut.In",
            "from lib.Base use ℕ\nmod In (j : ℕ) where\n\npub data T : Type 0 where\n  mk : T\n\nabbrev pub t : T\nt = mk\n\npub data U : Type 0 where\n  up : ℕ → U\n\nunfoldable pub v : ℕ\nv = j\n",
        ),
        (
            "lib.Hid",
            "from lib.Base use ℕ, suc\nmod In\nmod Hid {k} (j : ℕ) where\npub from In {k + 1} (suc j) use L, [], ◌∷◌, len, f, K, k, Law\n",
        ),
        (
            "lib.Hid.In",
            "from lib.Base use ℕ, zero, suc, ◌≡◌\nmod In {l} (j : ℕ) where\n\ninfixr 5 ◌∷◌\npub data L : Type l where\n  [] : L\n  ◌∷◌ : ℕ → L → L\n\nabbrev pub len : L → ℕ\nlen [] = j\nlen (_ ∷ xs) = suc (len xs)\n\npub f : L → L\nf xs = xs\n\nabbrev pub K : ℕ → ℕ → ℕ\nK x y = x\n\npub k : ℕ\nk = j\n\nabbrev pub Law : Type 0\nLaw = K zero k ≡ zero\n",
        ),
        (
            "lib.Veil",
            "mod In\nmod Veil {k} where\npub from In {k + 1} use T\npub from In {k + 2} use S as Up\npub from In {0} use S as Zero\n",
        ),
        (
            "lib.Veil.In",
            "mod In {l} where\n\npub data T : Type l where\n  mk : T\n\npub data S : Type l where\n  s : S\n",
        ),
        (
            "lib.Over",
            "from lib.Base use ℕ, zero\nmod Over {k} where\nuse lib.Veil {k} as V\n\npub t : V.T\nt = V.T.mk\n\npub asks : (V.T → V.T.Below (λ _. ℕ) V.T.mk → V.Up → V.Zero → ℕ) → ℕ\nasks _ = zero\n",
        ),
        (
            "lib.One",
            "from lib.Base use ℕ, zero\n\npub one : ℕ\none = zero\n",
        ),
        ("lib.Pass", "mod Pass {k} where\npub from lib.One use one\n"),
        ("lib.Via", "mod Via {k} where\npub use lib.Pass {k} as P\n"),
        (
            "lib.Rows",
            "mod Rows {k} where\npub use lib.Boxed {k + 1} as Up\n",
        ),
        (
            "lib.Plain",
            "from lib.Mon use nat\npub use lib.Zero as Z\npub use lib.Props nat as N\n",
        ),
        (
            "lib.Boxed",
            "mod Boxed {k} where\npub use lib.At (Type k) as A\n",
        ),
        (
            "lib.At",
            "mod At {k} (A : Type k) where\n\npub it : Type k\nit = A\n",
        ),
        (
            "lib.Laws",
            "mod Laws {k} where\nfrom lib.Base use ℕ, zero, ◌≡◌, refl\nfrom lib.Own {0} use count, count-zero\n\npub none : count ≡ zero\nnone = count-zero\n\npub it {j} : {A : Type j} → A → A\nit x = x\n\npub is {j} : {A : Type j} (x : A) → it x ≡ x\nunfolding it\nis x = refl\n\npub ruleset back = (← none)\n\npub ruleset all = (none, is)\n",
        ),
        (
            "lib.Given",
            "from lib.Base use ℕ, ◌≡◌\nmod Given (f : ℕ → ℕ) (law : (n : ℕ) → f n ≡ n) where\n\npub once : {n : ℕ} → f n ≡ n\nonce {n = n} = law n\n\npub ruleset given = once\n",
        ),
        (
            "lib.Sole",
            "from lib.Base use zero, Some\n\ninstance pub sole : Some\nsole = record { n = zero }\n",
        ),
        (
            "lib.Classed",
            "from lib.Base use ℕ, ◌≡◌, refl, Some\nmod Classed (k : ℕ) ⦃c : Some⦄ where\n\npub get : ℕ\nget = c.n\n\npub got : get ≡ c.n\nunfolding get\ngot = refl\n\npub ruleset classed = got\n",
        ),
        (
            "lib.Past",
            "mod Past (i : 𝕀) where\npub from lib.Zero use first\n",
        ),
        (
            "lib.First",
            "from lib.Base use ℕ\nmod First (a b : ℕ) where\n\nabbrev pub first : ℕ\nfirst = a\n",
        ),
        (
            "lib.Swap",
            "from lib.Base use ℕ\nmod Swap (x y : ℕ) where\npub from lib.First y x use first as submodule\n",
        ),
        (
            "lib.Twice",
            "from lib.Base use ℕ\nmod Twice (p q : ℕ) (i : 𝕀) where\npub from lib.Swap p q use submodule\n",
        ),
        ("lib.Mon", MON),
        ("lib.Props", PROPS),
        ("lib.Note", NOTE),
        ("lib.App.Kid", "mod Kid {a} where\n"),
        ("lib.Ax", "from lib.Base use ℕ\n\naxiom pub ax : ℕ\n"),
        (
            "lib.OnAx",
            "pub from lib.First lib.Ax.ax lib.Ax.ax use first\npub use lib.First lib.Ax.ax lib.Ax.ax as F\n",
        ),
        (
            "lib.Bind",
            "mod Bind (S : Type 0) where\n\ninfixl 1 ◌>>=◌\npub ◌>>=◌ : {A B : Type 0} → (S → A) → (A → S → B) → S → B\n◌>>=◌ m k s = k (m s) s\n",
        ),
        (
            "lib.Odd",
            "from package.lib.Base use ℕ\nmod Odd (j : ℕ) where\n\npub lib : ℕ\nlib = j\n\npub Prim : ℕ\nPrim = j\n",
        ),
        (
            "lib.Two",
            "from lib.Base use ℕ\nfrom lib.Mon use Mon, other\nmod Two (G : Mon ℕ) where\npub use lib.Props G as P\npub use lib.Props (other G) as Q\n",
        ),
        (
            "lib.Far0",
            "from lib.Base use zero\npub use lib.First zero zero as F\n",
        ),
        (
            "lib.Unf",
            "from lib.Base use ℕ, zero\nmod Unf {k} where\n\nunfoldable pub e : ℕ\ne = zero\n",
        ),
        (
            "lib.UnfF",
            "mod UnfF {k} where\npub from lib.Unf {k} use e\n",
        ),
        (
            "lib.Dots",
            "pub from lib.Props .. use ◌·◌, ε, ε-left, W, w, R, twice, any, laws\n",
        ),
        (
            "lib.NoteDots",
            "pub from lib.Note .. use ε, ◌⋆◌, laws\npub use lib.Note .. as It\npub use It.P\npub from lib.Own {0} use count\n",
        ),
        (
            "lib.DotsTwice",
            "pub from lib.Dots .. use ε\npub from lib.Props .. use ε-left\npub use lib.Dots .. as D\n",
        ),
        (
            "lib.Levels",
            "mod Levels {a b} where\npub from lib.Own {b} use holds\n\nabbrev pub T : Type ((a ⊔ b) + 1)\nT = Type (a ⊔ b)\n",
        ),
        ("lib.LevelsDots", "pub from lib.Levels .. use T, holds\n"),
        ("lib.Holder", "use lib.Note .. as It\npub use It.P as Way\n"),
        ("lib.Brought", "pub from lib.Holder .. use Way.ε\n"),
        ("lib.Few", "pub from lib.Props .. use ε\n"),
        ("lib.Brings", "pub use lib.Brought .. as P\n"),
        (
            "lib.Lift",
            "from lib.Mon use Mon, nat\nmod Lift {k} where\npub from lib.Props nat use R, ◌·◌ as ◌⋆◌\n",
        ),
    ]
}

fn run_for(entry: &str, record_info: bool) -> Checked {
    let root = "from lib.Base use ℕ\nmod root (j : ℕ) where\n\nabbrev pub f : ℕ\nf = j\n";
    let row = "from lib.Base use zero\npub use root zero\n";
    let modules = modules().into_iter();
    let modules = modules.chain([("root", root), ("lib.Row", row)]);
    let map = Map::from_iter(modules.map(|(name, text)| (name.to_string(), text.to_string())));
    let entry = entry.to_string();
    antt_terms::with_large_stack(move |stack| {
        let mut resolve = MemoryModules(map);
        let opts = CheckOptions {
            record_info,
            ..CheckOptions::on(stack)
        };
        check_with(&entry, "lib.App", &mut resolve, opts)
    })
}

/// The kind of the first refusal among the declarations of `header` and `text`; empty if all are admitted.
#[track_caller]
fn refusal(header: &str, text: &str) -> String {
    let c = run(&format!("{header}\n{text}"));
    assert!(c.stopped.is_none(), "{header}{text}: {:?}", c.stopped);
    let refused = c.decls.iter().find(|d| d.status != Status::Admitted);
    refused.map_or(String::new(), |d| d.errors[0].kind.name())
}

const MISMATCH: &str = "TypeMismatch";

const TWO: &str = "from lib.Base use ℕ, zero, ◌≡◌, refl\nmod App {a b} where\nfrom lib.Own {a} use Fml, emp, ◌∗◌, at, Box, Holds, holds, count, count-zero, counts\nuse lib.Own {b} as B\n";

#[test]
fn a_name_means_its_item_at_the_levels_of_the_line_that_brought_it() {
    for (text, is) in [
        ("h : Holds\nh = holds\n", ""),
        ("h : lib.Own.Holds {a}\nh = holds\n", ""),
        ("h : B.Holds\nh = B.holds\n", ""),
        ("h : B.Holds\nh = lib.Own.holds {b}\n", ""),
        ("h : B.Holds\nh = holds\n", MISMATCH),
        ("h : lib.Own.Holds {0}\nh = holds\n", MISMATCH),
        ("f : Fml → Fml\nf x = x ∗ emp\n", ""),
        ("f : B.Fml → B.Fml\nf x = x ∗ x\n", MISMATCH),
        // (its own levels are inferred, or written alone)
        ("t : at ℕ emp\nt = zero\n", ""),
        ("t : at {0} ℕ emp\nt = zero\n", ""),
        ("t : at {a, 0} ℕ emp\nt = zero\n", MISMATCH),
        ("f : Box → Fml\nf = Box.it\n", ""),
        ("f : B.Box → B.Fml\nf = B.Box.it\n", ""),
        ("f : B.Box → B.Fml\nf = Box.it\n", MISMATCH),
    ] {
        assert_eq!(refusal(TWO, text), is, "{text}");
    }
}

#[test]
fn a_whole_path_means_the_same_below_a_line() {
    let header = "from lib.Base use ℕ, zero\n\nabove : ℕ\nabove = zero\n";
    let last = |text: &str| {
        let c = run(&format!("{header}\n{text}"));
        let kinds = c
            .decls
            .iter()
            .flat_map(|d| &d.errors)
            .map(|e| e.kind.name());
        Vec::from_iter(kinds).join(" ")
    };
    for (text, is) in [
        (
            "use lib.False zero as Prim\n\nt : package.Prim.⊥\nt = zero\n",
            "Scope ConstructorOfWrongType",
        ),
        (
            "from lib.False zero use ⊥ as Prim\n\nt : package.Prim.⊥ → Prim\nt = absurd\n",
            "",
        ),
        ("use root zero\n\nt : ℕ → ℕ\nt = package.root.f\n", ""),
        ("use root zero\n\nt : ℕ\nt = root.f\n", ""),
    ] {
        assert_eq!(last(text), is, "{text}");
    }
    let through_a_row = "from lib.Base use ℕ\nuse lib.Row.root\n";
    let both = "t : ℕ → ℕ\nt = package.root.f\n\nu : ℕ\nu = root.f\n";
    assert_eq!(refusal(through_a_row, both), "");
}

#[test]
fn a_tactic_takes_a_lemma_and_a_set_at_those_levels() {
    for (text, is) in [
        ("p : count ≡ zero\np = rw count-zero refl\n", ""),
        ("p : count ≡ zero\np = simp counts\n", ""),
        ("p : count ≡ zero\np = search count-zero\n", ""),
        ("p : B.count ≡ zero\np = simp B.counts\n", ""),
        ("p : B.count ≡ zero\np = simp (counts, B.counts)\n", ""),
        (
            "p : B.count ≡ zero\np = search (count-zero, B.count-zero)\n",
            "",
        ),
        (
            "p : B.count ≡ zero\np = rw count-zero refl\n",
            "RewriteNoOccurrence",
        ),
        (
            "p : B.count ≡ zero\np = simp counts\n",
            "RewriteNoOccurrence",
        ),
        (
            "p : B.count ≡ zero\np = search count-zero\n",
            "NoProofFound",
        ),
    ] {
        assert_eq!(refusal(TWO, text), is, "{text}");
    }
    let base = "from lib.Base use zero, ◌≡◌\n";
    for (line, level, is) in [
        ("from lib.Sets {1} use up as s", 2, ""),
        ("from lib.Sets {1} use up as s", 1, "RewriteNoOccurrence"),
        // (a number stays where the set is taken with no levels)
        ("from lib.Sets use three as s", 3, ""),
        ("from lib.Sets use three as s", 2, "RewriteNoOccurrence"),
    ] {
        let text = format!("p : lib.Own.count {{{level}}} ≡ zero\np = simp s\n");
        assert_eq!(
            refusal(&format!("{base}{line}\n"), &text),
            is,
            "{line} {level}"
        );
    }
}

#[test]
fn the_members_that_simp_used_are_shown_at_what_the_line_passes_and_read_back() {
    const LAWS: &str = "from lib.Base use zero, ◌≡◌, refl\nfrom lib.Mon use nat, other\nmod App {a} where\nfrom lib.Own {0} use count\nfrom lib.Laws {a} use it, all, back\nuse lib.Laws {a + 1} as Up\nuse lib.Props nat as N\nfrom lib.Props (other nat) use ◌·◌, ε, laws\n";
    const OVER: &str = "from lib.Base use ℕ, ◌≡◌\nfrom lib.Mon use Mon\nmod App (G : Mon ℕ) where\nfrom lib.Props G use ◌·◌, ε, laws\n";
    let reads_back = |header: &str, head: &str, set: &str, used: &str| {
        let text = |list: &str| format!("{head} = simp {list}\n");
        let c = run_for(&format!("{header}\n{}", text(set)), true);
        let shown = c.info.iter().find(|i| i.ty.starts_with("`simp`: "));
        let shown = &shown.expect("what simp used").ty;
        assert!(shown.ends_with(&format!("`{used}`")), "{shown}");
        assert_eq!(refusal(header, &text(used)), "", "{used}");
    };
    // (a variable hides the argument, so it is left for the match to find)
    let hidden = "p : (G : ℕ) → ε · G ≡ G\np G";
    reads_back(OVER, hidden, "laws", "(lib.Props.ε-left)");
    let given = "from lib.Base use ℕ, zero, ◌≡◌\nmod App (g : ℕ → ℕ) (l : (n : ℕ) → g n ≡ n) where\nfrom lib.Given g l use given\n";
    let twice = "p : g (g zero) ≡ zero\np";
    reads_back(given, twice, "given", "(lib.Given.once g l)");
    // (at an entry's end an instance that is left out is matched, not looked up)
    let classed = "from lib.Base use zero, ◌≡◌\nfrom lib.Sole use sole\nfrom lib.Classed zero use get, classed\n";
    let used = "(lib.Classed.got 0 ⦃c = sole⦄)";
    reads_back(classed, "p : get ≡ sole.n\np", "classed", used);
    for (goal, set, used) in [
        (
            "it count ≡ zero",
            "all",
            "(lib.Laws.none {a}, lib.Laws.is {a, _})",
        ),
        ("Up.it count ≡ zero", "Up.all", "(Up.none, Up.is)"),
        ("it zero ≡ it count", "back", "(← lib.Laws.none {a})"),
        ("N.◌·◌ N.ε zero ≡ zero", "N.laws", "(N.ε-left)"),
        ("ε · zero ≡ zero", "laws", "(lib.Props.ε-left (other nat))"),
    ] {
        reads_back(LAWS, &format!("p : {goal}\np"), set, used);
    }
}

#[test]
fn a_refusal_names_a_constructor_behind_its_type_where_no_path_leads_to_it() {
    for text in ["f : U → ℕ\nf (U.up x y) = zero\n", "f : U\nf = U.up\n"] {
        let c = run(&format!(
            "from lib.Base use ℕ, zero\nfrom lib.Shut zero use U\n\n{text}"
        ));
        let said = c.decls.last().expect("f").errors[0].words().into_owned();
        assert!(said.contains("`U.up`") && !said.contains('‹'), "{said}");
    }
}

#[test]
fn what_a_module_passes_on_is_taken_at_the_levels_that_its_lines_compose_to() {
    let applied = "mod App {ℓ} where\nuse F.Up\nfrom Up use holds as up\nuse lib.Face {ℓ ⊔ 2} as F\nfrom lib.Face {ℓ} use Holds, HoldsUp\n";
    let far = "use lib.Far {0} as G\nfrom lib.Far.Same {5} use HoldsUp\n";
    let plain = "from lib.Face use Holds, holds\nuse lib.Face\n";
    for (header, text, is) in [
        (applied, "h : Holds\nh = lib.Own.holds {ℓ}\n", ""),
        (applied, "h : HoldsUp\nh = lib.Own.holds {ℓ + 1}\n", ""),
        (applied, "h : HoldsUp\nh = lib.Own.holds {ℓ}\n", MISMATCH),
        (
            applied,
            "h : F.Up.Holds\nh = lib.Own.holds {(ℓ + 1) ⊔ 3}\n",
            "",
        ),
        (applied, "h : Up.Holds\nh = up\n", ""),
        (applied, "h : F.Holds\nh = up\n", MISMATCH),
        (far, "h : G.Up.Holds\nh = lib.Own.holds {1}\n", ""),
        (far, "h : G.Up.HoldsUp\nh = lib.Own.holds {2}\n", ""),
        (far, "h : G.Up.Up.Holds\nh = lib.Own.holds {2}\n", ""),
        (far, "h : HoldsUp\nh = lib.Own.holds {6}\n", ""),
        (far, "h : HoldsUp\nh = lib.Own.holds {7}\n", MISMATCH),
        // (with no levels given, what is passed on as it is takes its own)
        (plain, "h : Holds {1}\nh = holds {1}\n", ""),
        (plain, "h : lib.Own.Holds {1}\nh = Face.Up.holds\n", "Scope"),
    ] {
        assert_eq!(refusal(header, text), is, "{header}{text}");
    }
}

#[test]
fn a_module_with_two_dots_is_given_what_the_module_behind_it_is_given() {
    const HEAD: &str =
        "from lib.Base use ℕ, zero, ◌≡◌, refl, Some\nfrom lib.Mon use Mon, nat, other\n";
    // (the module with `..`, the module behind it, what is given, the names, the text)
    let admitted = [
        "Dots|Props|nat|ε, ◌·◌, ε-left, laws, W, w, R|p : (x : ℕ) → ε · x ≡ x\np = ε-left\n\nq : ε · (ε · zero) ≡ zero\nq = simp laws\n\nf : R → W\nf r = w (R.it r)\n\ne : ε ≡ lib.Props.ε nat\ne = refl",
        "Dots|Props|nat|any|k : ⦃c : Some⦄ → ℕ\nk ⦃c⦄ = c.n\n\nn : ℕ\nn = k",
        "Dots|Props|{0}|ε|e : ℕ\ne = ε nat",
        "Dots|Props||ε, twice|e : ℕ\ne = twice {0, 0} nat zero (ε nat)",
        "NoteDots|Note|nat|ε, ◌⋆◌, laws, P.ε as ε'|p : (ε ⋆ ε ⋆ ε') ≡ lib.Props.ε nat\np = simp laws\n\nq : ε ≡ lib.Props.ε (other nat)\nq = refl",
        "NoteDots.It|Note|nat|ε-left|p : ℕ → ℕ\np x = ε-left x 0",
        "DotsTwice|Props|nat|ε, ε-left|p : lib.Props.◌·◌ nat ε zero ≡ zero\np = ε-left zero",
        "DotsTwice|Props||ε|e : ℕ\ne = ε nat",
        "DotsTwice.D|Props|nat|ε|e : ℕ\ne = ε",
        "LevelsDots|Levels|{0, 1}|T|t : T\nt = Type 0",
        "LevelsDots|Levels||T|t : T {1, 0}\nt = Type 0",
        "LevelsDots|Levels|{0, 1}|holds|h : lib.Own.Holds {1}\nh = holds",
        "Brings|Note|nat|P.ε|e : ε ≡ lib.Props.ε nat\ne = refl",
    ];
    let refused = [
        "Dots|Props|{1}|ε|e : ℕ\ne = ε nat",
        "Dots|Props|zero|ε|",
        "Dots|Props|nat nat|ε|",
        "Dots|Props|{0, 0}|ε|",
        "NoteDots|Note|nat|ε, P.ε as ε'|no : ε ≡ ε'\nno = refl",
        "NoteDots|Note||ε|",
        "NoteDots|Note|{0}|P.ε|",
        "LevelsDots|Levels|{0, 0}|T|t : T\nt = Type 0",
        "LevelsDots|Levels|{0}|T|",
        "LevelsDots|Levels|{1, 0}|holds|h : lib.Own.Holds {1}\nh = holds",
        "LevelsDots|Levels||holds|",
        "Brings|Note||P.ε|",
    ];
    for row in admitted.iter().chain(&refused) {
        let [module, behind, given, names, text] = Vec::from_iter(row.split('|'))[..] else {
            panic!("{row}");
        };
        let outcome = |module: &str| {
            let path = match given {
                "" => format!("lib.{module}"),
                _ => format!("lib.{module} {given}"),
            };
            let c = run(&format!("{HEAD}from {path} use {names}\n\n{text}\n"));
            let kind = |d: &crate::session::DeclReport| Some(d.errors.first()?.kind.name());
            let kinds = Vec::from_iter(c.decls.iter().filter_map(kind));
            (c.stopped.is_some(), kinds)
        };
        let is = outcome(module);
        assert_eq!(is, outcome(behind), "{row}");
        assert_eq!(
            is == (false, vec![]),
            admitted.contains(row),
            "{row}: {is:?}"
        );
    }
    // (one thing by two ways is one name; what other lines give stays as it is)
    for (header, text) in [
        (
            "use lib.Dots nat as D\nfrom lib.DotsTwice nat use D.ε\n",
            "e : ε ≡ D.ε\ne = refl\n",
        ),
        (
            "from lib.Dots use ε\nfrom lib.Props use ε\n",
            "e : ℕ\ne = ε nat\n",
        ),
        (
            "from lib.NoteDots nat use count\nuse lib.NoteDots as N\n",
            "e : count ≡ N.count\ne = refl\n",
        ),
    ] {
        assert_eq!(refusal(&format!("{HEAD}{header}"), text), "", "{header}");
    }
}

#[test]
fn a_goal_is_written_by_the_names_that_pass_its_levels_and_reads_back() {
    for (stated, shown) in [
        ("lib.Own.Holds {a}", "Holds"),
        ("lib.Own.Holds {b}", "B.Holds"),
        ("lib.Own.Holds {1}", "lib.Own.Holds {1}"),
        ("at B.Holds (emp ∗ emp)", "at B.Holds (emp ∗ emp)"),
        ("B.at ℕ (B.◌∗◌ B.emp B.emp)", "B.at ℕ (B.◌∗◌ emp emp)"),
        (
            "(Holds : Type 0) → Holds → lib.Own.Holds {a}",
            "(Holds : Type 0) → Holds → lib.Own.Holds {a}",
        ),
    ] {
        let c = run(&format!("{TWO}\ng : ({stated}) → {stated}\ng x = ?\n"));
        let goal = c.decls[0].goals[0].goal.as_ref().expect("a type");
        assert_eq!(goal.glued, shown);
        let back = format!("g : ({stated}) → {shown}\ng x = x\n");
        assert_eq!(refusal(TWO, &back), "", "{back}");
    }
}

#[test]
fn a_goal_is_not_written_by_a_name_that_lacks_its_arguments() {
    let stated = "lib.First.first zero zero ≡ zero";
    for line in ["use lib.Both\n", "use lib.Both.Q\n"] {
        let header = format!("from lib.Base use zero, ◌≡◌\n{line}");
        let c = run(&format!("{header}\ng : {stated}\ng = ?g\n"));
        let goal = &c.decls[0].goals[0];
        let lines = goal.uses.iter().map(crate::names::use_line);
        let header = lines.fold(header, |all, line| format!("{all}{line}\n"));
        let shown = &goal.goal.as_ref().expect("a type").glued;
        let back = format!("g : {stated} → {shown}\ng x = x\n");
        assert_eq!(refusal(&header, &back), "", "{header}{back}");
    }
    // (a constructor gets nothing from such a name, so it can stand behind one)
    for (lines, by) in [
        ("use lib.Shut\nfrom lib.Shut zero use t\n", "Shut.T.mk"),
        ("from lib.Shut zero use t, T as U\n", "U.mk"),
    ] {
        let c = run(&format!(
            "from lib.Base use zero, ◌≡◌\n{lines}\ng : t ≡ t\ng = ?g\n"
        ));
        let goal = c.decls.iter().find_map(|d| d.goals.first()?.goal.as_ref());
        let shown = format!("{:?}", goal.expect("a type"));
        assert!(shown.contains(by), "{shown}");
    }
}

#[test]
fn what_a_goal_computes_to_is_written_by_the_names_of_its_lines() {
    const HEAD: &str = "from lib.Base use ℕ, zero, suc, ◌≡◌\nfrom lib.Mon use nat\nfrom lib.Props nat use ε, ◌·◌\n\nabbrev pred : ℕ → ℕ\npred zero = zero\npred (suc n) = n\n\nmod _ (n : ℕ) where\n  from lib.Hid {0} (pred (suc n)) use L, ◌∷◌, len, f\n\n";
    for (stated, computed, normal) in [
        (
            "len (n ∷ xs) ≡ len (f xs)",
            Some("suc (len xs) ≡ len (f xs)"),
            "Path ℕ (suc (len xs)) (len (f xs))",
        ),
        ("f (n ∷ xs) ≡ xs", None, "Path L (f (n ∷ xs)) xs"),
        ("ε · n ≡ n", None, "Path ℕ (ε · n) n"),
    ] {
        let c = run(&format!("{HEAD}  g : (xs : L) → {stated}\n  g xs = ?\n"));
        let goal = &c.decls.last().expect("g").goals[0];
        let shown = goal.goal.as_ref().expect("a type");
        let forms = (
            &*shown.glued,
            goal.computed.as_deref(),
            shown.normal.as_deref(),
        );
        assert_eq!(forms, (stated, computed, Some(normal)));
        for form in computed.into_iter().chain([normal]) {
            let back = format!("  g : (xs : L) → {stated} → {form}\n  g xs p = p\n");
            assert_eq!(refusal(HEAD, &back), "", "{back}");
        }
    }
    // (an inner line brings the constructor with another fixity; a name as written goes before one as computed; an argument that has no text is unfolded away)
    for (lines, stated, shown) in [
        (
            "from lib.Hid {0} m use ◌∷◌\n    infixl 5 ◌∷◌",
            "len (◌∷◌ n (◌∷◌ n xs)) ≡ n",
            "len (n ∷ (n ∷ xs)) ≡ n",
        ),
        (
            "from lib.Hid {0} n use f as h",
            "h xs ≡ xs",
            "Path L (h xs) xs",
        ),
        ("from lib.Hid {0} m use K, k", "K n k ≡ n", "K n k ≡ n"),
        ("from lib.Hid {0} m use K, Law", "Law", "Path ℕ 0 0"),
        (
            "from lib.Hid {0} m use K",
            "{y : ℕ} → K n y ≡ n",
            "glued: \"n ≡ n\"",
        ),
    ] {
        let c = run(&format!(
            "{HEAD}  mod _ (m : ℕ) where\n    {lines}\n\n    g : (xs : L) → {stated}\n    g xs = ?\n"
        ));
        let goal = format!("{:?}", c.decls.last().expect("g").goals[0]);
        assert!(goal.contains(shown) && !goal.contains('‹'), "{goal}");
    }
    // (at other arguments the line's name means something else)
    let c = run(&format!(
        "{HEAD}  use lib.Hid {{0}} zero as Z\n\n  g : (xs : Z.L) (Z : ℕ) → ℕ\n  g xs Z = ?\n"
    ));
    let shown = format!("{:?}", c.decls.last().expect("g").goals[0].context);
    assert!(shown.contains("‹out of reach lib.Hid.In.L›"), "{shown}");
}

#[test]
fn what_a_private_module_has_is_written_by_a_line_that_applies_whoever_passes_it_on() {
    let header = "from lib.Base use ℕ, zero, ◌≡◌\nmod App {a} where\nfrom lib.Over {a} use asks\n";
    let c = run(&format!("{header}\ng : ℕ\ng = asks ?\n"));
    let goal = &c.decls[0].goals[0];
    let shown = &goal.goal.as_ref().expect("a type").glued;
    let types = "T → T.Below (λ x. ℕ) lib.Veil.T.mk → Up → lib.Veil.Zero → ℕ";
    assert_eq!(shown, types);
    let lines = Vec::from_iter(goal.uses.iter().map(crate::names::use_line));
    assert_eq!(lines, ["from lib.Veil {a} use T, Up"]);
    let back = format!("g : ({shown}) → ℕ\ng = asks\n");
    assert_eq!(refusal(&format!("{header}{}\n", lines[0]), &back), "");
    // (no line can name a definition's own level; a missing clause names the constructor behind its type)
    let c = run(
        "from lib.Base use ℕ\nfrom lib.Over use asks, t\n\ng {b} : ℕ\ng = asks {b} ?\n\nh : ℕ\nh = elim (t {0}) [ ]\n",
    );
    let said = format!("{:?}{}", c.decls[0].goals[0], c.decls[1].errors[0].words());
    assert!(
        said.contains("‹out of reach lib.Veil.In.T› {b + 1}"),
        "{said}"
    );
    assert!(said.contains("lib.Veil.T.mk"), "{said}");
}

#[test]
fn the_advice_to_turn_a_member_of_a_set_passes_its_levels() {
    let header = "from lib.Base use ℕ, zero, ◌≡◌, refl\nuse lib.Own {1} as U\nfrom lib.Sets {0} use up, three\n";
    for (set, goal, turned) in [
        ("up", "zero ≡ U.count", "← U.count-zero"),
        (
            "three",
            "zero ≡ lib.Own.count {3}",
            "← lib.Own.count-zero {3}",
        ),
    ] {
        let c = run(&format!(
            "{header}\ng : (x : ℕ) → x ≡ zero\ng x = rw {set}\n"
        ));
        let said = c.decls[0].errors[0].words().into_owned();
        assert!(said.contains(&format!("`{turned}`")), "{said}");
        let back = format!("g : {goal}\ng = rw ({turned}) refl\n");
        assert_eq!(refusal(header, &back), "", "{back}");
    }
}

#[test]
fn the_name_of_a_module_hovers_as_its_line() {
    let c = run_for("use lib.Own {0} as O\nuse lib.Base\nuse lib.Dots\n", true);
    let mut lines = Vec::from_iter(c.signatures.sorted().filter(|it| it.0.span.end == 0));
    lines.retain(|it| ["Own", "Base", "Dots"].iter().any(|of| it.1.contains(of)));
    assert_eq!(
        Vec::from_iter(lines.iter().map(|it| it.1)),
        ["(lib.Own) mod Own {ℓ}", "(lib.Dots) use lib.Props .."]
    );
}

#[test]
fn the_lines_under_a_goal_give_the_levels_that_no_argument_tells() {
    let header = "from lib.Base use ℕ\nmod App {a} where\n";
    for (stated, shown) in [
        (
            "lib.Own.Holds {a + 1} → lib.Own.Holds {a} → lib.Own.Holds {a + 1}",
            "Holds → lib.Own.Holds {a} → Holds | from lib.Own {a + 1} use Holds",
        ),
        (
            "lib.Own.Holds {b} → lib.Own.Holds {a}",
            "Holds {b} → Holds {a} | from lib.Own use Holds",
        ),
        ("lib.Paths.P {1} ℕ ℕ", "P ℕ ℕ | from lib.Paths use P"),
    ] {
        let c = run(&format!("{header}\ng {{b}} : {stated}\ng = ?g\n"));
        let both = super::supposed_lines::glued_with_lines(&c.decls[0].goals[0]);
        assert_eq!(both, shown);
        let (lines, text) = super::supposed_lines::lines_and_text(&both);
        let back = format!("g {{b}} : ({stated}) → {text}\ng x = x\n");
        assert_eq!(refusal(&format!("{lines}{header}"), &back), "", "{back}");
    }
    let c = run(&format!(
        "{header}\ng : lib.Own.Holds {{a}} → lib.Own.Holds {{0}}\ng x = x\n"
    ));
    let said = c.decls[0].errors[0].words();
    assert!(
        said.contains("`Holds {0}`") && said.contains("`Holds {a}`"),
        "{said}"
    );
}

/// The advised line is put in where `#` stands.
#[test]
fn the_line_that_is_advised_for_a_name_applies_its_module() {
    let nat = "from lib.Base use ℕ, ◌≡◌\nfrom lib.Mon use nat, Mon\n";
    for text in [
        "mod App {a} where\nfrom lib.Own {a} use holds\n#\nabbrev T : Type 0\nT = Holds\n",
        "use lib.Own {1} as O\nfrom O use holds\n#\nabbrev T : Type 0\nT = Holds\n",
        "from lib.Props nat use ε\n#\ne : ℕ\ne = ε · ε\n",
        "use lib.Props nat as P\n#\ne : ℕ\ne = twice P.ε P.ε\n",
        "from lib.Props nat use ε\n#\ne : ℕ\ne = twice ε ε\n",
        "use lib.Props nat as P\nfrom P use ε\n#\ne : ℕ\ne = twice ε ε\n",
        "\nmod _ (M : Mon ℕ) where\n  from lib.Props M use ε\n  #\n  e : ℕ\n  e = twice ε ε\n",
        "from lib.Props use ε\nuse lib.Props nat as P\n#\ne : ℕ\ne = twice nat P.ε (ε nat)\n",
        // (not where the names of the line do not hold)
        "#\nfrom lib.Props nat use ε\nmod App (x : W nat) where\n",
        "from lib.Props use W\n#\nmod _ (M : Mon ℕ) where\n  from lib.Props M use twice\n\n  e : ℕ → ℕ\n  e x = twice x x\n\nf : ℕ\nf = ε nat\n",
    ] {
        let c = run(&format!("{nat}{}", text.replace('#', "")));
        let refused = (c.decls.iter().flat_map(|d| &d.errors).chain(&c.stopped)).next();
        let message = &refused.expect("a name is not in scope").message;
        let mut parts = (message.found().iter()).chain(message.advice().into_iter().flatten());
        let line = parts.find_map(|part| match part {
            crate::message::Part::Import(line) => Some(crate::names::use_line(line)),
            _ => None,
        });
        let text = text.replace('#', &line.expect("advised"));
        assert_eq!(refusal(nat, &text), "", "{text}");
    }
    // (a `let` outside brackets can stand before no `use`)
    for given in [
        "from lib.Props (let m = nat in m) use twice`",
        "from lib.Props … use twice`, with the module's arguments",
    ] {
        let bare = given.contains('…');
        let argument = match bare {
            true => "coe 0 0 (i. Mon ℕ) let m = nat in m",
            false => "(let m = nat in m)",
        };
        let c = run(&format!(
            "{nat}use lib.Props {argument} as P\n\ne : ℕ\ne = twice P.ε P.ε\n"
        ));
        let said = c.decls.iter().flat_map(|d| &d.errors).next();
        let said = said.expect("a name is not in scope").words();
        assert!(said.contains(given), "{said}");
    }
}

#[test]
fn lines_that_are_refused() {
    for (header, said) in [
        ("from lib.Own {0, 0} use holds\n", "takes 1 level(s)"),
        ("from lib.Base {0} use zero\n", "has no level parameters"),
        ("from lib.Own {ℓ} use holds\n", "is no level parameter"),
        ("from lib.Face use HoldsUp\n", "is not given them all"),
        (
            "use lib.Own {0} as O\nfrom O {1} use holds\n",
            "has its arguments already",
        ),
        ("use lib.Own {0}.{holds}\n", "a module is applied as in"),
        ("pub use lib.Own {0} x as O\n", "binds terms"),
        ("pub use lib.Base hiding (zero)\n", "some of its names"),
        ("module {a} where\n", "stand on a line"),
        ("module M {a}\n", "stand on a line"),
        (
            "from lib.Face.Up {0} use holds\n",
            "has its arguments already",
        ),
        (
            "use lib.Face {0} as F\nfrom F.Up {0} use holds\n",
            "has its arguments already",
        ),
        (
            "from lib.Own {0} use holds\nfrom lib.Own {1} use holds\n",
            "names something else",
        ),
        (
            "use lib.Own {0} as O\nuse lib.Own {1} as O\n",
            "already names module",
        ),
        (
            "from lib.Own.Box {0} use it\n",
            "these arguments reach no name",
        ),
        ("from lib.Own {_ + 1} use holds\n", "takes no `_`"),
        ("mod Kid\nuse Kid {0}\n", "means the child module itself"),
        (
            "mod Kid\nuse Kid {0} as K\nfrom K use *\n",
            "these arguments reach no name",
        ),
        ("from lib.Own {16777216 + 1} use holds\n", "larger than"),
        (
            "mod App {a} where\nmod App {b} where\n",
            "one line for its parameters",
        ),
        ("use (lib.Own).{holds}\n", "a module is applied as in"),
        (
            "use (lib.Own {0} ..).{holds}\n",
            "a module is applied as in",
        ),
        (
            "mod App {a} where\nfrom lib.Own .. use holds\n",
            "in place of `..`",
        ),
        (
            "from lib.Own .. use Holds\n\nx : Holds\n",
            "in place of `..`",
        ),
        (
            "mod _ {a} where\n  from lib.Own .. use Holds\n",
            "in place of `..`",
        ),
        (
            "from lib.Own .. use holds\nfrom lib.Props lib.Mon.nat use ε\n",
            "in place of `..`",
        ),
        (
            "from lib.Props .. use ε\nfrom lib.Note .. use laws\n",
            "has its own",
        ),
        (
            "from lib.Own .. use holds\nfrom lib.Levels .. use T\n",
            "has its own",
        ),
        (
            "from lib.Own .. use holds\nfrom lib.Levels {0, ℓ + 1} use T\n",
            "in place of `..`",
        ),
        (
            "from lib.Face.Up .. use holds\n",
            "has its arguments already",
        ),
        (
            "pub from lib.First lib.Ax.ax lib.Ax.ax use nope\n",
            "NoSuchName",
        ),
    ] {
        let stopped = format!("{:?}", run(header).stopped);
        assert!(stopped.contains(said), "{header}: {stopped}");
    }
}

#[test]
fn an_instance_is_looked_up_at_those_levels() {
    let text = "k : ⦃c : Some⦄ → ℕ\nk ⦃c⦄ = c.n\n\nn : ℕ\nn = k\n";
    let base = "from lib.Base use ℕ, Some\n";
    assert_eq!(
        refusal(&format!("{base}from lib.Own {{1}} use some\n"), text),
        ""
    );
    assert_eq!(
        refusal(&format!("{base}from lib.Own use some\n"), text),
        "ImplicitRequired"
    );
}

#[test]
fn a_path_constructor_is_stated_by_a_name_that_passes_its_level() {
    let text = "data C : Type a where\n  b : C\n  l : P b b\n";
    assert_eq!(
        refusal("mod App {a} where\nfrom lib.Paths {a} use P\n", text),
        ""
    );
    assert_eq!(
        refusal("mod App {a} where\nfrom lib.Paths {a + 1} use P\n", text),
        MISMATCH
    );
}

#[test]
fn the_module_line_takes_parameters() {
    let header = "from lib.Base use ◌≡◌, refl\nmod App {ℓ} {A : Type ℓ} (a : A) where\n";
    let text = "abbrev it : A\nit = a\n\nsame : it ≡ a\nsame = refl\n";
    assert_eq!(refusal(header, text), "");
}

const TERMS: &str = "from lib.Base use ℕ, zero, ◌≡◌, refl, Some\nfrom lib.Mon use Mon, nat, other\nmod App {a} {X : Type a} (G : Mon X) where\nfrom lib.Props {a} G use ◌·◌, ε, ε-left, W, w, R, twice, laws, any\nuse lib.Props (other G) as O\nuse lib.Note nat as N\n";

/// The lines through which a name passes terms are read alike with a record pack and without ([`crate::incr::key::is_as_hashed`]).
#[test]
fn a_name_that_passes_terms_reads_the_same_with_packs_and_without() {
    let text = format!(
        "{TERMS}\np : (x : X) → O.◌·◌ O.ε x ≡ x\np = O.ε-left\n\nq : (x : X) → ε · (ε · x) ≡ x\nq x = simp laws\n\nk : ⦃c : Some⦄ → ℕ\nk ⦃c⦄ = c.n\n\nn : ℕ\nn = k\n"
    );
    let [with, without] = [true, false].map(|packs| {
        let (cache, text) = (super::modules::Tree::new("passes-terms", &[]), text.clone());
        let dir = cache.path("cache");
        let c = antt_terms::with_large_stack(move |stack| {
            let texts = modules().into_iter();
            let texts = texts.map(|(name, text)| (name.to_string(), text.to_string()));
            let opts = CheckOptions {
                cache: Some(crate::session::Cache { dir, threads: 0 }),
                keeps_records: if packs { |_, _| true } else { |_, _| false },
                ..CheckOptions::on(stack)
            };
            check_with(&text, "lib.App", &mut MemoryModules(texts.collect()), opts)
        });
        assert!(c.accepted(), "{:?}", c.decls);
        Vec::from_iter(c.group_records.iter().map(|g| g.reads.clone()))
    });
    assert!(!with.is_empty() && with == without);
}

#[test]
fn a_name_means_its_item_at_the_terms_of_its_line() {
    for (text, is) in [
        ("p : (x : X) → ε · x ≡ x\np = lib.Props.ε-left G\n", ""),
        ("p : (x : X) → O.◌·◌ O.ε x ≡ x\np = O.ε-left\n", ""),
        ("p : (x : X) → O.◌·◌ O.ε x ≡ x\np = ε-left\n", MISMATCH),
        ("p : (x : X) → ε · (ε · x) ≡ x\np x = simp laws\n", ""),
        ("p : (x : X) → ε · x ≡ x\np x = rw ε-left refl\n", ""),
        ("p : twice ε ε ≡ ε\np = simp (twice, ε-left)\n", ""),
        (
            "p : (x : X) → O.◌·◌ O.ε x ≡ x\np x = search (laws, O.laws)\n",
            "",
        ),
        (
            "p : (x : X) → O.◌·◌ O.ε x ≡ x\np x = search laws\n",
            "NoProofFound",
        ),
        ("t : X → X\nt x = twice {0} zero x\n", ""),
        ("f : R → W\nf r = w (R.it r)\n", ""),
        (
            "n : (x y : W) → Id W x y → Type a\nn = W.NoConfusion {0} X\n",
            "",
        ),
        ("k : ⦃c : Some⦄ → ℕ\nk ⦃c⦄ = c.n\n\nn : ℕ\nn = k\n", ""),
        (
            "record P {A : Type a} (p : A) : Type 0 where\n\nmod _ (x : X) (p : P {A = ε · x ≡ x} (simp laws)) where\n  y : X\n  y = x\n",
            "",
        ),
        // (through a module that passes names on)
        (
            "p : lib.Props.◌·◌ (other nat) N.ε zero ≡ zero\np = simp N.laws\n",
            "",
        ),
        ("p : N.P.ε ≡ lib.Props.ε nat\np = refl\n", ""),
        ("p : N.P.ε ≡ N.ε\np = refl\n", MISMATCH),
    ] {
        assert_eq!(refusal(TERMS, text), is, "{text}");
    }
}

#[test]
fn a_line_among_declarations_holds_to_the_end_of_its_block() {
    let header = "from lib.Base use ℕ, ◌≡◌, refl\nfrom lib.Mon use Mon, nat, other\nfrom lib.Props nat use ε\n";
    let block = "mod _ (G : Mon ℕ) where\n  abbrev H : Mon ℕ\n  H = other G\n\n  from lib.Note H use ε, ◌⋆◌\n  from lib.Props G use ◌·◌ as ◌∘◌\n  infixl 9 ◌∘◌\n\n";
    for (text, is) in [
        ("  p : ε ≡ lib.Props.ε (other H)\n  p = refl\n", ""),
        ("  p : (ε ⋆ ε ∘ ε) ≡ (ε ⋆ (ε ∘ ε))\n  p = refl\n", ""),
        ("p : ε ≡ lib.Props.ε nat\np = refl\n", ""),
        ("p : ℕ\np = ε ⋆ ε\n", "Scope"),
    ] {
        assert_eq!(refusal(header, &format!("{block}{text}")), is, "{text}");
    }
    let goal = format!(
        "{header}\n{block}  g : (x : ℕ) → lib.Props.◌·◌ G ε x ≡ lib.Props.◌·◌ nat x x\n  g x = ?\n"
    );
    let c = run(&goal);
    let goal = c.decls.last().expect("g").goals[0].goal.as_ref();
    assert_eq!(goal.expect("a type").glued, "ε ∘ x ≡ lib.Props.◌·◌ nat x x");
    for (line, is) in [
        ("from lib.Props {0} use ε as e\n\ny : ℕ\ny = e nat", ""),
        ("from lib.Props ℕ use ε", MISMATCH),
        ("from lib.Props {A = ℕ} use ε", MISMATCH),
        ("from lib.Base ℕ use zero", "Scope"),
        ("from lib.Gone ℕ use ε", "Scope"),
        ("pub from lib.Props nat use ε", "Scope"),
        ("from lib.Props nat use ε as x", "Scope"),
        ("from lib.Props nat ≡ nat use ε", "Scope"),
        // (nor is a private instance looked up for a line)
        (
            "instance i : lib.Base.Some\ni = record { n = ε }\n\nfrom lib.Inst x use T",
            "ImplicitRequired",
        ),
        (
            "instance i : lib.Base.Some\ni = record { n = ε }\n\nfrom lib.Inst ⦃c = i⦄ x use T",
            "",
        ),
        // (constructors of two types share a name, as in the header)
        (
            "from lib.Props nat use W, w\n\nmod _ where\n  from lib.Own {0} use Fml, emp as w\n\n  f : W → Fml\n  f (w n) = w",
            "",
        ),
        ("from lib.Props nat use ε as e\n\ne : ℕ\ne = ε", "Scope"),
        // (what a public signature may not name, it may not name through a line)
        (
            "m : Mon ℕ\nm = nat\n\nuse lib.Props m as M\n\npub p : M.W → ℕ\np w = ε",
            "Scope",
        ),
        (
            "m : Mon ℕ\nm = nat\n\nuse lib.Props m as M\n\npub ruleset r = M.ε-left",
            "Scope",
        ),
        (
            "abbrev m : Mon ℕ\nm = nat\n\nuse lib.Props m as M\n\npub p : M.W → ℕ\np w = ε",
            "",
        ),
    ] {
        let text = format!("x : Type 0\nx = ℕ\n\n{line}\n");
        assert_eq!(refusal(header, &text), is, "{line}");
    }
}

#[test]
fn what_a_block_binds_does_not_leave_it_through_a_set() {
    let header = "from lib.Base use zero, ◌≡◌\n";
    let set = "mod _ {a b} where\n  from lib.Own {b} use count-zero\n  ruleset r = count-zero\n\n";
    for level in ["c", "d"] {
        let text = format!(
            "{set}mod _ {{c d}} where\n  p : lib.Own.count {{{level}}} ≡ zero\n  p = simp r\n"
        );
        assert_eq!(refusal(header, &text), "", "{level}");
    }
}

#[test]
fn an_instance_of_a_line_is_found_in_the_parameters_of_a_block_below_it() {
    let header = "from lib.Base use ℕ, Some\nfrom lib.Mon use nat\n";
    let text = "T : ⦃c : Some⦄ → Type 0\nT = ℕ\n\nfrom lib.Props nat use any\n\nmod _ (x : T) where\n  y : T\n  y = x\n";
    assert_eq!(refusal(header, text), "");
}

#[test]
fn arguments_are_passed_on_under_a_dimension_and_past_a_module_that_does_not_use_its_own() {
    let text = "p : submodule ≡ suc zero\np = refl\n";
    let header =
        "from lib.Base use zero, suc, ◌≡◌, refl\nfrom lib.Twice zero (suc zero) 0 use submodule\n";
    assert_eq!(refusal(header, text), "");
    let header = "from lib.Base use zero, ◌≡◌, refl\nfrom lib.Past 1 use first\n";
    assert_eq!(refusal(header, "p : first ≡ zero\np = refl\n"), "");
}

#[test]
fn a_module_rests_on_the_axioms_among_the_arguments_that_it_passes_on() {
    for line in ["pub from lib.OnAx use first\n", "pub use lib.OnAx.F\n"] {
        let rests_on = run(line).axioms_rested_on();
        let rests_on = Vec::from_iter(rests_on.iter().map(|it| it.whole_name()));
        assert_eq!(rests_on, ["lib.Ax.ax"], "{line}");
    }
}

#[test]
fn a_line_hides_an_instance_with_its_name() {
    let header = "from lib.Base use ℕ, Some\nfrom lib.Own {0} use some\n";
    let text = "k : ⦃c : Some⦄ → ℕ\nk ⦃c⦄ = c.n\n\nfrom lib.Own {1} use some\n\nn : ℕ\nn = k\n";
    assert_eq!(refusal(header, text), "");
}

#[test]
fn lines_of_the_header_that_wait() {
    let through =
        "from lib.Base use ℕ\nfrom lib.Mon use nat\nfrom N use ε\nuse lib.Props nat as N\n";
    assert_eq!(refusal(through, "e : ℕ\ne = ε\n"), "");
    // (a glob leaves out what wants the child's arguments)
    let globbed = "from lib.Base use ℕ, zero\nmod Over\nfrom Over use *\n";
    assert_eq!(refusal(globbed, "e : ℕ\ne = f zero\n"), "");
    let refused = "mod App (n : Nope) where\npub use lib.Props lib.Mon.nat as N\n";
    assert!(run(refused).stopped.is_some());
}

#[test]
fn the_path_of_an_empty_group_is_read() {
    use crate::session::Verdict::Accepted;
    for (text, admitted) in [
        ("from lib.Base use\n", true),
        ("use lib.{Own.{}, Shut.{}}\nuse Prim.{}\n", true),
        ("from B use\nuse lib.Base as B\n", true),
        ("from N use\nuse lib.Props lib.Mon.nat as N\n", true),
        (
            "from lib.Base use zero\nfrom lib.First zero zero use\n",
            true,
        ),
        ("pub from lib.Own .. use\n", true),
        ("pub from lib.Nope .. use\n", false),
        ("from Nope use\n", false),
        ("pub from lib.Nope use\n\nu : Unit {0}\nu = tt\n", false),
        ("use lib.Base.{zero, Nope.{}}\n", false),
        ("from lib.Shut.In use\n", false),
        ("from lib.Nope use\nmod App {a} where\n", false),
        ("from lib.Base use\nmod App (lib : Type 0) where\n", true),
        ("from lib.Base use\nmod App (lib : Nope) where\n", false),
        ("from lib.Base {0} use\n", false),
        ("from lib.First tt tt use\n", false),
        ("u : Unit {0}\nu = tt\n\nfrom lib.First tt tt use\n", false),
        (
            "u : Unit {0}\nu = tt\n\nuse (lib.Own {0}).{emp, No.{}}\n",
            false,
        ),
    ] {
        assert_eq!(run(text).verdict() == Accepted, admitted, "{text}");
    }
}

/// Each module passes two terms on, each over both of its parameters.
#[test]
fn a_use_through_many_modules_costs_no_more_than_through_few() {
    let steps = |depth: usize| {
        let module = |k: usize| match k {
            0 => "mod F0 (A B : Type 0) where\n\npub T : Type 0\nT = A\n".to_string(),
            _ => format!(
                "mod F{k} (A B : Type 0) where\npub use lib.F{} (A → B) (B → A) as N\npub from N use T\n",
                k - 1
            ),
        };
        let modules = (0..=depth).map(|k| (format!("lib.F{k}"), module(k)));
        let map = Map::from_iter(modules.chain([("lib.Base".into(), BASE.into())]));
        // (by two routes it is one name)
        let entry = format!(
            "from lib.Base use ℕ\nfrom lib.F{depth} ℕ ℕ use T, N.T\n\nf : T → T\nf x = x\n"
        );
        antt_terms::with_large_stack(move |stack| {
            let mut resolve = MemoryModules(map);
            let c = check_with(&entry, "lib.App", &mut resolve, CheckOptions::on(stack));
            let f = c.decls.last().expect("f");
            assert_eq!((&*f.name, f.status), ("f", Status::Admitted));
            f.steps.elaboration
        })
    };
    assert_eq!(steps(30), steps(3));
}

#[test]
fn an_instance_stays_while_another_name_means_it() {
    let header = "from lib.Base use ℕ, Some\nfrom lib.Own {0} use some, some as j\n";
    let text =
        "k : ⦃c : Some⦄ → ℕ\nk ⦃c⦄ = c.n\n\nfrom lib.Own {1} use count as some\n\nn : ℕ\nn = k\n";
    assert_eq!(refusal(header, text), "");
}

#[test]
fn both_lines_are_laid_out_once_and_for_all() {
    let slack = "from   package.a.b  {ℓ+1 ,0}  use x\nmod  M  {ℓ}  (A : Type ℓ)  where\nuse c {ℓ}  as  d\nf : A\nf = x\n";
    let laid = "from package.a.b {ℓ + 1, 0} use x\nmod M {ℓ} (A : Type ℓ) where\nuse c {ℓ} as d\n\nf : A\nf = x\n";
    let format = |text: &str| crate::fmt::format(text, antt_terms::StackBudget::UNLIMITED).ok();
    assert_eq!(format(&slack.replace('+', " + ")).as_deref(), Some(laid));
    assert_eq!(format(laid).as_deref(), Some(laid));
    let dots = format("pub from  a.b  ..  use y ,x\nuse c ..  as  d\n");
    assert_eq!(
        dots.as_deref(),
        Some("pub from a.b .. use y, x\nuse c .. as d\n")
    );
    let (path, name) = ("a.b".repeat(20), "c".repeat(30));
    let long = format!("from {path} {{ℓ, 0}}\n    {name} {name} use x\n");
    assert_eq!(format(&long.replace("\n   ", "")), Some(long));
}

/// The print of `text`, driven through an entry as `lib.Use`. The text is admitted whole, the builder makes the same groups, and the print reads back.
#[track_caller]
fn printed(text: &str) -> String {
    let dir = std::env::temp_dir().join(format!("antt-applied-{}", std::process::id()));
    let src = dir.join("src");
    for folder in ["Shut", "Hid", "Veil"] {
        std::fs::create_dir_all(src.join(folder)).expect("a folder");
    }
    let mut all = modules();
    all.retain(|it| !it.0.starts_with("lib.App."));
    all.push(("lib.Use", text));
    let mut root = String::new();
    for (name, text) in all {
        let name = &name["lib.".len()..];
        if !name.contains('.') {
            root += &format!("pub mod {name}\n");
        }
        let file = src.join(format!("{}.antt", name.replace('.', "/")));
        std::fs::write(file, text).expect("written");
    }
    std::fs::write(src.join("Lib.antt"), root).expect("written");
    std::fs::write(dir.join("antt-project.json"), "{\"name\": \"lib\"}").expect("written");
    let (path, text) = (src.join("Use.antt"), text.to_string());
    let (held, first) = antt_terms::with_large_stack(move |stack| {
        let first = super::entry::printed(&path, &text, stack, None, false).expect("driven");
        let admitted = first.statuses.iter().all(|it| it.1 == Status::Admitted);
        assert!(admitted, "{text}: {:?}", first.errors);
        super::entry::replayed_through_the_builder(&path, &text, stack, None);
        (super::print::held(&path, stack, None), first.print.text)
    });
    _ = std::fs::remove_dir_all(&dir);
    assert!(matches!(held, Ok(Some(_))), "{first}: {held:?}");
    first
}

#[test]
fn lines_that_give_terms_are_printed_and_read_back() {
    const HEAD: &str = "from lib.Base use ℕ, zero, ◌≡◌, refl\nfrom lib.Mon use Mon, nat, other\n";
    const LINE: &str = "mod Use {a} {X : Type a} (G : Mon X) where\n";
    for (text, parts) in [
        (
            "from lib.Props {a} G use ◌·◌, ε, W, w, R, twice, laws\nuse lib.Props (other G) as O\nuse lib.Note nat as N\n\np : (x : X) → ε · (ε · x) ≡ x\np x = simp laws\n\nq : (x : X) → O.◌·◌ O.ε x ≡ x\nq = O.ε-left\n\nf : R → W\nf r = w (R.it r)\n\nn : (x y : W) → Id W x y → Type a\nn = W.NoConfusion {0} X\n\ns : X → X\ns = ε ·◌\n\nt : X → X\nt x = twice {0} zero x\n\nu : N.P.ε ≡ lib.Props.ε nat\nu = refl\n",
            &[
                "\nmod Use {a} {X : Type a} (G : Mon X) where\nfrom lib.Props {a} G use R, W, laws, twice, ε, ◌·◌\n",
                "\nfrom lib.Props (other G) use ε as ε', ε-left, ◌·◌ as ◌·'◌\n",
                "\nfrom lib.Note nat use P.ε as ε''\n\np :",
                "(R.it r)",
            ][..],
        ),
        // (two blocks bring one name; a line that brings nothing brings the module; an instance stays behind the module's name)
        (
            "mod _ (H : Mon ℕ) where\n  from lib.Note H use ◌⋆◌\n\n  mod _ (p : (zero ⋆ zero) ≡ zero) where\n    y : ℕ\n    y = zero ⋆ zero\n\nmod _ (K : Mon ℕ) where\n  from lib.Note K use ◌⋆◌\n  from lib.Props K use ε\n  use lib.Props G as Q\n\n  z : ℕ\n  z = zero ⋆ (Q.any).n\n",
            &[
                "  from lib.Note H use ◌⋆◌\n",
                "  from lib.Note K use ◌⋆◌\n  use lib.Props K\n  use lib.Props G as Props'\n",
                "Props'.any",
            ],
        ),
        // (the library's name is hidden; a `do` block looks its operator up)
        (
            "mod _ (S : Type 0) (lib : S → S) where\n  from package.lib.Bind S use ◌>>=◌\n\n  both : S → S × S\n  both = do\n    x ← lib\n    y ← lib\n    λ s. (x, y)\n",
            &["from package.lib.Bind S use ◌>>=◌", "both = do x ← lib;"],
        ),
        // (a name that gives no right to unfold does not stand on an `unfolding` line)
        (
            "use lib.Unf {a} as U\nfrom lib.UnfF {a} use e\n\nc : e ≡ zero\nunfolding lib.Unf.e\nc = refl\n",
            &["c : e ≡ zero\nunfolding lib.Unf.e\n"],
        ),
        // (no name is brought that begins a path)
        (
            "from lib.Odd zero use lib as l, Prim as p\n\nn : ℕ × ℕ\nn = (l, p)\n",
            &["from lib.Odd zero use Prim as Prim', lib as lib'"],
        ),
        // (names that other modules pass on with their terms: behind one of two rows for a module, from a private child, by a row)
        (
            "use lib.Two nat as T\nuse lib.Shut zero as S\nuse lib.Far0\n\nx : ℕ × ℕ × ℕ\nx = (T.P.ε, T.Q.ε, Far0.F.first)\n\ny : S.v ≡ zero\nunfolding S.v\ny = refl\n",
            &["use P.ε, Q.ε as ε'\n", "unfolding v\n"],
        ),
        (
            "from lib.Zero use first\nuse lib.Lift {a} as L\n\np : first ≡ zero\np = refl\n\nq : L.R → ℕ\nq r = L.◌⋆◌ (L.R.it r) zero\n",
            &["p : first ≡ zero", "q r = ◌⋆◌ (L.R.it r) zero"],
        ),
        // (a constructor and a name to unfold behind names that lack their arguments)
        (
            "from lib.Hid {0} zero use len, L\nfrom lib.Shut zero use v\n\nx : ℕ\nx = len L.[]\n\ny : zero ≡ zero\nunfolding v\ny = refl\n",
            &["x = len Hid.[]", "unfolding Shut'.v"],
        ),
        // (behind a plain row, at moved levels, and an instance)
        (
            "x : ℕ × ℕ\nx = (lib.Plain.Z.first, (lib.Plain.N.any).n)\n",
            &["from lib.Plain.Z use first", "(lib.Plain.N.any).n"],
        ),
        (
            "use lib.Rows {a} as R\n\ny : Type (a + 2)\ny = R.Up.A.it\n",
            &["from lib.Rows {a} use Up.A.it"],
        ),
        // (a name that passes nothing, behind a module that is applied)
        (
            "x : ℕ\nx = lib.Via.P.one\n",
            &["use lib.Via\n", "x = Via.P.one"],
        ),
        // (a variable has the name of the stated line, which is not stated again)
        (
            "use lib.Lift {a} as R\nuse lib.Face {a} as F\n\ny : ℕ\ny = (F.Up.some).n\n\nz : ℕ → ℕ\nz F = F\n",
            &["y = (F.Up.some).n"],
        ),
    ] {
        let print = printed(&format!("{HEAD}{LINE}{text}"));
        for part in parts {
            assert!(print.contains(part), "{part} in {print}");
        }
    }
    let lines = "pub from lib.Props .. use W, ε\npub use lib.Dots .. as D\n";
    assert_eq!(printed(lines), lines);
    // (of two modules that take the terms, the one that has the name)
    let print = printed(&format!(
        "{HEAD}from lib.Few use ε\nfrom lib.Dots nat use W\n\nx : W → ℕ\nx _ = ε nat\n"
    ));
    assert!(print.contains("\nfrom lib.Dots nat use W\n"), "{print}");
}

/// A plug-in that builds `H.Goals`, a `mod … where` line over `ℓ` with two abbreviations of `L.Own.Holds {ℓ}`, and `H.Face`, such a line and a `use` line alone.
struct Host;

fn at_the_first_plus(n: u32) -> crate::ast::Passes {
    use antt_terms::level::{Level, LevelParam};
    crate::ast::Passes::new(vec![Some(Level::param(LevelParam(0), n))])
}

fn both_levels() -> Vec<Option<antt_terms::level::Level>> {
    let param = |k| antt_terms::level::Level::param(antt_terms::level::LevelParam(k), 0);
    vec![Some(param(0)), Some(param(1))]
}

const READ: &str = "at (at {0} Holds emp) (emp ∗ emp)";
const TWIN: &str = "T.Below (λ _. T) T.c";
const TWINS: [&str; 5] = [
    "L.Twin.{T}",
    "L.Face.{count, counts}",
    "L.Face.Up",
    "L.Zero.{count-zero}",
    PROVES[1],
];

impl Plugin for Host {
    fn root(&self) -> &str {
        "H"
    }
    fn describe(&self) -> String {
        "a host of levels".into()
    }
    fn children(&self, name: &str) -> Option<Vec<Child>> {
        Some(Child::among(
            "H.Goals H.Face H.Over H.Hole H.Let H.Cites H.Answer H.Block H.Below H.Empty H.Same H.Lacks H.Other H.Twin H.Dots H.More H.Named H.Nor H.Two"
                .split(' '),
            name,
        ))
    }
    fn module(&self, name: &str) -> Result<PluginModule, String> {
        let built = match name {
            "H.Goals" => BuiltModule {
                stretches: vec![Stretch::at_the_margin(READ, crate::span::Handle(0))],
                reads: super::leaves(&["L.Own.{Holds, at, emp, ◌∗◌}", "L.Block.{x}"]),
                ..BuiltModule::default()
            },
            "H.Face" | "H.Same" => BuiltModule {
                uses: vec![super::stated_use(UseLine {
                    applied: Some(match name {
                        "H.Face" => (2, at_the_first_plus(1)),
                        _ => (2, at_the_first_plus(0)),
                    }),
                    ..UseLine::new("L.Own.holds", None, true, false, Span::default())
                })],
                ..BuiltModule::default()
            },
            "H.Over" | "H.Hole" => BuiltModule {
                stretches: ["ε · ε ≡ ε", "let p : ε · ε ≡ ε = ? in ε ≡ ε"]
                    .map(|text| Stretch::at_the_margin(text, crate::span::Handle(0)))
                    .into(),
                reads: super::leaves(&[
                    "L.Props.{ε, ◌·◌}",
                    "L.Base.{◌≡◌}",
                    "L.Mon.{Mon}",
                    "L.Base.{ℕ}",
                ]),
                ..BuiltModule::default()
            },
            "H.Let" => BuiltModule {
                stretches: (UNDER_A_LET.iter().flat_map(|it| [it.1, it.2]))
                    .map(|text| Stretch::at_the_margin(text, crate::span::Handle(0)))
                    .collect(),
                reads: super::leaves(&[AROUND, &["L.Note.{ε}"]].concat()),
                ..BuiltModule::default()
            },
            "H.Cites" => BuiltModule {
                stretches: vec![Stretch::at_the_margin("W", crate::span::Handle(0))],
                reads: super::leaves(&["L.Again.{W}"]),
                ..BuiltModule::default()
            },
            "H.Answer" | "H.Block" | "H.Below" | "H.Other" => BuiltModule {
                stretches: ["count ≡ zero", "simp counts"]
                    .map(|text| Stretch::at_the_margin(text, crate::span::Handle(0)))
                    .into(),
                uses: [
                    match name {
                        "H.Other" => ("H.Goals", Some("goal"), 2, 1),
                        "H.Below" => ("L.Round.Goals", Some("goal"), 2, 0),
                        _ => ("H.Goals", Some("goal"), 2, 0),
                    },
                    ("L.Own.count", None, 2, 0),
                ]
                .map(|(path, rename, names, up)| UseLine {
                    applied: Some((names, at_the_first_plus(up))),
                    ..UseLine::new(path, rename.map(nm), false, false, Span::default())
                })
                .map(super::stated_use)
                .into(),
                reads: super::leaves(&[PROVES[0], PROVES[1], "H.Goals.{built}"]),
                ..BuiltModule::default()
            },
            "H.Twin" => BuiltModule {
                stretches: [
                    "Type 0",
                    TWIN,
                    "count ≡ zero",
                    "simp counts",
                    "Type 0",
                    "Up.count-zero ≡ Up.count-zero",
                    "Type 0",
                    "count-zero ≡ count-zero",
                ]
                .map(|text| Stretch::at_the_margin(text, crate::span::Handle(0)))
                .into(),
                uses: vec![super::stated_use(UseLine::new(
                    "L.Twin",
                    None,
                    false,
                    false,
                    Span::default(),
                ))],
                reads: super::leaves(&TWINS),
                ..BuiltModule::default()
            },
            "H.Dots" | "H.More" | "H.Named" => BuiltModule {
                uses: [
                    ("L.Note.ε", crate::ast::Passes::same()),
                    ("L.Note.P", crate::ast::Passes::same()),
                    match name {
                        "H.Named" => ("L.Own.count", at_the_first_plus(0)),
                        _ => ("L.Note.laws", crate::ast::Passes::same()),
                    },
                ]
                .map(|(path, passes)| UseLine {
                    applied: Some((2, passes)),
                    form: Some(match path {
                        "L.Note.P" => LeafForm::Module,
                        _ => LeafForm::Item,
                    }),
                    ..UseLine::new(path, None, true, false, Span::default())
                })
                .map(super::stated_use)
                .into(),
                ..BuiltModule::default()
            },
            "H.Nor" => BuiltModule {
                reads: Vec::from_iter(super::leaves(&["L.Note.{ε}"]).into_iter().map(|leaf| {
                    let applied = Some((2, crate::ast::Passes::same()));
                    GuestUse { applied, ..leaf }
                })),
                ..BuiltModule::default()
            },
            "H.Two" => BuiltModule {
                uses: vec![super::stated_use(UseLine {
                    applied: Some((2, crate::ast::Passes::new(both_levels()))),
                    ..UseLine::new("L.Two.T", None, true, false, Span::default())
                })],
                ..BuiltModule::default()
            },
            "H.Empty" => BuiltModule::default(),
            "H.Lacks" => BuiltModule {
                uses: vec![super::stated_use(UseLine::new(
                    "H.Face.holds",
                    None,
                    false,
                    false,
                    Span::default(),
                ))],
                ..BuiltModule::default()
            },
            _ => return Err("a node".into()),
        };
        Ok(PluginModule::new(Some(built), Vec::new(), name))
    }
    fn build(&self, _: &Bracket<'_>, _: &mut Scope<'_, '_, '_>) -> Result<Node, Refusal> {
        unreachable!("no module has syntax")
    }
    fn format(&self, _: &Bracket<'_>, _: &mut FmtScope<'_>) -> Result<String, Refusal> {
        unreachable!("no module has syntax")
    }
    fn fill<'t>(
        &self,
        name: &str,
        mut m: Filling<'_, 't>,
        mut names: NameTable<'_, 't>,
    ) -> Result<(), Refusal> {
        if let Some(nth) = ["H.Over", "H.Hole"].iter().position(|it| *it == name) {
            return over_a_monoid(m, names, nth);
        }
        if name == "H.Let" {
            return under_a_let(m, names);
        }
        if ["H.Answer", "H.Block", "H.Below", "H.Other"].contains(&name) {
            return an_answer(m, names, name == "H.Block");
        }
        if name == "H.Cites" {
            let (at, uses) = (m.stretch(0), super::leaves(&["L.Again.{W}"]));
            let scope = GuestScope {
                uses,
                ..GuestScope::default()
            };
            let mut g = m.builder().group(&[], &[]);
            let body = m.term(&mut names, &mut g, at, &scope)?;
            let ty = g.universe(Level::num(0), at);
            let f = names.given(&nm("cites"), "the host", at)?;
            g.clause(Lhs::Alias, body, Vec::new(), at);
            m.submit(&names, &g.function(f, ty).expect("closes"));
        }
        if name == "H.More" {
            let at = Span::default();
            let mut g = m.builder().group(&[], &[]);
            let (ty, body) = (g.universe(Level::num(1), at), g.universe(Level::num(0), at));
            let f = names.given(&nm("more"), "the host", at)?;
            g.clause(Lhs::Alias, body, Vec::new(), at);
            m.submit(&names, &g.function(f, ty).expect("closes"));
        }
        if name == "H.Two" {
            let mut level = |it| names.given(&nm(it), "the host", Span::default());
            _ = m.builder().module_line(&[level("a")?, level("b")?]);
        }
        if ["H.Empty", "H.Face", "H.Same"].contains(&name) {
            let level = names.given(&nm("ℓ"), "the host", Span::default())?;
            _ = m.builder().module_line(&[level]);
        }
        if name != "H.Goals" && name != "H.Twin" {
            return Ok(());
        }
        let (at, mut builder) = (m.stretch(0), m.builder());
        let level = names.given(&nm("ℓ"), "the host", at)?;
        let block = (builder.module_line(&[level]).module_header(Vec::new(), at)).expect("closes");
        if name == "H.Twin" {
            let scope = GuestScope {
                uses: Vec::from_iter(super::leaves(&TWINS).into_iter().map(applied)),
                ..GuestScope::default()
            };
            for (k, name) in [(0, "goal"), (2, "proof"), (4, "up"), (6, "low")] {
                let mut g = builder.group(&[level], &[&block]);
                let ty = m.term(&mut names, &mut g, m.stretch(k), &scope)?;
                let body = m.term(&mut names, &mut g, m.stretch(k + 1), &scope)?;
                let f = names.given(&nm(name), "the host", at)?;
                g.clause(Lhs::Alias, body, Vec::new(), at);
                m.submit(&names, &g.function(f, ty).expect("closes"));
            }
            return Ok(());
        }
        let leaves = super::leaves(&["L.Own.{Holds, at, emp, ◌∗◌}"]);
        let scope = GuestScope {
            uses: leaves.into_iter().map(applied).collect(),
            ..GuestScope::default()
        };
        for goal in ["read", "built"] {
            let mut g = builder.group(&[level], &[&block]);
            let body = match goal {
                "read" => m.term(&mut names, &mut g, at, &scope)?,
                _ => {
                    let holds = m.named("L.Own", &nm("Holds"))[0].global;
                    assert_eq!(m.levels_taken(holds), 1);
                    let in_a_block = m.named("L.Block", &nm("x"))[0].global;
                    assert_eq!(m.levels_taken(in_a_block), 0);
                    g.global_at(holds, at_the_first_plus(0), at)
                }
            };
            let ty = g.universe(Level::num(0), at);
            let f = names.given(&nm(goal), "the host", at)?;
            g.clause(Lhs::Alias, body, Vec::new(), at);
            m.submit(&names, &g.function(f, ty).expect("closes"));
        }
        Ok(())
    }
}

/// `leaf` at the first level, if its module takes one.
fn applied(leaf: GuestUse) -> GuestUse {
    let takes = !["Base", "Zero"].contains(&leaf.path[1].canonical());
    GuestUse {
        applied: takes.then(|| (2, at_the_first_plus(0))),
        ..leaf
    }
}

const PROVES: [&str; 2] = ["L.Own.{count, counts}", "L.Base.{zero, ◌≡◌}"];

/// A statement by a stated line's name and a proof by a set, under a `mod … where` line; with a declaration `before` it, or none.
fn an_answer<'t>(
    mut m: Filling<'_, 't>,
    mut names: NameTable<'_, 't>,
    before: bool,
) -> Result<(), Refusal> {
    let (at, mut builder) = (m.stretch(0), m.builder());
    assert_eq!((m.takes("H.Goals"), m.takes("L.Base")), (Some(1), Some(0)));
    let level = names.given(&nm("w"), "the host", at)?;
    let block = (builder.module_line(&[level]).module_header(Vec::new(), at)).expect("closes");
    let scope = GuestScope {
        uses: super::leaves(&PROVES).into_iter().map(applied).collect(),
        ..GuestScope::default()
    };
    for name in ["before", "goal'", "proof"]
        .into_iter()
        .skip(usize::from(!before))
    {
        let mut g = match name {
            "before" => builder.group(&[], &[]),
            _ => builder.group(&[level], &[&block]),
        };
        let (ty, body) = match name {
            "before" => (g.universe(Level::num(1), at), g.universe(Level::num(0), at)),
            "proof" => (
                m.term(&mut names, &mut g, at, &scope)?,
                m.term(&mut names, &mut g, m.stretch(1), &scope)?,
            ),
            _ => {
                let built = m.named("H.Goals", &nm("built"))[0].global;
                let ty = g.universe(Level::num(0), at);
                (ty, g.global_at(built, at_the_first_plus(0), at))
            }
        };
        let f = names.given(&nm(name), "the host", at)?;
        g.clause(Lhs::Alias, body, Vec::new(), at);
        m.submit(&names, &g.function(f, ty).expect("closes"));
    }
    Ok(())
}

/// `mod Over (G : Mon ℕ) where`, `from L.Props G use ε, ◌·◌`, and `goal`, the `nth` stretch, which is read under that line.
fn over_a_monoid<'t>(
    mut m: Filling<'_, 't>,
    mut names: NameTable<'_, 't>,
    nth: usize,
) -> Result<(), Refusal> {
    use crate::build::{Argument, Bind, Var};
    let (at, mut builder) = (Span::new(0, 2), m.builder());
    let [mon, nat] =
        [("L.Mon", "Mon"), ("L.Base", "ℕ")].map(|(of, it)| m.named(of, &nm(it))[0].global);
    let name = Var::given(&mut names, &nm("G"), "the host", at)?;
    let mut header = builder.module_line(&[]);
    let (mon, nat) = (header.global(mon, at), header.global(nat, at));
    let ty = header.app(mon, Argument::Explicit(nat), at);
    let kind = crate::ast::BinderKind::Explicit;
    let block = header.module_header(vec![Bind::Named { name, kind, ty }], at);
    let block = block.expect("closes");
    let again = builder.module_line(&[]).module_header(Vec::new(), at);
    assert!(again.is_err(), "an entry has one line");
    let made = names.generated(&nm("module"), "the host", at)?;
    let takes = builder.group(&[], &[&block]).parameters(made, at);
    m.comment("over a monoid")?;
    m.submit(&names, &takes.expect("closes"));
    let mut g = builder.group(&[], &[&block]);
    let head = g.global(m.parameters_of("L.Props").expect("it binds terms"), at);
    let given = g.local(name, at);
    let value = g.app(head, Argument::Explicit(given), at);
    let made = names.generated(&nm("props"), "the host", at)?;
    let line = m.submit(&names, &g.arguments(value, made).expect("closes"));
    let step = antt_text::show::Step::Terms(line.generated[0].1.0);
    let mut uses = super::leaves(&["L.Props.{ε, ◌·◌}", "L.Base.{◌≡◌}"]);
    for leaf in &mut uses[..2] {
        leaf.applied = Some((2, crate::ast::Passes::by([step.clone()])));
    }
    let scope = GuestScope {
        uses,
        ..GuestScope::default()
    };
    let mut g = builder.group(&[], &[&block]);
    let whole = m.stretch(nth);
    let body = m.term(&mut names, &mut g, whole, &scope)?;
    let ty = g.universe(Level::num(0), at);
    let f = names.given(&nm("goal"), "the host", at)?;
    g.clause(Lhs::Alias, body, Vec::new(), at);
    m.submit(&names, &g.function(f, ty).expect("closes"));
    Ok(())
}

const AROUND: &[&str] = &["L.Props as P", "L.Base.{ℕ, ◌≡◌}", "L.Mon.{Mon, nat, other}"];
const LEFT: &str = "(G : Mon ℕ) → (x : ℕ) → P.◌·◌ G (P.ε G) x ≡ x";
/// A tree whose module is given `G`, a type, a term that is read under `λ G`, and whether it has the type. The last three are given another module's arguments, a blank, and nothing.
const UNDER_A_LET: [(&str, &str, &str, bool); 19] = [
    ("L.Props.{ε}", "Mon ℕ → ℕ", "G.e", true),
    ("L.Props.{ε-left}", LEFT, "ε-left", true),
    ("L.Props.{laws}", LEFT, "λ x. simp laws", true),
    ("L.Props as N", LEFT, "λ x. N.ε-left x", true),
    (
        "L.Props.{ε, ◌·◌, ε-left}",
        LEFT,
        "λ G. let p : ε · G ≡ G = ε-left G in p",
        true,
    ),
    (
        "L.Props.{ε-left}",
        "(G : Mon ℕ) → {x : ℕ} → P.◌·◌ G (P.ε G) x ≡ x",
        "λ {x}. ε-left x",
        true,
    ),
    (
        "L.Props.{ε, ◌·◌}",
        "Mon ℕ → ℕ → ℕ",
        "elim [ ℕ.zero ↦ ε | ℕ.suc k ↦ k · ε ]",
        true,
    ),
    (
        "L.Props.{ε, W, w, twice}",
        "(G : Mon ℕ) → P.W G",
        "let a : W = w (twice ε ε) in a",
        true,
    ),
    (
        "L.Props.{ε, ε-left}",
        "(G : Mon ℕ) → (n : ℕ) → P.◌·◌ G (P.ε G) n ≡ n",
        "λ n. elim n [ ℕ.zero ↦ rw ε-left | m ↦ search ε-left ]",
        true,
    ),
    ("L.Props.{any}", "Mon ℕ → ℕ", "any.n", true),
    ("L.Props.{twice}", "Mon ℕ → ℕ → ℕ", "twice {0} ℕ.zero", true),
    (
        "L.Props.{R, ε}",
        "(G : Mon ℕ) → P.R G → ℕ × P.R G",
        "λ r. (R.it r, record { it = ε })",
        true,
    ),
    (
        "L.Note.{ε-left}",
        "(G : Mon ℕ) → (x : ℕ) → P.◌·◌ (other G) (P.ε (other G)) x ≡ x",
        "ε-left",
        true,
    ),
    ("L.Note.{ε-left}", LEFT, "ε-left", false),
    (
        "L.Props.{ε-left}",
        "Mon ℕ → (x : ℕ) → P.◌·◌ nat (P.ε nat) x ≡ x",
        "ε-left",
        false,
    ),
    ("L.Props.{ε}", "Mon ℕ → ℕ", "let p : ε ≡ ε = ? in ε", false),
    ("L.Note|L.Props.{ε}", "Mon ℕ → ℕ", "ε", false),
    ("L.Props.{ε-left}", LEFT, "ε-left", false),
    ("L.Props.{ε}", "Mon ℕ → ℕ", "ε", false),
];

fn under_a_let<'t>(mut m: Filling<'_, 't>, mut names: NameTable<'_, 't>) -> Result<(), Refusal> {
    use crate::build::{Argument, LamBind, Let, LetBind, Var};
    for (k, (tree, ..)) in UNDER_A_LET.into_iter().enumerate() {
        let (at, mut g) = (m.stretch(2 * k), m.builder().group(&[], &[]));
        let mut scope = GuestScope {
            uses: super::leaves(AROUND),
            ..GuestScope::default()
        };
        let ty = m.term(&mut names, &mut g, at, &scope)?;
        let monoid = Var::given(&mut names, &nm("G"), "the host", at)?;
        let line = Var::generated(&mut names, &nm("line"), "the host", at)?;
        let (module, tree) = tree.split_once('|').unwrap_or((tree, tree));
        let module = module.split([' ', '{']).next().expect("a path");
        let takes = m.parameters_of(module.trim_end_matches('.'));
        let takes = takes.expect("it binds terms");
        let applied = Some((2, line.gives(takes)));
        let leaves = super::leaves(&[tree]).into_iter();
        (scope.uses).extend(leaves.map(|it| crate::session::entry::GuestUse {
            applied: applied.clone(),
            ..it
        }));
        scope.locals.push((nm("G"), monoid));
        let body = m.term(&mut names, &mut g, m.stretch(2 * k + 1), &scope)?;
        let mut value = g.global(takes, at);
        if k + 1 < UNDER_A_LET.len() {
            let given = match k + 2 < UNDER_A_LET.len() {
                true => g.local(monoid, at),
                false => g.placeholder(at),
            };
            value = g.app(value, Argument::Explicit(given), at);
        }
        let (pat, ty_) = (LetBind::Arguments(line), None);
        let parts = Let {
            pat,
            ty: ty_,
            value,
            body,
        };
        let body = g.let_below_implicits(parts, at);
        let body = g.lam(vec![LamBind::Name(monoid)], body, at);
        g.clause(Lhs::Alias, body, Vec::new(), at);
        let f = names.given(&nm(&format!("f{k}")), "the host", at)?;
        m.submit(&names, &g.function(f, ty).expect("closes"));
    }
    Ok(())
}

#[test]
fn a_hosts_modules_are_taken_at_levels_and_its_leaves_give_them() {
    let checked = |text: &str, root: &'static str| {
        let in_l = |text: &str| text.replace("lib.", "L.");
        let files = [
            (
                "L",
                "pub mod Base\npub mod Own\npub mod Mon\npub mod Props\npub mod Block\npub mod Private\npub mod Again\npub mod Round\npub mod Twin\npub mod Face\npub mod Zero\npub mod Note\npub mod Two\n"
                    .to_string(),
            ),
            (
                "L.Block",
                "mod _ {a} where\n  pub x : Type (a + 1)\n  x = Type a\n".to_string(),
            ),
            ("L.Private", "use L.Props L.Mon.nat as N\npub from N use W\n".to_string()),
            ("L.Again", "pub from L.Private use W\n".to_string()),
            ("L.Round", "mod Round {k} where\npub use H.Goals {k}\n".to_string()),
            (
                "L.Twin",
                "mod Twin {k} where\n\npub data T : Type 0 where\n  c : T\n  n : T → T\n\npub data U : Type 0 where\n  c : U\n".to_string(),
            ),
            ("L.Face", in_l(FACE)),
            ("L.Note", in_l(NOTE)),
            (
                "L.Two",
                "mod Two {a b} where\n\nabbrev pub T : Type ((a ⊔ b) + 1)\nT = Type (a ⊔ b)\n".to_string(),
            ),
            ("L.Zero", "pub from L.Own {0} use count-zero\n".to_string()),
            ("L.Mon", in_l(MON)),
            ("L.Props", in_l(PROPS)),
            ("L.Base", in_l(BASE)),
            ("L.Own", in_l(OWN)),
            ("A", text.to_string()),
        ];
        antt_terms::with_large_stack(move |stack| {
            let texts = MemoryModules(Map::from_iter(files.map(|(n, t)| (n.to_string(), t))));
            let plugins = Plugins::new(vec![Arc::new(Host)]).expect("one");
            let mut resolve = WithPlugins::new(Box::new(texts), plugins).expect("roots");
            // (by the headers alone, a line that states a level is no way to its item)
            let (opts, hosts) = (CheckOptions::on(stack), ["H".to_string()]);
            let ways = crate::session::passed_on_below("H", &hosts, &mut resolve, &opts);
            let ways = ways
                .iter()
                .map(|it| format!("{}.{}", it.holder, it.spelling));
            let ways = Vec::from_iter(ways.filter(|it| !["H.M", "H.N"].contains(&&it[..3])));
            assert_eq!(ways, ["H.Dots.laws", "H.Dots.ε"]);
            let roots = [root.to_string()];
            let c = print_modules(&roots, &mut resolve, CheckOptions::on(stack)).expect("opens");
            let root = c.checked.module(root).expect("the root");
            let refused = ["H.Lacks", "H.Named", "H.Nor"].contains(&&*root.name);
            assert_eq!(root.stopped.is_some(), refused, "{root:?}");
            (
                root.decls.clone(),
                c.prints.into_iter().map(|it| it.1.text).collect::<String>(),
            )
        })
    };
    let statuses = |text: &str| {
        Vec::from_iter(
            checked(text, "A")
                .0
                .iter()
                .map(|d| d.status == Status::Admitted),
        )
    };
    let with_a_hole = checked("", "H.Hole").0.pop().expect("goal");
    let goal = with_a_hole.goals[0].goal.as_ref().expect("a type");
    assert_eq!(goal.glued, "ε · ε ≡ ε");
    // (through a private line of a module that the host does not state)
    assert_eq!(checked("", "H.Cites").0[0].status, Status::Admitted);
    let print = checked("", "H.Goals").1;
    let read =
        "\nread = Own.at {ℓ, _} (Own.at {ℓ, 0} (Own.Holds {ℓ}) Own.emp) (Own.emp ∗ Own.emp)\n";
    assert!(!print.contains("does not read back"), "{print}");
    assert!(
        print.contains(read)
            && print.contains("\nmod Goals {ℓ} where\n")
            && print.contains("\nfrom L.Own {ℓ} use ◌∗◌\n"),
        "{print}"
    );
    assert_eq!(
        checked("", "H.Face").1,
        "mod Face {ℓ} where\npub from L.Own {ℓ + 1} use holds\n"
    );
    for (module, line) in [
        ("H.Answer", "\nmod Answer {w} where\n"),
        ("H.Block", "\nmod _ {w} where\n"),
    ] {
        let (decls, print) = checked("", module);
        assert!(
            decls.iter().all(|d| d.status == Status::Admitted),
            "{decls:?}"
        );
        let lines = [
            "use H.Goals {w} as goal",
            "from L.Own {w} use count",
            "goal' = goal.built",
        ];
        for part in lines
            .into_iter()
            .chain([line, ": count ≡ ", "proof = simp counts"])
        {
            assert!(print.contains(part), "{part} in {print}");
        }
        // (in a block the stated lines make no row of the module's table, and the print says so)
        let said = (print.contains("read back"), print.contains("left out"));
        assert_eq!(said, (module == "H.Block", false), "{print}");
    }
    let print = checked("", "H.Below").1;
    for part in ["use Round.Goals as goal\n", "\nuse L.Round {w}\n"] {
        assert!(print.contains(part), "{part} in {print}");
    }
    assert!(!print.contains("read back"), "{print}");
    // (it is checked as the module `A`)
    let as_a = |print: &str, own: &str| print.replace(&format!("mod {own} "), "mod A ");
    assert_eq!(statuses(&as_a(&print, "Below")), [true; 2]);
    let print = checked("", "H.Other").1;
    assert!(print.contains("= H.Goals.built {w}\n"), "{print}");
    // (a derived name at levels, one of two constructors that share a name behind a stated module, and names that a module passes on at other levels)
    let print = checked("", "H.Twin").1;
    for part in [
        "\ngoal = Twin.T.Below {ℓ, _} (λ _. Twin.T {ℓ}) Twin.T.c\n",
        "\nfrom L.Face {ℓ} use count, counts\n",
        "\nproof = simp counts\n",
        "\nfrom L.Face {ℓ} use Up.count-zero\n",
        "\nfrom L.Zero use count-zero as count-zero'\n",
    ] {
        assert!(print.contains(part), "{part} in {print}");
    }
    assert!(!print.contains("read back"), "{print}");
    assert_eq!(statuses(&as_a(&print, "Twin")), [true; 4]);
    assert_eq!(checked("", "H.Empty").1, "mod Empty {ℓ} where\n");
    // (a stated line that lacks levels is refused)
    checked("", "H.Lacks");
    assert_eq!(
        checked("", "H.Dots").1,
        "pub from L.Note .. use ε\npub use Note.P\npub from L.Note .. use laws\n-- the `use` lines below are this print's own: the module states none of them\nuse L.Note ..\n"
    );
    let text = "from L.Base use ◌≡◌, refl\nfrom L.Mon use nat, other\nfrom H.Dots nat use ε, P.ε as e\n\np : ε ≡ L.Props.ε (other nat)\np = refl\n\nq : e ≡ L.Props.ε nat\nq = refl\n\nno : e ≡ ε\nno = refl\n";
    assert_eq!(statuses(text), [true, true, true, false]);
    assert_ne!(checked("", "H.More").0[0].status, Status::Admitted);
    checked("", "H.Named");
    checked("", "H.Nor");
    let text =
        "from H.Two {0, 1} use T\nuse H.Two\n\nt : T\nt = Type 0\n\nu : Two.T {1, 0}\nu = Type 0\n";
    assert_eq!(statuses(text), [true; 2]);
    assert!(statuses("use H.Empty {0} as goal\n").is_empty());
    let text = "mod A {a} where\nuse H.Goals {a + 1} as goal\nfrom H.Face {a} use holds\n\nr : goal.read\nr = holds\n\nb : goal.built\nb = holds\n\nno : goal.read\nno = L.Own.holds {a}\n";
    assert_eq!(statuses(text), [true, true, false]);
    let print = checked("", "H.Over").1;
    let lines =
        "\n-- over a monoid\nmod Over (G : Mon.Mon Base.ℕ) where\nfrom L.Props G use ε, ◌·◌\n";
    assert!(
        print.contains(lines) && print.ends_with("goal = ε · ε ≡ ε\n"),
        "{print}"
    );
    assert_eq!(statuses(&as_a(&print, "Over")), [true; 3]);
    let (decls, under) = checked("", "H.Let");
    let admitted = Vec::from_iter(decls.iter().map(|d| d.status == Status::Admitted));
    let said = Vec::from_iter(decls.iter().flat_map(|d| &d.errors).map(|e| e.words()));
    assert_eq!(admitted, UNDER_A_LET.map(|it| it.3), "{said:?}");
    let goal = decls[15].goals[0].goal.as_ref().expect("a type");
    assert_eq!(decls[15].goals[0].context.len(), 1);
    assert_eq!(goal.glued, "P.ε G ≡ P.ε G");
    for it in &decls[16..] {
        let code = it.errors[0].message.matter().map(|it| it.code());
        assert_eq!(code, Some("arguments-of-an-import-are-not-there"));
    }
    let left_out = under.matches("is left out of this print").count();
    assert_eq!(left_out, UNDER_A_LET.len(), "{under}");
    let text = "from L.Mon use nat, other\nfrom H.Over nat use goal\n\nt : goal\nt = L.Props.ε-left nat (L.Props.ε nat)\n\nno : goal\nno = L.Props.ε-left (other nat) (L.Props.ε (other nat))\n";
    assert_eq!(statuses(text), [true, true, false]);
}

#[test]
fn what_stands_under_a_hosts_let_goes_with_the_modules_line() {
    let room = super::axioms::Room::new("under-a-let");
    let statuses = |props: String, dir: Option<std::path::PathBuf>| {
        let all = [
            ("Base", BASE),
            ("Mon", MON),
            ("Note", NOTE),
            ("Props", &*props),
        ];
        let all = all.map(|(name, text)| (format!("L.{name}"), text.replace("lib.", "L.")));
        antt_terms::with_large_stack(move |stack| {
            let plugins = Plugins::new(vec![Arc::new(Host)]).expect("one");
            let texts = Box::new(MemoryModules(Map::from_iter(all)));
            let mut resolve = WithPlugins::new(texts, plugins).expect("roots");
            let opts = CheckOptions {
                cache: dir.map(|dir| crate::session::Cache { dir, threads: 0 }),
                ..CheckOptions::on(stack)
            };
            let roots = ["H.Let".to_string()];
            let c = crate::session::check_modules(&roots, &mut resolve, opts).expect("opens");
            let decls = &c.module("H.Let").expect("the root").decls;
            Vec::from_iter(decls.iter().map(|d| d.status == Status::Admitted))
        })
    };
    let more = PROPS.replace("(M : Mon A) where", "(M : Mon A) (a : A) where");
    for props in [PROPS, PROPS, &more, PROPS] {
        let warm = statuses(props.into(), Some(room.0.clone()));
        assert_eq!(warm, statuses(props.into(), None));
        assert_eq!(warm[1], props == PROPS);
    }
}

/// A block's line hides a module's name also where it gives another module the same levels.
#[test]
fn a_goal_is_not_shown_behind_a_name_that_a_block_has_given_to_another_module() {
    let text = "from lib.Base use ℕ, ◌≡◌\n\nd : Type 1\nd = Type 0\n\nuse lib.Own {0} as Q\n\nmod _ (y : ℕ) where\n  use lib.Face {0} as Q\n\n  g : (n : ℕ) → lib.Own.count {0} ≡ n\n  g n = ?\n";
    let c = run(text);
    let goal = c.decls.iter().find_map(|d| d.goals.first()?.goal.as_ref());
    let shown = &goal.expect("a goal").glued;
    assert!(!shown.contains("Q.count"), "{shown}");
}

fn check_ruleset_line_after_block(argument: &str, closed: bool) {
    let source = format!(
        "from lib.Base use ℕ\nfrom lib.Mon use Mon, nat, other\nmod _ (M : Mon ℕ) where\n  from lib.Props {argument} use ε-left\n  ruleset selected = ε-left\n  keep : ℕ\n  keep = M.e\n"
    );
    let checked = run(&source);
    assert!(checked.stopped.is_none(), "{:?}", checked.stopped);
    assert!(checked.decls.iter().all(|d| d.status == Status::Admitted));
    let (_, set) = checked
        .table
        .rows()
        .find(|(_, g)| g.name == "selected")
        .expect("ruleset");
    let entry = set.set.first().expect("member");
    let recorder = crate::incr::Recorder::default();
    let seen = crate::elab::seen::Seen::new(&checked.table, &checked.globals, &recorder);
    let here = crate::elab::ModulePrefix::default();
    let member = seen.row(entry.member);
    assert!(entry.passes.gives_terms());
    let kept = seen.line_after_block(&entry.passes, &here);
    assert_eq!(kept.is_empty(), !closed);
    assert_eq!(seen.terms_given(&member, &kept).is_some(), closed);
    let given = crate::elab::termmap::outside_a_task(antt_terms::StackBudget::UNLIMITED, |steps| {
        seen.passed(steps, (&member, &kept), (&here, &Default::default(), 0))
    })
    .expect("within budget")
    .expect("admitted line");
    assert_eq!(given.is_some_and(|(_, args)| !args.is_empty()), closed);
}

#[test]
fn a_closed_ruleset_line_still_gives_its_arguments_after_a_parameterized_block() {
    check_ruleset_line_after_block("nat", true);
    check_ruleset_line_after_block("(other nat)", true);
}

#[test]
fn a_mixed_ruleset_line_gives_neither_the_closed_type_nor_the_local_mon_argument() {
    // Props takes the closed type ℕ and the local value M.
    check_ruleset_line_after_block("M", false);
}
