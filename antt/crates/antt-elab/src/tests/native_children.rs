// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The child modules of a native extension's module.

use crate::names::NameTable;
use crate::session::entry::{Entry, GuestScope, ImportLine};
use crate::session::{
    Cache, CheckOptions, Checked, MemoryModules, ModuleOrigin, NoModules, check_modules, check_with,
};
use crate::span::Span;
use antt_terms::StackBudget;
use antt_terms::native::{ExtensionRef, NativeExtension, NativeModule, NativeRegistry, NativeSet};

/// An extension that binds nothing.
#[derive(Debug)]
struct Ships(Option<NativeModule>, &'static [NativeModule]);

impl NativeExtension for Ships {
    fn name(&self) -> &'static str {
        "bit"
    }
    fn summary(&self) -> &'static str {
        "binds nothing"
    }
    fn module(&self) -> Option<NativeModule> {
        self.0
    }
    fn children(&self) -> &'static [NativeModule] {
        self.1
    }
}

const fn module(name: &'static str, source: &'static str) -> NativeModule {
    NativeModule { name, source }
}

const BIT: NativeModule = module(
    "Prim.Native.Bit",
    "pub data Bit : Type 0 where\n  off on : Bit\n\npub flip : Bit → Bit\nflip off = on\nflip on = off\n\nabbrev kept : Bit\nkept = on\n",
);
/// `flip` stands beside the definition of that name, unfolds it, and declares a name spelled like a constructor. `more` has no definition beside it. It names what is private
/// to the parent, and a child that comes before it.
const CHILDREN: [NativeModule; 2] = [
    module(
        "Prim.Native.Bit.flip",
        "from Prim.Native.Bit use Bit, on, flip\n\npub off : Id Bit (flip Bit.off) on\nunfolding flip\noff = refl\n",
    ),
    module(
        "Prim.Native.Bit.more",
        "use Prim.Native.Bit.flip\nfrom Prim.Native.Bit use Bit, off, flip, kept\n\npub again : Id Bit (flip off) kept\nagain = flip.off\n\nhidden : Bit\nhidden = off\n",
    ),
];

fn registry(parent: Option<NativeModule>, children: &[NativeModule]) -> NativeRegistry {
    let ships: ExtensionRef = Box::leak(Box::new(Ships(parent, children.to_vec().leak())));
    NativeRegistry::new(vec![ships].leak())
}

fn on() -> NativeSet {
    (registry(Some(BIT), &CHILDREN).select("bit")).expect("the one extension")
}

fn options(natives: NativeSet, stack: StackBudget) -> CheckOptions {
    CheckOptions {
        natives,
        allow_holes: true,
        ..CheckOptions::on(stack)
    }
}

fn checked(text: &str, natives: NativeSet) -> Checked {
    let text = text.to_string();
    super::with_large_stack(move |stack| {
        let mut none = MemoryModules(Default::default());
        check_with(&text, "L.Main", &mut none, options(natives, stack))
    })
}

/// What is said first of `text`: nothing, if it is all admitted.
fn said(text: &str, natives: NativeSet) -> String {
    let c = checked(text, natives);
    let refused = c.decls.iter().find_map(|d| d.errors.first());
    (c.stopped.as_ref().or(refused)).map_or(String::new(), |e| e.words().to_string())
}

const STATED: &str = "t : Id Bit (flip off) on\n";
const ITEMS: &str = "from Prim.Native.Bit use Bit, off, on, flip\n";

#[test]
fn a_child_is_named_as_a_module_below_its_parent_is() {
    for (lines, term) in [
        ("use Prim.Native.Bit.flip\n", "flip.off"),
        ("use Prim.Native.Bit.flip as f\n", "f.off"),
        ("from Prim.Native.Bit.flip use off as law\n", "law"),
        ("use Prim.Native.Bit as B\n", "B.flip.off"),
        ("", "Prim.Native.Bit.flip.off"),
        ("", "package.Prim.Native.Bit.more.again"),
    ] {
        for text in [
            format!("{lines}{ITEMS}\n{STATED}t = {term}\n"),
            format!("{ITEMS}{lines}\n{STATED}t = {term}\n"),
        ] {
            assert_eq!(said(&text, on()), "", "{text}");
        }
    }
}

