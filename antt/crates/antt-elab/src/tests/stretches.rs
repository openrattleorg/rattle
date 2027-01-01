// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A module that its plug-in builds states what its author wrote as stretches ([`Stretch`]): antt lays them out in a buffer of
//! its own, reads them at the author's columns, and reports in the plug-in's terms.

use crate::build::{Lhs, Node};
use crate::fmt::FmtScope;
use crate::names::NameTable;
use crate::plugin::{
    Bracket, BuiltImport, BuiltModule, BuiltUse, Filling, Plugin, PluginModule, Plugins, Refusal,
    Scope, StatedAt, Stretch, WithPlugins,
};
use crate::session::entry::GuestScope;
use crate::session::{
    Cache, CheckOptions, Child, LibraryChecked, MemoryModules, ModuleOrigin, Placed, Status,
    check_modules,
};
use crate::span::{Handle, Span};
use std::sync::Arc;

const BY: &str = "this test";

/// A type, written in an author's first column.
const TYPE: &str = "(Type 0 → Type 0 → Type 0) → Type 0 → Type 0";
/// A term whose second line goes by layout. It stood eight columns in, so the first statement of its `do` block stood in column 21, and
/// there its second statement stands too.
const LAID: &str = "λ ◌>>◌ t. do t\n                     t";
/// A term that does not have the type.
const WRONG: &str = "Type  2";

/// `S.M` declares `x : ⟨stretch 0⟩`, `x = ⟨stretch 1⟩` and `y : ⟨stretch 0⟩`, `y = ⟨stretch 2⟩`, the names at tickets.
struct Stretches {
    /// the column that it states for the second stretch
    column: u32,
    /// an import that it states
    import: Option<&'static str>,
    /// where it says that the import stands, if an author wrote it: a stretch's number, and bytes of that stretch
    import_written: Option<(usize, std::ops::Range<u32>)>,
    /// `y` is left out, so that all of the module is admitted
    right: bool,
    /// what it states last, and builds nothing of, is two stretches and not one. The buffer is the same.
    split: bool,
    /// a `use` line that it states
    uses: Option<&'static str>,
    /// the column that it states for the third stretch, and the handle
    third: (u32, u32),
}

impl Default for Stretches {
    fn default() -> Stretches {
        Stretches {
            column: 8,
            import: None,
            import_written: None,
            right: false,
            split: false,
            uses: None,
            third: (3, 72),
        }
    }
}

