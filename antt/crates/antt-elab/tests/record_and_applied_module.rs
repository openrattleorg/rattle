// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use antt_elab::elab::error::ElabError;
use antt_elab::hash::Map;
use antt_elab::matter::{Matter, scope::Finding};
use antt_elab::session::{CheckOptions, Checked, MemoryModules, check_with};

const BASE: &str = r#"pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ
infix 4 ◌≡◌
abbrev pub ◌≡◌ {a} : {A : Type a} → A → A → Type a
◌≡◌ {A = A} x y = Path A x y
abbrev pub refl {a} : {A : Type a} → {x : A} → x ≡ x
refl {x = x} = λ i. x
"#;

fn findings(text: &str, entry: &str, modules: &[(&str, &str)]) -> Vec<ElabError> {
    let map: Map<String, String> = modules
        .iter()
        .map(|(name, src)| ((*name).to_string(), (*src).to_string()))
        .collect();
    let text = text.to_string();
    let entry = entry.to_string();
    antt_terms::with_large_stack(move |stack| {
        let c: Checked = check_with(
            &text,
            &entry,
            &mut MemoryModules(map),
            CheckOptions::on(stack),
        );
        let mut errors = Vec::new();
        if let Some(error) = &c.stopped {
            errors.push(error.clone());
        }
        for decl in &c.decls {
            for error in &decl.errors {
                errors.push(error.clone());
            }
        }
        for module in &c.modules {
            if let Some(error) = &module.stopped {
                errors.push(error.clone());
            }
            for decl in &module.decls {
                for error in &decl.errors {
                    errors.push(error.clone());
                }
            }
        }
        errors
    })
}

fn permutations_3(xs: [&str; 3]) -> Vec<[&str; 3]> {
    vec![
        [xs[0], xs[1], xs[2]],
        [xs[0], xs[2], xs[1]],
        [xs[1], xs[0], xs[2]],
        [xs[1], xs[2], xs[0]],
        [xs[2], xs[0], xs[1]],
        [xs[2], xs[1], xs[0]],
    ]
}

#[test]
fn header_plain_record_and_applied_module_leaf_order_independent() {
    let lib = "pub mod Base\npub mod T\npub mod P\n";
    let t = r#"from lib.Base use ℕ
pub record R : Type 0 where
  pub f : ℕ
"#;
    let p = r#"from lib.Base use ℕ, suc
mod P (n : ℕ) where
abbrev pub f : ℕ
f = n
abbrev pub g : ℕ
g = suc n
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.T", t), ("lib.P", p)];
    let body = r#"
eq_f : f (record { f = suc zero }) ≡ suc zero
eq_f = refl

eq_g : g ≡ suc zero
eq_g = refl
"#;
    let cases = [
        (
            "from lib.T use R\nuse lib.P zero as R\nfrom R use f, g\n",
            "T,P,f+g",
        ),
        (
            "from lib.T use R\nuse lib.P zero as R\nfrom R use g, f\n",
            "T,P,g+f",
        ),
        (
            "use lib.P zero as R\nfrom lib.T use R\nfrom R use f, g\n",
            "P,T,f+g",
        ),
        (
            "use lib.P zero as R\nfrom lib.T use R\nfrom R use g, f\n",
            "P,T,g+f",
        ),
        (
            "from R use f, g\nfrom lib.T use R\nuse lib.P zero as R\n",
            "f+g,T,P",
        ),
        (
            "from R use g, f\nuse lib.P zero as R\nfrom lib.T use R\n",
            "g+f,P,T",
        ),
    ];
    for (header, label) in cases {
        let src = format!("from lib.Base use ℕ, zero, suc, ◌≡◌, refl\n{header}{body}");
        let errors = findings(&src, "Test", &modules);
        assert!(errors.is_empty(), "case {label} failed: {errors:?}");
    }
}