#[test]
fn what_is_refused_of_a_child_says_what_to_write() {
    for (text, words) in [
        (
            format!("{ITEMS}\n{STATED}t = more.again\n"),
            "`more.again`: no module, record or data type `more` is in scope; the module `Prim.Native.Bit` has a module of that name: add `use Prim.Native.Bit.more`",
        ),
        (
            format!("use Prim.Native.Bit.more as M\n{ITEMS}\n{STATED}t = more.again\n"),
            "which is brought in as `M`: write `M.again`",
        ),
        (
            "from Prim.Native.Bit use more\n".to_string(),
            "Write `use Prim.Native.Bit.more`",
        ),
        (
            "from Prim.Native.Bit.more use hidden\n".to_string(),
            "it is private to `Prim.Native.Bit.more`",
        ),
        (
            format!("use Prim.Native.Bit.flip\n{ITEMS}\n{STATED}unfolding flip\nt = refl\n"),
            "`flip` cannot be unfolded here",
        ),
    ] {
        let said = said(&text, on());
        assert!(said.contains(words), "{text}\n{said}");
    }
    // (with the definition alone, the name is read as a projection from it)
    let c = checked(&format!("{ITEMS}\n{STATED}t = flip.off\n"), on());
    let notes = format!("{:?}", c.decls[0].notes);
    assert!(
        notes.contains("For the module `flip`, add `use Prim.Native.Bit.flip`"),
        "{notes}"
    );
    // (where the extension is off, a child is refused in the words that its parent gets)
    let off = NativeSet::none_of(registry(Some(BIT), &CHILDREN));
    for text in [
        "use Prim.Native.Bit.flip\n",
        "t : Type 0\nt = Prim.Native.Bit.flip.off\n",
    ] {
        let said = said(text, off);
        assert!(said.contains("which this run has not enabled"), "{said}");
    }
}

#[test]
fn a_goal_names_a_childs_item_by_the_shortest_path_that_reads_back() {
    for (line, written) in [
        ("use Prim.Native.Bit.flip\n", "flip.off"),
        ("use Prim.Native.Bit as B\n", "B.flip.off"),
        ("", "Prim.Native.Bit.flip.off"),
    ] {
        let text = |goal: &str, body: &str| {
            format!(
                "{line}{ITEMS}\nt : (P : Id Bit (flip off) on → Type 0) → P {goal} → P {goal}\nt P h = {body}\n"
            )
        };
        let c = checked(&text("Prim.Native.Bit.flip.off", "?"), on());
        let goal = c.decls[0].goals[0].goal.as_ref().expect("it has a type");
        assert_eq!(goal.glued, format!("P {written}"), "{line}");
        assert_eq!(said(&text(written, "h"), on()), "", "{line}");
    }
}