impl Plugin for Stretches {
    fn root(&self) -> &str {
        "S"
    }
    fn describe(&self) -> String {
        BY.into()
    }
    fn children(&self, name: &str) -> Option<Vec<Child>> {
        let m = Child {
            name: "M".to_string(),
            public: true,
        };
        Some(if name == "S" { vec![m] } else { Vec::new() })
    }
    fn module(&self, name: &str) -> Result<PluginModule, String> {
        let laid = Stretch {
            bytes: LAID.into(),
            column: self.column,
            handle: Handle(71),
        };
        let wrong = Stretch {
            bytes: WRONG.into(),
            column: self.third.0,
            handle: Handle(self.third.1),
        };
        let last: &[&str] = if self.split { &["a", "b"] } else { &["a\nb"] };
        let last = last
            .iter()
            .map(|bytes| Stretch::at_the_margin(*bytes, Handle(73)));
        let built = BuiltModule {
            stretches: [Stretch::at_the_margin(TYPE, Handle(70)), laid, wrong]
                .into_iter()
                .chain(last)
                .collect(),
            imports: (self.import.iter())
                .map(|module| BuiltImport {
                    module: module.to_string(),
                    at: match self.import_written.clone() {
                        Some((stretch, bytes)) => StatedAt::Written { stretch, bytes },
                        None => Handle(60).into(),
                    },
                })
                .collect(),
            uses: (self.uses.iter())
                .map(|path| BuiltUse {
                    applied: Default::default(),
                    path: path.to_string(),
                    rename: None,
                    public: false,
                    unfoldable: false,
                    at: Handle(61).into(),
                    form: None,
                })
                .collect(),
            ..BuiltModule::default()
        };
        match name {
            "S.M" => Ok(PluginModule {
                built: Some(built),
                syntax: Vec::new(),
                identity: String::new(),
                keeps_its_imports: false,
            }),
            _ => Err(format!("no module `{name}`")),
        }
    }
    fn build(&self, at: &Bracket<'_>, _: &mut Scope<'_, '_, '_>) -> Result<Node, Refusal> {
        Err(Refusal::new(at.body, "it exports no syntax"))
    }
    fn format(&self, at: &Bracket<'_>, _: &mut FmtScope<'_>) -> Result<String, Refusal> {
        Ok(at.text().into())
    }
    /// What it built lies in a file that is named after its handle.
    fn place(
        &self,
        _: &str,
        _: Option<&std::path::Path>,
        at: &Placed,
    ) -> Option<(std::path::PathBuf, Span)> {
        match at {
            Placed::Host(handle) => Some((
                format!("/no/such/folder/{}.foreign", handle.0).into(),
                Span::new(0, 1),
            )),
            _ => None,
        }
    }
    fn fill<'t>(
        &self,
        _: &str,
        mut m: Filling<'_, 't>,
        mut names: NameTable<'_, 't>,
    ) -> Result<(), Refusal> {
        assert_eq!(
            [m.written(0), m.written(1), m.written(2)],
            [TYPE, LAID, WRONG]
        );
        for (name, body, handle) in [("x", 1, 80), ("y", 2, 81)] {
            if self.right && name == "y" {
                continue;
            }
            let at = names.place(Handle(handle));
            let mut g = m.builder().group(&[], &[]);
            let scope = GuestScope::default();
            let ty = m.term(&mut names, &mut g, m.stretch(0), &scope)?;
            let body = m.term(&mut names, &mut g, m.stretch(body), &scope)?;
            g.clause(Lhs::Alias, body, Vec::new(), at);
            let name = names.given(&super::nm(name), BY, at)?;
            m.submit(&names, &g.function(name, ty).expect("closes"));
        }
        Ok(())
    }
}

fn checked(
    plugin: Stretches,
    stack: antt_terms::StackBudget,
    cache: Option<std::path::PathBuf>,
) -> LibraryChecked {
    let plugins = Plugins::new(vec![Arc::new(plugin)]).expect("one");
    let inner = Box::new(MemoryModules(Default::default()));
    let mut resolve = WithPlugins::new(inner, plugins).expect("each root is a library");
    let opts = CheckOptions {
        cache: cache.map(|dir| Cache { dir, threads: 0 }),
        ..CheckOptions::on(stack)
    };
    check_modules(&["S.M".to_string()], &mut resolve, opts).expect("it opens")
}

/// Each stretch is read at the column that its author wrote it at, and what is refused in one is reported as bytes of that stretch, under the
/// plug-in's handle for it.
#[test]
fn a_stretch_is_read_at_its_authors_column_and_reported_by_its_handle() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches::default();
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        assert!(m.stopped.is_none(), "{:?}", m.stopped);
        let statuses: Vec<_> = m
            .decls
            .iter()
            .map(|d| (d.name.as_str(), d.status))
            .collect();
        assert_eq!(
            statuses,
            [("x", Status::Admitted), ("y", Status::Rejected)],
            "{:?}",
            m.decls
        );
        assert_eq!(m.path, None);
        // what the plug-in built, by its handle
        assert_eq!(m.placed(m.decls[0].span), Placed::Host(Handle(80)));
        // what the author wrote, by the stretch's handle and the stretch's own bytes
        let error = &m.decls[1].errors[0];
        let whole = Placed::Written {
            stretch: Handle(72),
            bytes: 0..WRONG.len() as u32,
        };
        assert_eq!(m.placed(error.span), whole, "{error:?}");
        // lines are counted from the stretch's first, and columns are the author's
        let lines = crate::span::LineMap::new(&m.src);
        let first = lines.line_col(&m.src, 0);
        let said = crate::report::place_json("S.M", m, &lines, error.span);
        assert_eq!(said["handle"], 72);
        assert_eq!(said["bytes"], serde_json::json!([0, WRONG.len()]));
        assert_eq!(said["start"], serde_json::json!([first.0, first.1 + 3]));
        assert_eq!(
            said["end"],
            serde_json::json!([first.0, first.1 + 3 + WRONG.len()])
        );
    });
}

