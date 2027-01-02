// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A declaration in a `mod _` block is elaborated under the block's parameters, which are bound as the first entries of its
//! context, once.

use antt_elab::session::{Status, check_file};

/// The elaboration steps of `g`, which mentions none of the `parameters` of the block that it stands in.
fn steps_under(parameters: usize) -> u64 {
    let header: Vec<String> = (0..parameters)
        .map(|i| format!("(a{i} : F zero)"))
        .collect();
    let text = format!(
        "\
data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

F : ℕ → Type 0
F n = ℕ

mod _ {} where
  g : ℕ
  g = zero
",
        header.join(" ")
    );
    antt_terms::with_large_stack(move |stack| {
        let checked = check_file(&text, stack);
        let g = (checked.decls.iter())
            .find(|d| d.name == "g")
            .expect("the text declares it");
        assert_eq!(g.status, Status::Admitted);
        g.steps.elaboration
    })
}

/// A parameter's type is read once for the declaration, in some sixteen steps: a second reading shows.
#[test]
fn a_parameter_whose_type_has_no_blank_is_bound_once() {
    let a_parameter = (steps_under(200) - steps_under(100)) / 100;
    assert!(a_parameter < 25, "{a_parameter} steps for each parameter");
}

mod named_block_reservations {
    //! Named blocks: stratified future-reservation checks for `mod _` sections inside named blocks
    //! (`antt/docs/packaging.md`).