#[test]
fn header_applied_record_and_applied_module_all_line_and_leaf_orders() {
    let lib = "pub mod Base\npub mod Q\npub mod P\n";
    let q = r#"from lib.Base use ℕ, ◌≡◌
mod Q (n : ℕ) where
pub record R : Type 0 where
  pub f : n ≡ n
"#;
    let p = r#"from lib.Base use ℕ, suc
mod P (n : ℕ) where
abbrev pub f : ℕ
f = n
abbrev pub g : ℕ
g = suc n
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.Q", q), ("lib.P", p)];
    let body_fg = r#"
use_f : R → zero ≡ zero
use_f = f

eq_g : g ≡ suc zero
eq_g = refl
"#;
    for leaves in ["from R use f, g", "from R use g, f"] {
        for perm in permutations_3(["from lib.Q zero use R", "use lib.P zero as R", leaves]) {
            let header = perm.join("\n");
            let src = format!("from lib.Base use ℕ, zero, suc, ◌≡◌, refl\n{header}\n{body_fg}");
            let errors = findings(&src, "Test", &modules);
            assert!(errors.is_empty(), "perm {perm:?} failed: {errors:?}");
        }
    }
    let only_f = r#"from lib.Base use ℕ, zero, ◌≡◌
use lib.P zero as R
from lib.Q zero use R
from R use f

use_f : R → zero ≡ zero
use_f = f
"#;
    let errors = findings(only_f, "Test", &modules);
    assert!(errors.is_empty(), "only_f failed: {errors:?}");
}

#[test]
fn header_applied_record_and_plain_module_leaf_order_independent() {
    let lib = "pub mod Base\npub mod Q\npub mod M\n";
    let q = r#"from lib.Base use ℕ, ◌≡◌
mod Q (n : ℕ) where
pub record R : Type 0 where
  pub f : n ≡ n
"#;
    let m = r#"from lib.Base use ℕ, zero, suc
abbrev pub f : ℕ
f = zero
abbrev pub g : ℕ
g = suc zero
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.Q", q), ("lib.M", m)];
    let body = r#"
use_f : R → zero ≡ zero
use_f = f

eq_g : g ≡ suc zero
eq_g = refl
"#;
    for leaves in ["from R use f, g", "from R use g, f"] {
        for perm in permutations_3(["from lib.Q zero use R", "use lib.M as R", leaves]) {
            let header = perm.join("\n");
            let src = format!("from lib.Base use ℕ, zero, suc, ◌≡◌, refl\n{header}\n{body}");
            let errors = findings(&src, "Test", &modules);
            assert!(errors.is_empty(), "perm {perm:?} failed: {errors:?}");
        }
    }
}

#[test]
fn header_waiting_line_depending_on_applied_record_order_independent() {
    let lib = "pub mod Base\npub mod Q\npub mod P\n";
    let q = r#"from lib.Base use ℕ
mod Q (n : ℕ) where
pub record R : Type 0 where
  pub f : ℕ
"#;
    let p = r#"mod P (A : Type 0) where
abbrev pub T : Type 0
T = A
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.Q", q), ("lib.P", p)];
    let body = r#"
eq_t : T ≡ R
eq_t = refl

eq_f : f (record { f = suc zero }) ≡ suc zero
eq_f = refl
"#;
    for perm in permutations_3(["from lib.Q zero use R", "use lib.P R as M", "from M use T"]) {
        let header = perm.join("\n");
        let src =
            format!("from lib.Base use ℕ, zero, suc, ◌≡◌, refl\n{header}\nfrom R use f\n{body}");
        let errors = findings(&src, "Test", &modules);
        assert!(errors.is_empty(), "perm {perm:?} failed: {errors:?}");
    }
    let self_named_p = r#"from lib.Base use ℕ
mod P (n : ℕ) where
abbrev pub M : ℕ
M = n
"#;
    let modules2 = [
        ("lib", "pub mod Base\npub mod P\n"),
        ("lib.Base", BASE),
        ("lib.P", self_named_p),
    ];
    for order in [
        "use lib.P zero as M\nfrom M use M",
        "from M use M\nuse lib.P zero as M",
    ] {
        let src = format!(
            "from lib.Base use ℕ, zero, ◌≡◌, refl\n{order}\neq_m : M ≡ zero\neq_m = refl\n"
        );
        let errors = findings(&src, "Test", &modules2);
        assert!(
            errors.is_empty(),
            "self_named order {order:?} failed: {errors:?}"
        );
    }
}