/// At another column the same bytes are another text: the second line no longer stands under the block's first statement.
#[test]
fn the_column_that_is_stated_counts() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches {
            column: 20,
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        // (refused as it is read, or as it is checked)
        let error = (m.stopped.as_ref()).or_else(|| m.decls[0].errors.first());
        let error = error.expect("it is no term of the type any more");
        let Placed::Written { stretch, .. } = m.placed(error.span) else {
            panic!("{error:?}")
        };
        assert_eq!(stretch, Handle(71), "{error:?}");
    });
}

/// A stated import that is refused is reported at the handle that was stated with it, though the plug-in was never handed a table.
#[test]
fn a_stated_line_is_reported_at_its_handle() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches {
            import: Some("S.Nowhere"),
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        let stopped = m.stopped.as_ref().expect("the import is refused");
        assert_eq!(
            m.placed(stopped.span),
            Placed::Host(Handle(60)),
            "{stopped:?}"
        );
    });
}

/// A stated import that an author wrote is reported as bytes of the stretch in which it was stated to stand, under that stretch's handle.
#[test]
fn a_stated_line_that_an_author_wrote_is_reported_in_its_stretch() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches {
            import: Some("S.Nowhere"),
            import_written: Some((2, 1..3)),
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        let stopped = m.stopped.as_ref().expect("the import is refused");
        let there = Placed::Written {
            stretch: Handle(72),
            bytes: 1..3,
        };
        assert_eq!(m.placed(stopped.span), there, "{stopped:?}");
        // Beside it a line that nobody wrote: that one has the table's first ticket, and is reported at its handle.
        let plugin = Stretches {
            import: Some("Prim.Axiom"),
            import_written: Some((2, 1..3)),
            uses: Some("Prim.no-such-name"),
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        let stopped = m.stopped.as_ref().expect("the `use` line is refused");
        assert_eq!(
            m.placed(stopped.span),
            Placed::Host(Handle(61)),
            "{stopped:?}"
        );
        assert_eq!(stopped.span, Span::ticket(0).expect("a ticket"));
    });
}

/// A line that is stated at bytes which no stretch has is the plug-in's bug, and the module cannot be had: a stretch that is not there; bytes past a stretch's end; a range
/// that ends before it begins; numbers that run over; a range that begins inside a character.
#[test]
fn a_stated_line_at_bytes_that_no_stretch_has_is_refused() {
    antt_terms::with_large_stack(|stack| {
        #[expect(
            clippy::reversed_empty_ranges,
            reason = "what a plug-in's bug may hand over"
        )]
        for written in [
            (9, 0..1),
            (2, 0..WRONG.len() as u32 + 1),
            (2, 3..1),
            (2, 0..u32::MAX),
            // (inside the `→` of the first stretch)
            (
                0,
                TYPE.find('→').expect("an arrow") as u32 + 1..TYPE.len() as u32,
            ),
        ] {
            let plugin = Stretches {
                import: Some("S.Nowhere"),
                import_written: Some(written),
                ..Default::default()
            };
            let c = checked(plugin, stack, None);
            let said = format!(
                "{:?}",
                c.modules.iter().map(|m| &m.stopped).collect::<Vec<_>>()
            );
            assert!(
                said.contains("states a line at bytes that none of its stretches has"),
                "{said}"
            );
        }
    });
}

