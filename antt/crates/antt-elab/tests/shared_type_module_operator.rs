// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use antt_elab::elab::error::ElabError;
use antt_elab::hash::Map;
use antt_elab::matter::{Matter, scope::Finding};
use antt_elab::project::{Library, Mount, Project};
use antt_elab::session::{CheckOptions, Checked, MemoryModules, check_library, check_with};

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

fn is_covered_module_operator(err: &ElabError) -> bool {
    matches!(
        err.message.matter(),
        Some(Matter::Scope(f)) if matches!(**f, Finding::CoveredModuleOperator { .. })
    )
}

#[test]
fn record_field_covers_module_operator_in_infix_form() {
    let lib = "pub mod Base\npub mod M\npub mod T\n";
    let m = r#"from lib.Base use ℕ
infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
◌+◌ x y = x
infixl 7 ◌*◌
abbrev pub ◌*◌ : ℕ → ℕ → ℕ
◌*◌ x y = x
"#;
    let t = r#"from lib.Base use ℕ
pub record M : Type 0 where
  pub ◌+◌ : ℕ → ℕ → ℕ
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.M", m), ("lib.T", t)];
    let accepted = r#"use lib.M
from lib.T use M
from lib.Base use ℕ, zero

prefix : M → ℕ → ℕ → ℕ
prefix = M.◌+◌

uncovered : ℕ
uncovered = zero M.* zero
"#;
    let errors = findings(accepted, "Test", &modules);
    assert!(errors.is_empty(), "{errors:?}");

    let refused = r#"use lib.M
from lib.T use M
from lib.Base use ℕ, zero

covered : ℕ
covered = zero M.+ zero
"#;
    let errors = findings(refused, "Test", &modules);
    assert!(errors.iter().any(is_covered_module_operator), "{errors:?}");
}

#[test]
fn data_constructor_covers_other_module_operator_in_terms_and_patterns() {
    let lib = "pub mod Base\npub mod M\npub mod T\n";
    let m = r#"from lib.Base use ℕ
pub data Other : Type 0 where
  infixr 5 ◌∷◌
  ◌∷◌ : ℕ → Other → Other
"#;
    let t = r#"from lib.Base use ℕ
pub data M : Type 0 where
  nil : M
  infixr 5 ◌∷◌
  ◌∷◌ : ℕ → M → M
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.M", m), ("lib.T", t)];
    let term_entry = r#"use lib.M
from lib.T use M
from lib.Base use ℕ, zero

term : M → M
term m = zero M.∷ m
"#;
    let term_errors = findings(term_entry, "Test", &modules);
    assert!(
        term_errors.iter().any(is_covered_module_operator),
        "expected CoveredModuleOperator for term: {term_errors:?}"
    );

    let pattern_entry = r#"use lib.M
from lib.T use M
from lib.Base use ℕ, zero

pattern : M → M
pattern (x M.∷ xs) = xs
"#;
    let pattern_errors = findings(pattern_entry, "Test", &modules);
    assert!(
        pattern_errors.iter().any(is_covered_module_operator),
        "expected CoveredModuleOperator for pattern: {pattern_errors:?}"
    );
}