#[test]
fn body_record_and_applied_module_line_and_leaf_order_independent() {
    let lib = "pub mod Base\npub mod T\npub mod Q\npub mod P\n";
    let t = r#"from lib.Base use ℕ
pub record R : Type 0 where
  pub f : ℕ
"#;
    let q = r#"from lib.Base use ℕ, ◌≡◌
mod Q (n : ℕ) where
pub record R : Type 0 where
  pub f : n ≡ n
"#;
    let p = r#"from lib.Base use ℕ, suc
mod P (n : ℕ) where
abbrev pub f : ℕ
f = n
abbrev pub g : ℕ
g = suc n
"#;
    let modules = [
        ("lib", lib),
        ("lib.Base", BASE),
        ("lib.T", t),
        ("lib.Q", q),
        ("lib.P", p),
    ];
    for (rec_line, f_check) in [
        (
            "from lib.T use R",
            "eq_f : R.f (record { f = suc n }) ≡ suc n\n  eq_f = refl",
        ),
        ("from lib.Q n use R", "use_f : R → n ≡ n\n  use_f = R.f"),
    ] {
        for (a, b) in [
            (rec_line, "use lib.P n as R"),
            ("use lib.P n as R", rec_line),
        ] {
            let ok_src = format!(
                "from lib.Base use ℕ, suc, ◌≡◌, refl\nmod _ (n : ℕ) where\n  {a}\n  {b}\n  from R use g\n  {f_check}\n  eq_g : g ≡ suc n\n  eq_g = refl\n"
            );
            let errors = findings(&ok_src, "Test", &modules);
            assert!(
                errors.is_empty(),
                "body ok ({a}; {b}; from R use g) failed: {errors:?}"
            );

            for leaves in ["from R use f, g", "from R use g, f"] {
                let src = format!(
                    "from lib.Base use ℕ, suc, ◌≡◌, refl\nmod _ (n : ℕ) where\n  {a}\n  {b}\n  {leaves}\n  eq_g : g ≡ suc n\n  eq_g = refl\n"
                );
                let errors = findings(&src, "Test", &modules);
                assert!(
                    errors.iter().any(|err| matches!(
                        err.message.matter(),
                        Some(Matter::Scope(f)) if matches!(**f, Finding::LeafIsAMemberBesideABlock { .. })
                    )),
                    "body ({a}; {b}; {leaves}) expected LeafIsAMemberBesideABlock, got: {errors:?}"
                );
            }
        }
    }
}

#[test]
fn own_record_beside_named_block_still_refuses_covered_leaf() {
    let lib = "pub mod Base\n";
    let modules = [("lib", lib), ("lib.Base", BASE)];
    let src = r#"from lib.Base use ℕ, zero
record R : Type 0 where
  f : ℕ
mod R where
  pub f : ℕ
  f = zero
mod X where
  from R use f
"#;
    let errors = findings(src, "Test", &modules);
    assert!(
        errors.iter().any(|err| matches!(
            err.message.matter(),
            Some(Matter::Scope(f)) if matches!(
                **f,
                Finding::LeafIsAMemberBesideABlock { .. }
                    | Finding::NameInABlockIsAMembers { .. }
            )
        )),
        "expected refusal for covered member beside named block, got: {errors:?}"
    );
}

/// `use lib.P (…) as M` and a line that takes `T` out of `M`: the `T` in the argument is the argument's own.
fn a_name_of_the_arguments_own_orders_no_line(p: &str, argument: &str, body: &str) {
    let lib = "pub mod Base\npub mod R\npub mod P\n";
    let r = "from lib.Base use ℕ\npub record Pt : Type 0 where\n  pub T : ℕ\n";
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.R", r), ("lib.P", p)];
    let applied = format!("use lib.P {argument} as M");
    for [a, b] in [
        ["from M use T", applied.as_str()],
        [applied.as_str(), "from M use T"],
    ] {
        let src = format!("from lib.Base use ℕ, zero, suc, ◌≡◌, refl\n{a}\n{b}\n{body}");
        let errors = findings(&src, "Test", &modules);
        assert!(errors.is_empty(), "{a}; {b}: {errors:?}");
    }
}

#[test]
fn a_variable_bound_in_an_argument_orders_no_line() {
    let p = "from lib.Base use ℕ\nmod P (h : ℕ → ℕ) where\nabbrev pub T : ℕ → ℕ\nT = h\n";
    let body = "eq : T zero ≡ zero\neq = refl\n";
    for argument in ["(λ T. T)", "(λ (T : ℕ). T)", "(λ x. let T = x in T)"] {
        a_name_of_the_arguments_own_orders_no_line(p, argument, body);
    }
}