/// A module that is loaded from its checked file says its places as it did when it was filled. And the file does not outlive a change in where
/// a stretch ends, though the buffer is the same.
#[test]
fn a_loaded_module_says_its_places_alike_and_where_a_stretch_ends_is_hashed() {
    antt_terms::with_large_stack(|stack| {
        let dir = std::env::temp_dir().join(format!("antt-stretches-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let run = |split| {
            let plugin = Stretches {
                right: true,
                split,
                ..Default::default()
            };
            checked(plugin, stack, Some(dir.clone()))
        };
        let (filled, loaded, other) = (run(false), run(false), run(true));
        let [filled, loaded, other] =
            [&filled, &loaded, &other].map(|c| c.module("S.M").expect("there"));
        assert!(filled.accepted(), "{:?}", filled.decls);
        let from_its_file =
            [filled, loaded, other].map(|m| matches!(m.origin, ModuleOrigin::Artifact { .. }));
        assert_eq!(from_its_file, [false, true, false]);
        assert_eq!(filled.src, other.src);
        assert_eq!(filled.handles, loaded.handles);
        let second = Span::new(TYPE.len() + 1 + 8, TYPE.len() + 1 + 8 + 3);
        let written = Placed::Written {
            stretch: Handle(71),
            bytes: 0..3,
        };
        assert_eq!(
            [filled.placed(second), loaded.placed(second)],
            [written.clone(), written]
        );
        let _ = std::fs::remove_dir_all(&dir);
    });
}

/// How the buffer is laid, and what a range of it is a place of.
#[test]
fn the_buffer_and_its_places() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches::default();
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        assert_eq!(*m.src, format!("{TYPE}\n        {LAID}\n   {WRONG}\na\nb"));
        let written = |stretch: u32, bytes| Placed::Written {
            stretch: Handle(stretch),
            bytes,
        };
        let second = TYPE.len() + 1 + 8;
        // the first stretch begins the buffer; its end is its own
        assert_eq!(m.placed(Span::new(0, 4)), written(70, 0..4));
        let end = TYPE.len() as u32;
        assert_eq!(m.placed(Span::at(TYPE.len())), written(70, end..end));
        // antt's own filling between two stretches is nobody's
        assert_eq!(
            m.placed(Span::new(TYPE.len() + 2, TYPE.len() + 3)),
            Placed::Nowhere
        );
        assert_eq!(m.placed(Span::new(second, second + 3)), written(71, 0..3));
        // what runs on past its stretch's end is cut there
        let past = Span::new(second + 1, m.src.len());
        assert_eq!(m.placed(Span::at(m.src.len())), written(73, 3..3));
        assert_eq!(m.placed(past), written(71, 1..LAID.len() as u32));
        assert_eq!(m.placed(Span::default()), Placed::Nowhere);
    });
}

/// So is a stated `use` line. The tickets of the stated lines come first, the imports' before the `use` lines', and the plug-in's own follow.
#[test]
fn a_stated_use_line_is_reported_at_its_handle_and_the_stated_lines_tickets_come_first() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches {
            uses: Some("Prim.no-such-name"),
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        let stopped = m.stopped.as_ref().expect("the line is refused");
        assert_eq!(
            m.placed(stopped.span),
            Placed::Host(Handle(61)),
            "{stopped:?}"
        );
        let plugin = Stretches {
            import: Some("Prim.Axiom"),
            uses: Some("Prim.Axiom"),
            right: true,
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let m = c.module("S.M").expect("there");
        assert!(m.accepted(), "{:?} {:?}", m.stopped, m.decls);
        assert_eq!(m.handles, [60, 61, 80].map(Handle));
    });
}