#[test]
fn same_constructor_in_module_and_type_remains_accepted() {
    let lib = "pub mod Base\npub mod L\n";
    let l = r#"from lib.Base use ℕ
pub data L : Type 0 where
  nil : L
  infixr 5 ◌∷◌
  ◌∷◌ : ℕ → L → L
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.L", l)];
    let entry = r#"use lib.L
from lib.L use L
from lib.Base use ℕ, zero, ◌≡◌, refl

prefix : ℕ → L → L
prefix = L.◌∷◌

term : L
term = zero L.∷ L.nil

pattern : L → L
pattern L.nil = L.nil
pattern (x L.∷ xs) = x L.∷ xs

proof : (zero L.∷ L.nil) ≡ (L.◌∷◌ zero L.nil)
proof = refl
"#;
    let errors = findings(entry, "Test", &modules);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn covered_operator_behind_nested_module_row_is_refused() {
    let lib = "pub mod Base\npub mod M\npub mod Q\npub mod T\n";
    let m = r#"from lib.Base use ℕ
infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
◌+◌ x y = x
infixl 7 ◌*◌
abbrev pub ◌*◌ : ℕ → ℕ → ℕ
◌*◌ x y = x
"#;
    let t = r#"from lib.Base use ℕ
pub record M : Type 0 where
  pub ◌+◌ : ℕ → ℕ → ℕ
"#;
    let q = r#"pub use lib.M
pub from lib.T use M
"#;
    let modules = [
        ("lib", lib),
        ("lib.Base", BASE),
        ("lib.M", m),
        ("lib.T", t),
        ("lib.Q", q),
    ];
    let accepted = r#"use lib.Q
from lib.Base use ℕ, zero

uncovered : ℕ
uncovered = zero Q.M.* zero
"#;
    let errors = findings(accepted, "Test", &modules);
    assert!(errors.is_empty(), "{errors:?}");

    let refused = r#"use lib.Q
from lib.Base use ℕ, zero

covered : ℕ
covered = zero Q.M.+ zero
"#;
    let errors = findings(refused, "Test", &modules);
    assert!(errors.iter().any(is_covered_module_operator), "{errors:?}");
}

#[test]
fn covered_operator_behind_whole_and_rooted_multi_segment_paths() {
    let lib = "pub mod Base\npub mod M\npub mod Q\npub mod T\n";
    let m = r#"from lib.Base use ℕ
infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
◌+◌ x y = x
infixl 7 ◌*◌
abbrev pub ◌*◌ : ℕ → ℕ → ℕ
◌*◌ x y = x
"#;
    let t = r#"from lib.Base use ℕ
pub record M : Type 0 where
  pub ◌+◌ : ℕ → ℕ → ℕ
"#;
    let q = r#"pub use lib.M
pub from lib.T use M
"#;
    let modules = [
        ("lib", lib),
        ("lib.Base", BASE),
        ("lib.M", m),
        ("lib.T", t),
        ("lib.Q", q),
    ];

    let accepted_whole = r#"from lib.Base use ℕ, zero

uncovered_whole : ℕ
uncovered_whole = zero lib.Q.M.* zero

uncovered_rooted : ℕ
uncovered_rooted = zero package.lib.Q.M.* zero
"#;
    let errors = findings(accepted_whole, "Test", &modules);
    assert!(errors.is_empty(), "{errors:?}");

    let refused_whole = r#"from lib.Base use ℕ, zero

covered : ℕ
covered = zero lib.Q.M.+ zero
"#;
    let errors = findings(refused_whole, "Test", &modules);
    assert!(
        errors.iter().any(is_covered_module_operator),
        "expected CoveredModuleOperator for lib.Q.M.+: {errors:?}"
    );

    let refused_rooted = r#"from lib.Base use ℕ, zero

covered : ℕ
covered = zero package.lib.Q.M.+ zero
"#;
    let errors = findings(refused_rooted, "Test", &modules);
    assert!(
        errors.iter().any(is_covered_module_operator),
        "expected CoveredModuleOperator for package.lib.Q.M.+: {errors:?}"
    );
}

#[test]
fn covered_operator_in_named_block_beside_type_via_own_path() {
    let lib = "pub mod Base\npub mod T\n";
    let t = r#"from lib.Base use ℕ
pub record M : Type 0 where
  pub ◌+◌ : ℕ → ℕ → ℕ
"#;
    let modules = [("lib", lib), ("lib.Base", BASE), ("lib.T", t)];

    let accepted = r#"from lib.Base use ℕ, zero
from lib.T use M

mod M where
  infixl 6 ◌+◌
  abbrev pub ◌+◌ : ℕ → ℕ → ℕ
  ◌+◌ x y = x
  infixl 7 ◌*◌
  abbrev pub ◌*◌ : ℕ → ℕ → ℕ
  ◌*◌ x y = x

uncovered_short : ℕ
uncovered_short = zero M.* zero

uncovered_own : ℕ
uncovered_own = zero Test.M.* zero
"#;
    let errors = findings(accepted, "Test", &modules);
    assert!(errors.is_empty(), "{errors:?}");

    let refused_short = r#"from lib.Base use ℕ, zero
from lib.T use M

mod M where
  infixl 6 ◌+◌
  abbrev pub ◌+◌ : ℕ → ℕ → ℕ
  ◌+◌ x y = x

covered : ℕ
covered = zero M.+ zero
"#;
    let errors = findings(refused_short, "Test", &modules);
    assert!(
        errors.iter().any(is_covered_module_operator),
        "expected CoveredModuleOperator for M.+: {errors:?}"
    );

    let refused_own = r#"from lib.Base use ℕ, zero
from lib.T use M

mod M where
  infixl 6 ◌+◌
  abbrev pub ◌+◌ : ℕ → ℕ → ℕ
  ◌+◌ x y = x

covered : ℕ
covered = zero Test.M.+ zero
"#;
    let errors = findings(refused_own, "Test", &modules);
    assert!(
        errors.iter().any(is_covered_module_operator),
        "expected CoveredModuleOperator for Test.M.+: {errors:?}"
    );
}

#[test]
fn covered_operator_with_sibling_postfix_does_not_reparse() {
    let lib = "pub mod Base\npub mod M2\npub mod T\n";
    let m2 = r#"from lib.Base use ℕ
infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
◌+◌ x y = x
infixl 9 ◌+
abbrev pub ◌+ : ℕ → ℕ
◌+ x = x
"#;
    let t = r#"from lib.Base use ℕ
pub record M2 : Type 0 where
  pub ◌+◌ : ℕ → ℕ → ℕ
"#;
    let modules = [
        ("lib", lib),
        ("lib.Base", BASE),
        ("lib.M2", m2),
        ("lib.T", t),
    ];
    let entry = r#"use lib.M2
from lib.T use M2
from lib.Base use ℕ, zero

covered : ℕ
covered = zero M2.+ zero
"#;
    let errors = findings(entry, "Test", &modules);
    assert!(!errors.is_empty(), "expected an error");
    assert!(errors.iter().all(is_covered_module_operator), "{errors:?}");
}

/// Library `r` mounts `ext` at `lib.Q.M`, and its file brings that module and a record `M` that has `◌+◌` under one name. The infix form is refused where the record's
/// member covers the operator, and `◌*◌`, which the record has not, stays the module's.
#[test]
fn covered_operator_of_a_mounted_library_is_refused() {
    for (lines, way) in [
        ("use lib.Q.M\nfrom lib.T use M", "M"),
        ("from lib.T use M\nuse lib.Q.M", "M"),
        ("use lib.Q.M as N\nfrom lib.T use M as N", "N"),
    ] {
        let text = |op: &str| {
            format!("{lines}\nfrom base use ℕ, zero\n\nn : ℕ\nn = zero {way}.{op} zero\n")
        };
        let errors = mounted("", &text("*"));
        assert!(errors.is_empty(), "{lines}; {way}.*: {errors:?}");
        let errors = mounted("", &text("+"));
        assert!(
            errors.iter().any(is_covered_module_operator),
            "{lines}; {way}.+: {errors:?}"
        );
    }
    // (by the module's own path nothing shares its name)
    for way in ["lib.Q.M", "package.lib.Q.M"] {
        let text =
            format!("from lib.T use M\nfrom base use ℕ, zero\n\nn : ℕ\nn = zero {way}.+ zero\n");
        let errors = mounted("", &text);
        assert!(errors.is_empty(), "{way}.+: {errors:?}");
    }
}

/// The module above the mount has no type of the mount's name: the project is refused, so behind `lib.Q.M` there is never one beside the mounted module.
#[test]
fn no_library_is_mounted_beside_a_type_of_its_name() {
    let source = "from base use ℕ, zero\n\nn : ℕ\nn = zero lib.Q.M.+ zero\n";
    let errors = mounted("pub from lib.T use M\n", source);
    let refused = |e: &ElabError| {
        e.message
            .to_string()
            .contains("move the mount, or rename that item")
    };
    assert!(errors.iter().any(refused), "{errors:?}");
}

/// The errors of a file `source` of the library `r`, where the module above the mount has the text `above`.
fn mounted(above: &str, source: &str) -> Vec<ElabError> {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = Scratch(std::env::temp_dir().join(format!("antt-e269-{n}-{}", std::process::id())));
    let operators = "from base use ℕ
infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
◌+◌ x y = x
infixl 7 ◌*◌
abbrev pub ◌*◌ : ℕ → ℕ → ℕ
◌*◌ x y = x
";
    let record = "from base use ℕ\npub record M : Type 0 where\n  pub ◌+◌ : ℕ → ℕ → ℕ\n";
    for (file, text) in [
        ("base/Lib.antt", BASE),
        ("lib/Lib.antt", "pub mod Q\npub mod T\n"),
        ("lib/T.antt", record),
        ("lib/Q.antt", above),
        ("ext/Lib.antt", operators),
        ("r/Lib.antt", source),
    ] {
        let at = dir.0.join(file);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("made");
        std::fs::write(at, text).expect("written");
    }
    let library = |name: &str, mounts| Library::of_files(name, dir.0.join(name), mounts);
    let project = Project {
        file: dir.0.join("antt-project.json"),
        libraries: vec![
            library("r", vec![1, 2, 3]),
            library("base", vec![]),
            library("lib", vec![1]),
            library("ext", vec![1]),
        ],
        native_extensions: Vec::new(),
        axioms: Vec::new(),
        mounts: vec![Mount {
            by: 0,
            library: 3,
            at: "lib.Q.M".to_string(),
        }],
        unread: Vec::new(),
    };
    antt_terms::with_large_stack(move |stack| {
        let checked = check_library(&project, 0, CheckOptions::on(stack)).expect("listed");
        assert!(checked.unusable.is_empty(), "{:?}", checked.unusable);
        let of_module = |m: antt_elab::session::ModuleReport| {
            let decls = m.decls.into_iter().flat_map(|d| d.errors);
            Vec::from_iter(m.stopped.into_iter().chain(decls))
        };
        checked.modules.into_iter().flat_map(of_module).collect()
    })
}

/// A folder that is removed when this goes, also if the test panics.
struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        _ = std::fs::remove_dir_all(&self.0);
    }
}