    use antt_elab::hash::Map;
    use antt_elab::session::{
        Cache, CheckOptions, Checked, CheckedFile, MemoryModules, Status, check_modules, check_with,
    };
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir =
                std::env::temp_dir().join(format!("antt-r92-{tag}-{}-{id}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("create temp cache dir");
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const BASE: &str = "pub data N : Type 0 where
  z : N
  s : N → N

pub data D1 : Type 0 where
  c : D1
  c_alt : D1

pub data D2 : Type 0 where
  c : D2
  d2 : D2

pub f : N
f = z
";

    const MOD_A: &str = "from lib.Base use N, D1, c, c_alt

pub from lib.Base use D1, c, c_alt

infixl 6 ◌⊕◌
pub data Op1 : Type 0 where
  ◌⊕◌ : N → N → Op1
";

    const MOD_B: &str = "from lib.Base use N, z, D2, c, d2, f

pub from lib.Base use N, z, D2, c, d2, f

infixl 6 ◌⊕◌
pub data Op2Same : Type 0 where
  ◌⊕◌ : N → N → Op2Same
";

    const MOD_B_DIFF_FIX: &str = "from lib.Base use N

infixr 7 ◌⊕◌
pub data Op2Diff : Type 0 where
  ◌⊕◌ : N → N → Op2Diff
";

    const MOD_PARAM: &str = "from lib.Base use N, z, D2, c, f
mod Param (k : N) where

pub from lib.Base use D2, c

pub val : N
val = k
";

    fn run(entry: &str) -> Checked {
        let map = Map::from_iter([
            ("lib.Base".to_string(), BASE.to_string()),
            ("lib.A".to_string(), MOD_A.to_string()),
            ("lib.B".to_string(), MOD_B.to_string()),
            ("lib.BDiff".to_string(), MOD_B_DIFF_FIX.to_string()),
            ("lib.Param".to_string(), MOD_PARAM.to_string()),
        ]);
        let entry = format!(
            "from lib.Base use N, z, s, D1, D2\nfrom lib.A use Op1\nfrom lib.B use Op2Same\nfrom lib.BDiff use Op2Diff\n{entry}"
        );
        antt_terms::with_large_stack(move |stack| {
            check_with(
                &entry,
                "lib.App",
                &mut MemoryModules(map),
                CheckOptions::on(stack),
            )
        })
    }

    fn first_refusal_finding(entry: &str) -> Option<String> {
        let c = run(entry);
        if let Some(stopped) = &c.stopped {
            return Some(format!("stopped:{}", stopped.message.finding()));
        }
        let refused = c.decls.iter().find(|d| d.status != Status::Admitted)?;
        Some(match refused.errors.first() {
            Some(e) => e.message.finding(),
            None => refused.status.name().to_string(),
        })
    }

    #[track_caller]
    fn assert_admitted(entry: &str) {
        assert_eq!(first_refusal_finding(entry), None, "{entry}");
    }

    #[track_caller]
    fn assert_refused_bound_here(entry: &str) {
        let finding = first_refusal_finding(entry).unwrap_or_default();
        assert!(
        finding.contains(
            "is taken (by a variable, a declaration, a child or another line, here or further down)"
        ),
        "expected NameOfAUseIsBoundHere, got `{finding}` for:\n{entry}"
    );
    }

    #[test]
    fn valid_constructor_overloading_with_future_local_data_and_reopening() {
        // Disjoint local data constructor in the same opening.
        assert_admitted(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  data Local : Type 0 where
    c : Local

  use_local : Local
  use_local = c
",
        );

        // Disjoint local data constructor in a later reopening of the same named block.
        assert_admitted(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

mod X where
  data Local : Type 0 where
    c : Local

  use_local : Local
  use_local = c
",
        );
    }

    #[test]
    fn valid_constructor_overloading_with_future_plain_and_applied_use() {
        // Future plain `use` bringing a constructor of a disjoint data type.
        assert_admitted(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  from lib.B use c

  use_b : D2
  use_b = c
",
        );

        // Future applied `use` bringing a constructor of a disjoint data type.
        assert_admitted(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  from lib.Param z use c

  use_p : D2
  use_p = c
",
        );

        // Compatible operator constructor fixities (both `infixl 6`).
        assert_admitted(
            "mod X where
  mod _ where
    from lib.A use ◌⊕◌
    use_a : Op1
    use_a = z ⊕ z

  from lib.B use ◌⊕◌

  use_b : Op2Same
  use_b = z ⊕ z
",
        );
    }

    #[test]
    fn future_non_constructor_reservations_refuse_section_constructor() {
        // (a) Future non-constructor declaration in the same opening.
        assert_refused_bound_here(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  c : N
  c = z
",
        );

        // (b) Future plain `use` bringing a non-constructor.
        assert_refused_bound_here(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  from lib.B use f as c

  use_c : N
  use_c = c
",
        );

        // (c) Future applied `use` bringing a non-constructor (term-independent Layer-1 classification).
        assert_refused_bound_here(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  from lib.Param z use val as c

  use_c : N
  use_c = c
",
        );

        // (d) Future `use` resolved through a prior persistent block-level module alias.
        assert_refused_bound_here(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  use lib.B as M
  from M use f as c

  use_c : N
  use_c = c
",
        );

        // (e) Future non-constructor declaration in a reopening of the same named block.
        assert_refused_bound_here(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

mod X where
  c : N
  c = z
",
        );

        // (f) Nested named block with the same spelling (refused as `NameOfAUseIsABlocks`).
        let nested_finding = first_refusal_finding(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  mod c where
    u : N
    u = z
",
        )
        .unwrap_or_default();
        assert!(
            nested_finding.contains("is the name of a block here"),
            "expected NameOfAUseIsABlocks, got `{nested_finding}`"
        );
    }

    #[test]
    fn same_data_type_or_incompatible_fixity_refused() {
        // Distinct constructor of the same data type (`D1`).
        assert_refused_bound_here(
            "mod X where
  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  from lib.A use c_alt as c

  use_alt : D1
  use_alt = c
",
        );

        // Incompatible operator fixities (`infixl 6` vs `infixr 7`).
        assert_refused_bound_here(
            "mod X where
  mod _ where
    from lib.A use ◌⊕◌
    use_a : Op1
    use_a = z ⊕ z

  from lib.BDiff use ◌⊕◌

  use_b : Op2Diff
  use_b = z ⊕ z
",
        );
    }

    #[test]
    fn transient_section_alias_does_not_leak_into_block_alias_resolution() {
        // A transient `use lib.Param z as M` inside an earlier `mod _` must not be treated as a
        // persistent block alias when classifying a later `from M use c` where `M` is the header alias.
        assert_admitted(
            "use lib.B as M

mod X where
  mod _ where
    use lib.Param z as M
    v : N
    v = M.val

  mod _ where
    from lib.A use c
    use_a : D1
    use_a = c

  from M use c

  use_b : D2
  use_b = c
",
        );
    }

    #[test]
    fn clean_and_incremental_cache_agree_on_future_reservation_changes() {
        let room = TempDir::new("blocks-reservations-cache");
        let mod_a = "pub data D1 : Type 0 where\n  c : D1\n";
        let dep_con = "pub data D2 : Type 0 where\n  c : D2\n";
        let dep_def = "pub data N : Type 0 where\n  z : N\n\npub c : N\nc = z\n";
        let app = "from A use D1

mod X where
  mod _ where
    from A use c
    u : D1
    u = c

  from Dep use c
";

        let check_once = |dep: &str, use_cache: bool| {
            let files = Map::from_iter([
                ("A".to_string(), mod_a.to_string()),
                ("Dep".to_string(), dep.to_string()),
                ("App".to_string(), app.to_string()),
            ]);
            let dir = room.0.clone();
            let top = ["App".to_string()];
            antt_terms::with_large_stack(move |stack| {
                let opts = CheckOptions {
                    cache: use_cache.then_some(Cache { dir, threads: 0 }),
                    session_wanted: false,
                    ..CheckOptions::on(stack)
                };
                let mut mods = MemoryModules(files);
                let c = check_modules(&top, &mut mods, opts).expect("check_modules succeeds");
                let held = matches!(
                    c.module("App").expect("reported").checked_file,
                    CheckedFile::Held(_)
                );
                (c.accepted(), held)
            })
        };

        // 1. When `lib.Dep.c` is a disjoint constructor, both clean and cached checks accept.
        assert!(check_once(dep_con, false).0);
        assert_eq!(check_once(dep_con, true), (true, false));
        assert_eq!(check_once(dep_con, true), (true, true));

        // 2. When `lib.Dep.c` changes to a non-constructor, cache invalidates and matches clean check.
        assert!(!check_once(dep_def, false).0);
        assert_eq!(check_once(dep_def, true), (false, false));
    }
}