/// A module passes on a child and an item of a child. Both come back from its checked file, which no run without the extension takes.
#[test]
fn a_checked_file_passes_a_child_on() {
    let files = [
        (
            "L.Pass",
            "pub use Prim.Native.Bit.flip\npub from Prim.Native.Bit.more use again\n".to_string(),
        ),
        (
            "L.Top",
            format!(
                "use L.Pass\nfrom L.Pass use again\n{ITEMS}\n{STATED}t = Pass.flip.off\n\nu : Id Bit (flip off) on\nu = again\n"
            ),
        ),
    ];
    let dir = std::env::temp_dir().join(format!("antt-native-children-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let run = |natives, edit: &'static str| {
        let (dir, files) = (dir.clone(), files.clone());
        super::with_large_stack(move |stack| {
            let edited = |(name, text): (&str, String)| match name {
                "L.Top" => (name.to_string(), text + edit),
                _ => (name.to_string(), text),
            };
            let mut modules = MemoryModules(files.into_iter().map(edited).collect());
            let opts = CheckOptions {
                cache: Some(Cache { dir, threads: 0 }),
                ..options(natives, stack)
            };
            let c = check_modules(&["L.Top".to_string()], &mut modules, opts).expect("opens");
            let cached = |m: &&crate::session::ModuleReport| {
                matches!(m.origin, ModuleOrigin::Artifact { .. })
            };
            let cached = c.modules.iter().filter(cached).map(|m| m.name.clone());
            (c.accepted(), cached.collect::<Vec<String>>())
        })
    };
    assert_eq!(run(on(), ""), (true, vec![]));
    assert_eq!(run(on(), "\n-- edited\n"), (true, vec!["L.Pass".into()]));
    let off = NativeSet::none_of(registry(Some(BIT), &CHILDREN));
    assert_eq!(run(off, "\n-- edited\n"), (false, vec![]));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_cached_file_goes_with_the_modules_that_extensions_ship() {
    let dir = std::env::temp_dir().join(format!("antt-native-lists-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let accepted = |shipped: &'static str| {
        let ships = registry(Some(module("Prim.Native.Bit", shipped)), &[]);
        let (dir, natives) = (dir.clone(), ships.select("bit").expect("the one"));
        super::with_large_stack(move |stack| {
            let texts = [
                ("Pass", "abbrev pub S : Type 0\nS = Prim.Native.Bit.T\n"),
                ("Top", "v : Pass.S → ⊥\nv x = x\n"),
            ];
            let texts = texts.map(|(name, text)| (name.to_string(), text.to_string()));
            let opts = CheckOptions {
                cache: Some(Cache { dir, threads: 0 }),
                ..options(natives, stack)
            };
            let mut modules = MemoryModules(texts.into_iter().collect());
            let c = check_modules(&["Top".to_string()], &mut modules, opts);
            c.expect("opens").accepted()
        })
    };
    assert!(accepted("abbrev pub T : Type 0\nT = ⊥\n"));
    assert!(!accepted("abbrev pub T : Type 0\nT = Unit {0}\n"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A host may state a child by its whole name, alone or beside its parent.
#[test]
fn a_host_names_a_child_as_data() {
    let line = |module: &str| ImportLine::new(module, Span::default());
    let (parent, child) = (line("Prim.Native.Bit"), line("Prim.Native.Bit.flip"));
    let read = |lines: &[ImportLine], leaves: &[&str], src: &str| {
        let opts = options(on(), StackBudget::UNLIMITED);
        let mut entry = Entry::open("Host", lines, &mut NoModules, opts).expect("opens");
        let mut names = NameTable::unbranded(src);
        let mut builder = entry.builder();
        let mut g = builder.group(&[], &[]);
        let scope = GuestScope {
            uses: super::leaves(leaves),
            ..GuestScope::default()
        };
        let read = entry.term(&mut names, &mut g, Span::new(0, src.len()), &scope);
        read.map(|_| ()).map_err(|e| e.message.to_string())
    };
    let both = ["Prim.Native.Bit.{flip}", "Prim.Native.Bit.flip"];
    for lines in [vec![parent.clone()], vec![parent, child.clone()]] {
        assert_eq!(read(&lines, &both, "flip"), Ok(()));
        assert_eq!(read(&lines, &both, "flip.off"), Ok(()));
    }
    let alone = [child];
    assert_eq!(read(&alone, &both[1..], "flip.off"), Ok(()));
    let no_such = [line("Prim.Native.Bit.less")];
    let opts = options(on(), StackBudget::UNLIMITED);
    let entry = Entry::open("Host", &no_such, &mut NoModules, opts).expect("opens");
    assert!(entry.imports()[0].1.is_err());
}

/// What a child's core text declares is the child's: it is named, applied, matched on and listed like what a text declares.
#[test]
fn a_child_has_what_its_core_text_declares() {
    let core = r#"data "Prim.Native.Bit.two.Two" : Type 0 where
  "Prim.Native.Bit.two.both" : "Prim.Native.Bit.Bit" → "Prim.Native.Bit.Bit" → "Prim.Native.Bit.two.Two"

"Prim.Native.Bit.two.twice" : "Prim.Native.Bit.Bit" → "Prim.Native.Bit.two.Two"
"Prim.Native.Bit.two.twice" = λ b. "Prim.Native.Bit.two.both" b b
"#;
    let children = [
        module("Prim.Native.Bit.two.core", core),
        module("Prim.Native.Bit.two", "pub ruleset all = (twice)\n"),
    ];
    let natives = registry(Some(BIT), &children).select("bit");
    let text = "from Prim.Native.Bit use Bit, on\nfrom Prim.Native.Bit.two use Two, both, twice, all\n\n\
        first : Two → Bit\nfirst (both a b) = a\n\n\
        inferred : Id Bit on (first (twice on))\nunfolding first\ninferred = let t = both on on in refl\n\n\
        same : (a b c d : Bit) → Id Two (both a c) (both b d) → Id Bit a b\nsame a b c d refl = refl\n\n\
        ruleset more = (all)\n";
    assert_eq!(said(text, natives.expect("the one")), "");
}

/// A cache keeps the built-in modules. A load leaves what elaboration leaves, and a file that does not serve costs only its time.
#[test]
#[cfg_attr(
    windows,
    ignore = "a test program is linked without /Brepro there, so it has no build id and no cache keeps the built-in modules"
)]
fn a_cache_keeps_the_built_in_modules() {
    use crate::artifact::BuiltIn;
    use crate::session::{Fault, FaultAt, with_planted_fault};
    let dir = std::env::temp_dir().join(format!("antt-built-in-{}", std::process::id()));
    let file = dir.join(BuiltIn::FILE);
    // (with `planted`, a run that elaborates `flip` stops)
    let run = |natives: NativeSet, keeps: bool, planted: bool| {
        let (dir, declaration) = (dir.clone(), if planted { "flip" } else { "" }.to_string());
        super::with_large_stack(move |stack| {
            let options = CheckOptions {
                cache: Some(Cache { dir, threads: 0 }),
                keeps_records: if keeps { |_, _| true } else { |_, _| false },
                ..options(natives, stack)
            };
            let at = FaultAt::Signature;
            let check = || check_with("", "L.Main", &mut NoModules, options);
            let c = with_planted_fault(Fault { declaration, at }, check);
            let names = c
                .globals
                .defs()
                .iter()
                .flatten()
                .map(|d| d.name.to_string());
            let left = (Vec::from_iter(names), c.table.left_behind(&c.globals));
            (c.stopped.is_none() && c.globals.trust_report().on_trust.is_empty()).then_some(left)
        })
    };
    let elaborated = run(on(), false, false);
    assert!(elaborated.is_some() && !file.exists());
    assert_eq!(run(on(), true, true), None);
    assert_eq!(run(on(), true, false), elaborated);
    assert_eq!(run(on(), true, true), elaborated, "loaded");
    let cache = Some(Cache {
        dir: dir.clone(),
        threads: 0,
    });
    let told = super::with_large_stack(move |stack| {
        let options = CheckOptions {
            cache,
            ..options(on(), stack)
        };
        (check_with("", "L.Main", &mut NoModules, options).elaboration_from_cache()).join(" ")
    });
    assert_eq!(told, "Prim.Derive Prim.Native.Bit");
    let whole = std::fs::read(&file).expect("written");
    let body = &whole[..whole.len() - BuiltIn::sum(&[]).len()];
    let at = body
        .windows(6)
        .position(|it| it == b"\"flip\"")
        .expect("a row");
    let mut wrong = body.to_vec();
    wrong[at + 3] = b'o';
    let summed = BuiltIn::sum(&[&wrong]);
    for sum in [&whole[body.len()..], summed.as_bytes()] {
        std::fs::write(&file, [&wrong[..], sum].concat()).expect("damaged");
        assert_eq!(run(on(), true, false), elaborated);
        assert!(std::fs::read(&file).expect("written anew") == whole);
    }
    // (the children were made over another parent)
    let edited = module(BIT.name, format!("{}\n", BIT.source).leak());
    let edited = registry(Some(edited), &CHILDREN).select("bit");
    assert!(run(edited.expect("the one"), true, false).is_some());
    let anew = std::fs::read(&file).expect("written anew");
    let keys = |of: &[u8]| of.windows(6).filter(|it| it == b"xxh64:").count();
    assert_eq!(keys(&anew), keys(&whole));
    assert_eq!(run(on(), true, true), None);
    _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_session_does_not_start_on_a_child_that_cannot_be() {
    let text = "pub one : Type 1\none = Type 0\n";
    let twice = [module("Prim.Native.Bit.a", text); 2];
    for (parent, children, words) in [
        (None, &twice[..1], "ships no module"),
        (Some(BIT), &twice[..], "has a module so named already"),
        (
            Some(BIT),
            &[module("Prim.Native.Bit.a.b", text)],
            "with no further dot",
        ),
        (
            Some(BIT),
            &[module("Prim.Native.Bits.a", text)],
            "with no further dot",
        ),
        (
            Some(BIT),
            &[module("Prim.Native.Bit.Bit", text)],
            "has a record or a data type so named",
        ),
        (
            Some(BIT),
            &[module(
                "Prim.Native.Bit.a",
                "pub one : Type 0\none = Type 0\n",
            )],
            "`Prim.Native.Bit.a`: `one`",
        ),
        (
            Some(BIT),
            &[module("Prim.Native.Bit.a.core", "")],
            "has a core text, and is no child",
        ),
        (
            Some(BIT),
            &[
                module(
                    "Prim.Native.Bit.a.core",
                    "axiom \"Prim.Native.Bit.a.x\" : \"Prim.Native.Bit.Bit\"\n",
                ),
                module("Prim.Native.Bit.a", ""),
            ],
            "its core text has an axiom",
        ),
    ] {
        let natives = registry(parent, children).select("bit").expect("the one");
        let said = said("", natives);
        assert!(said.contains(words), "{said}");
    }
}

/// The names of the threads on which the built-in modules were opened in [`the_built_in_modules_come_beside_the_rest`]: a session asks
/// its host about `Prim` on the thread that opens them.
static OPENED_ON: std::sync::Mutex<Vec<Option<String>>> = std::sync::Mutex::new(Vec::new());

fn noted_where_opened(module: &str, _: bool) -> bool {
    if module == "Prim" {
        let name = std::thread::current().name().map(String::from);
        OPENED_ON.lock().expect("no panic holds it").push(name);
    }
    true
}

/// With threads to spare the built-in modules come beside what is read before the first group. The session is the one that a check on one thread has, and so is what is said if it cannot open.
#[test]
fn the_built_in_modules_come_beside_the_rest() {
    let dir = std::env::temp_dir().join(format!("antt-beside-{}", std::process::id()));
    let run = |natives: NativeSet, jobs: usize| {
        let dir = dir.join(jobs.to_string());
        super::with_large_stack(move |stack| {
            let text = format!("{ITEMS}use Prim.Native.Bit.flip\n\n{STATED}t = flip.off\n");
            let texts = [
                ("Top".to_string(), format!("use Below\n{text}")),
                ("Below".to_string(), text),
            ];
            let threads = jobs - 1;
            let places = crate::session::Threads::new(jobs, || None);
            let options = CheckOptions {
                cache: Some(Cache { dir, threads }),
                places: Some(std::sync::Arc::new(places)),
                keeps_records: noted_where_opened,
                ..options(natives, stack)
            };
            let mut modules = MemoryModules(texts.into_iter().collect());
            let c = check_modules(&["Top".to_string()], &mut modules, options).expect("opens");
            let reports = c.modules.iter().map(|m| {
                let said = m.stopped.as_ref().map(|e| e.words().to_string());
                let steps = Vec::from_iter(m.decls.iter().map(|d| (d.status, d.steps)));
                (m.name.clone(), said, format!("{steps:?}"))
            });
            let names = c.globals.defs().iter().flatten().map(|d| &d.name);
            let names = Vec::from_iter(names.map(|it| it.to_string()));
            let from_cache = c.elaboration_from_cache().join(" ");
            (Vec::from_iter(reports), names, from_cache, c.accepted())
        })
    };
    // (the second time over what the first has written)
    for warm in [false, true] {
        OPENED_ON.lock().expect("no panic holds it").clear();
        let alone = run(on(), 1);
        assert!(alone.3, "{alone:?}");
        assert_eq!(alone.2.contains("Below"), warm);
        assert_eq!(run(on(), 4), alone);
        let on_one_of_its_own = |it: &Option<String>| it.as_deref() == Some("antt-prelude");
        let opened = OPENED_ON.lock().expect("no panic holds it").clone();
        let opened = Vec::from_iter(opened.iter().map(on_one_of_its_own));
        // (no thread is started under a limit on address space or data)
        if antt_text::pool::limit_on_stacks().is_none() {
            assert_eq!(opened, [false, true]);
        }
    }
    let twice = [module("Prim.Native.Bit.a", "pub one : Type 1\none = Type 0\n"); 2];
    let natives = registry(Some(BIT), &twice).select("bit").expect("the one");
    let alone = run(natives, 1);
    let said = alone.0[0].1.clone().unwrap_or_default();
    assert!(said.contains("has a module so named already"), "{said}");
    assert_eq!(run(natives, 4), alone);
    _ = std::fs::remove_dir_all(&dir);
}