#[test]
fn a_label_in_an_argument_orders_no_line() {
    let p = "from lib.Base use ℕ
from lib.R use Pt
mod P (r : Pt) where
abbrev pub T : ℕ
T = r.T
";
    let body = "eq : T ≡ zero
eq = refl
";
    a_name_of_the_arguments_own_orders_no_line(p, "(record { T = zero })", body);
}

#[test]
fn a_variable_of_an_elims_clause_orders_no_line() {
    let p = "from lib.Base use ℕ\nmod P (h : ℕ → ℕ) where\nabbrev pub T : ℕ → ℕ\nT = h\n";
    let body = "eq : T zero ≡ zero\neq = refl\n";
    for argument in [
        "(λ n. elim n [ zero ↦ zero | suc T ↦ T ])",
        "(λ n. elim n [ zero ↦ zero | suc (T → h) ↦ T ])",
    ] {
        a_name_of_the_arguments_own_orders_no_line(p, argument, body);
    }
}

const TAKES_A_TYPE: &str = "mod P (A : Type 0) where\nabbrev pub T : Type 0\nT = A\n";

#[test]
fn a_variable_or_a_field_of_a_type_in_an_argument_orders_no_line() {
    for argument in [
        "((T : ℕ) → ℕ)",
        "((T : ℕ) → T ≡ T)",
        "((T : ℕ) × ℕ)",
        "((T : ℕ) × T ≡ T)",
        "(record { T : ℕ })",
        "(record { T : ℕ ; b : T ≡ T })",
    ] {
        a_name_of_the_arguments_own_orders_no_line(TAKES_A_TYPE, argument, "x : Type 0\nx = T\n");
    }
}

/// In `(U : U) → ℕ` the first `U` is the argument's own, and the second is what another line brings.
#[test]
fn a_name_that_a_binders_type_leaves_free_orders_the_lines() {
    let lib = "pub mod Base\npub mod P\n";
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.P", TAKES_A_TYPE)];
    let lines = [
        "use lib.P ℕ as K",
        "from K use T as U",
        "use lib.P ((U : U) → ℕ) as M",
    ];
    for order in permutations_3(lines) {
        for at in 0..=order.len() {
            let mut lines = order.to_vec();
            lines.insert(at, "from M use T");
            let lines = lines.join("\n");
            let src = format!("from lib.Base use ℕ, zero\n{lines}\nx : T\nx = λ n. zero\n");
            let errors = findings(&src, "Test", &modules);
            assert!(errors.is_empty(), "{lines}: {errors:?}");
        }
    }
}

/// A header line that gives arguments names `N`, and a glob of the header has brought a row `N` for another module. No order of the lines, and none of the list behind `N`,
/// makes the list the glob's in silence: the name is refused. So too where `N` is spelled like a library.
#[test]
fn a_list_behind_a_name_of_an_applied_line_and_a_glob_is_refused() {
    let lib = "pub mod Base\npub mod P\npub mod Other\n";
    let p = "from lib.Base use ℕ, suc\nmod P (n : ℕ) where\nabbrev pub f : ℕ\nf = n\nabbrev pub g : ℕ\ng = suc n\n";
    let other = "from lib.Base use ℕ, zero, suc\nabbrev pub f : ℕ\nf = suc zero\nabbrev pub g : ℕ\ng = zero\n";
    for name in ["N", "store"] {
        let sub = format!("pub use lib.Other as {name}\n");
        let modules = [
            ("lib", lib),
            ("lib.Base", BASE),
            ("lib.P", p),
            ("lib.Other", other),
            ("Test.Sub", sub.as_str()),
            ("store", "pub mod Real\n"),
            ("store.Real", ""),
        ];
        let applied = format!("use lib.P zero as {name}");
        for list in ["f, g", "g, f"] {
            let items = format!("from {name} use {list}");
            for order in permutations_3(["from Sub use *", &applied, &items]) {
                let lines = order.join("\n");
                let src = format!(
                    "pub mod Sub\nfrom lib.Base use ℕ, zero, suc, ◌≡◌, refl\n{lines}\neq_f : f ≡ zero\neq_f = refl\neq_g : g ≡ suc zero\neq_g = refl\n"
                );
                let errors = findings(&src, "Test", &modules);
                let refused =
                    |e: &ElabError| e.message.to_string().contains("already names module");
                assert!(errors.iter().any(refused), "{lines}: {errors:?}");
            }
        }
    }
}