/// What moves a built module's hash, so that its checked file is not taken: a stretch's column. What does not: a handle.
#[test]
fn a_column_moves_the_hash_and_a_handle_does_not() {
    antt_terms::with_large_stack(|stack| {
        let dir = std::env::temp_dir().join(format!("antt-stretches-hash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let loaded = |third| {
            let plugin = Stretches {
                right: true,
                third,
                ..Default::default()
            };
            let c = checked(plugin, stack, Some(dir.clone()));
            let m = c.module("S.M").expect("there");
            assert!(m.accepted(), "{:?}", m.decls);
            matches!(m.origin, ModuleOrigin::Artifact { .. })
        };
        assert_eq!(
            [(3, 72), (3, 72), (3, 99), (4, 99), (4, 99)].map(loaded),
            [false, true, true, false, true]
        );
        let _ = std::fs::remove_dir_all(&dir);
    });
}

/// [`crate::report::place_json`] of each kind of place.
#[test]
fn a_place_as_json() {
    antt_terms::with_large_stack(|stack| {
        let c = checked(Stretches::default(), stack, None);
        let m = c.module("S.M").expect("there");
        let lines = crate::span::LineMap::new(&m.src);
        let (line, column) = lines.line_col(&m.src, 0);
        let json = |at| crate::report::place_json("S.M", m, &lines, at);
        // what the plug-in built
        let built = serde_json::json!({"file": "S.M", "handle": 80});
        assert_eq!(json(m.decls[0].span), built);
        // nowhere, and antt's own filling between two stretches
        let nowhere = serde_json::json!({"file": "S.M"});
        assert_eq!(json(Span::default()), nowhere);
        assert_eq!(json(Span::at(TYPE.len() + 2)), nowhere);
        // the last `t` of the second stretch, on the stretch's second line, in the author's column 21
        let second = TYPE.len() + 1 + 8;
        let t = Span::new(second + LAID.len() - 1, second + LAID.len());
        let said = json(t);
        assert_eq!(said["handle"], 71);
        assert_eq!(said["start"], serde_json::json!([line + 1, column + 21]));
        assert_eq!(
            said["bytes"],
            serde_json::json!([LAID.len() - 1, LAID.len()])
        );
        // a range that runs on into the next stretch is cut at its own stretch's end
        let on = json(Span::new(t.start as usize, m.src.len()));
        assert_eq!((&on["bytes"], &on["end"]), (&said["bytes"], &said["end"]));
    });
}

/// What comes to 2 GiB when it is laid out is refused, and is no panic.
#[test]
fn stretches_that_are_too_long_for_spans_are_refused() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches {
            third: (u32::MAX, 72),
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let said = format!(
            "{:?}",
            c.modules.iter().map(|m| &m.stopped).collect::<Vec<_>>()
        );
        assert!(said.contains("comes to 2 GiB or more"), "{said}");
    });
}

/// Spaces before the stretches take memory that no text does: many stretches far to the right of one long line.
#[test]
fn stretches_with_too_much_room_before_them_are_refused() {
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches {
            third: ((1 << 28) + 1, 72),
            ..Default::default()
        };
        let c = checked(plugin, stack, None);
        let said = format!(
            "{:?}",
            c.modules.iter().map(|m| &m.stopped).collect::<Vec<_>>()
        );
        assert!(said.contains("256 MiB of spaces"), "{said}");
    });
}

/// An editor is led from a use of a name that the plug-in generated to where the plug-in says, which it is asked by its own handle.
#[test]
fn an_editor_is_led_by_a_handle() {
    use antt_ide::{DefSite, FrontEnd};
    const SRC: &str =
        "from S.M use x\n\nabbrev z : (Type 0 → Type 0 → Type 0) → Type 0 → Type 0\nz = x\n";
    antt_terms::with_large_stack(|stack| {
        let plugin = Stretches {
            right: true,
            ..Default::default()
        };
        let plugins = Plugins::new(vec![Arc::new(plugin)]).expect("one");
        let surface = crate::ide::Surface::on_stack(stack).with_resolver(Box::new(move |_, _| {
            let inner = Box::new(MemoryModules(Default::default()));
            let resolve = WithPlugins::new(inner, plugins.clone()).expect("each root is a library");
            Ok((crate::session::TEXT_MODULE.to_string(), Box::new(resolve)))
        }));
        let a = surface.analyze("made/up/Z.antt", SRC);
        assert_eq!(a.diagnostics(), []);
        let led = DefSite::OtherFile {
            path: "/no/such/folder/80.foreign".to_string(),
            span: Span::new(0, 1).into(),
        };
        assert_eq!(a.definition(SRC.rfind('x').expect("written") as u32), [led]);
    });
}
