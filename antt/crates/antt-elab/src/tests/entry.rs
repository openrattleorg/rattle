// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The session's entry below the parser (src/session/entry.rs), driven here by antt's own scope
//! checker one group at a time, so that what it returns can be held against a file check of the
//! same text.

use super::nm;
use crate::ast::GlobalId;
use crate::names::NameTable;
use crate::scope::{
    Admit, FileId, GlobalEntry, GlobalKind, GlobalTable, ScopeError, Scoped, Scoper, Toks,
};
use crate::session::entry::{Built, Entry, ImportLine, OpenError, PatternVariable};
use crate::session::{CheckOptions, MemoryModules, NoModules, Status, check_with};
use crate::span::Span;
use crate::token::TokIx;
use antt_text::digest::Hashed as _;

const UNLIMITED: antt_terms::StackBudget = antt_terms::StackBudget::UNLIMITED;

/// antt's scope checker as the front end: each group it finishes is submitted to the entry, and
/// the ids the entry minted are what the scope checker declares. The scope checker reads its own
/// copy of the table, brought up to date after each group.
/// One group, by the first name it declares, and how it is spoiled before it is submitted.
type Spoil = Option<(&'static str, fn(&mut Scoped))>;

struct Driver<'n, 's> {
    entry: Entry<'static>,
    names: &'n NameTable<'s, 'static>,
    submitted: Vec<(String, usize)>,
    /// the group of this name is spoiled this way before it is submitted
    spoil: Spoil,
    /// when set, each group is built again through the surface builder, held against what the
    /// scope checker made, and the REBUILT group is what is submitted
    builder: Option<crate::build::Builder<'static>>,
    blocks: super::build::Blocks,
    /// when set, the groups are rebuilt with generated binders in the place of written ones, and not held against what the
    /// scope checker made
    twin: Option<super::build::Twin>,
    rebuilt: usize,
    /// before the group that declares the first name is submitted, the second is begun as the
    /// next module ([`Entry::next_module`])
    modules_at: &'n [(&'n str, &'n str)],
    /// where the refusals stand that the scope checker has told of ([`Admit::unscoped`])
    refused_at: Vec<Span>,
    /// [`Admit::fields_of_the_open`]
    fields_opened: Option<crate::scope::FieldsOpened>,
    /// what has been declared under generated names
    made: Vec<GlobalId>,
}

const GENERATED: &str = ".@generated";

fn less_its_hint(name: &str) -> String {
    let made = name.ends_with(GENERATED);
    (if made { GENERATED } else { name }).to_string()
}

/// A level that a header's line gives to a module, over the levels that the `mod … where` line has `declared`.
fn level_over(
    l: &crate::cst::Level,
    declared: &[String],
    text: &dyn Fn(TokIx) -> String,
) -> Option<antt_terms::level::Level> {
    use crate::cst::Level::{Max, Num, Paren, Plus, Var};
    use antt_terms::level::{Level, LevelParam};
    let over = |l| level_over(l, declared, text);
    match l {
        Num(n) => Some(Level::constant(text(*n).parse().ok()?)),
        Var(x) => (declared.iter().position(|it| *it == text(*x)))
            .map(|k| Level::param(LevelParam(k as u32), 0)),
        Plus(l, _, n) => over(l)?.plus(text(*n).parse().ok()?),
        Max(a, _, b) => Some(over(a)?.max(&over(b)?)),
        Paren { inner, .. } => over(inner),
    }
}

/// The modules to which the dotted names in the terms of `src` and its `use` lines among declarations lead, which a loader fetches too.
fn named_by_paths(
    (src, toks, cst): (&str, &crate::token::Tokens, &crate::cst::Cst),
    module: &str,
    modules: &mut crate::session::Resolve<'_>,
    stack: antt_terms::StackBudget,
) -> Vec<String> {
    let text = |t: TokIx| toks.text(src, t);
    let mut lines = String::from_iter(cst.mods().iter().map(|it| format!("mod {}\n", text(it.0))));
    let leaves = [cst.uses(), cst.uses_in_the_body()].concat();
    let of_a_line = |t: &TokIx| (leaves.iter()).any(|it| it.path == *t || it.groups.contains(t));
    let dotted = (0..toks.toks.len() as u32)
        .map(TokIx)
        .filter(|t| toks.kind(*t) == crate::token::TokKind::QName && !of_a_line(t))
        .filter_map(|t| text(t).rsplit_once('.'))
        // (a bare `*` would be the glob)
        .map(|(path, last)| (path, if last == "*" { "«*»" } else { last }))
        .map(|(path, last)| format!("from {path} use {last}\n"));
    let applied = (cst.uses_in_the_body().into_iter())
        .map(|leaf| format!("use {}\n", text(*leaf.groups.first().unwrap_or(&leaf.path))));
    lines.extend((dotted.chain(applied)).filter(|line| crate::parse_file(line, stack).is_ok()));
    let (toks, cst) = crate::parse_file(&lines, stack).expect("each line parses");
    let named = crate::session::named_by_the_use_lines(&lines, &toks, &cst, module, modules, stack);
    let first = antt_text::show::first_name;
    let found = named.into_iter().filter_map(|line| {
        let whole = line.module.ok().filter(|it| it != module)?;
        let from_a_library = first(&whole) == first(&line.written);
        Some(if from_a_library { line.written } else { whole })
    });
    found.collect()
}

thread_local! {
    /// When set (only by [`replayed_through_the_builder`] under `ANTT_SCOPED_DIGESTS`), a line per
    /// group the scope checker hands over: its first name and two digests of it.
    static GROUP_DIGESTS: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

/// What two readings of one group are compared by.
pub(super) struct Tree {
    /// the first name that the group declares
    pub name: String,
    /// the group's tree with no place in it ([`crate::incr::key::GroupKey::tree`]), less the names that `open` lines above it bring
    pub tree: Vec<u8>,
    /// the same tree, less what hangs on who made its names ([`crate::incr::key::GroupKey::likeness`])
    pub likeness: Option<Vec<u8>>,
    /// whether the group is held to its likeness alone: it holds a nested action `(← t)`, say
    pub by_likeness: bool,
    /// whether the scope checker has generated a name in it for the value of an `open` line
    pub opens_a_term: bool,
}

/// One [`Tree`] for each group of a text.
type Trees = Vec<Tree>;

thread_local! {
    /// When set (by [`printed`]): a [`Tree`] for each group that the scope checker hands over.
    static TREES: std::cell::RefCell<Option<Trees>> = const { std::cell::RefCell::new(None) };
}

thread_local! {
    /// The drivers made on this thread rebuild each group with generated binders ([`Driver::twin`]).
    static TWIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// [`at_tickets`] takes the driven text's IMPORTS from the checked files in this folder, and writes them there
    pub(super) static IMPORTS_FROM: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
    /// [`driven`] has each group built again at tickets, so ([`at_tickets`])
    static AT_TICKETS: std::cell::Cell<Option<super::build::AtTickets>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// The resolution table of the last text that was driven on this thread while `TREES` was set.
    static RESOLVED: std::cell::RefCell<Vec<crate::scope::Resolution>> = const { std::cell::RefCell::new(Vec::new()) };
    /// What the patterns of that text's groups bind.
    static BOUND: std::cell::RefCell<Vec<PatternVariable>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The print of that text's groups.
    static PRINTED: std::cell::RefCell<crate::print::Printed> = std::cell::RefCell::new(Default::default());
    /// The types that were recorded of them.
    static RECORDED: std::cell::RefCell<Vec<crate::elab::Info>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// [`Driver::modules_at`] for the drivers made on this thread (set and reset by [`in_modules`]).
    static MODULES_AT: std::cell::Cell<&'static [(&'static str, &'static str)]> = const { std::cell::Cell::new(&[]) };
}

thread_local! {
    /// The drivers on this thread submit the group that declares this name twice, as a front end
    /// may (antt's own scope checker refuses the second).
    static TWICE: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// Why each [`Entry::next_module`] a driver on this thread called was refused.
    static MODULES_REFUSED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// When set: after each group that a driver on this thread submits, the group's first name,
    /// what the entry then lists as installed ([`Entry::elaboration_from_records`]), and what the
    /// submit itself said (`Submitted::installed`).
    static INSTALLED_SO_FAR: std::cell::RefCell<Option<Vec<(String, String, bool)>>> = const { std::cell::RefCell::new(None) };
}

thread_local! {
    /// The time spent inside [`Entry::submit`] on this thread since it was last reset.
    static SUBMIT_TIME: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
}

/// Two digests of a group as the scope checker made it: of the group exactly as made (spans, token
/// numbers, arena order, block numbers: ANY difference shows), and of its canonical form
/// (`tests/build.rs` `canon`: arena order aside and unreachable nodes dropped, spans and block
/// numbers kept: what must never move).
fn group_digests(g: &Scoped) -> (String, String) {
    let hex = |s: String| antt_text::hash::Sha256::digest(s.as_bytes()).to_hex();
    (
        hex(format!("{g:?}")),
        hex(format!("{:?}", super::build::canon(g))),
    )
}

impl Driver<'_, '_> {
    /// The table is a copy of the text's tokens. What the scope checker has made since, a name for the value of an `open` or the label of `r.f`, is copied into it, and gets the same
    /// number there. Returns whether one of them is a nested action's.
    fn copies_what_grew(&self, tk: Toks<'_>) -> bool {
        let (own, theirs) = (self.names.toks().tokens(), tk.tokens());
        let holds_an_action = (own.end()..theirs.end())
            .filter_map(|t| theirs.generated(TokIx(t)))
            .any(|(_, g)| crate::scope::nested_action_of(&g.by).is_some());
        own.grow_as(theirs);
        holds_an_action
    }

    /// [`Entry::submit`], timed, its `installed` held to the entry's list and to the group's reports,
    /// no record dropped, and no refusal but of the group that the driver spoils.
    fn submit(
        &mut self,
        built: &Built<'static>,
        first: &str,
    ) -> crate::session::entry::Submitted<'static> {
        use crate::session::RecordUse::{Dropped, Installed};
        let listed = self.entry.elaboration_from_records().len();
        let started = std::time::Instant::now();
        let out = self.entry.submit(self.names, built);
        SUBMIT_TIME.set(SUBMIT_TIME.get() + started.elapsed());
        assert_eq!(
            out.installed,
            self.entry.elaboration_from_records().len() > listed,
            "{first}: the submit and the entry's list disagree on whether it was installed"
        );
        let reported = |d: &crate::session::DeclReport| matches!(d.record, Installed { .. });
        assert!(
            out.reports.is_empty() || out.installed == out.reports.iter().any(reported),
            "{first}: the submit and its reports disagree on whether it was installed"
        );
        let dropped = |d: &crate::session::DeclReport| matches!(d.record, Dropped { .. });
        assert!(
            !out.reports.iter().any(dropped),
            "{first}: a report says that its group's record was dropped"
        );
        assert!(
            out.refused.is_none() || self.spoil.is_some_and(|(which, _)| which == first),
            "{first}: the entry refused a group that antt's own scope checker made: {:?}",
            out.refused
        );
        out
    }
}

impl Admit for Driver<'_, '_> {
    fn admit(
        &mut self,
        tk: Toks<'_>,
        globals: &mut GlobalTable,
        group: &Scoped,
    ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
        let holds_an_action = self.copies_what_grew(tk);
        let first = group
            .declared_names()
            .first()
            .map(|t| tk.text(*t).to_string());
        GROUP_DIGESTS.with_borrow_mut(|sink| {
            if let Some(lines) = sink {
                let (made, canon) = group_digests(group);
                lines.push(format!(
                    "{}\t{made}\t{canon}",
                    first.as_deref().unwrap_or("?")
                ));
            }
        });
        TREES.with_borrow_mut(|sink| {
            if let Some(trees) = sink {
                // (A line's definition is named after its first name, which the print may change, so it goes by its number. A host cannot mark such a line `pub`.)
                let name_of = |g: GlobalId| -> std::sync::Arc<str> {
                    match self.made.iter().position(|made| *made == g) {
                        Some(k) => k.to_string().into(),
                        None => globals.get(g).name.as_str().into(),
                    }
                };
                let mut bare = super::print::comparable(group);
                let lists = matches!(&group.kind, crate::scope::ScopedKind::Open { names, .. } if names.is_empty());
                bare.private |= lists;
                let unlimited = antt_terms::StackBudget::UNLIMITED;
                trees.push(Tree {
                    name: less_its_hint(first.as_deref().unwrap_or_default()),
                    tree: crate::incr::key::GroupKey::tree(tk, &name_of, &bare),
                    likeness: crate::incr::key::GroupKey::likeness(tk, &name_of, &bare, unlimited)
                        .map(|(tree, _)| tree),
                    by_likeness: holds_an_action
                        || lists
                        || opens_in_a_where_block(group)
                        || matches!(&group.kind, crate::scope::ScopedKind::Record(r) if r.field_opened.iter().any(Option::is_some)),
                    opens_a_term: (group.members().into_iter())
                        .any(|name| crate::scope::names_an_opened_value(tk.tokens(), name)),
                });
            }
        });
        let mut group = group.clone();
        if let Some((which, how)) = self.spoil
            && first.as_deref() == Some(which)
        {
            how(&mut group);
        }
        let built = match self.builder.as_mut() {
            None => Built::from_scoper(group, self.entry.identity()),
            Some(_) if !super::build::expressible(&group) => {
                Built::from_scoper(group, self.entry.identity())
            }
            Some(b) => {
                let twin = self.twin.as_ref();
                let rebuilt = super::build::rebuild(b, &mut self.blocks, self.names, &group, twin)
                    .unwrap_or_else(|m| {
                        panic!(
                            "{}: the builder refused it: {m}",
                            first.as_deref().unwrap_or("?")
                        )
                    });
                // (a twin's names take their numbers in the scope checker's stream too, so that what it makes next is numbered alike in both)
                tk.tokens().grow_as(self.names.toks().tokens());
                if twin.is_none() && AT_TICKETS.get().is_none() {
                    assert_eq!(
                        super::build::canon(rebuilt.scoped()),
                        super::build::canon(&group),
                        "{}: the builder made another tree",
                        first.as_deref().unwrap_or("?")
                    );
                }
                self.rebuilt += 1;
                rebuilt
            }
        };
        if let Some((_, m)) = (self.modules_at.iter()).find(|(at, _)| Some(*at) == first.as_deref())
            && let Err(why) = self.entry.next_module(m)
        {
            MODULES_REFUSED.with_borrow_mut(|r| r.push(why));
        }
        if TREES.with_borrow(|sink| sink.is_some()) {
            BOUND.with_borrow_mut(|it| it.extend(built.pattern_variables(self.names)));
        }
        let out = self.submit(&built, first.as_deref().unwrap_or("?"));
        INSTALLED_SO_FAR.with_borrow_mut(|sink| {
            if let Some(lines) = sink {
                let so_far = self.entry.elaboration_from_records().join(" ");
                lines.push((first.clone().unwrap_or_default(), so_far, out.installed));
            }
        });
        if TWICE.get().is_some() && TWICE.get() == first.as_deref() {
            self.submit(&built, first.as_deref().unwrap_or("?"));
        }
        self.submitted
            .push((first.unwrap_or_default(), out.reports.len()));
        *globals = self.entry.scope_table().clone();
        self.fields_opened = out.fields_opened;
        self.made.extend(out.generated.iter().map(|it| it.1));
        let generated = out.generated.into_iter().map(|(n, g)| (n.tok(), g));
        Ok((out.minted.into_iter().map(|(n, g)| (n.tok(), g)))
            .chain(generated)
            .collect())
    }

    fn fields_of_the_open(&mut self) -> Option<crate::scope::FieldsOpened> {
        self.fields_opened.take()
    }

    fn fields_ahead(
        &mut self,
        tk: Toks<'_>,
        globals: &mut GlobalTable,
        so_far: &Scoped,
    ) -> Option<crate::scope::FieldsOpened> {
        self.copies_what_grew(tk);
        let fields = self.entry.fields_ahead(self.names, so_far);
        *globals = self.entry.scope_table().clone();
        fields
    }

    /// A group the scope checker (here: the front end) refused goes in through
    /// `submit_refused`.
    fn unscoped(
        &mut self,
        _tk: Toks<'_>,
        globals: &mut GlobalTable,
        _file: FileId,
        _group: Option<TokIx>,
        names: &[(TokIx, GlobalKind, Option<Span>)],
        err: &ScopeError,
    ) -> Vec<(TokIx, GlobalId)> {
        use crate::session::entry::{Declared, DeclaredKind};
        let declared: Vec<Declared<'static>> = (names.iter())
            .map(|(t, kind, _)| Declared {
                name: self.names.of_token(*t),
                kind: match kind {
                    GlobalKind::Sort => DeclaredKind::Sort,
                    GlobalKind::Record => DeclaredKind::Record,
                    GlobalKind::Con { .. } => DeclaredKind::Con,
                    _ => DeclaredKind::Def,
                },
                // (the scope checker does not say these through `Admit::unscoped`; no test here looks at
                // what a text with a refused private or operator group exports)
                private: false,
                fixity: None,
            })
            .collect();
        self.refused_at.push(err.span);
        let out = self
            .entry
            .submit_refused(self.names, &declared, err.clone());
        assert!(!out.installed);
        *globals = self.entry.scope_table().clone();
        out.minted.into_iter().map(|(n, g)| (n.tok(), g)).collect()
    }
}

/// Submit `src` group by group as module `module` with `imports`, and finish.
fn through_the_entry(
    module: &str,
    src: &str,
    imports: &[ImportLine],
    modules: &mut crate::session::Resolve<'_>,
) -> (crate::session::entry::Finished, Vec<(String, usize)>) {
    through_the_entry_spoiling(module, src, imports, modules, None)
}

/// [`through_the_entry`], one group spoiled on the way.
fn through_the_entry_spoiling(
    module: &str,
    src: &str,
    imports: &[ImportLine],
    modules: &mut crate::session::Resolve<'_>,
    spoil: Spoil,
) -> (crate::session::entry::Finished, Vec<(String, usize)>) {
    let (fin, submitted, _) = through_the_entry_with_exports(module, src, imports, modules, spoil);
    (fin, submitted)
}

/// [`through_the_entry_spoiling`], with what antt's own scope checker would export for the text.
fn through_the_entry_with_exports(
    module: &str,
    src: &str,
    imports: &[ImportLine],
    modules: &mut crate::session::Resolve<'_>,
    spoil: Spoil,
) -> (
    crate::session::entry::Finished,
    Vec<(String, usize)>,
    Vec<crate::scope::Import>,
) {
    let (fin, submitted, exports, _) = driven(
        module,
        src,
        Some(imports),
        modules,
        spoil,
        None,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
        None,
    )
    .expect("the text lexes, lays out, parses and scopes as a whole");
    (fin, submitted, exports)
}

/// Submit `src` group by group; `None` if it does not lex, lay out or parse, or if the scope
/// checker stops on the file as a whole. With `imports` left out they are read off the text. With
/// `rebuilt_under`, each group is built again by a builder of the entry that has this stack budget
/// ([`Driver::builder`]).
#[expect(clippy::type_complexity, reason = "a test driver's one return")]
fn driven(
    module: &str,
    src: &str,
    imports: Option<&[ImportLine]>,
    modules: &mut crate::session::Resolve<'_>,
    spoil: Spoil,
    rebuilt_under: Option<antt_terms::StackBudget>,
    opts: CheckOptions,
    records: Option<crate::session::entry::Records<'_>>,
) -> Option<(
    crate::session::entry::Finished,
    Vec<(String, usize)>,
    Vec<crate::scope::Import>,
    usize,
)> {
    let raw = crate::token::lex(src).ok()?;
    let mut toks = crate::layout::layout(src, raw).ok()?;
    // (as a table is that a host made: [`crate::names::NameTable::new`])
    toks.minted = AT_TICKETS.get() == Some(super::build::AtTickets::Ranges);
    let toks = toks;
    let cst = crate::parse::parse(src, &toks, opts.limits.stack).ok()?;
    let read_off: Vec<ImportLine>;
    let imports = match imports {
        Some(i) => i,
        None => {
            let stack = opts.limits.stack;
            let named =
                crate::session::named_by_the_use_lines(src, &toks, &cst, module, modules, stack);
            let mut by_paths = named_by_paths((src, &toks, &cst), module, modules, stack);
            by_paths.retain(|path| !named.iter().any(|line| line.written == *path));
            read_off = (named.into_iter())
                .map(|line| ImportLine {
                    module: line.written,
                    at: line.at,
                })
                .chain(
                    by_paths
                        .iter()
                        .map(|it| ImportLine::new(it, Span::default())),
                )
                // (the prelude is open in every file and is no import line; the built-in
                // `Prim.Axiom` is given one like any other module: `Entry::prelude`)
                .filter(|l| l.module != crate::session::PRIM_MODULE_NAME)
                .collect();
            &read_off
        }
    };
    let entry = match records {
        None => Entry::open(module, imports, modules, opts).ok()?,
        Some(r) => Entry::open_recording(module, imports, modules, opts, r).ok()?,
    };
    let mut names = NameTable::from_toks(Toks::new(src, &toks));
    // (tickets enough for every place of the text, the least last)
    if let Some(how) = AT_TICKETS
        .get()
        .filter(|how| *how != super::build::AtTickets::Ranges)
    {
        let most = 8 * toks.toks.len() as u32 + 8;
        let mut free: Vec<Span> = (0..most)
            .map(|k| names.place(crate::span::Handle(k)))
            .collect();
        free.reverse();
        let one = free.pop().expect("there are eight");
        super::build::TICKETS.set(Some(super::build::Pool {
            how,
            free,
            one,
            given: Default::default(),
            kept: 0,
            in_a_block: false,
            moved: 0,
        }));
    }
    let names = names;
    let available: crate::scope::Available = (entry.imports().iter())
        .map(|(line, found)| (line.module.clone(), found.clone()))
        .chain([(
            crate::session::PRIM_MODULE_NAME.to_string(),
            Ok(std::sync::Arc::new(entry.prelude().clone())),
        )])
        .collect();
    let available = std::sync::Arc::new(available);
    let mut entry = entry;
    // (for a print, the entry is told the text's header as a built module's is told: as data)
    if TREES.with_borrow(|sink| sink.is_some()) {
        entry.prints();
        entry.records();
        use crate::session::entry::{LeafForm, UseLine};
        let text = |t: TokIx| toks.text(src, t).to_string();
        let children: Vec<crate::session::Child> = (cst.mods().into_iter())
            .map(|(name, public)| crate::session::Child {
                name: text(name),
                public,
            })
            .collect();
        // (A line that is given as data holds no glob. So a glob is spelled out here into the leaves that it stands for: one for each spelling among the `pub` rows of
        // the child's table, but those that a `mod` line of the file covers. A glob yields to a declaration and to another leaf of the file too, which this does not model: such a text fails here.)
        let covered = |name: &str| children.iter().any(|c| c.name == name);
        // (nor does it give terms: the print writes such a line for the group that lists them)
        let gives_terms = |line: &&crate::cst::UseDecl| {
            (line.applied.as_ref()).is_some_and(|it| it.levels.is_none())
        };
        let giving = cst.use_lines().filter(gives_terms);
        let giving = Vec::from_iter(giving.flat_map(|line| line.leaves(false, false)));
        let declared = match cst.module_line() {
            Some(crate::cst::Decl::Module {
                levels: Some(levels),
                ..
            }) => Vec::from_iter(levels.names.iter().map(|it| text(*it))),
            _ => Vec::new(),
        };
        let at_levels = |leaf: &crate::cst::UseLeaf| {
            let its = |line: &&crate::cst::UseDecl| {
                (line.leaves(false, false).iter()).any(|it| it.path == leaf.path)
            };
            let line = cst.use_lines().find(its)?;
            let applied = line.applied.as_ref()?;
            let levels = applied.levels.as_ref()?.iter();
            let levels = levels.map(|l| level_over(l, &declared, &text)).collect();
            let names = text(line.tree.span_tokens().0).split('.').count();
            Some(match applied.rest {
                Some(_) => (names, crate::ast::Passes::same()),
                None => (names, crate::ast::Passes::new(levels)),
            })
        };
        let uses: Vec<UseLine> = (cst.uses().iter())
            .filter(|leaf| !giving.iter().any(|it| it.path == leaf.path))
            .flat_map(|leaf| {
                let line = |path: String, unfoldable: bool, form: LeafForm| UseLine {
                    applied: at_levels(leaf),
                    path,
                    rename: leaf.alias.map(|alias| nm(&text(alias))),
                    public: leaf.public,
                    unfoldable,
                    at: toks.span(leaf.path),
                    form: Some(form),
                };
                let whole = leaf.whole(src, &toks);
                let below = whole.strip_suffix(".*").filter(|_| leaf.glob(src, &toks));
                let Some((module, Some(Ok(table)))) = below.map(|m| (m, available.get(m))) else {
                    let form = match leaf.groups.is_empty() {
                        true => LeafForm::Module,
                        false => LeafForm::Item,
                    };
                    return vec![line(whole, leaf.unfoldable, form)];
                };
                let items = (table.names.chunk_by(|a, b| a.spelling == b.spelling))
                    .filter(|same| {
                        same[0].public
                            && !crate::scope::is_made(&same[0])
                            && !covered(&antt_text::atoms::canonical(&same[0].spelling))
                    })
                    .map(|same| {
                        let unfoldable = leaf.unfoldable && same.iter().all(|row| row.unfold);
                        let path = format!("{module}.{}", same[0].spelling);
                        line(path, unfoldable, LeafForm::Item)
                    });
                let modules = (table.modules.iter())
                    .filter(|row| row.public && !covered(row.spelling.characters()))
                    .map(|row| {
                        let path = format!("{module}.{}", row.spelling.characters());
                        line(path, false, LeafForm::Module)
                    });
                items.chain(modules).collect()
            })
            .collect();
        let loaded = std::sync::Arc::new(crate::scope::with_reasons_in_words(&available));
        // (A host may not give a child that is spelled like a definition of the module, as a text may.)
        let declared: Vec<String> = cst.declares().into_iter().map(text).collect();
        let mut children = children;
        children.retain(|child| !declared.contains(&child.name));
        if let Err(refused) = entry.headed(children, &uses, &loaded) {
            eprintln!(
                "{module}: its header is refused as data: {}",
                refused.message
            );
            return None;
        }
    }
    // (where no group is built again, nothing else tells the entry of the `mod … where` line)
    if let (None, Some(crate::cst::Decl::Module { levels, .. })) =
        (rebuilt_under, cst.module_line())
    {
        let levels = levels.iter().flat_map(|it| &it.names);
        let levels = Vec::from_iter(levels.map(|it| names.of_token(*it)));
        let stack = antt_terms::StackBudget::UNLIMITED;
        drop(crate::build::Builder::nth(stack, 0, entry.identity().clone()).module_line(&levels));
    }
    let mut table = entry.scope_table().clone();
    let prelude = std::sync::Arc::new(entry.prelude().clone());
    let builder =
        rebuilt_under.map(|stack| crate::build::Builder::nth(stack, 0, entry.identity().clone()));
    let mut driver = Driver {
        entry,
        names: &names,
        submitted: Vec::new(),
        spoil,
        builder,
        blocks: Default::default(),
        twin: TWIN.get().then(Default::default),
        rebuilt: 0,
        modules_at: MODULES_AT.get(),
        refused_at: Vec::new(),
        fields_opened: None,
        made: Vec::new(),
    };
    let scoped_exports;
    {
        let loaded = available.sorted().map(|(m, _)| m.clone()).collect();
        let mut scoper = Scoper::new(
            src,
            &toks,
            &cst,
            FileId(0),
            &mut table,
            antt_terms::StackBudget::UNLIMITED,
        )
        .with_modules(available)
        // (so that a path goes down from a module that a line brings, as in a file)
        .with_mentioned(loaded)
        .named(module);
        // (the prelude is open in every antt file: session/texts.rs `import_prelude`)
        for i in &prelude.names {
            scoper.import(i.clone());
        }
        scoper.qualify("Prim", std::sync::Arc::clone(&prelude));
        // (a group that does not scope is refused and the file goes on: `Driver::unscoped`)
        scoper.file(&cst.file, &mut driver).ok()?;
        // (What the scope checker refuses outside any group, such as a fixity line that names nothing of its block, it tells no admitter. Of a text the session reports that under no name
        // (`report_loose_scope_errors`): so a front end hands it over like any other refusal of its own.)
        for loose in &scoper.errors {
            if !driver.refused_at.contains(&loose.span) {
                let out = driver.entry.submit_refused(&names, &[], loose.clone());
                assert!(out.refused.is_none(), "{:?}", out.refused);
            }
        }
        scoped_exports = scoper.exports();
        if TREES.with_borrow(|sink| sink.is_some()) {
            RESOLVED.set(scoper.finish());
        }
    }
    if TREES.with_borrow(|sink| sink.is_some()) {
        PRINTED.set(driver.entry.printed());
        RECORDED.set(driver.entry.recorded());
    }
    let rebuilt = driver.rebuilt;
    let taken =
        |records: Vec<&str>, cache: Vec<&str>, clean| (records.join(" "), cache.join(" "), clean);
    let at_the_last = taken(
        driver.entry.elaboration_from_records(),
        driver.entry.elaboration_from_cache(),
        driver.entry.is_clean(),
    );
    let fin = driver.entry.finish(&names);
    assert_eq!(
        at_the_last,
        taken(
            fin.elaboration_from_records(),
            fin.elaboration_from_cache(),
            fin.is_clean()
        ),
        "what the entry says after its last group is what the finished run says"
    );
    Some((fin, driver.submitted, scoped_exports, rebuilt))
}

/// What came of a text that was driven through an entry ([`printed`]).
pub(super) struct Driven {
    pub print: crate::print::Printed,
    pub trees: Trees,
    pub statuses: Vec<(String, Status)>,
    /// each error, with the name of its declaration
    pub errors: Vec<(String, String)>,
    /// the scope checker's resolution table of the text
    pub resolved: Vec<crate::scope::Resolution>,
    /// what the patterns of each group bind, group by group
    pub bound: Vec<PatternVariable>,
    /// the types that were recorded
    pub recorded: Vec<crate::elab::Info>,
    /// whether a note says that some text stands in a dead position, and was passed over
    pub passes_over: bool,
}

/// The declarations' reports of the text `src`, driven through an entry as the module `module`: what a host that builds the module is told. `twin`: as for [`printed`].
pub(super) fn reports_of_the_driven(
    module: &str,
    src: &str,
    modules: &mut crate::session::Resolve<'_>,
    opts: CheckOptions,
    twin: bool,
) -> Option<Vec<crate::session::DeclReport>> {
    TREES.set(Some(Vec::new()));
    TWIN.set(twin);
    let builder = twin.then_some(opts.limits.stack);
    let ran = driven(module, src, None, modules, None, builder, opts, None);
    TWIN.set(false);
    (_, _, _, _, _) = (
        TREES.take(),
        PRINTED.take(),
        RESOLVED.take(),
        BOUND.take(),
        RECORDED.take(),
    );
    let (finished, ..) = ran?;
    Some(finished.report.decls)
}

/// The text `src`, which stands at `path`, driven through an entry; its imports are taken from and left in `cache`, if there is one.
/// `twin`: each group is built again with generated binders in the place of written ones. `None` if it cannot be driven.
pub(super) fn printed(
    path: &std::path::Path,
    src: &str,
    stack: antt_terms::StackBudget,
    cache: Option<&std::path::Path>,
    twin: bool,
) -> Option<Driven> {
    let (module, mut modules) = match crate::session::resolver_for(path, stack) {
        Ok(found) => found,
        Err(_) => (
            "Main".to_string(),
            Box::new(NoModules) as Box<crate::session::Resolve<'static>>,
        ),
    };
    TREES.set(Some(Vec::new()));
    let opts = CheckOptions {
        cache: cache.map(|dir| crate::session::Cache {
            dir: dir.to_path_buf(),
            threads: 0,
        }),
        computed_types: true,
        ..CheckOptions::on(stack)
    };
    TWIN.set(twin);
    let builder = twin.then_some(stack);
    let ran = driven(&module, src, None, &mut *modules, None, builder, opts, None);
    TWIN.set(false);
    let (trees, bound) = (TREES.take().expect("set above"), BOUND.take());
    let (finished, ..) = ran?;
    let statuses = (finished.report.decls.iter()).map(|d| (less_its_hint(&d.name), d.status));
    let errors = (finished.report.decls.iter()).flat_map(|d| {
        d.errors
            .iter()
            .map(|e| (d.name.clone(), e.message.finding()))
    });
    Some(Driven {
        errors: errors.collect(),
        statuses: statuses.collect(),
        print: PRINTED.take(),
        trees,
        resolved: RESOLVED.take(),
        bound,
        recorded: RECORDED.take(),
        passes_over: (finished.report.decls.iter().flat_map(|d| &d.notes))
            .any(|(_, note)| note.contains("that can never hold here")),
    })
}

/// The text `src`, which stands at `path`, driven through an entry with each group built again through the surface builder: where the text has
/// it, or at tickets as `how` says; recording, with the packs `earlier` at hand. `None` if it cannot be driven.
pub(super) fn at_tickets(
    path: &std::path::Path,
    src: &str,
    stack: antt_terms::StackBudget,
    how: Option<super::build::AtTickets>,
    earlier: &[&[u8]],
) -> Option<AtTickets> {
    let (module, mut modules) = match crate::session::resolver_for(path, stack) {
        Ok(found) => found,
        Err(_) => (
            "Main".to_string(),
            Box::new(NoModules) as Box<crate::session::Resolve<'static>>,
        ),
    };
    AT_TICKETS.set(how);
    let opts = CheckOptions {
        cache: IMPORTS_FROM.with_borrow(|dir| {
            dir.clone()
                .map(|dir| crate::session::Cache { dir, threads: 0 })
        }),
        ..CheckOptions::on(stack)
    };
    // (recording, so that each group is keyed and its report held to its extent)
    let records = Some(crate::session::entry::Records { earlier });
    let ran = driven(
        &module,
        src,
        None,
        &mut *modules,
        None,
        Some(stack),
        opts,
        records,
    );
    AT_TICKETS.set(None);
    let pool = super::build::TICKETS.take();
    let (finished, submitted, _, rebuilt) = ran?;
    if let Some(pool) = &pool {
        assert!(
            !pool.free.is_empty(),
            "{}: the tickets ran out",
            path.display()
        );
    }
    // (no check of antt's own broke)
    let modules = std::iter::once(&finished.report).chain(&finished.imported);
    let found = super::internal::in_modules(modules).into_iter();
    super::internal::none(found.map(|f| format!("{}: {f}", path.display())).collect());
    let decls = &finished.report.decls;
    Some(AtTickets {
        statuses: decls.iter().map(|d| (d.name.clone(), d.status)).collect(),
        errors: (decls.iter().flat_map(|d| &d.errors))
            .map(|e| e.message.finding())
            .collect(),
        kernel: kernel_items(&finished),
        said: (decls.iter())
            .map(|d| {
                // (what the incremental oracle's `render` holds of a declaration, with places as they are and not as lines of a text)
                let errors: Vec<_> = (d.errors.iter())
                    .map(|e| (&e.kind, e.span, e.message.finding(), &e.related))
                    .collect();
                let goals: Vec<_> = (d.goals.iter())
                    .map(|g| (g.span, crate::report::goal_text(g)))
                    .collect();
                let owed: Vec<_> = d.obligations.iter().map(crate::report::obligation_text).collect();
                let steps = (d.steps.elaboration, d.steps.kernel, d.steps.generated);
                let metas = (d.counters.metas_created, d.counters.metas_solved);
                format!(
                    "{} {} {:?} {} {steps:?} {metas:?} {} {errors:?} {goals:?} {owed:?} {:?} {:?} {:?} {:?}",
                    d.name,
                    d.kind.name(),
                    d.span,
                    d.signature.name(),
                    d.assumed,
                    d.depends_on_unadmitted,
                    d.depends_on_holes,
                    d.notes,
                    d.auxiliary
                )
            })
            .collect(),
        imported: finished.imported.iter().map(|m| m.name.clone()).collect(),
        module: module.clone(),
        groups: (submitted.len(), rebuilt),
        moved: pool.map_or(0, |pool| pool.moved),
        records: (finished.records.iter())
            .filter(|r| r.module == module)
            .map(|r| (r.made, r.installed))
            .fold((0, 0), |all, r| (all.0 + r.0, all.1 + r.1)),
        packs: (finished.records.iter())
            .filter_map(|r| r.bytes.as_ref().ok().cloned())
            .collect(),
    })
}

/// What came of a text that was driven by [`at_tickets`].
pub(super) struct AtTickets {
    /// each declaration's name and status
    pub statuses: Vec<(String, Status)>,
    /// each error's words
    pub errors: Vec<String>,
    /// the kernel's items, each with its hashes
    pub kernel: Vec<(String, String, String)>,
    /// of each declaration all that its report says but for its status: its name, kind, place, steps, errors, goals, obligations, notes,
    /// auxiliaries, and what it rests on
    pub said: Vec<String>,
    /// the text's own module, and the modules that it reached
    pub module: String,
    pub imported: Vec<String>,
    /// how many groups the text has, and how many of them were built again (the builder cannot say the others)
    pub groups: (usize, usize),
    /// how many places were given as tickets
    pub moved: usize,
    /// of the text's own module: how many records the run made, and how many groups it installed from `earlier`
    pub records: (usize, usize),
    /// the packs that it finished with
    pub packs: Vec<Vec<u8>>,
}

/// The file at `path` driven through the entry as the scope checker makes its groups, and then
/// with every group built again through the surface builder (`tests/build.rs`), with and without
/// records: the reports agree declaration by declaration. How many groups were rebuilt, and
/// whether the file could be driven at all.
pub(super) fn replayed_through_the_builder(
    path: &std::path::Path,
    src: &str,
    stack: antt_terms::StackBudget,
    cache: Option<std::path::PathBuf>,
) -> (usize, bool) {
    let opts = |allow_holes| CheckOptions {
        allow_holes,
        cache: cache
            .clone()
            .map(|dir| crate::session::Cache { dir, threads: 0 }),
        ..CheckOptions::on(stack)
    };
    let run_with = |allow_holes: bool,
                    builder: Option<antt_terms::StackBudget>,
                    records: Option<crate::session::entry::Records<'_>>| {
        let (module, mut modules) = match crate::session::resolver_for(path, stack) {
            Ok(found) => found,
            Err(_) => (
                "Main".to_string(),
                Box::new(NoModules) as Box<crate::session::Resolve<'static>>,
            ),
        };
        let ran = driven(
            &module,
            src,
            None,
            &mut *modules,
            None,
            builder,
            opts(allow_holes),
            records,
        );
        // (every run is asked: what a run caught is compared with nothing below)
        if let Some((finished, ..)) = &ran {
            let modules = std::iter::once(&finished.report).chain(&finished.imported);
            let found = super::internal::in_modules(modules).into_iter();
            super::internal::none(found.map(|f| format!("{}: {f}", path.display())).collect());
        }
        ran
    };
    let run = |builder| run_with(false, builder, None);
    // Under `ANTT_SCOPED_DIGESTS=<file>` the first run also appends a line per group to that file:
    // the module's path, the group's first name and its two digests ([`group_digests`]). It is how a
    // change to the scope checker is held against trunk's own output: run the replay tests with it
    // set, to a file that does not exist yet (lines are appended), on the base and on the change,
    // and compare the two files sorted (the third and fourth fields, both digests, for a change that
    // must move nothing; the fourth alone for one that only reorders the arena or drops unreachable
    // nodes). The path is written relative to antt's root, so two checkouts compare.
    let digest_file = std::env::var_os("ANTT_SCOPED_DIGESTS");
    if digest_file.is_some() {
        GROUP_DIGESTS.set(Some(Vec::new()));
    }
    let first_run = run(None);
    if let (Some(file), Some(lines)) = (&digest_file, GROUP_DIGESTS.take()) {
        use std::io::Write as _;
        let mut out = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .expect("the digest file opens");
        // (one write per module, so that lines of two modules never interleave)
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let shown = (root.canonicalize().ok())
            .and_then(|r| {
                path.canonicalize()
                    .ok()?
                    .strip_prefix(r)
                    .ok()
                    .map(|p| p.to_path_buf())
            })
            .unwrap_or_else(|| path.to_path_buf());
        let chunk: String = (lines.iter())
            .map(|l| format!("{}\t{l}\n", shown.display()))
            .collect();
        out.write_all(chunk.as_bytes())
            .expect("the digest file takes a module's lines");
    }
    let Some((plain, _, _, _)) = first_run else {
        eprintln!("could not be driven: {}", path.display());
        return (0, false);
    };
    let rebuilding = || Some(stack);
    let (built, _, _, n) = run(rebuilding()).expect("what drove once drives again");
    let line = |d: &crate::session::DeclReport| {
        (
            d.name.clone(),
            d.status,
            d.steps.elaboration,
            d.steps.kernel,
            d.errors
                .iter()
                .map(|e| e.message.finding())
                .collect::<Vec<_>>(),
            d.notes.iter().map(|n| n.1.clone()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        built.report.decls.iter().map(line).collect::<Vec<_>>(),
        plain.report.decls.iter().map(line).collect::<Vec<_>>(),
        "{}",
        path.display()
    );
    // and twice more, rebuilt, keeping records (`Entry::open_recording`), with none and then with the
    // first run's: both report what the plain run does, the second installs every record the first
    // made, holds the same kernel items and leaves the same bytes
    let (cold, _, _, _) = run_with(false, rebuilding(), Some(Default::default()))
        .expect("what drove once drives again");
    let first = packs(&cold);
    // (the scope checker's own groups leave the same bytes)
    let (own, _, _, _) =
        run_with(false, None, Some(Default::default())).expect("what drove once drives again");
    // (but for a group with which it has left a refusal, which is in the key)
    let left = (path.file_stem()).is_some_and(|it| it.to_string_lossy().starts_with("AFormAtA"));
    assert!(
        left || packs(&own) == first,
        "{}: other bytes",
        path.display()
    );
    let (warm, _, _, _) = run_with(
        false,
        rebuilding(),
        Some(crate::session::entry::Records {
            earlier: &slices(&first),
        }),
    )
    .expect("what drove once drives again");
    for (what, fin) in [("recording", &cold), ("from its records", &warm)] {
        assert_eq!(
            fin.report.decls.iter().map(line).collect::<Vec<_>>(),
            plain.report.decls.iter().map(line).collect::<Vec<_>>(),
            "{}, {what}",
            path.display()
        );
        assert_eq!(
            kernel_items(fin),
            kernel_items(&plain),
            "{}, {what}",
            path.display()
        );
        assert_eq!(
            exported(fin),
            exported(&plain),
            "{}, {what}",
            path.display()
        );
    }
    assert_eq!(
        (warm.records[0].installed, warm.records[0].made),
        (cold.records[0].made, 0),
        "{}",
        path.display()
    );
    assert!(packs(&warm) == first, "{}: other bytes", path.display());
    assert!(
        decoded(&first[0]).encode() == first[0],
        "{}: a pack antt wrote is not its own re-encoding",
        path.display()
    );
    // and, for the library's modules, once more recording under `allow_holes`: with no hole in
    // sight the option moves every record's key and nothing else (`CheckOptions::allow_holes`)
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lib/src");
    if path.starts_with(lib) && plain.report.decls.iter().all(|d| d.goals.is_empty()) {
        let at = path.display();
        let granted = |earlier: &[&[u8]]| {
            run_with(true, rebuilding(), Some(Records { earlier }))
                .expect("what drove once drives again")
                .0
        };
        let holes = granted(&[]);
        let lines = |f: &Finished| f.report.decls.iter().map(line).collect::<Vec<_>>();
        assert_eq!(lines(&holes), lines(&plain), "{at}");
        assert_eq!(kernel_items(&holes), kernel_items(&plain), "{at}");
        assert_eq!(exported(&holes), exported(&plain), "{at}");
        let (on, off) = (decoded(&packs(&holes)[0]), decoded(&first[0]));
        assert!(sans_keys(&on) == sans_keys(&off), "{at}: other records");
        let shared = on.records().iter().any(|r| off.peek(&r.key).is_some());
        assert!(!shared, "{at}: a key of one pack is in the other");
        // and from those packs: all is installed unchecked, and nothing else moves
        let theirs = packs(&holes);
        let again = granted(&slices(&theirs));
        assert_eq!(lines(&again), lines(&plain), "{at}");
        assert_eq!(kernel_items(&again), kernel_items(&plain), "{at}");
        assert_eq!(exported(&again), exported(&plain), "{at}");
        assert_eq!(
            (again.records[0].installed, again.records[0].made),
            (holes.records[0].made, 0),
            "{at}"
        );
        assert!(packs(&again) == theirs, "{at}: other bytes");
    }
    (n, true)
}

fn decoded(pack: &[u8]) -> crate::records::Pack {
    crate::records::Pack::decode(pack).expect("a pack").0
}

/// A pack's records, the key of each overwritten.
fn sans_keys(pack: &crate::records::Pack) -> Vec<crate::records::Record> {
    let key = crate::records::RecordKey([0; 32]);
    let mut all: Vec<_> = (pack.records().iter())
        .map(|r| crate::records::Record { key, ..r.clone() })
        .collect();
    all.sort_by_cached_key(|r| format!("{r:?}"));
    all
}

const NAT: &str = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

abbrev add : ℕ → ℕ → ℕ
add zero n = n
add (suc m) n = suc (add m n)

abbrev two : ℕ
two = add (suc zero) (suc zero)

abbrev bad : ℕ
bad = suc

abbrev uses : ℕ
uses = suc bad
";

/// A module submitted group by group ends in the same declarations, each with the status and the
/// step counts a file check of the same text gives it: the rejected one rejected with the same
/// message, the one that mentions it skipped for depending on it.
#[test]
fn a_module_submitted_group_by_group_is_reported_as_the_file_check_reports_it() {
    let (fin, submitted) = through_the_entry("M", NAT, &[], &mut NoModules);
    let file = check_with(
        NAT,
        "M",
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    );
    let line = |d: &crate::session::DeclReport| {
        (
            d.name.clone(),
            d.status,
            d.steps.elaboration,
            d.steps.kernel,
            d.errors
                .iter()
                .map(|e| e.message.finding())
                .collect::<Vec<_>>(),
            d.depends_on_unadmitted.clone(),
        )
    };
    assert_eq!(
        fin.report.decls.iter().map(line).collect::<Vec<_>>(),
        file.decls.iter().map(line).collect::<Vec<_>>()
    );
    assert_eq!(
        (fin.report.decls.iter().map(|d| (d.name.as_str(), d.status))).collect::<Vec<_>>(),
        [
            ("ℕ", Status::Admitted),
            ("add", Status::Admitted),
            ("two", Status::Admitted),
            ("bad", Status::Rejected),
            ("uses", Status::Skipped),
        ]
    );
    // one submit per group, each returning that group's own reports
    assert_eq!(
        submitted,
        [("ℕ", 1), ("add", 1), ("two", 1), ("bad", 1), ("uses", 1)]
            .map(|(n, k)| (n.to_string(), k))
    );
    assert_eq!(fin.report.name, "M");
    assert!(fin.imported.is_empty());
}

/// What the session caught is handed out for a host's entry too: its own in [`Finished::report`], an imported module's in that
/// module's report, and [`Finished::all_caught`] has both, each with its module's name.
///
/// [`Finished::report`]: crate::session::entry::Finished::report
/// [`Finished::all_caught`]: crate::session::entry::Finished::all_caught
#[test]
fn what_was_caught_is_handed_out_for_an_entry_and_for_what_it_imports() {
    use crate::report::CaughtDuring::ItsOwnRun;
    use crate::session::{Fault, FaultAt, with_planted_fault};
    let nat = (NAT.split("abbrev bad :").next().unwrap())
        .replace("data ℕ :", "pub data ℕ :")
        .replace("add :", "pub add :")
        .replace("two :", "pub two :");
    let src = "from Lib.Nat use ℕ, add, two\n\nabbrev pub four : ℕ\nfour = add two two\n";
    let lines = [ImportLine {
        module: "Lib.Nat".into(),
        at: Span::new(4, 11),
    }];
    let run = |declaration: Option<&str>| {
        let mut lib = MemoryModules([("Lib.Nat".to_string(), nat.clone())].into_iter().collect());
        let mut driven = || through_the_entry("Main", src, &lines, &mut lib).0;
        match declaration {
            None => driven(),
            Some(declaration) => with_planted_fault(
                Fault {
                    declaration: declaration.to_string(),
                    at: FaultAt::Body,
                },
                driven,
            ),
        }
    };
    let seen = |fin: &crate::session::entry::Finished| {
        let all: Vec<(String, String)> = (fin.all_caught().into_iter())
            .map(|(module, c)| {
                assert_eq!(c.during, ItsOwnRun);
                (module.to_string(), c.declaration.clone())
            })
            .collect();
        let imported: usize = fin.imported.iter().map(|m| m.caught.len()).sum();
        (fin.report.caught.len(), imported, all)
    };
    let of = |m: &str, d: &str| vec![(m.to_string(), d.to_string())];
    assert_eq!(seen(&run(None)), (0, 0, Vec::new()));
    assert_eq!(seen(&run(Some("four"))), (1, 0, of("Main", "four")));
    assert_eq!(seen(&run(Some("add"))), (0, 1, of("Lib.Nat", "add")));
}

/// Imports are given as data at `open`: the module they name is loaded and admitted before the
/// first group, its export set handed out by spelling, and an import that names nothing keeps its
/// reason for the front end to report at its own line.
#[test]
fn imports_given_as_data_are_loaded_before_the_first_group() {
    // (what `Main` names of it is marked `pub`)
    let nat = (NAT.split("abbrev bad :").next().unwrap())
        .replace("data ℕ :", "pub data ℕ :")
        .replace("add :", "pub add :")
        .replace("two :", "pub two :");
    let mut lib = MemoryModules([("Lib.Nat".to_string(), nat)].into_iter().collect());
    let src = "from Lib.Nat use ℕ, add, two\n\nabbrev pub four : ℕ\nfour = add two two\n";
    let at = Span::new(4, 11);
    let lines = [
        ImportLine {
            module: "Lib.Nat".into(),
            at,
        },
        ImportLine {
            module: "No.Such".into(),
            at,
        },
        // (a name of the shape of a native extension's module, which no extension ships)
        ImportLine {
            module: "Prim.Native.NoSuch".into(),
            at,
        },
    ];
    let (fin, _) = {
        // (the scope checker reads the import line of `src` itself; the entry was given it as data)
        let only = [lines[0].clone()];
        through_the_entry("Main", src, &only, &mut lib)
    };
    assert_eq!(
        (fin.report.decls.iter().map(|d| (d.name.as_str(), d.status))).collect::<Vec<_>>(),
        [("four", Status::Admitted)]
    );
    assert_eq!(
        fin.imported
            .iter()
            .map(|m| m.name.as_str())
            .collect::<Vec<_>>(),
        ["Lib.Nat"]
    );
    let entry = Entry::open(
        "Main",
        &lines,
        &mut lib,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let [(_, found), (_, missing), (_, unshipped)] = entry.imports() else {
        panic!("three lines, in the order given")
    };
    let exports = found.as_ref().expect("Lib.Nat loaded");
    assert!(exports.names.iter().any(|i| i.spelling == "two"));
    assert!(missing.is_err(), "{missing:?}");
    // (It was told "internal error: … This is a bug in antt", which it is not.)
    let why = unshipped.as_ref().expect_err("no extension ships it");
    assert!(
        why.starts_with("not found: a `Prim.Native.…` module belongs to a native extension")
            && !why.contains("internal error")
            && !why.contains("bug in antt"),
        "{why}"
    );
    let two = exports
        .names
        .iter()
        .find(|i| i.spelling == "two")
        .unwrap()
        .global;
    assert_eq!(entry.global(two).map(|e| e.name.as_str()), Some("two"));
    assert!(entry.global(GlobalId(u32::MAX)).is_none());
}

/// In a host's entry too a name of the elaborator's says which module declares the item: one that an import line loaded, one that such a module imports in its turn, and the entry's own.
#[test]
fn in_an_entry_a_name_of_the_elaborators_has_the_module_that_declares_the_item() {
    let mut lib = MemoryModules(
        [
            (
                "Lib.Nat",
                "pub mod Deep\npub from Lib.Nat.Deep use 𝔹, true\n\npub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n",
            ),
            (
                "Lib.Nat.Deep",
                "pub data 𝔹 : Type 0 where\n  true : 𝔹\n  false : 𝔹\n",
            ),
        ]
        .map(|(name, text)| (name.to_string(), text.to_string()))
        .into_iter()
        .collect(),
    );
    let src = "from Lib.Nat use ℕ, zero, 𝔹, true\n\ndata Own : Type 0 where\n  own : Own\n\na : 𝔹\na = zero\n\nb : ℕ\nb = true\n\nc : ℕ\nc = own\n";
    let at = Span::new(4, 11);
    // (one line: `Lib.Nat.Deep` is loaded because `Lib.Nat` imports it)
    let lines = [ImportLine {
        module: "Lib.Nat".into(),
        at,
    }];
    let (fin, _) = through_the_entry("Main", src, &lines, &mut lib);
    let owner = |declaration: &str| -> (String, Option<String>) {
        let d = (fin.report.decls.iter())
            .find(|d| d.name == declaration)
            .expect("declared");
        let Some(crate::matter::Matter::ConstructorOfWrongType(finding)) =
            d.errors[0].message.matter()
        else {
            panic!("{}", d.errors[0].words())
        };
        let crate::matter::constructor_of_wrong_type::Finding::OfAnotherDataType { of, .. } =
            &**finding
        else {
            panic!("{finding:?}")
        };
        let item = &of.0[0];
        (
            item.whole().expect("known").to_string(),
            item.module().map(str::to_string),
        )
    };
    let of = |module: &str, name: &str| (format!("{module}.{name}"), Some(module.to_string()));
    assert_eq!(owner("a"), of("Lib.Nat", "ℕ"));
    assert_eq!(owner("b"), of("Lib.Nat.Deep", "𝔹"));
    assert_eq!(owner("c"), of("Main", "Own"));
}

/// A module that an import of the entry only seems to mention is not among what the entry reports. `Id.App` writes
/// `Id.refl`, the constructor of the prelude's `Id` behind its type's name, which the loader takes for the module `Id.refl`.
#[test]
fn a_module_that_an_import_only_seems_to_mention_is_not_reported() {
    let mut lib = MemoryModules(
        [
            (
                "Id.App",
                "abbrev pub it : (A : Type 0) → (a : A) → Id A a a\nit A a = Id.refl\n",
            ),
            ("Id.refl", "abbrev pub wrong : Type 0\nwrong = Type 0\n"),
        ]
        .into_iter()
        .map(|(name, text)| (name.to_string(), text.to_string()))
        .collect(),
    );
    let src =
        "from Id.App use it\n\nabbrev pub again : (A : Type 0) → (a : A) → Id A a a\nagain = it\n";
    let lines = [ImportLine {
        module: "Id.App".into(),
        at: Span::new(4, 10),
    }];
    let (fin, _) = through_the_entry("Main", src, &lines, &mut lib);
    assert_eq!(
        (fin.report.decls.iter().map(|d| (d.name.as_str(), d.status))).collect::<Vec<_>>(),
        [("again", Status::Admitted)]
    );
    assert_eq!(
        (fin.imported.iter().map(|m| m.name.as_str())).collect::<Vec<_>>(),
        ["Id.App"]
    );
}

/// The first node of `g`'s arena that `pick` takes, rewritten by it.
fn rewrite_first(g: &mut Scoped, pick: &dyn Fn(&crate::ast::Tm) -> Option<crate::ast::Tm>) {
    let n = g.ast.len() as u32;
    for k in 0..n {
        let r = crate::ast::TmRef(k);
        if let Some(new) = pick(g.ast.get(r)) {
            g.ast.replace(r, new);
            return;
        }
    }
    panic!("the group has such a node");
}

/// What the session refuses in a group before it admits it, whoever made the group: each of these
/// spoils one thing in the group of `add` that antt's own scope checker made, and each time `add`
/// is reported rejected with words that say what is wrong, nothing of it reaches the kernel, its
/// name is entered all the same, and `two`, which mentions it, is skipped for depending on it.
#[test]
fn a_group_put_together_wrongly_is_refused_before_it_is_admitted() {
    use crate::ast::{GlobalId, Head, Level, Tm};
    type Case = (&'static str, fn(&mut Scoped), &'static str);
    let cases: [Case; 10] = [
        (
            "an operator whose head is a hole with contents",
            |g| {
                rewrite_first(g, &|t| {
                    matches!(t, Tm::App(..)).then(|| Tm::OpApp {
                        op: Head::Hole {
                            name: None,
                            contents: Some(crate::ast::TmRef(0)),
                        },
                        parts: Vec::new(),
                        args: Vec::new(),
                    })
                })
            },
            "an operator's head is a hole with contents",
        ),
        (
            "a name of an open left unrewritten",
            |g| {
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Sibling(_))).then(|| Tm::Head(Head::Opened { k: 0 }))
                })
            },
            "brought in by an `open`",
        ),
        (
            "a global past the session's rows",
            |g| {
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Global(..)))
                        .then(|| Tm::Head(Head::global(GlobalId(u32::MAX - 7))))
                })
            },
            "the session has only",
        ),
        (
            "something that is no constructor in a constructor's candidate set",
            |g| {
                let sort = (0..g.ast.len() as u32)
                    .find_map(|k| match g.ast.get(crate::ast::TmRef(k)) {
                        Tm::Head(Head::Global(s, _)) => Some(*s),
                        _ => None,
                    })
                    .expect("ℕ is mentioned in add's type");
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Con(_))).then(|| Tm::Head(Head::Con(vec![sort])))
                })
            },
            "is not a constructor",
        ),
        (
            "an empty candidate set",
            |g| {
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Con(_))).then(|| Tm::Head(Head::Con(Vec::new())))
                })
            },
            "candidate set is empty",
        ),
        (
            "a level parameter the group has no name for",
            |g| {
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Global(..))).then(|| Tm::Type(Level::Param(3)))
                })
            },
            "level parameter number 3",
        ),
        (
            "a member of the group that the group does not declare",
            |g| {
                // (the token of `n`, a pattern variable: a name, and not one the group declares)
                let crate::scope::ScopedKind::Function { clauses, .. } = &g.kind else {
                    panic!("add is a function")
                };
                let crate::scope::ClauseLhs::Patterns { pats, .. } = &clauses[0].lhs else {
                    panic!("add's first clause has patterns")
                };
                let Some(crate::ast::ArgPat::Explicit(crate::ast::Pat::Var(n))) =
                    pats.last().cloned()
                else {
                    panic!("its last pattern is the variable n")
                };
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Sibling(_))).then(|| Tm::Head(Head::Sibling(n)))
                })
            },
            "one of this group's own declarations",
        ),
        (
            "a where-function no clause of it declares",
            |g| {
                let crate::scope::ScopedKind::Function { name, .. } = &g.kind else {
                    panic!("add is a function")
                };
                let name = *name;
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Sibling(_))).then(|| Tm::Head(Head::Where(name)))
                })
            },
            "`where`-function",
        ),
        (
            "a variable that no binder in force binds",
            |g| {
                // (byte 3 of the text is inside the word `data`: no binder's name is written there)
                rewrite_first(g, &|t| {
                    matches!(t, Tm::Head(Head::Local(_)))
                        .then(|| Tm::Head(Head::Local(crate::ast::BinderId::at_byte(3))))
                })
            },
            "is not among the binders around that use",
        ),
        (
            "a variable whose binder is written in the group and does not enclose the use",
            |g| {
                // (`add zero n = n`: the first clause's `n`, used in the second clause's body in
                // place of one of that clause's own variables)
                let crate::scope::ScopedKind::Function { clauses, .. } = &g.kind else {
                    panic!("add is a function")
                };
                let Tm::Head(Head::Local(first_n)) = g.ast.get(clauses[0].body).clone() else {
                    panic!("add's first clause's body is the variable n")
                };
                let (mut todo, mut kids) = (vec![clauses[1].body], Vec::new());
                while let Some(t) = todo.pop() {
                    if matches!(g.ast.get(t), Tm::Head(Head::Local(_))) {
                        g.ast.replace(t, Tm::Head(Head::Local(first_n)));
                        return;
                    }
                    kids.clear();
                    g.ast.children(t, &mut kids);
                    todo.extend(kids.iter().copied());
                }
                panic!("add's second clause's body uses a variable");
            },
            "is not among the binders around that use",
        ),
    ];
    for (what, how, words) in cases {
        let (fin, _) =
            through_the_entry_spoiling("M", NAT, &[], &mut NoModules, Some(("add", how)));
        let by_name = |n: &str| {
            (fin.report.decls.iter().find(|d| d.name == n))
                .unwrap_or_else(|| panic!("{what}: {n} is reported"))
        };
        let add = by_name("add");
        assert_eq!(add.status, Status::Rejected, "{what}");
        assert!(
            add.errors
                .iter()
                .any(|e| e.message.finding().contains(words)
                    && e.message.finding().contains("malformed declaration")),
            "{what}: {:?}",
            add.errors
        );
        assert_eq!(
            (add.steps.elaboration, add.steps.kernel),
            (0, 0),
            "{what}: nothing ran"
        );
        let two = by_name("two");
        assert_eq!(two.status, Status::Skipped, "{what}");
        assert_eq!(two.depends_on_unadmitted, ["add"], "{what}");
        assert_eq!(by_name("ℕ").status, Status::Admitted, "{what}");
    }
}

/// The same of a `ruleset`: its list is held as every other group's terms are. A member past the session's rows is
/// refused in words, before the session looks the row up.
#[test]
fn a_set_put_together_wrongly_is_refused_before_its_members_are_read() {
    use crate::ast::{GlobalId, Head, Tm};
    let src = format!("{NAT}\nruleset S = (add, two)\n");
    let spoil: fn(&mut Scoped) = |g| {
        rewrite_first(g, &|t| {
            matches!(t, Tm::Head(Head::Global(..)))
                .then(|| Tm::Head(Head::global(GlobalId(u32::MAX - 7))))
        })
    };
    let (fin, _) = through_the_entry_spoiling("M", &src, &[], &mut NoModules, Some(("S", spoil)));
    let set = (fin.report.decls.iter().find(|d| d.name == "S")).expect("S is reported");
    assert_eq!(set.status, Status::Rejected);
    assert!(
        (set.errors.iter()).any(|e| e.message.finding().contains("the session has only")
            && e.message.finding().contains("malformed declaration")),
        "{:?}",
        set.errors
    );
}

/// A place past the text and a token past the table are refused too, and reported at the start
/// of the text, since the place itself is what is wrong.
#[test]
fn a_place_or_a_token_outside_the_lent_text_is_refused() {
    type Case = (fn(&mut Scoped), &'static str);
    let cases: [Case; 2] = [
        (
            |g| {
                let crate::scope::ScopedKind::Function { clauses, .. } = &mut g.kind else {
                    panic!("add is a function")
                };
                clauses[0].span = Span::new(1 << 30, (1 << 30) + 1);
            },
            "not a piece of the source text",
        ),
        (
            |g| {
                let crate::scope::ScopedKind::Function { name, .. } = &mut g.kind else {
                    panic!("add is a function")
                };
                *name = TokIx(u32::MAX - 1);
            },
            "the name table that came with it has only",
        ),
    ];
    // (nothing after `add` mentions it: a group whose name is no name of the table leaves none
    // behind for a later group to mention)
    let lone = (NAT.split("abbrev two :").next()).expect("the text before `two`");
    for (how, words) in cases {
        let (fin, _) =
            through_the_entry_spoiling("M", lone, &[], &mut NoModules, Some(("add", how)));
        let errors: Vec<String> = (fin.report.decls.iter())
            .flat_map(|d| d.errors.iter().map(|e| e.message.finding()))
            .collect();
        assert!(
            errors.iter().any(|m| m.contains(words)),
            "{words}: {errors:?}"
        );
    }
}

/// A name the session already holds cannot be declared again: the kernel refuses the second
/// declaration at its front door, as it does for a file.
#[test]
fn a_second_declaration_of_a_name_is_refused_by_the_kernel() {
    let src = "data ℕ : Type 0 where\n  zero : ℕ\n\nabbrev one : ℕ\none = zero\n";
    let raw = crate::token::lex(src).expect("lexes");
    let toks = crate::layout::layout(src, raw).expect("lays out");
    let cst = crate::parse::parse(src, &toks, antt_terms::StackBudget::UNLIMITED).expect("parses");
    // submit the whole file, then its last group once more
    let (fin, _) = through_the_entry("M", src, &[], &mut NoModules);
    assert_eq!(fin.report.decls.len(), 2);
    struct Again<'n, 's>(Driver<'n, 's>, Option<Scoped>);
    impl Admit for Again<'_, '_> {
        fn admit(
            &mut self,
            tk: Toks<'_>,
            globals: &mut GlobalTable,
            group: &Scoped,
        ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
            self.1 = Some(group.clone());
            self.0.admit(tk, globals, group)
        }
        fn unscoped(
            &mut self,
            tk: Toks<'_>,
            globals: &mut GlobalTable,
            file: FileId,
            group: Option<TokIx>,
            names: &[(TokIx, GlobalKind, Option<Span>)],
            err: &ScopeError,
        ) -> Vec<(TokIx, GlobalId)> {
            self.0.unscoped(tk, globals, file, group, names, err)
        }
    }
    let entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let names = NameTable::from_toks(Toks::new(src, &toks));
    let mut table = entry.scope_table().clone();
    let prelude = std::sync::Arc::new(entry.prelude().clone());
    let mut again = Again(
        Driver {
            entry,
            names: &names,
            submitted: Vec::new(),
            spoil: None,
            builder: None,
            blocks: Default::default(),
            twin: None,
            rebuilt: 0,
            modules_at: &[],
            refused_at: Vec::new(),
            fields_opened: None,
            made: Vec::new(),
        },
        None,
    );
    {
        let mut scoper = Scoper::new(
            src,
            &toks,
            &cst,
            FileId(0),
            &mut table,
            antt_terms::StackBudget::UNLIMITED,
        )
        .named("M");
        for i in &prelude.names {
            scoper.import(i.clone());
        }
        scoper.qualify("Prim", std::sync::Arc::clone(&prelude));
        scoper.file(&cst.file, &mut again).expect("scopes");
    }
    let Again(mut driver, last) = again;
    let last = Built::from_scoper(last.expect("the file has groups"), driver.entry.identity());
    let out = driver.entry.submit(&names, &last);
    let [second] = out.reports.as_slice() else {
        panic!(
            "one report for the group submitted again: {:?}",
            out.reports
        )
    };
    assert_eq!(
        (second.name.as_str(), second.status),
        ("one", Status::Rejected)
    );
    assert!(
        second
            .errors
            .iter()
            .any(|e| matches!(e.kind, crate::elab::error::ElabErrorKind::KernelRejected(_))),
        "the kernel is who refuses it: {:?}",
        second.errors
    );
    assert!(out.refused.is_none(), "a rejection, not a malformed group");
}

/// What a finished module exports is what antt's own scope checker exports for the same text:
/// a private name by a row that is not `pub`, which the modules below alone can name, a record's fields
/// left out, constructors that share a spelling separately,
/// each operator with its declared fixity; and the names of a group that did not scope and of a
/// definition the elaborator rejected are exported too, unadmitted, as the scope checker's are.
#[test]
fn a_finished_module_exports_what_the_scope_checker_does() {
    let src = "pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

pub data 𝔹 : Type 0 where
  zero : 𝔹
  one : 𝔹

infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
zero + n = n
suc m + n = suc (m + n)

abbrev hidden : ℕ
hidden = zero

pub record Pt : Type 0 where
  pub px : ℕ
  pub py : ℕ

abbrev pub unscoped : Nope
unscoped = zero

abbrev pub rejected : ℕ
rejected = suc

abbrev mutual
  infixl 7 ◌⊗◌
  pub ◌⊗◌ : ℕ → ℕ → ℕ
  zero ⊗ n = zero
  suc m ⊗ n = n + (m ⊛ n)
  infixl 7 ◌⊛◌
  pub ◌⊛◌ : ℕ → ℕ → ℕ
  m ⊛ n = m ⊗ n
";
    let (fin, _, scoped) = through_the_entry_with_exports("M", src, &[], &mut NoModules, None);
    let statuses: Vec<(&str, Status)> =
        (fin.report.decls.iter().map(|d| (d.name.as_str(), d.status))).collect();
    assert!(
        statuses.contains(&("unscoped", Status::Rejected)),
        "{statuses:?}"
    );
    assert!(
        statuses.contains(&("rejected", Status::Rejected)),
        "{statuses:?}"
    );
    assert_eq!(
        &fin.exports.names[..],
        &scoped[..],
        "the scope checker's own export list"
    );
    let line = |i: &crate::scope::Import| (i.spelling.clone(), i.fixity.map(|f| f.level));
    let (open, kept): (Vec<_>, Vec<_>) = fin.exports.names.iter().partition(|i| i.public);
    assert_eq!(
        kept.into_iter().map(line).collect::<Vec<_>>(),
        [("hidden".to_string(), None)]
    );
    assert_eq!(
        open.into_iter().map(line).collect::<Vec<_>>(),
        [
            ("Pt", None),
            ("one", None),
            ("rejected", None),
            ("suc", None),
            ("unscoped", None),
            ("zero", None),
            ("zero", None),
            ("ℕ", None),
            ("◌+◌", Some(6)),
            ("◌⊗◌", Some(7)),
            ("◌⊛◌", Some(7)),
            ("𝔹", None),
        ]
        .map(|(s, f)| (s.to_string(), f))
    );
    assert_eq!(fin.exports.module, "M");
    assert_eq!(fin.exports.namespaces.len(), 3, "ℕ, 𝔹 and Pt own names");
}

/// A group the front end itself rejected leaves its names behind, unadmitted and exported, and is
/// reported rejected with the front end's own error. (That a later group which mentions one of
/// the names is skipped for depending on it: `a_finished_module_exports_what_the_scope_checker_does`
/// and `a_module_submitted_group_by_group_is_reported_as_the_file_check_reports_it`.)
#[test]
fn a_group_the_front_end_rejected_leaves_its_names_unadmitted() {
    use crate::session::entry::{Declared, DeclaredKind};
    let src = "abbrev broken : Oops\nbroken = nope\n\nabbrev uses : Oops\nuses = broken\n";
    let mut names = NameTable::unbranded(src);
    let at = |what: &str| {
        let s = src.find(what).expect("in the text");
        Span::new(s, s + what.len())
    };
    let broken = names.name(&nm("broken"), at("broken")).expect("a name");
    let mut entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let err = ScopeError {
        span: at("Oops"),
        message: "`Oops` is not in scope".into(),
        kind: Default::default(),
    };
    let out = entry.submit_refused(
        &names,
        &[Declared {
            name: broken,
            kind: DeclaredKind::Def,
            private: false,
            fixity: None,
        }],
        err,
    );
    let [(n, id)] = out.minted.as_slice() else {
        panic!("one name entered: {:?}", out.minted)
    };
    assert_eq!(
        (*n, entry.global(*id).map(|e| e.name.as_str())),
        (broken, Some("broken"))
    );
    let [rep] = out.reports.as_slice() else {
        panic!("one report: {:?}", out.reports)
    };
    assert_eq!(
        (rep.name.as_str(), rep.status),
        ("broken", Status::Rejected)
    );
    assert!(
        rep.errors
            .iter()
            .any(|e| e.message.finding().contains("`Oops` is not in scope"))
    );
    // (it is declared all the same, and exported: an importer that mentions it is told that it
    // depends on an unadmitted declaration, as for a group antt's own scope checker refused)
    assert_eq!(
        (entry.exports().names.iter())
            .map(|i| i.spelling.as_str())
            .collect::<Vec<_>>(),
        ["broken"]
    );
}

/// The recording session mints a row per declared name in order and keeps what it was given, with
/// no kernel behind it: what a front end's lowering is tested against.
#[test]
fn the_recording_session_mints_ids_in_order_and_elaborates_nothing() {
    use crate::session::entry::Session;
    use crate::session::entry::testing::RecordingSession;
    let raw = crate::token::lex(NAT).expect("lexes");
    let toks = crate::layout::layout(NAT, raw).expect("lays out");
    let cst = crate::parse::parse(NAT, &toks, antt_terms::StackBudget::UNLIMITED).expect("parses");
    let names = NameTable::from_toks(Toks::new(NAT, &toks));
    struct Through<'n, 's>(RecordingSession<'static>, &'n NameTable<'s, 'static>);
    impl Admit for Through<'_, '_> {
        fn admit(
            &mut self,
            tk: Toks<'_>,
            globals: &mut GlobalTable,
            group: &Scoped,
        ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
            self.1.toks().tokens().grow_as(tk.tokens());
            let built = Built::from_scoper(group.clone(), self.0.identity());
            let out = self.0.submit(self.1, &built);
            assert!(!out.installed);
            // (the scope checker's table: the same rows the recording session made)
            for (n, g) in &out.minted {
                let e = self.0.global(*g).expect("minted").clone();
                assert_eq!(globals.push(e), *g, "{}", self.1.text(*n));
            }
            Ok(out.minted.into_iter().map(|(n, g)| (n.tok(), g)).collect())
        }
        fn unscoped(
            &mut self,
            _tk: Toks<'_>,
            _globals: &mut GlobalTable,
            _file: FileId,
            _group: Option<TokIx>,
            _names: &[(TokIx, GlobalKind, Option<Span>)],
            err: &ScopeError,
        ) -> Vec<(TokIx, GlobalId)> {
            panic!("the test's text scopes: {err:?}")
        }
    }
    let mut table = GlobalTable::default();
    let mut through = Through(
        RecordingSession::on_stack(antt_terms::StackBudget::UNLIMITED),
        &names,
    );
    Scoper::new(
        NAT,
        &toks,
        &cst,
        FileId(0),
        &mut table,
        antt_terms::StackBudget::UNLIMITED,
    )
    .file(&cst.file, &mut through)
    .expect("scopes");
    let first_names: Vec<String> = (through.0.submitted.iter())
        .map(|b| {
            names
                .toks()
                .text(b.scoped().declared_names()[0])
                .to_string()
        })
        .collect();
    assert_eq!(first_names, ["ℕ", "add", "two", "bad", "uses"]);
    assert_eq!(
        through.0.global(GlobalId(0)).map(|e| e.name.as_str()),
        Some("ℕ")
    );
    assert_eq!(
        through
            .0
            .global(GlobalId(2))
            .map(|e| (e.name.as_str(), e.kind)),
        Some(("suc", GlobalKind::Con { sort: GlobalId(0) }))
    );
}

/// A FILE check goes through the same checks, and a group they refuse costs that file one
/// declaration, not the rest of it: the group is reported rejected in the words for antt's own
/// bug, nothing of it runs, its name is entered, what mentions it is skipped, and what follows is
/// checked.
#[test]
fn a_file_check_refuses_a_malformed_group_of_its_own_and_goes_on() {
    use crate::session::{Fault, FaultAt, check_with_fault};
    let c = check_with_fault(
        NAT,
        "M",
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
        Fault {
            declaration: "add".into(),
            at: FaultAt::SpoiledGroup,
        },
    );
    assert!(c.stopped.is_none(), "the file goes on: {:?}", c.stopped);
    let by_name = |n: &str| {
        (c.decls.iter().find(|d| d.name == n)).unwrap_or_else(|| panic!("{n} is reported"))
    };
    let add = by_name("add");
    assert_eq!(add.status, Status::Rejected);
    assert!(
        add.errors.iter().any(|e| e
            .message
            .finding()
            .contains("internal error: antt's scope checker produced a malformed declaration")
            && e.message.finding().contains("Please report it")
            // (a gate that goes by the kind hears it)
            && e.kind == crate::elab::error::ElabErrorKind::Internal),
        "{:?}",
        add.errors
    );
    assert_eq!((add.steps.elaboration, add.steps.kernel), (0, 0));
    assert_eq!(by_name("two").status, Status::Skipped);
    assert_eq!(by_name("two").depends_on_unadmitted, ["add"]);
    assert_eq!(by_name("ℕ").status, Status::Admitted);
    assert_eq!(
        by_name("bad").status,
        Status::Rejected,
        "what follows is still checked"
    );
}

/// A group whose key's walk ran out of stack is admitted all the same, and leaves no record. The groups
/// round it are recorded as ever.
#[test]
fn a_group_without_a_key_for_its_depth_is_admitted_and_leaves_no_records() {
    use crate::session::{Cache, Fault, FaultAt, check_with_fault};
    let src = "data N : Type 0 where\n  zero : N\n\ndata T : Type 0 where\n  a b : T\n\n\
               abbrev plain : N\nplain = zero\n";
    let dir = std::env::temp_dir().join(format!("antt-no-key-for-depth-{}", std::process::id()));
    let recorded = |fault: Option<&str>| -> Vec<String> {
        let opts = CheckOptions {
            cache: Some(Cache {
                dir: dir.join(fault.unwrap_or("none")),
                threads: 0,
            }),
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let fault = Fault {
            declaration: fault.unwrap_or("nothing of this name").into(),
            at: FaultAt::KeyOutOfStack,
        };
        let c = check_with_fault(src, "M", &mut NoModules, opts, fault);
        assert!(c.stopped.is_none(), "{:?}", c.stopped);
        for d in &c.decls {
            assert_eq!(d.status, Status::Admitted, "{}: {:?}", d.name, d.errors);
        }
        c.group_records.iter().map(|g| g.name.clone()).collect()
    };
    assert_eq!(recorded(None), ["N", "T", "plain"]);
    assert_eq!(recorded(Some("T")), ["N", "plain"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A group whose elaboration looked at a table row and recorded no read of it is admitted all the
/// same, and leaves no record: the next run elaborates it again and installs the groups round it.
#[test]
fn a_group_with_an_unrecorded_read_is_admitted_and_leaves_no_record() {
    use crate::session::{Cache, Fault, FaultAt, check_with_fault};
    let src = "data N : Type 0 where\n  zero : N\n\nabbrev unread : N\nunread = zero\n\n\
               abbrev plain : N\nplain = zero\n";
    let dir = std::env::temp_dir().join(format!("antt-unrecorded-read-{}", std::process::id()));
    // (each declaration's name, and whether it was installed from a record)
    let run = |cache: &str, fault: &str| -> Vec<(String, bool)> {
        let opts = CheckOptions {
            cache: Some(Cache {
                dir: dir.join(cache),
                threads: 0,
            }),
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let fault = Fault {
            declaration: fault.into(),
            at: FaultAt::UnrecordedRead,
        };
        let c = check_with_fault(src, "M", &mut NoModules, opts, fault);
        assert!(c.stopped.is_none(), "{:?}", c.stopped);
        for d in &c.decls {
            assert_eq!(d.status, Status::Admitted, "{}: {:?}", d.name, d.errors);
        }
        (c.decls.iter().map(|d| (d.name.clone(), d.reused))).collect()
    };
    let installed = |of: &[(String, bool)]| -> Vec<String> {
        (of.iter().filter(|d| d.1).map(|d| d.0.clone())).collect()
    };
    const NONE: &str = "nothing of this name";
    assert!(installed(&run("sound", NONE)).is_empty());
    assert_eq!(installed(&run("sound", NONE)), ["N", "unread", "plain"]);
    assert!(installed(&run("faulted", "plain")).is_empty());
    assert_eq!(installed(&run("faulted", NONE)), ["N", "unread"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A group the front end refused before it had a name for it (the name itself was what it
/// refused) is reported all the same, under no name, and the module does not finish clean.
#[test]
fn a_refused_group_with_no_usable_name_is_still_reported() {
    let src = "let : Nope\n";
    let names = NameTable::unbranded(src);
    let mut entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let err = ScopeError {
        span: Span::new(0, 3),
        message: "`let` cannot be a name".into(),
        kind: Default::default(),
    };
    let out = entry.submit_refused(&names, &[], err);
    assert!(out.minted.is_empty());
    let [rep] = out.reports.as_slice() else {
        panic!("one report: {:?}", out.reports)
    };
    assert_eq!((rep.name.as_str(), rep.status), ("", Status::Rejected));
    assert!(
        rep.errors
            .iter()
            .any(|e| e.message.finding().contains("cannot be a name"))
    );
    let fin = entry.finish(&names);
    assert_eq!(fin.report.decls.len(), 1);
    assert_eq!(
        &*fin.report.src, src,
        "the report carries the text its places point into"
    );
}

/// What reaches the session with a name of another table, or a place outside the text, is
/// refused in words and never indexed: a group whose fixity names a token past the table, and a
/// refused group's declared name minted by another table.
#[test]
fn a_name_of_another_table_is_refused_in_words() {
    use crate::session::entry::{Declared, DeclaredKind};
    let spoil: fn(&mut Scoped) = |g| {
        g.fixities.push((
            TokIx(u32::MAX - 1),
            crate::ast::Fixity {
                assoc: crate::cst::Assoc::Left,
                level: 6,
            },
        ))
    };
    let lone = (NAT.split("abbrev two :").next()).expect("the text before `two`");
    let (fin, _) = through_the_entry_spoiling("M", lone, &[], &mut NoModules, Some(("add", spoil)));
    let add = (fin.report.decls.iter().find(|d| d.name == "add")).expect("add is reported");
    assert_eq!(add.status, Status::Rejected);
    assert!(add.errors.iter().any(|e| {
        e.message
            .finding()
            .contains("the name table that came with it has only")
    }));
    // a Declared whose name another table minted
    let (src, other_src) = (
        "abbrev x : Nope\n",
        "a longer text, so that its tokens are past this one's: y z w",
    );
    let names = NameTable::unbranded(src);
    let mut other = NameTable::unbranded(other_src);
    for w in ["a", "longer", "text"] {
        let s = other_src.find(w).unwrap();
        other
            .name(&nm(w), Span::new(s, s + w.len()))
            .expect("a name");
    }
    let s = other_src.find("y").unwrap();
    let foreign = other.name(&nm("y"), Span::new(s, s + 1)).expect("a name");
    let mut entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let out = entry.submit_refused(
        &names,
        &[Declared {
            name: foreign,
            kind: DeclaredKind::Def,
            private: false,
            fixity: None,
        }],
        ScopeError {
            span: Span::new(1 << 20, (1 << 20) + 1),
            message: "`Nope` is not in scope".into(),
            kind: Default::default(),
        },
    );
    assert!(out.minted.is_empty(), "the foreign name is left out");
    let refused = out.refused.expect("the front end is told of its bug");
    assert!(
        refused
            .message
            .finding()
            .contains("1 of the names it says the group declares is not in the name table"),
        "{refused:?}"
    );
    assert!(
        refused.message.finding().contains("outside the text"),
        "{refused:?}"
    );
    assert_eq!(
        out.reports.len(),
        1,
        "and the user's error is still reported: {:?}",
        out.reports
    );
}

/// The recording session mints what the real one mints: the same names with the same kinds IN THE
/// SAME ORDER, and both refuse a group or neither does. Here for groups that are admitted: a
/// record's fields after the record and before its clauses' names; a `mutual` block's clauses' names
/// after all its members' own.
#[test]
fn the_recording_session_mints_what_the_real_one_does() {
    let groups = both_sessions(
        "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

record Pt : Type 0 where
  infixl 6 ◌+◌
  px : ℕ
  ◌+◌ : ℕ → ℕ → ℕ

abbrev one : ℕ
one = suc zero

data B : Type 0 where
  t : B

record R : Type 0 where
  f : B
  g : B

mutual
  data E : Type 0 where
    ez : E
    es : O → E
  data O : Type 0 where
    os : E → O

mutual
  data X : Type 0 where
    x0 : X
    x1 : Y → X
  data Y : Type 0 where
    y1 : X → Y

abbrev mutual
  evenE : E → B
  evenE ez = t
  evenE (es y) = oddO y
  oddO : O → B
  oddO (os x) = evenE x
",
        None,
    );
    assert_eq!(groups.len(), 8);
    for (k, g) in groups.iter().enumerate() {
        g.agree(k);
        assert!(!g.refused, "group {k}");
        let admitted = g.reported.iter().all(|s| *s == Status::Admitted);
        assert!(
            admitted && !g.reported.is_empty(),
            "group {k}: {:?}",
            g.reported
        );
    }
    // (the real session's lists, said once in words that do not depend on the fake)
    assert_eq!(
        groups[1].real,
        [
            ("Pt", "Record"),
            ("px", "field 0 of Pt, None"),
            (
                "◌+◌",
                "field 1 of Pt, Some(Fixity { assoc: Left, level: 6 })"
            )
        ]
        .map(|(n, k)| (n.to_string(), k.to_string()))
    );
    assert_eq!(groups[3].names(), ["B", "t"]);
    assert_eq!(groups[4].names(), ["R", "f", "g"]);
    assert_eq!(groups[5].names(), ["E", "ez", "es", "O", "os"]);
    assert_eq!(groups[6].names(), ["X", "x0", "x1", "Y", "y1"]);
    assert_eq!(groups[7].names(), ["evenE", "oddO"]);
}

/// The recording session mints what the real one mints for groups that get past the checks and are
/// NOT admitted. One that the real session goes on to elaborate (rejected, skipped, or with a hole)
/// has the names, the kinds and the order of an admitted one. A `mutual` block that it turns away on
/// its syntax has the other order, each member's clauses' names with the member: here one whose
/// members do not spell the same list of level parameters, and one of mixed kinds.
#[test]
fn the_recording_session_mints_what_the_real_one_does_for_a_group_that_is_not_admitted() {
    let groups = both_sessions(
        "data B : Type 0 where
  t : B

abbrev bad : B
bad = B

record R : Type 0 where
  f : B
  g : t

data D : Type 0 where
  d : t → D

mutual
  data E : Type 0 where
    ez : E
    es : O → E
  data O : Type 0 where
    os : t → O

abbrev mutual
  p : B → B
  p x = q x
  q : B → B
  q x = B

mutual
  data Up {ℓ} : Type ℓ where
    up : Up
  data Dn : Type 0 where
    dn : Dn

abbrev mutual
  data M1 : Type 0 where
    m1 : M1
  mf : B
  mf = t
  data M2 : Type 0 where
    m2 : M2

record S : Type 0 where
  h : R

abbrev hole : B
hole = ?
",
        None,
    );
    assert_eq!(groups.len(), 10);
    use Status::{Admitted, HasHoles, Rejected, Skipped};
    for (k, g) in groups.iter().enumerate() {
        g.agree(k);
        assert!(!g.refused, "group {k}");
        let all = |s: Status| !g.reported.is_empty() && g.reported.iter().all(|r| *r == s);
        let expected = match k {
            0 => Admitted,
            8 => Skipped,
            9 => HasHoles,
            _ => Rejected,
        };
        assert!(all(expected), "group {k}: {:?}", g.reported);
    }
    assert_eq!(groups[2].names(), ["R", "f", "g"]);
    assert_eq!(groups[3].names(), ["D", "d"]);
    assert_eq!(groups[4].names(), ["E", "ez", "es", "O", "os"]);
    assert_eq!(groups[6].names(), ["Up", "up", "Dn", "dn"]);
    assert_eq!(groups[7].names(), ["M1", "m1", "mf", "M2", "m2"]);
    assert_eq!(groups[8].names(), ["S", "h"]);
}

/// The recording session mints what the real one mints for a group that `submit` rejects whole (here:
/// its level parameters are named `⊔`) or refuses (here: a declaration's type is no node of its
/// arena): each declaration's own names, and no fields for a record. It keeps such a group among `refused`, not among `submitted`. antt's scope
/// checker makes neither group, so each is made of a good one by hand.
#[test]
fn the_recording_session_mints_what_the_real_one_does_for_a_group_turned_away_by_the_checks() {
    const TEXT: &str = "data B : Type 0 where
  t : B

abbrev lub {a b} : Type (a ⊔ b) → Type (a ⊔ b)
lub A = A

record R {ℓ} : Type ℓ where
  f : B
  g : B

mutual
  data E {ℓ} : Type ℓ where
    ez : E
    es : O → E
  data O {ℓ} : Type ℓ where
    os : E → O
";
    /// every level parameter's token moved to the text's first `⊔`
    fn sign(tk: Toks<'_>, g: &mut Scoped) {
        let at = (0..tk.tokens().len() as u32)
            .map(TokIx)
            .find(|t| tk.text(*t) == "⊔")
            .expect("the text has one");
        g.levels.iter_mut().for_each(|l| *l = at);
        if let crate::scope::ScopedKind::Mutual(ms) = &mut g.kind {
            ms.iter_mut().for_each(|m| sign(tk, m));
        }
    }
    let groups = both_sessions(TEXT, Some(sign));
    assert_eq!(groups.len(), 4);
    for (k, g) in groups.iter().enumerate() {
        g.agree(k);
        // (rejected whole as the text's mistake: `refused` stays `None`. `B` has no level
        // parameter; `lub`, the record and the block each have one or two, all moved)
        assert!(!g.refused, "group {k}");
        let rejected = !g.reported.is_empty() && g.reported.iter().all(|s| *s == Status::Rejected);
        assert_eq!(rejected, k > 0, "group {k}: {:?}", g.reported);
        assert_eq!(
            g.fake_kept,
            if k > 0 { (1, 0) } else { (0, 1) },
            "group {k}"
        );
    }
    assert_eq!(groups[1].names(), ["lub"]);
    assert_eq!(groups[2].names(), ["R"]);
    assert_eq!(groups[3].names(), ["E", "ez", "es", "O", "os"]);
    /// a record's or a data type's type given as a node outside the arena
    fn outside(_tk: Toks<'_>, g: &mut Scoped) {
        match &mut g.kind {
            crate::scope::ScopedKind::Record(r) => r.ty = crate::ast::TmRef(u32::MAX),
            crate::scope::ScopedKind::Mutual(ms) => {
                if let crate::scope::ScopedKind::Data(d) = &mut ms[0].kind {
                    d.ty = crate::ast::TmRef(u32::MAX);
                }
            }
            _ => {}
        }
    }
    let groups = both_sessions(TEXT, Some(outside));
    assert_eq!(groups.len(), 4);
    for (k, g) in groups.iter().enumerate() {
        g.agree(k);
        assert_eq!(g.refused, k >= 2, "group {k}");
        assert_eq!(
            g.fake_kept,
            if k >= 2 { (1, 0) } else { (0, 1) },
            "group {k}"
        );
    }
    assert_eq!(groups[2].names(), ["R"]);
    assert_eq!(groups[3].names(), ["E", "ez", "es", "O", "os"]);
}

/// What one submit minted: each name with its kind, a constructor's with its data type's name, a
/// field's with its record's name and its fixity.
type Minted = Vec<(String, String)>;

/// One group as both sessions took it ([`both_sessions`]).
struct Taken {
    real: Minted,
    fake: Minted,
    /// the statuses the real session reported for it
    reported: Vec<Status>,
    /// [`crate::session::entry::Submitted::refused`] of the real session, and of the recording one
    refused: bool,
    fake_refused: bool,
    /// how many groups the recording session then holds as `refused`, and as `submitted`
    fake_kept: (usize, usize),
}

impl Taken {
    fn agree(&self, k: usize) {
        assert_eq!(self.real, self.fake, "group {k}");
        assert_eq!(self.refused, self.fake_refused, "group {k}: refused");
    }

    fn names(&self) -> Vec<&str> {
        self.real.iter().map(|(n, _)| n.as_str()).collect()
    }
}

/// `src`, which scopes, submitted group by group to the real session and to a recording one. Each group
/// meets a recording session of its own, seeded with the real one's rows so far: the real one enters
/// rows of its own, and the group's ids are the real one's. `alter`
/// changes each group before it is submitted.
fn both_sessions(src: &str, alter: Option<fn(Toks<'_>, &mut Scoped)>) -> Vec<Taken> {
    use crate::session::entry::Session;
    use crate::session::entry::testing::RecordingSession;
    let raw = crate::token::lex(src).expect("lexes");
    let toks = crate::layout::layout(src, raw).expect("lays out");
    let cst = crate::parse::parse(src, &toks, antt_terms::StackBudget::UNLIMITED).expect("parses");
    let names = NameTable::from_toks(Toks::new(src, &toks));
    struct Both<'n, 's> {
        real: Entry<'static>,
        names: &'n NameTable<'s, 'static>,
        alter: Option<fn(Toks<'_>, &mut Scoped)>,
        taken: Vec<Taken>,
    }
    impl Admit for Both<'_, '_> {
        fn admit(
            &mut self,
            tk: Toks<'_>,
            globals: &mut GlobalTable,
            group: &Scoped,
        ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
            let mut group = group.clone();
            if let Some(alter) = self.alter {
                alter(tk, &mut group);
            }
            let mut fake = RecordingSession::on_stack(antt_terms::StackBudget::UNLIMITED);
            for e in &self.real.scope_table().entries {
                fake.seed(&e.name, e.kind);
            }
            let built = Built::from_scoper(group.clone(), self.real.identity());
            let real = self.real.submit(self.names, &built);
            let built = Built::from_scoper(group, fake.identity());
            let faked = Session::submit(&mut fake, self.names, &built);
            let line = |row: &dyn Fn(GlobalId) -> GlobalEntry,
                        out: &crate::session::entry::Submitted<'static>| {
                (out.minted.iter())
                    .map(|(n, g)| {
                        let kind = match row(*g).kind {
                            GlobalKind::Con { sort } => {
                                format!("constructor of {}", row(sort).name)
                            }
                            GlobalKind::Field {
                                record,
                                index,
                                fixity,
                                ..
                            } => format!("field {index} of {}, {fixity:?}", row(record).name),
                            k => format!("{k:?}"),
                        };
                        (self.names.text(*n).to_string(), kind)
                    })
                    .collect::<Vec<_>>()
            };
            self.taken.push(Taken {
                real: line(&|g| self.real.global(g).expect("a row").clone(), &real),
                fake: line(
                    &|g| Session::global(&fake, g).expect("a row").clone(),
                    &faked,
                ),
                reported: real.reports.iter().map(|r| r.status).collect(),
                refused: real.refused.is_some(),
                fake_refused: faked.refused.is_some(),
                fake_kept: (fake.refused.len(), fake.submitted.len()),
            });
            *globals = self.real.scope_table().clone();
            Ok(real.minted.into_iter().map(|(n, g)| (n.tok(), g)).collect())
        }
        fn unscoped(
            &mut self,
            _tk: Toks<'_>,
            _globals: &mut GlobalTable,
            _file: FileId,
            _group: Option<TokIx>,
            _names: &[(TokIx, GlobalKind, Option<Span>)],
            err: &ScopeError,
        ) -> Vec<(TokIx, GlobalId)> {
            panic!("the test's text scopes: {err:?}")
        }
    }
    let real = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let mut table = real.scope_table().clone();
    let prelude = std::sync::Arc::new(real.prelude().clone());
    let mut both = Both {
        real,
        names: &names,
        alter,
        taken: Vec::new(),
    };
    {
        let mut scoper = Scoper::new(
            src,
            &toks,
            &cst,
            FileId(0),
            &mut table,
            antt_terms::StackBudget::UNLIMITED,
        )
        .named("M");
        for i in &prelude.names {
            scoper.import(i.clone());
        }
        scoper.qualify("Prim", std::sync::Arc::clone(&prelude));
        scoper.file(&cst.file, &mut both).expect("scopes");
    }
    both.taken
}

/// With every name good and only the error's place outside the text, the front end is told of
/// that alone.
#[test]
fn only_the_place_of_a_refused_groups_error_is_outside_the_text() {
    use crate::session::entry::{Declared, DeclaredKind};
    let src = "abbrev x : Nope\n";
    let mut names = NameTable::unbranded(src);
    let x = names.name(&nm("x"), Span::new(7, 8)).expect("a name");
    let mut entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let out = entry.submit_refused(
        &names,
        &[Declared {
            name: x,
            kind: DeclaredKind::Def,
            private: false,
            fixity: None,
        }],
        ScopeError {
            span: Span::new(1 << 20, (1 << 20) + 1),
            message: "`Nope` is not in scope".into(),
            kind: Default::default(),
        },
    );
    assert_eq!(out.minted.len(), 1);
    let refused = out.refused.expect("told").message.finding();
    assert!(
        refused.contains("the place of its error is outside the text"),
        "{refused}"
    );
    assert!(!refused.contains("of the names"), "{refused}");
}

/// A term that is part of itself is refused, and the check comes back: nothing that walks a term
/// by its parts is then asked to.
#[test]
fn a_term_that_is_part_of_itself_is_refused() {
    use crate::ast::{Arg, Tm, TmRef};
    let cyclic: fn(&mut Scoped) = |g| {
        // the first application becomes an application of itself to itself
        let k = (0..g.ast.len() as u32)
            .find(|k| matches!(g.ast.get(TmRef(*k)), Tm::App(..)))
            .expect("add's clauses have an application");
        g.ast
            .replace(TmRef(k), Tm::App(TmRef(k), Arg::Explicit(TmRef(k))));
    };
    let (fin, _) = through_the_entry_spoiling("M", NAT, &[], &mut NoModules, Some(("add", cyclic)));
    let add = (fin.report.decls.iter().find(|d| d.name == "add")).expect("add is reported");
    assert_eq!(add.status, Status::Rejected);
    assert!(
        add.errors
            .iter()
            .any(|e| e.message.finding().contains("a term is part of itself")),
        "{:?}",
        add.errors
    );
}

const KEYED: &str = "pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

pub record P (X : Type 0) : Type 0 where
  pub fst : X
  pub snd : X

mod _ (A : Type 0) (a : A) where
  abbrev pub keep : (B C : Type 0) (f : B → C) → B → C
  keep B C f = λ b. let c = f b in c

  abbrev pub twice : P A → P A
  twice p = go p where
    go : P A → P A
    go q = record { fst = q.snd ; snd = a }

abbrev pub pred : ℕ → ℕ
pred n = elim n [ zero ↦ zero | suc m ↦ m ]

abbrev pub pair : ℕ × ℕ → ℕ
pair = λ (x , y). let (u , v) = (y , x) in u

abbrev pub k2 : ℕ → ℕ → ℕ
k2 = λ (x y : ℕ). x

abbrev pub Line : (A : Type 0) (a b : A) → Type 0
Line A a b = (i : 𝕀) → A [ i = 0 ↦ a | i = 1 ↦ b ]

abbrev pub tr : (A B : Type 0) (p : Line A A B) → A → B
tr A B p x = coe 0 1 (i. p i) x

abbrev pub cmp : (A : Type 0) (a b c : A) → Line A a b → Line A b c → Line A a c
cmp A a b c p q = λ i. hcom 0 1 (p i) [ i = 0 ↦ _. a | i = 1 ↦ j. q j ]

mod _ (B : Type 0) where
  abbrev pub again : B → B
  again b = b
";

/// The scoped groups of `text`, as a session that checks nothing receives them one by one, handed
/// to `f` with the text's names and the name each global of the text has.
fn with_scoped_groups_of<R>(
    text: &str,
    f: impl FnOnce(
        &NameTable<'_, 'static>,
        &(dyn Fn(GlobalId) -> std::sync::Arc<str> + Sync),
        Vec<&Scoped>,
    ) -> R,
) -> R {
    use crate::session::entry::Session;
    use crate::session::entry::testing::RecordingSession;
    let raw = crate::token::lex(text).expect("lexes");
    let toks = crate::layout::layout(text, raw).expect("lays out");
    let cst = crate::parse::parse(text, &toks, antt_terms::StackBudget::UNLIMITED).expect("parses");
    let names = NameTable::from_toks(Toks::new(text, &toks));
    struct Through<'n, 's>(RecordingSession<'static>, &'n NameTable<'s, 'static>);
    impl Admit for Through<'_, '_> {
        fn admit(
            &mut self,
            tk: Toks<'_>,
            globals: &mut GlobalTable,
            group: &Scoped,
        ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
            self.1.toks().tokens().grow_as(tk.tokens());
            let built = Built::from_scoper(group.clone(), self.0.identity());
            let out = self.0.submit(self.1, &built);
            for (_, g) in &out.minted {
                let e = self.0.global(*g).expect("minted").clone();
                assert_eq!(globals.push(e), *g);
            }
            Ok(out.minted.into_iter().map(|(n, g)| (n.tok(), g)).collect())
        }
        /// (a group the scope checker refused is told to the session with its names, as a front
        /// end does, and the text goes on)
        fn unscoped(
            &mut self,
            _tk: Toks<'_>,
            globals: &mut GlobalTable,
            _file: FileId,
            _group: Option<TokIx>,
            names: &[(TokIx, GlobalKind, Option<Span>)],
            err: &ScopeError,
        ) -> Vec<(TokIx, GlobalId)> {
            use crate::session::entry::{Declared, DeclaredKind};
            let declared: Vec<Declared<'static>> = (names.iter())
                .map(|(t, kind, _)| Declared {
                    name: self.1.of_token(*t),
                    kind: match kind {
                        GlobalKind::Sort => DeclaredKind::Sort,
                        GlobalKind::Record => DeclaredKind::Record,
                        GlobalKind::Con { .. } => DeclaredKind::Con,
                        _ => DeclaredKind::Def,
                    },
                    private: false,
                    fixity: None,
                })
                .collect();
            let out = self.0.submit_refused(self.1, &declared, err.clone());
            for (_, g) in &out.minted {
                let e = self.0.global(*g).expect("minted").clone();
                assert_eq!(globals.push(e), *g);
            }
            out.minted.into_iter().map(|(n, g)| (n.tok(), g)).collect()
        }
    }
    let mut table = GlobalTable::default();
    let mut through = Through(
        RecordingSession::on_stack(antt_terms::StackBudget::UNLIMITED),
        &names,
    );
    Scoper::new(
        text,
        &toks,
        &cst,
        FileId(0),
        &mut table,
        antt_terms::StackBudget::UNLIMITED,
    )
    .file(&cst.file, &mut through)
    .expect("scopes");
    let session = &through.0;
    let name_of = |g: GlobalId| -> std::sync::Arc<str> {
        session
            .global(g)
            .expect("a global of this text")
            .name
            .as_str()
            .into()
    };
    f(
        &names,
        &name_of,
        session.submitted.iter().map(|b| b.scoped()).collect(),
    )
}

/// The key of each group of `text`, taken with no context, beside the group's first name.
fn keys_of(text: &str) -> Vec<(String, String)> {
    with_scoped_groups_of(text, |names, name_of, groups| {
        groups
            .iter()
            .map(|g| {
                let (key, _, _) =
                    crate::incr::key::GroupKey::begin(names.toks(), name_of, b"", UNLIMITED)
                        .finish(g);
                (
                    names.toks().text(g.declared_names()[0]).to_string(),
                    key.expect("hashed").to_hex(),
                )
            })
            .collect()
    })
}

/// What a cache key hashes for a use of a local variable is the distance its own walk counts from
/// the use to its binder, and that distance is the number the use's de Bruijn index was when a use
/// carried one. These are the keys of the groups of a fixed text (module parameters, repeated Π and
/// λ binders, λ, a tuple λ, let, a tuple let, a where-function that uses its clause's and its
/// module's variables, a record's fields, an elim's case variables, an extension type's dimension,
/// a coe line, hcom tubes; not `∀` in a cofibration, which no fixture or library writes either),
/// taken with no context while the index still existed: the walk alone reproduces them. (A key in
/// use also holds this build's stamp, so a user's keys change with every build; what this pins is
/// the walk. It will fail on any change to what a key is made of: then say so and pin anew.)
/// The last group, `again`, stands in a second `mod _` block after groups outside any, so its
/// key also pins the block's NUMBER, which a key hashes; that key was read off the scope checker
/// after the index was gone.
#[test]
fn the_keys_of_a_fixed_text_are_what_they_were() {
    let keys = keys_of(KEYED);
    let want: &[(&str, &str)] = &[
        (
            "ℕ",
            "8c102d21d57e7a0d60e2db06bd0ad3b12285aa552cde5127e67f37511871821b",
        ),
        (
            "P",
            "c981a580a80ebca919a73a8c7a2d4b79e616fb6acb6c41e72d7c0524cba03ce7",
        ),
        (
            "keep",
            "d1e78dccebccf49052067d0cf1c5a3eddb93ae87d708d988a36fb222c77501fc",
        ),
        (
            "twice",
            "71262cb001a7f020fd0d09ed96f7cf6c3e451ec8ab9957ddb3c5ff41cf67e0a7",
        ),
        (
            "pred",
            "fdc48891e2f7731d999845ee2f97f1982317a0ab923b9de2f50fa020763d12d7",
        ),
        (
            "pair",
            "5573b4f1845770cd5b2730feda296ddecdb373d090351d6d93b6212fc230e19d",
        ),
        (
            "k2",
            "e7183ff930d02e4a7f899833dff4239329216f8ee7bdf1b81b6b5d3620bc7ed1",
        ),
        (
            "Line",
            "754a4279680a665449b5ae8f6d9b569c9f6a15bf807e976c643d7175bc23bafa",
        ),
        (
            "tr",
            "709be586db169ea505e73d6648e327d7d454e7c47b40f4b794500ed54980905a",
        ),
        (
            "cmp",
            "a2f3542e350a198db3fde0760d4a2d1166ca9281447809235533b33226b40c14",
        ),
        (
            "again",
            "b5d936229a51a2bf3df000b84a2496264e57a854b0f17f9959a12841357700a9",
        ),
    ];
    let got: Vec<(&str, &str)> = keys.iter().map(|(n, k)| (n.as_str(), k.as_str())).collect();
    assert_eq!(
        got, want,
        "the key of a group of the fixed text is not what it was. Either what a key is made of changed: if that is meant, say so in the change and pin the new keys. Or the walk's count of binders changed, which is a bug."
    );
}

/// A key takes the token of a named hole as it is written. Only a likeness drops the token's `?` (`incr/key.rs`, `Head::Hole`).
#[test]
fn the_key_of_a_group_with_a_named_hole_is_what_it_was() {
    let keys = keys_of("data ℕ : Type 0 where\n  zero : ℕ\n\nh : ℕ\nh = ?q\n");
    let (name, key) = keys.last().expect("the key of `h`");
    assert_eq!(
        (name.as_str(), key.as_str()),
        (
            "h",
            "4f52406e802405445d8a044bc848d59159d2b533955c63a0302afdcf01177ce3"
        )
    );
}

/// Tuple patterns in tuple patterns, under a λ and in a `let`: the key takes their binders from left to right,
/// the inner ones where they stand. (The keys were taken from the recursion that pushed them
/// before it became a loop.)
#[test]
fn the_keys_of_nested_tuple_patterns_are_what_they_were() {
    let keys = keys_of(
        "pub data N : Type 0 where\n  zero : N\n\nabbrev pub f : N\nf = λ ((a , b) , (c , (d , e))). d\n\n\
         abbrev pub g : N\ng = let ((a , b) , (c , (d , e))) = zero in b\n",
    );
    let got: Vec<(&str, &str)> = keys.iter().map(|(n, k)| (n.as_str(), k.as_str())).collect();
    let want = [
        (
            "N",
            "024a21759097cb0c49e3225991ff5623286f09794b0752b804d2589bbbe39f9c",
        ),
        (
            "f",
            "2ba7049eaf71826884c38bb044747255a0c653ba4ee93f65e977feb4b7c7d4bf",
        ),
        (
            "g",
            "c0b3aa4a3ae2e040b41ad20ad251a5602e3e9eeee12cab501ba70b599bb2509c",
        ),
    ];
    assert_eq!(got, want);
}

/// The key's walk does not double at each level of a nest of groups.
#[test]
fn a_nest_of_binder_groups_takes_a_key() {
    for (opens, closes) in [
        ("(a b : ", ") → Type 0"),
        ("λ (a b : ", "). Type 0"),
        ("(a b : ", ") × Type 0"),
    ] {
        let nest = format!("{}Type 0{}", opens.repeat(60), closes.repeat(60));
        assert_eq!(keys_of(&format!("f : Type 1\nf = {nest}\n")).len(), 1);
    }
}

/// Groups of repeated binders within the types of groups of repeated binders: Π in Π, a λ with typed
/// repeats in Π, three deep, and in a `mod _` block's telescope.
#[test]
fn the_keys_of_groups_within_groups_are_what_they_were() {
    let keys = keys_of(
        "pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

abbrev pub Q : ℕ → ℕ → Type 0
Q m n = ℕ

abbrev pub nest : (x y : ℕ) (p q : (a b : ℕ) (c d : Q a x) → Q b y) → Q x y
nest x y p q = x

abbrev pub lam : (x y : ℕ) (f g : Q x ((λ (a b : ℕ) (c d : Q a y). b) x y x y)) → ℕ
lam x y f g = y

abbrev pub three : (x y : ℕ) (p q : (a b : Q x y) (r s : (c d : Q a y) → Q b c) → Q x b) → ℕ
three x y p q = y

mod _ (x y : ℕ) (p q : (a b : Q x y) → Q y a) where
  abbrev pub under : (r s : (c d : Q x y) → Q c x) → ℕ
  under r s = x
",
    );
    let want = [
        (
            "ℕ",
            "8c102d21d57e7a0d60e2db06bd0ad3b12285aa552cde5127e67f37511871821b",
        ),
        (
            "Q",
            "f9733de4f6275d91620e2297bd666d347bee4264d4ce33e6761e1d66c4b16ccd",
        ),
        (
            "nest",
            "8c0cb251bc6d6ddc6c9876c84421cb0b09e1351a5c14cd03f5120ba9a0cbcfe9",
        ),
        (
            "lam",
            "4387ff0b9d20e1b43e8760b8a961c900e0bdcf934e0808f35643f059a7fe4eb4",
        ),
        (
            "three",
            "d3d3ef94b0948dbf792c436a59f5f306a66021fa7c74c95870c9df5faa981fc3",
        ),
        (
            "under",
            "37d014461081270c244afdc5bd58bae43726595661bd11f56653c883c9ade733",
        ),
    ];
    let got: Vec<(&str, &str)> = keys.iter().map(|(n, k)| (n.as_str(), k.as_str())).collect();
    assert_eq!(
        got, want,
        "as in `the_keys_of_a_fixed_text_are_what_they_were`"
    );
}

/// A `mod _` block takes its number when it is ENTERED, whether or not its header is then made:
/// of four blocks of which the second's header is refused at its FIRST check (its parameter repeats
/// its enclosing block's) and the third's at its last (its telescope names nothing in scope), the
/// first and the fourth are blocks 0 and 3 (their groups say so, and a cache key hashes it). The
/// scope checker counts that way and so does the builder it builds through
/// ([`crate::build::Builder::module_group`]).
#[test]
fn a_refused_module_header_keeps_its_number() {
    let text = "data ℕ : Type 0 where\n  zero : ℕ\n\nmod _ (a : ℕ) where\n  abbrev one : ℕ\n  one = a\n\n  mod _ (a : ℕ) where\n    abbrev inner : ℕ\n    inner = a\n\nmod _ (b : Nope) where\n  abbrev two : ℕ\n  two = zero\n\nmod _ (c : ℕ) where\n  abbrev three : ℕ\n  three = c\n";
    let blocks: Vec<(String, Vec<u32>)> = with_scoped_groups_of(text, |names, _, groups| {
        groups
            .iter()
            .map(|g| {
                (
                    names.toks().text(g.declared_names()[0]).to_string(),
                    g.modules.iter().map(|(id, _, _)| id.0).collect(),
                )
            })
            .collect()
    });
    let of = |n: &str| {
        blocks
            .iter()
            .find(|(name, _)| name == n)
            .map(|(_, ids)| ids.clone())
    };
    assert_eq!(of("ℕ"), Some(vec![]), "{blocks:?}");
    assert_eq!(of("one"), Some(vec![0]), "{blocks:?}");
    // (the two refused blocks' bodies reach no group)
    assert_eq!(of("inner"), None, "{blocks:?}");
    assert_eq!(of("two"), None, "{blocks:?}");
    assert_eq!(of("three"), Some(vec![3]), "{blocks:?}");
}

/// Two forms are nested by a LOOP in the operator resolver, so that nothing has gone down them
/// with a stack probe before the key's walk and the check that every use is bound: a run of
/// restrictions `A [φ ↦ u] [ψ ↦ v] …` and a chain of a left-associative operator
/// `a + b + a + b …`. Both walks take each as a loop that writes what the recursive walk it
/// replaced wrote: the keys below are that walk's (read on a large stack before the loops
/// existed), for a short run whose parts differ, so that a wrong order shows, and for a long one
/// that does not read the same backward; and the long ones are walked on a thread with 256 KiB
/// of stack, where a frame per link overflows.
#[test]
fn runs_the_resolver_nests_by_a_loop_keep_their_keys_and_take_no_stack() {
    // (parenthesized: written bare after `(i : 𝕀) →` the outermost restriction becomes the
    // extension type's own system and the run is one shorter)
    let restrictions = |n: usize| {
        format!(
            "abbrev pub Line : (A : Type 0) (a b : A) → Type 0\nLine A a b = (i : 𝕀) → (A{})\n",
            " [ i = 0 ↦ a ] [ i = 1 ↦ b ]".repeat(n)
        )
    };
    let operators = |n: usize| {
        format!(
            "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\ninfixl 6 ◌+◌\nabbrev pub ◌+◌ : ℕ → ℕ → ℕ\nzero + m = m\nsuc n + m = suc (n + m)\n\nabbrev pub sum : ℕ → ℕ → ℕ\nsum a b = a + b{}\n",
            " + a + b".repeat(n)
        )
    };
    let key_of = |text: &str, name: &str| -> String {
        (keys_of(text).into_iter())
            .find(|(n, _)| n == name)
            .expect("the group")
            .1
    };
    assert_eq!(
        key_of(&restrictions(1), "Line"),
        "205cd12f1c11480c06fcc56211155d6afae8a074969674d571fa9ea59feafb3c"
    );
    assert_eq!(
        key_of(&operators(1), "sum"),
        "10d9d7be2bdc9071cfc16fbd30843d167e2b45b8dee8b3ea62822ced7011e6ca"
    );
    let (long_r, long_o) = (restrictions(25_000), operators(25_000));
    // (lexing, parsing and scope checking on a large stack, and the long keys once there; then
    // only the two walks on the small one)
    antt_terms::with_large_stack(move |_| {
        for (text, name, pin) in [
            (
                &long_r,
                "Line",
                "68f78cf9910e7676b07d478ccc388debd86f198eb110e7e3719ee1e7f13bed95",
            ),
            (
                &long_o,
                "sum",
                "45263613f7abf8807074bcf842baac199ce94f4c6c8e339735a60702a65ea8a5",
            ),
        ] {
            with_scoped_groups_of(text, |names, name_of, groups| {
                let group = *(groups.iter())
                    .find(|g| names.toks().text(g.declared_names()[0]) == name)
                    .expect("the group");
                let (key, _, _) =
                    crate::incr::key::GroupKey::begin(names.toks(), name_of, b"", UNLIMITED)
                        .finish(group);
                assert_eq!(key.expect("hashed").to_hex(), pin, "{name}");
                std::thread::scope(|s| {
                    std::thread::Builder::new()
                        .name("runs_the_resolver_nests_by_a_loop_take_no_stack".into())
                        .stack_size(256 << 10)
                        .spawn_scoped(s, || {
                            assert_eq!(
                                crate::incr::key::GroupKey::scoping_fault(
                                    names.toks(),
                                    name_of,
                                    group,
                                    UNLIMITED
                                ),
                                None
                            );
                            crate::incr::key::GroupKey::begin(
                                names.toks(),
                                name_of,
                                b"",
                                UNLIMITED,
                            )
                            .finish(group);
                        })
                        .expect("a thread")
                        .join()
                        .expect("the two walks")
                })
            })
        }
    });
}

/// A group too deep for the stack that is left has no key, and `scoping_fault` says so too. (The
/// walk runs outside any task. Without its stack check it overflows this thread, which aborts the
/// test run.)
#[test]
fn a_group_too_deep_for_the_stack_has_no_key() {
    use crate::incr::key::{GroupKey, NoKey};
    const STACK: usize = 2 * antt_terms::StackBudget::MARGIN;
    let nest_to = |deep: usize, open: &str, inner: &str, close: &str| {
        format!("{}{inner}{}", open.repeat(deep), close.repeat(deep))
    };
    let nest = |open: &str, inner: &str, close: &str| nest_to(50_000, open, inner, close);
    // (the walk's frames at a level and at a cofibration are small)
    let deeper = |open: &str, inner: &str, close: &str| nest_to(200_000, open, inner, close);
    let texts = [
        format!("abbrev f : N → N\nf x = {}\n", nest("suc (", "x", ")")),
        format!("abbrev f : N → N\nf {} = zero\n", nest("(suc ", "x", ")")),
        format!("abbrev f : Type {}\nf = f\n", deeper("(", "0", " ⊔ 0)")),
        format!(
            "abbrev f : (i : 𝕀) → N [ {} ↦ zero ]\nf = f\n",
            deeper("(", "i = 0", " ∧ i = 0)")
        ),
        format!(
            "abbrev f : N → N\nf x = let {} = x in zero\n",
            nest("(_ , ", "y", ")")
        ),
    ];
    antt_terms::with_large_stack(move |_| {
        for text in texts {
            let text = format!("data N : Type 0 where\n  zero : N\n  suc : N → N\n\n{text}");
            with_scoped_groups_of(&text, |names, name_of, groups| {
                let group = *groups.last().expect("f");
                std::thread::scope(|s| {
                    std::thread::Builder::new()
                        .stack_size(STACK)
                        .spawn_scoped(s, || {
                            let budget = antt_terms::StackBudget::at_thread_entry(STACK);
                            let unbound =
                                GroupKey::scoping_fault(names.toks(), name_of, group, budget);
                            let what: String = text.chars().skip(48).take(30).collect();
                            assert!(
                                matches!(unbound, Some(NoKey::TooDeep(_))),
                                "{what}: {unbound:?}"
                            );
                            let key = GroupKey::begin(names.toks(), name_of, b"", budget);
                            let key = key.finish_checked(group);
                            let key = key.map(|(key, ..)| key.expect("hashed").to_hex());
                            assert!(matches!(key, Err(NoKey::TooDeep(_))), "{what}: {key:?}");
                        })
                        .expect("a thread")
                        .join()
                        .expect("the two walks")
                })
            })
        }
    });
}

/// [`replayed_through_the_builder`] for a text that imports nothing but the prelude: how many of
/// its groups were rebuilt. Panics if the text cannot be driven.
pub(super) fn replayed_text(src: &str) -> usize {
    let run = |builder: Option<antt_terms::StackBudget>| {
        driven(
            "M",
            src,
            None,
            &mut NoModules,
            None,
            builder,
            CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
            None,
        )
        .expect("the text lexes, lays out, parses and scopes as a whole")
    };
    let (plain, _, _, _) = run(None);
    let (built, _, _, n) = run(Some(antt_terms::StackBudget::UNLIMITED));
    let line = |d: &crate::session::DeclReport| {
        (
            d.name.clone(),
            d.status,
            d.steps.elaboration,
            d.steps.kernel,
            d.errors
                .iter()
                .map(|e| e.message.finding())
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        built.report.decls.iter().map(line).collect::<Vec<_>>(),
        plain.report.decls.iter().map(line).collect::<Vec<_>>()
    );
    n
}

// ------------------------------------------------------------------ records through the entry

use crate::session::entry::{Finished, Records};

/// Run `f` with every driver made on this thread beginning the named module before the group that
/// declares the named name ([`Driver::modules_at`]).
fn in_modules<R>(at: &'static [(&'static str, &'static str)], f: impl FnOnce() -> R) -> R {
    MODULES_AT.set(at);
    let r = f();
    MODULES_AT.set(&[]);
    r
}

/// `src`, which imports nothing, driven through an entry opened under `module` with `earlier`.
fn recorded(module: &str, src: &str, earlier: &[&[u8]]) -> Finished {
    driven(
        module,
        src,
        Some(&[]),
        &mut NoModules,
        None,
        None,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
        Some(Records { earlier }),
    )
    .expect("the text lexes, lays out, parses and scopes as a whole")
    .0
}

/// What is printed while a module of an entry is submitted is printed for a reader of THAT module:
/// after [`Entry::next_module`] the new module's own items are bare, and those of the module
/// before it, which it can name, are whole.
#[test]
fn after_next_module_the_new_modules_items_are_the_bare_ones() {
    let src = "data A : Type 0 where\n  a : A\n\nabbrev badA : A\nbadA = A\n\n\
               data B : Type 0 where\n  b : B\n\nabbrev badB : B\nbadB = a\n";
    let fin = in_modules(&[("B", "lib.Second")], || recorded("lib.First", src, &[]));
    let said = |name: &str| {
        let d = (fin.report.decls.iter().find(|d| d.name == name)).expect("reported");
        d.errors[0].message.finding()
    };
    let first = said("badA");
    assert!(first.contains("`A`") && !first.contains("lib."), "{first}");
    let second = said("badB");
    assert!(
        second.contains("`B`")
            && second.contains("`lib.First.A`")
            && !second.contains("lib.Second."),
        "{second}"
    );
}

/// After [`Entry::next_module`] the instances of the module before are no candidates.
#[test]
fn after_next_module_the_earlier_modules_instances_are_not_looked_up() {
    let src = "data A : Type 0 where\n  a : A\n\ninstance it : A\nit = a\n\nf : ⦃x : A⦄ → A\nf = a\n\n\
               first : A\nfirst = f\n\nsecond : A\nsecond = f\n";
    let fin = in_modules(&[("second", "lib.Second")], || {
        recorded("lib.First", src, &[])
    });
    let refused = |name: &str| {
        let d = (fin.report.decls.iter().find(|d| d.name == name)).expect("reported");
        !d.errors.is_empty()
    };
    assert_eq!((refused("first"), refused("second")), (false, true));
}

#[test]
fn after_next_module_an_axiom_is_accepted_and_listed_under_the_module_that_declares_it() {
    let src = "axiom a : Unit {0}\n\naxiom b : Unit {0}\n";
    for (accepted, lacks) in [("lib.First.b", true), ("lib.Second.b", false)] {
        let axioms = ["lib.First.a", accepted].map(str::to_string).to_vec();
        let opts = CheckOptions {
            axioms: crate::session::AcceptedAxioms::Only(axioms),
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let (none, nothing) = (&mut NoModules, Some(&[][..]));
        let fin = in_modules(&[("b", "lib.Second")], || {
            driven("lib.First", src, nothing, none, None, None, opts, None)
        });
        let fin = fin.expect("it scopes").0;
        let listed = Vec::from_iter(fin.axioms().iter().map(|it| it.whole_name()));
        assert_eq!(listed, ["lib.First.a", "lib.Second.b"]);
        let not = Vec::from_iter(fin.report.not_accepted.iter().map(|it| it.whole_name()));
        assert_eq!(not, &["lib.Second.b"][..usize::from(lacks)]);
    }
}

/// After [`Entry::next_module`] a name of the elaborator's has the module that declares the item: the earlier module for an earlier module's item, the new one for its own.
#[test]
fn after_next_module_a_name_has_the_module_that_declares_the_item() {
    let src = "pub data A : Type 0 where\n  a : A\n\n\
               pub data B : Type 0 where\n  b : B\n\nabbrev badB : B\nbadB = a\n\nabbrev badA : A\nbadA = b\n\n\
               data C : Type 0 where\n  c : C\n\nabbrev badC : C\nbadC = b\n";
    let fin = in_modules(&[("B", "lib.Second"), ("C", "lib.Third")], || {
        recorded("lib.First", src, &[])
    });
    let owner = |name: &str| -> (String, Option<String>) {
        let d = (fin.report.decls.iter().find(|d| d.name == name)).expect("reported");
        let Some(crate::matter::Matter::ConstructorOfWrongType(finding)) =
            d.errors[0].message.matter()
        else {
            panic!("{}", d.errors[0].words())
        };
        let crate::matter::constructor_of_wrong_type::Finding::OfAnotherDataType { of, .. } =
            &**finding
        else {
            panic!("{finding:?}")
        };
        let item = &of.0[0];
        (
            item.whole().expect("known").to_string(),
            item.module().map(str::to_string),
        )
    };
    assert_eq!(
        owner("badB"),
        ("lib.First.A".to_string(), Some("lib.First".to_string()))
    );
    assert_eq!(
        owner("badA"),
        ("lib.Second.B".to_string(), Some("lib.Second".to_string()))
    );
    // (from a third module, the second's)
    assert_eq!(
        owner("badC"),
        ("lib.Second.B".to_string(), Some("lib.Second".to_string()))
    );
}

/// In a later module of an entry, a variable of a goal's context that is spelled like the first segment of an earlier
/// module's name keeps its name. An item of that module is printed beside it behind `package.`, which the variable
/// does not hide.
#[test]
fn a_variable_spelled_like_an_earlier_modules_library_keeps_its_name() {
    let src = "pub data A : Type 0 where\n  a : A\n\nabbrev h1 : A → A\nh1 mid = ?\n\n\
               pub data B : Type 0 where\n  b : B\n\n\
               data C : Type 0 where\n  c : C\n\nabbrev h3 : A → B → A\nh3 mid y = ?\n";
    // the lines of the one goal of `name`: the variable, its type, the note
    let context = |fin: &Finished, name: &str| -> Vec<(String, String, String)> {
        let d = (fin.report.decls.iter().find(|d| d.name == name)).expect("reported");
        let [goal] = d.goals.as_slice() else {
            panic!("{name}: one goal, not {}", d.goals.len())
        };
        (goal.context.iter())
            .map(|e| {
                let ty = e.ty.as_ref().expect("a variable has a type").glued.clone();
                (e.name.clone(), ty, e.note.clone().unwrap_or_default())
            })
            .collect()
    };
    let line =
        |name: &str, ty: &str, note: &str| (name.to_string(), ty.to_string(), note.to_string());
    let fin = in_modules(&[("B", "mid.Second"), ("C", "one.Third")], || {
        recorded("one.First", src, &[])
    });
    assert_eq!(context(&fin, "h1"), [line("mid", "A", "")]);
    assert_eq!(
        context(&fin, "h3"),
        [
            line("mid", "one.First.A", ""),
            line("y", "package.mid.Second.B", "")
        ]
    );
}

/// The mark for another module's private item goes by the rows and the modules' names alone. So in a later module of
/// an entry an earlier module's private item is marked, though the group can mention it. One that is `pub` is whole.
#[test]
fn in_a_later_module_of_an_entry_an_earlier_modules_private_item_is_marked() {
    let src = "data A : Type 0 where\n  a : A\n\npub data O : Type 0 where\n  o : O\n\n\
               data B : Type 0 where\n  b : B\n\nabbrev h : A → O → B\nh x y = ?\n";
    let fin = in_modules(&[("B", "lib.Second")], || recorded("lib.First", src, &[]));
    let d = (fin.report.decls.iter().find(|d| d.name == "h")).expect("reported");
    let types: Vec<&str> = (d.goals[0].context.iter())
        .map(|e| e.ty.as_ref().expect("a variable has a type").glued.as_str())
        .collect();
    assert_eq!(types, ["‹private lib.First.A›", "lib.First.O"]);
}

/// A binder INSIDE a printed type may be spelled like the first segment of a whole name that the type prints: under a binder `mid` the
/// item is written `package.mid.Second.B`, which the binder does not hide. (Guards against a primed binder.)
#[test]
fn a_binder_inside_a_printed_type_may_be_spelled_like_the_library_of_a_type_that_it_prints() {
    let src = "pub data A : Type 0 where\n  a : A\n\npub data P : A → Type 0 where\n  p : (x : A) → P x\n\n\
               pub data B : Type 0 where\n  b : B\n\n\
               data C : Type 0 where\n  c : C\n\nabbrev q : (mid : A) → P mid → B\nq mid x = b\n\n\
               abbrev bad : A\nbad = q\n";
    let said = |second: &'static [(&'static str, &'static str)]| {
        let fin = in_modules(second, || recorded("one.First", src, &[]));
        let d = (fin.report.decls.iter().find(|d| d.name == "bad")).expect("reported");
        d.errors[0].message.finding()
    };
    let said = said(&[("B", "mid.Second"), ("C", "one.Third")]);
    assert!(
        said.starts_with(
            "expected type `one.First.A`, but this has type `(mid : one.First.A) → one.First.P mid → package.mid.Second.B`"
        ),
        "{said}"
    );
}

/// Each module's pack.
fn packs(fin: &Finished) -> Vec<Vec<u8>> {
    (fin.records.iter())
        .map(|r| r.bytes.clone().expect("the pack reads back"))
        .collect()
}

fn slices(packs: &[Vec<u8>]) -> Vec<&[u8]> {
    packs.iter().map(Vec::as_slice).collect()
}

/// What a run reports of each declaration, but for whether it was installed.
#[expect(clippy::type_complexity, reason = "a test's one comparison")]
fn report_lines(
    fin: &Finished,
) -> Vec<(
    String,
    Span,
    Status,
    u64,
    u64,
    Vec<(Span, String)>,
    Vec<(Span, String)>,
    Vec<String>,
)> {
    (fin.report.decls.iter())
        .map(|d| {
            (
                d.name.clone(),
                d.span,
                d.status,
                d.steps.elaboration,
                d.steps.kernel,
                d.errors
                    .iter()
                    .map(|e| (e.span, e.message.finding()))
                    .collect(),
                d.notes.clone(),
                d.depends_on_unadmitted.clone(),
            )
        })
        .collect()
}

/// Everything the kernel holds after a run: each item's name and hashes, in admission order by kind.
pub(super) fn kernel_items(fin: &Finished) -> Vec<(String, String, String)> {
    let g = &fin.globals;
    // (ids go by who did the work)
    let mut defs = Vec::from_iter(g.defs().iter().flatten());
    defs.sort_by_key(|d| d.unfold_rank);
    (defs.into_iter())
        .map(|d| {
            (
                d.name.to_string(),
                g.iface_hash(g.lookup(&d.name).expect("held"))
                    .expect("held")
                    .to_hex(),
                g.body_hash(g.lookup(&d.name).expect("held"))
                    .expect("held")
                    .to_hex(),
            )
        })
        .chain((g.datas().iter().flatten()).map(|d| {
            (
                d.sorts[0].name.to_string(),
                g.data_hash(d.id).expect("held").to_hex(),
                String::new(),
            )
        }))
        .chain((g.records().iter().flatten()).map(|r| {
            (
                r.name.to_string(),
                g.record_hash(r.id).expect("held").to_hex(),
                String::new(),
            )
        }))
        .collect()
}

/// The kernel names of what a run's kernel holds on trust.
fn on_trust(fin: &Finished) -> Vec<String> {
    let report = crate::session::trust_but_for_idle_axioms(&fin.globals);
    report.on_trust.iter().map(|n| n.to_string()).collect()
}

/// Why the record of `name`'s group, which an earlier run made, was declined.
fn declined<'f>(fin: &'f Finished, name: &str) -> &'f str {
    use crate::session::{NotUsed, RecordFrom, RecordUse};
    let d = fin.report.decls.iter().find(|d| d.name == name);
    match &d.unwrap_or_else(|| panic!("no report of {name}")).record {
        RecordUse::NotInstalled {
            from: RecordFrom::CacheDirectory,
            why: NotUsed::Declined(why),
        } => why,
        other => panic!("{name}: {other:?}"),
    }
}

/// The names of the declarations a run installed.
fn reused(fin: &Finished) -> Vec<&str> {
    (fin.report.decls.iter())
        .filter(|d| d.reused)
        .map(|d| d.name.as_str())
        .collect()
}

/// A tactic's refusal in a built group has a record. It is taken while nothing that the group read has moved, and says what a run from nothing says.
#[test]
fn a_refusal_by_a_tactic_is_taken_from_its_record_while_its_reads_hold() {
    // (each line above `t` keeps its length in bytes, so that `t` stays where it is)
    let text = |f: &str, set: &str, lemma: &str, below: &str| {
        format!(
            "data N : Type 0 where\n  z : N\n  s : N → N\n\nabbrev Path : N → N → Type 0\nPath a b = (i : 𝕀) → N [ i = 0 ↦ a | i = 1 ↦ b ]\n\n\
             abbrev f : N → N\nf n = {f:9}\n\naxiom g : N → N\n\naxiom g-is : (n : N) → Path (g n) {lemma:5}\n\nno : Path z z\nno i = z\n\n\
             ruleset R = ({set:8})\n\nt : (n : N) → Path (f (g n)) n\nt n = search R\n\nu : (n : N) → Path (f (g n)) n\nu = t\n{below}"
        )
    };
    let said = |fin: &Finished| {
        let errors = fin.report.decls.iter().map(|d| format!("{:?}", d.errors));
        (report_lines(fin), errors.collect::<Vec<_>>())
    };
    let first = text("n", "no", "n", "");
    let cold = recorded("M", &first, &[]);
    for (edited, kept, status) in [
        (first.clone(), true, Status::Rejected),
        (
            text("n", "no", "n", "\nv : N\nv = z\n"),
            true,
            Status::Rejected,
        ),
        // (a lemma that is not in the set)
        (text("n", "no", "(s n)", ""), true, Status::Rejected),
        (text("n", "no, g-is", "n", ""), false, Status::Admitted),
        (text("s n", "no", "n", ""), false, Status::Rejected),
        // (it names places in the text)
        (format!("\n{first}"), false, Status::Rejected),
    ] {
        let warm = recorded("M", &edited, &slices(&packs(&cold)));
        let t = (warm.report.decls.iter().find(|d| d.name == "t")).expect("reported");
        assert_eq!(
            (t.reused, t.status),
            (kept, status),
            "{edited}\n{:?}",
            t.record
        );
        assert_eq!(said(&warm), said(&recorded("M", &edited, &[])), "{edited}");
    }
}

/// Each definition under a header is held to what the header reads, and takes the same steps whichever of them came from a record.
#[test]
fn the_definitions_under_a_header_fare_alike_on_every_road() {
    let text = |t: &str, first: &str| {
        format!(
            "data N : Type 0 where\n  z : N\n\ndata P : N → Type 0 where\n\nabbrev T : Type 0\nT = {t}\n\nrecord R : Type 0 where\n  f : {{k : N}} → P k → N\n\n\
             mod _ (n : T) (p : P n) (r : R) (q : P (r.f p)) where\n  abbrev a : Type 1\n  a = {first}\n\n  abbrev b : Type 1\n  b = Type 0\n\n\
             mod _ (x : _) where\n  abbrev c : P x → N\n  c q = x\n\n  abbrev d : x → Type 0\n  d q = x\n"
        )
    };
    let cold = recorded("M", &text("N", "Type 0"), &[]);
    let status =
        |fin: &Finished, name| (fin.report.decls.iter().find(|d| d.name == name)).map(|d| d.status);
    assert_eq!(status(&cold, "c"), Some(Status::Admitted));
    for (edited, kept) in [
        (text("N", "N → Type 0"), "b"),
        (
            text("N", "Type 0").replace("b = Type 0", "b = N → Type 0"),
            "a",
        ),
        (text("N → N", "Type 0"), ""),
    ] {
        let warm = recorded("M", &edited, &slices(&packs(&cold)));
        let under = reused(&warm)
            .into_iter()
            .filter(|it| ["a", "b"].contains(it));
        assert_eq!(under.collect::<String>(), kept, "{edited}");
        let fresh = recorded("M", &edited, &[]);
        assert_eq!(report_lines(&warm), report_lines(&fresh), "{edited}");
        assert!(packs(&warm) == packs(&fresh), "{edited}");
    }
}

/// A dear header counts alike for each definition under it, whichever of them it was read for.
#[test]
fn a_dear_header_counts_alike_for_each_definition() {
    for numeral in ["0", "1", "2", "(p 0)"] {
        let text = format!(
            "data N : Type 0 where\n  z : N\n  s : N → N\n\nabbrev drain : N → N → N\ndrain z m = m\ndrain (s n) m = drain n m\n\n\
             abbrev slow : N → N\nslow z = z\nslow (s n) = drain n (slow n)\n\ndata Q (a b : N) (e : Id N (slow a) z) : Type 0 where\n\n\
             mod _ (p : Path N z z) (x : Q 900 {numeral} refl) where\n  t : N\n  t = z\n\n  u : N\n  u = z\n"
        );
        let fin = recorded("M", &text, &[]);
        let [.., t, u] = &fin.report.decls[..] else {
            panic!("reported")
        };
        assert_eq!((t.status, u.status), (Status::Admitted, Status::Admitted));
        assert_eq!(t.steps, u.steps);
    }
}

/// A probe in a header is a hole for each definition, also after the probe was judged for the first.
#[test]
fn a_probe_in_a_header_is_a_hole_for_each_definition() {
    let text = "data N : Type 0 where\n  z : N\n  s : N → N\n\ndata Is : N → Type 0 where\n\n\
                mod _ (x : N) (u : Is {! 2 !}) where\n  d : N → N\n  d z = x\n  d (s n) = x\n\n  e : N\n  e = x\n";
    let fin = recorded("M", text, &[]);
    let holed = (fin.report.decls.iter()).filter(|d| d.status == Status::HasHoles);
    assert_eq!(holed.count(), 2);
}

/// A run that records reports what a run that does not reports. A second run handed the first's
/// records installs every group that was admitted and elaborates the rest again, ends with the
/// same reports and the same kernel items, and leaves the same bytes.
#[test]
fn a_module_opened_with_its_records_installs_what_was_admitted() {
    let (bare, _) = through_the_entry("M", NAT, &[], &mut NoModules);
    assert!(bare.records.is_empty());
    let cold = recorded("M", NAT, &[]);
    assert_eq!(report_lines(&cold), report_lines(&bare));
    assert_eq!(kernel_items(&cold), kernel_items(&bare));
    assert_eq!(reused(&cold), Vec::<&str>::new());
    assert_eq!(cold.records.len(), 1);
    assert_eq!(
        (
            cold.records[0].module.as_str(),
            cold.records[0].installed,
            cold.records[0].made
        ),
        ("M", 0, 3)
    );
    let first = packs(&cold);
    let warm = recorded("M", NAT, &slices(&first));
    assert_eq!(reused(&warm), ["ℕ", "add", "two"]);
    assert_eq!(report_lines(&warm), report_lines(&bare));
    assert_eq!(kernel_items(&warm), kernel_items(&bare));
    assert_eq!((warm.records[0].installed, warm.records[0].made), (3, 0));
    assert_eq!(packs(&warm), first);
}

const SUMS: &str = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

abbrev add : ℕ → ℕ → ℕ
add zero n = n
add (suc m) n = suc (add m n)

abbrev two : ℕ
two = add (suc zero) (suc zero)

abbrev computes : Id ℕ two (suc (suc zero))
computes = refl

abbrev apart : ℕ → ℕ
apart n = suc n
";

/// After an edit the edited group and those that read what it changed are elaborated, and no
/// other: wherever the groups now stand in the text.
#[test]
fn an_edit_costs_the_groups_that_read_it_and_a_tail_costs_itself() {
    let first = packs(&recorded("M", SUMS, &[]));
    // a tail, and a declaration and a comment put in front: every place in the text moves
    let longer = format!(
        "-- a comment\nabbrev front : Type 1\nfront = Type 0\n\n{SUMS}\nabbrev tail : ℕ\ntail = suc two\n"
    );
    let run = recorded("M", &longer, &slices(&first));
    assert_eq!(reused(&run), ["ℕ", "add", "two", "computes", "apart"]);
    assert_eq!(
        report_lines(&run),
        report_lines(&recorded("M", &longer, &[]))
    );
    // another body for `add`, with the same values: `computes` unfolded it
    let edited = SUMS.replace(
        "add (suc m) n = suc (add m n)",
        "add (suc m) n = add m (suc n)",
    );
    assert_ne!(edited, SUMS);
    let run = recorded("M", &edited, &slices(&first));
    assert!(
        run.report
            .decls
            .iter()
            .all(|d| d.status == Status::Admitted)
    );
    assert!(reused(&run).contains(&"ℕ") && reused(&run).contains(&"apart"));
    assert!(!reused(&run).contains(&"add") && !reused(&run).contains(&"computes"));
    let scratch = recorded("M", &edited, &[]);
    assert_eq!(report_lines(&run), report_lines(&scratch));
    assert_eq!(kernel_items(&run), kernel_items(&scratch));
    assert_eq!(packs(&run), packs(&scratch));
    // both runs' packs in one pool. `computes` has one key in both texts and a record in each
    // pack, which differ in what they read of `add`: the pack handed over first is the one asked
    let second = packs(&run);
    let both: Vec<&[u8]> = slices(&first).into_iter().chain(slices(&second)).collect();
    assert_eq!(reused(&recorded("M", SUMS, &both)).len(), 5);
    assert_eq!(
        reused(&recorded("M", &edited, &both)),
        ["ℕ", "add", "two", "apart"]
    );
    let both: Vec<&[u8]> = slices(&second).into_iter().chain(slices(&first)).collect();
    assert_eq!(reused(&recorded("M", &edited, &both)).len(), 5);
}

const FILE_N: &str = "data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

abbrev add : ℕ → ℕ → ℕ
add zero n = n
add (suc m) n = suc (add m n)
";

const FILE_B: &str = "data 𝔹 : Type 0 where
  tt : 𝔹
  ff : 𝔹

abbrev not : 𝔹 → 𝔹
not tt = ff
not ff = tt
";

/// Two texts that join the same two files, in either order, each before a file of its own: every
/// declaration has its file's name in the kernel, and the second text's run installs both files
/// from the first's records and leaves the bytes a run that elaborates them leaves.
#[test]
fn files_joined_into_two_texts_share_their_names_and_records() {
    let one = format!("{FILE_N}\n{FILE_B}\nabbrev uses : ℕ\nuses = add (suc zero) zero\n");
    let other = format!("{FILE_B}\n{FILE_N}\nabbrev flips : 𝔹\nflips = not tt\n");
    let first = in_modules(&[("𝔹", "Bool"), ("uses", "One")], || {
        recorded("Nat", &one, &[])
    });
    assert!(
        first
            .report
            .decls
            .iter()
            .all(|d| d.status == Status::Admitted)
    );
    let modules = |f: &Finished| -> Vec<(String, usize, usize)> {
        (f.records.iter())
            .map(|r| (r.module.clone(), r.installed, r.made))
            .collect()
    };
    assert_eq!(
        modules(&first),
        [
            ("Nat".to_string(), 0, 2),
            ("Bool".to_string(), 0, 2),
            ("One".to_string(), 0, 1)
        ]
    );
    for name in ["Nat.add", "Bool.not", "One.uses"] {
        assert!(first.globals.lookup(name).is_some(), "{name}");
    }
    let handed = packs(&first);
    let second = in_modules(&[("ℕ", "Nat"), ("flips", "Other")], || {
        recorded("Bool", &other, &slices(&handed))
    });
    assert_eq!(
        modules(&second),
        [
            ("Bool".to_string(), 2, 0),
            ("Nat".to_string(), 2, 0),
            ("Other".to_string(), 0, 1)
        ]
    );
    assert_eq!(reused(&second), ["𝔹", "not", "ℕ", "add"]);
    let scratch = in_modules(&[("ℕ", "Nat"), ("flips", "Other")], || {
        recorded("Bool", &other, &[])
    });
    assert_eq!(report_lines(&second), report_lines(&scratch));
    assert_eq!(kernel_items(&second), kernel_items(&scratch));
    assert_eq!(packs(&second), packs(&scratch));
    // under the text's one name nothing is shared: the names differ
    let flat = recorded("Other", &other, &slices(&handed));
    assert_eq!(reused(&flat), Vec::<&str>::new());
}

/// What `next_module` refuses, each leaving the entry as it was.
#[test]
fn a_module_is_begun_once_under_a_name_a_module_may_have() {
    let mut modules = MemoryModules(
        [(
            "Lib".to_string(),
            "abbrev thing : Type 1\nthing = Type 0\n".to_string(),
        )]
        .into_iter()
        .collect(),
    );
    let line = ImportLine {
        module: "Lib".to_string(),
        at: Span::at(0),
    };
    let mut entry = Entry::open(
        "A",
        &[line],
        &mut modules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    assert!(
        entry
            .next_module("A")
            .unwrap_err()
            .contains("begun earlier")
    );
    assert!(
        entry
            .next_module("Lib")
            .unwrap_err()
            .contains("import lines loaded")
    );
    assert!(entry.next_module("not a name").is_err());
    entry.next_module("B").expect("a new name");
    assert!(
        entry
            .next_module("A")
            .unwrap_err()
            .contains("begun earlier")
    );
    assert!(
        entry
            .next_module("B")
            .unwrap_err()
            .contains("begun earlier")
    );
}

/// `open` holds the name of the module that it opens to what `next_module` holds one to: not the name of a
/// module that its import lines reach, by a line or through another module, and not a name that is,
/// or lies under, that of a type which they brought.
#[test]
fn a_module_is_not_opened_under_a_name_that_its_import_lines_bring() {
    let opened = |module: &str, line: &str| {
        let texts = [
            ("Lib", "pub data D : Type 0 where\n  d : D\n"),
            (
                "Over",
                "from Lib use D\n\nabbrev pub over : Type 0\nover = D\n",
            ),
        ];
        let mut modules =
            MemoryModules((texts.iter().map(|(n, t)| (n.to_string(), t.to_string()))).collect());
        let line = ImportLine {
            module: line.to_string(),
            at: Span::at(0),
        };
        match Entry::open(
            module,
            &[line],
            &mut modules,
            CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
        ) {
            Ok(_) => "opened".to_string(),
            Err(OpenError::Name(why)) => why,
            Err(other) => panic!("{other}"),
        }
    };
    assert_eq!(opened("A", "Over"), "opened");
    assert!(opened("Lib", "Lib").contains("import lines reach"));
    assert!(opened("Lib", "Over").contains("import lines reach"));
    for under in ["Lib.D", "Lib.D.Sub"] {
        let why = opened(under, "Over");
        assert!(why.contains("`Lib.D` is a data type"), "{under}: {why}");
    }
}

/// What every key of a record begins with: the build, the options that move words, and the room of the arena.
#[test]
fn the_build_and_the_options_are_in_every_key() {
    let prefix = |opts| {
        let entry: Entry<'static> = Entry::open("M", &[], &mut NoModules, opts).expect("opens");
        String::from_utf8_lossy(entry.key_prefix()).into_owned()
    };
    let bare = prefix(CheckOptions::on(UNLIMITED));
    assert!(
        bare.starts_with(&format!("kernel={} ", crate::artifact::kernel_id())),
        "{bare}"
    );
    // the parts of a goal that a host wants are in the key, row by row
    let wanting = |place| {
        let mut options = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
        let of = "M.Seq".to_string();
        (options.parts_of_the_goal).push(crate::session::WantedArgument { of, place });
        prefix(options)
    };
    use crate::session::ArgumentPlace::{FromTheEnd, FromTheStart};
    let keys = [FromTheStart(0), FromTheStart(1), FromTheEnd(0)].map(wanting);
    assert!(keys[0] != keys[1] && keys[0] != keys[2] && keys[0] != bare);
    // so is whether the host wants heads
    let with_heads = CheckOptions {
        heads: Some(|_| false),
        ..CheckOptions::on(UNLIMITED)
    };
    assert_ne!(prefix(with_heads), bare);
    // the room of the session's term arena is in every key as well: what the process gives where the
    // limits name none, and else what they name. So a pack made under another arena serves nothing here
    let room = antt_terms::syntax::ArenaCapacity::for_this_process().nodes;
    assert!(bare.contains(&format!(" arena_nodes={room} ")), "{bare}");
    let small = antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED)
        .with_arena(antt_terms::syntax::ArenaCapacity::with_nodes(1 << 16));
    let under_less = prefix(CheckOptions::under(small));
    assert!(under_less.contains(" arena_nodes=65536 "), "{under_less}");
    // so is the room of the arena's other tables, which a host can size by hand: as many nodes and other room there is another key
    let sized = antt_terms::syntax::ArenaCapacity::with_nodes(1 << 16);
    for by_hand in [
        antt_terms::syntax::ArenaCapacity {
            runs: sized.runs * 2,
            ..sized
        },
        antt_terms::syntax::ArenaCapacity {
            interned: sized.interned * 2,
            ..sized
        },
    ] {
        let limits =
            antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED).with_arena(by_hand);
        let key = prefix(CheckOptions::under(limits));
        assert_ne!(key, under_less, "{by_hand:?}");
    }
}

/// The installed items are not checked again, and the run says so three
/// ways: each declaration's report, the kernel's count, the kernel's trust report by name.
#[test]
fn installed_records_are_named_in_the_trust_report() {
    let cold = recorded("M", NAT, &[]);
    assert!(crate::session::kernel::is_clean(
        &crate::session::trust_but_for_idle_axioms(&cold.globals)
    ));
    let first = packs(&cold);
    let warm = recorded("M", NAT, &slices(&first));
    assert_eq!(reused(&warm), ["ℕ", "add", "two"]);
    let report = crate::session::trust_but_for_idle_axioms(&warm.globals);
    for name in ["M.ℕ", "M.add", "M.two"] {
        assert!(
            report.on_trust.iter().any(|n| &**n == name),
            "{name}: {report:?}"
        );
    }
    assert_eq!(warm.globals.admitted_on_trust(), report.on_trust.len());
    assert_eq!(kernel_items(&warm), kernel_items(&recorded("M", NAT, &[])));
    assert_eq!(packs(&warm), first);
}

/// A definition `n : Type 1` with the value `v`.
fn universe(n: &str, v: &str) -> String {
    format!("abbrev {n} : Type 1\n{n} = {v}\n\n")
}

/// Two definitions that change places cost the group below them that compared them, and no other.
#[test]
fn a_swap_costs_the_group_that_compared_the_two() {
    let d = universe;
    let (a, b) = (d("a", "Type 0"), d("b", "Type 0"));
    let below = format!("{}abbrev e : Id (Type 1) a b\ne = refl\n", d("c", "a"));
    let (abc, bac) = (format!("{a}{b}{below}"), format!("{b}{a}{below}"));
    let made = packs(&recorded("M", &abc, &[]));
    let again = recorded("M", &abc, &slices(&made));
    assert_eq!(reused(&again), ["a", "b", "c", "e"]);
    let installed = packs(&again);
    let scratch = recorded("M", &bac, &[]);
    for bytes in [&made, &installed] {
        let run = recorded("M", &bac, &slices(bytes));
        assert_eq!(reused(&run), ["b", "a", "c"]);
        assert_eq!(report_lines(&run), report_lines(&scratch));
        assert_eq!(kernel_items(&run), kernel_items(&scratch));
        assert_eq!(packs(&run), packs(&scratch));
    }
}

/// A read of another module of the same entry goes stale like any other.
#[test]
fn an_edit_in_one_module_costs_its_readers_in_the_next() {
    let tail = "abbrev computes : Id ℕ (add (suc zero) zero) (suc zero)\ncomputes = refl\n\nabbrev apart : ℕ → ℕ\napart n = suc n\n";
    let before = format!("{FILE_N}\n{tail}");
    let after = before.replace(
        "add (suc m) n = suc (add m n)",
        "add (suc m) n = add m (suc n)",
    );
    assert_ne!(before, after);
    let at: &'static [(&'static str, &'static str)] = &[("computes", "Uses")];
    let first = packs(&in_modules(at, || recorded("Nat", &before, &[])));
    let run = in_modules(at, || recorded("Nat", &after, &slices(&first)));
    assert_eq!(reused(&run), ["ℕ", "apart"]);
    let scratch = in_modules(at, || recorded("Nat", &after, &[]));
    assert_eq!(report_lines(&run), report_lines(&scratch));
    assert_eq!(kernel_items(&run), kernel_items(&scratch));
    assert_eq!(packs(&run), packs(&scratch));
}

/// Which of two definitions conversion unfolds first goes by which was admitted later, and here
/// that decides how many steps it takes to solve the implicit `m`. So when two earlier modules change places the
/// record that went by their order is not used, and the run ends as one from nothing does.
#[test]
fn two_earlier_modules_that_change_places_cost_what_compared_their_definitions() {
    let n = "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\n";
    let a = "abbrev a : ℕ → ℕ\na n = n\n\n";
    let b = "abbrev b : ℕ → ℕ\nb n = n\n\n";
    let c = "abbrev pick : {m : ℕ} → Id ℕ (a m) (b zero) → ℕ\npick p = zero\n\nabbrev uses : ℕ\nuses = pick refl\n";
    let first = in_modules(&[("a", "A"), ("b", "B"), ("pick", "Uses")], || {
        recorded("N", &format!("{n}{a}{b}{c}"), &[])
    });
    assert!(
        first
            .report
            .decls
            .iter()
            .all(|d| d.status == Status::Admitted)
    );
    let handed = packs(&first);
    let at: &'static [(&'static str, &'static str)] = &[("b", "B"), ("a", "A"), ("pick", "Uses")];
    let other = format!("{n}{b}{a}{c}");
    let warm = in_modules(at, || recorded("N", &other, &slices(&handed)));
    let scratch = in_modules(at, || recorded("N", &other, &[]));
    assert_eq!(reused(&warm), ["ℕ", "b", "a", "pick"]);
    assert_eq!(kernel_items(&warm), kernel_items(&scratch));
    assert_eq!(report_lines(&warm), report_lines(&scratch));
    assert_eq!(packs(&warm), packs(&scratch));
    // (the example is one: the two orders do cost `uses` other steps)
    assert_ne!(steps_of_uses(&first), steps_of_uses(&scratch));
}

fn steps_of_uses(f: &Finished) -> (u64, u64) {
    let uses = (f.report.decls.iter().find(|d| d.name == "uses")).expect("uses");
    (uses.steps.elaboration, uses.steps.kernel)
}

/// Under `allow_holes` a declaration names a hole of its own module as declared, and one of another
/// module with that module's name, whatever module the entry ends in.
#[test]
fn a_hole_is_named_from_the_module_of_the_declaration_that_depends_on_it() {
    let src = "abbrev h : Type 1\nh = ?\n\nabbrev near : Type 1\nnear = h\n\nabbrev far : Type 1\nfar = h\n\nabbrev last : Type 1\nlast = Type 0\n";
    let run = || {
        driven(
            "A",
            src,
            Some(&[]),
            &mut NoModules,
            None,
            None,
            CheckOptions {
                allow_holes: true,
                ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
            },
            None,
        )
        .expect("drives")
        .0
    };
    let holes = |f: &Finished| -> Vec<(String, Vec<String>)> {
        (f.report.decls.iter())
            .map(|d| (d.name.clone(), d.depends_on_holes.clone()))
            .collect()
    };
    let named = |near: &str, far: &str| -> Vec<(String, Vec<String>)> {
        vec![
            ("h".into(), vec![]),
            ("near".into(), vec![near.into()]),
            ("far".into(), vec![far.into()]),
            ("last".into(), vec![]),
        ]
    };
    assert_eq!(holes(&run()), named("h", "h"));
    assert_eq!(holes(&in_modules(&[("last", "C")], run)), named("h", "h"));
    assert_eq!(
        holes(&in_modules(&[("far", "B"), ("last", "C")], run)),
        named("h", "A.h")
    );
}

/// Under `allow_holes`, a run handed an earlier run's records says of each declaration what a run from
/// scratch says: which holes stand under it, at any remove, across modules, whether its group was
/// installed from a record or elaborated again. Once the hole is filled, the records of what rested on it
/// are still taken, and no row says a hole. A run without the flag takes none of them.
#[test]
fn what_rests_on_a_hole_is_said_alike_from_records_handed_back() {
    let holed = "abbrev h : Type 1\nh = ?\n\nabbrev b : Type 1\nb = h\n\nabbrev c : Type 1\nc = b\n\nabbrev free : Type 1\nfree = Type 0\n\nabbrev d : Type 1\nd = c\n";
    let filled = holed.replace("h = ?", "h = Type 0");
    let run = |src: &str, earlier: &[&[u8]], allow_holes: bool| {
        driven(
            "A",
            src,
            Some(&[]),
            &mut NoModules,
            None,
            None,
            CheckOptions {
                allow_holes,
                ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
            },
            Some(Records { earlier }),
        )
        .expect("drives")
        .0
    };
    let rows = |f: &Finished| -> Vec<(String, Status, bool, Vec<String>)> {
        (f.report.decls.iter())
            .map(|d| {
                (
                    d.name.clone(),
                    d.status,
                    d.assumed,
                    d.depends_on_holes.clone(),
                )
            })
            .collect()
    };
    let at: &'static [(&'static str, &'static str)] = &[("d", "B")];
    let cold = in_modules(at, || run(holed, &[], true));
    let handed = packs(&cold);
    let warm = in_modules(at, || run(holed, &slices(&handed), true));
    assert_eq!(rows(&warm), rows(&cold));
    assert_eq!(reused(&warm), ["h", "b", "c", "free", "d"]);
    assert_eq!(kernel_items(&warm), kernel_items(&cold));
    let want = |n: &str| {
        rows(&warm)
            .into_iter()
            .find(|r| r.0 == n)
            .expect("reported")
    };
    assert_eq!(want("h"), ("h".into(), Status::HasHoles, true, vec![]));
    assert_eq!(want("b").3, ["h"]);
    assert_eq!(want("c").3, ["h"]);
    assert_eq!(want("d").3, ["A.h"]);
    assert_eq!(want("free").3, Vec::<String>::new());
    // the hole filled, the same records handed back: nothing says a hole
    let after = in_modules(at, || run(&filled, &slices(&handed), true));
    assert!(
        rows(&after)
            .iter()
            .all(|r| r.1 == Status::Admitted && !r.2 && r.3.is_empty())
    );
    // (what rested on the hole IS installed from its record: the kernel term named `h` and unfolded nothing, so
    // it stands for any body of that type, and the kernel checks it again on the way in)
    assert_eq!(reused(&after), ["b", "c", "free", "d"]);
    assert_eq!(
        kernel_items(&after),
        kernel_items(&in_modules(at, || run(&filled, &[], true)))
    );
    // the records of a run under the flag, handed to a run without it
    let plain = in_modules(at, || run(holed, &slices(&handed), false));
    assert!(rows(&plain).iter().all(|r| !r.2 && r.3.is_empty()));
    let of_plain = |n: &str| {
        rows(&plain)
            .into_iter()
            .find(|r| r.0 == n)
            .expect("reported")
    };
    assert_eq!(of_plain("h").1, Status::HasHoles);
    for n in ["b", "c", "d"] {
        assert_eq!(of_plain(n).1, Status::Skipped, "{n}");
    }
    assert!(reused(&plain).is_empty(), "{:?}", reused(&plain));
}

/// Below a hole and a definition that rests on it, groups of every kind that look at neither are
/// reported and recorded as without `allow_holes`, but for the key.
/// (With no hole in the run: [`replayed_through_the_builder`].) The packs that the run
/// with the hole leaves serve a run of the filled text, which then fares as one from scratch.
#[test]
fn below_a_hole_allow_holes_moves_only_the_key_of_a_group_that_looks_at_none() {
    let src = format!(
        "abbrev h : Type 1\nh = ?\n\nabbrev rests : Type 1\nrests = h\n\n{}\nabbrev viaWhere : Bool → Bool\nviaWhere y = go y\n  where\n    go : (x : Bool) → Bool\n    go x = true\n",
        super::faults::SRC
    );
    antt_terms::with_large_stack(move |stack| {
        let run = |src: &str, allow_holes, earlier: &[&[u8]]| {
            let opts = CheckOptions {
                allow_holes,
                ..CheckOptions::on(stack)
            };
            let records = Some(Records { earlier });
            driven(
                "A",
                src,
                Some(&[]),
                &mut NoModules,
                None,
                None,
                opts,
                records,
            )
            .expect("drives")
            .0
        };
        let (holed, off) = (run(&src, true, &[]), run(&src, false, &[]));
        assert_eq!(report_lines(&holed)[2..], report_lines(&off)[2..]);
        let (on, off) = (decoded(&packs(&holed)[0]), decoded(&packs(&off)[0]));
        // (without the option `h` is not admitted and `rests` is skipped: no record)
        assert_eq!(on.len(), off.len() + 2);
        let with = sans_keys(&on);
        assert!(sans_keys(&off).iter().all(|without| with.contains(without)));
        assert!(on.records().iter().all(|r| off.peek(&r.key).is_none()));
        let again = run(&src, true, &slices(&packs(&holed)));
        assert_eq!(
            (again.records[0].installed, again.records[0].made),
            (on.len(), 0)
        );
        assert!(packs(&again) == packs(&holed), "other bytes");
        let filled = src.replace("h = ?", "h = Type 0");
        let warm = run(&filled, true, &slices(&packs(&holed)));
        let fresh = run(&filled, true, &[]);
        assert_eq!(warm.records[0].installed, on.len() - 1, "all but `h`");
        assert_eq!(report_lines(&warm), report_lines(&fresh));
        assert_eq!(kernel_items(&warm), kernel_items(&fresh));
        assert!(packs(&warm) == packs(&fresh), "other bytes");
    })
}

/// A block over the sorts of a `mutual` signature has each method and each eliminator admitted apart (the matches specification, 11.9.6 (ii)), so in an eliminator's line of the report each
/// method is a definition's bare name. A case's pattern names every field and hypothesis: it names them as that definition's own λs do, which is as the author did. A name that the printer
/// made up there, `h`, was held against the module's items like any binder of a pattern, so that a module that came to declare an `h` made every such group stale.
#[test]
fn the_cases_of_a_blocks_eliminator_name_their_binders_as_its_methods_do() {
    let lines: Vec<String> = antt_terms::with_large_stack(|stack| {
        let opts = CheckOptions {
            for_a_report: true,
            ..CheckOptions::on(stack)
        };
        let text = crate::session::check_with(super::faults::SRC, "A", &mut NoModules, opts);
        (text.decls.iter().flat_map(|d| &d.auxiliary))
            .map(|a| a.body.to_string())
            .filter(|body| body.contains("elim "))
            .collect()
    });
    // (of a group that a front end built no line is printed)
    let built = recorded("A", super::faults::SRC, &[]);
    let mut built = built.report.decls.iter().flat_map(|d| &d.auxiliary);
    assert!(built.all(|a| a.ty.starts_with("(not printed") && !a.body.contains("elim ")));
    assert!(
        !lines.is_empty(),
        "the block has no eliminator of its own any more"
    );
    for line in lines {
        assert!(line.contains("e1 (y → hy) ↦ "), "{line}");
        assert!(!line.contains("→ h)"), "{line}");
    }
}

/// In module `A` a data type `B` owns the names `A.B.…`, so it and a module `A.B` do not stand in one
/// entry, whichever comes first: the later is refused in words, with and without records.
#[test]
fn a_type_and_a_module_do_not_share_a_name() {
    let data = "pub data B : Type 0 where\n  b : B\n";
    let alone = packs(&recorded("A", data, &[]));
    // the module first: the type is rejected, its names are declared and unadmitted
    let joined = format!("abbrev pub Below : Type 1\nBelow = Type 0\n\n{data}");
    let scratch = in_modules(&[("B", "A")], || recorded("A.B", &joined, &[]));
    let warm = in_modules(&[("B", "A")], || recorded("A.B", &joined, &slices(&alone)));
    let b = &scratch.report.decls[1];
    assert_eq!((b.name.as_str(), b.status), ("B", Status::Rejected));
    assert!(
        b.errors[0]
            .message
            .finding()
            .contains("a module named `A.B`, or under it, was begun earlier"),
        "{}",
        b.errors[0].message.finding()
    );
    assert_eq!(report_lines(&warm), report_lines(&scratch));
    let spellings = |f: &Finished| -> Vec<String> {
        f.exports.names.iter().map(|i| i.spelling.clone()).collect()
    };
    assert_eq!(spellings(&warm), ["B", "Below", "b"]);
    assert_eq!(spellings(&warm), spellings(&scratch));
    // the type first: the module is not begun
    MODULES_REFUSED.set(Vec::new());
    let fin = in_modules(&[("after", "A.B.C")], || {
        recorded(
            "A",
            &format!("{data}\nabbrev after : Type 1\nafter = Type 0\n"),
            &[],
        )
    });
    let refused = MODULES_REFUSED.take();
    assert_eq!(refused.len(), 1);
    assert!(
        refused[0].contains("`A.B` is a data type or a record this session already holds"),
        "{refused:?}"
    );
    assert!(fin.globals.lookup("A.after").is_some());
}

/// A row the kernel did not admit is named after its own module whichever group first mentions
/// it. Here the rejected `D`'s constructor `c` is a candidate for the `c` that `u` writes, so it is
/// in `u`'s key: the run from records finds `u`'s record under the key the first run gave it.
#[test]
fn an_unadmitted_row_is_named_after_its_own_module() {
    let src = "data D : Type 0 where\n  c : (D → D) → D\n\ndata E : Type 0 where\n  e : E\n\nabbrev k : E\nk = e\n\ndata F : Type 0 where\n  c : F\n\nabbrev u : F\nu = c\n";
    let cold = in_modules(&[("F", "B")], || recorded("A", src, &[]));
    let first = packs(&cold);
    let warm = in_modules(&[("F", "B")], || recorded("A", src, &slices(&first)));
    assert_eq!(reused(&warm), ["E", "k", "F", "u"]);
    assert_eq!(report_lines(&warm), report_lines(&cold));
    assert_eq!(packs(&warm), first);
}

/// What a front end holds after a run: the export set by spelling, id and fixity.
fn exported(fin: &Finished) -> Vec<(String, u32, Option<crate::ast::Fixity>)> {
    (fin.exports.names.iter())
        .map(|i| (i.spelling.clone(), i.global.0, i.fixity))
        .collect()
}

/// Every kind of declaration that declares more than one name is installed: a record with its
/// fields, a data type with its constructors.
#[test]
fn a_record_and_its_fields_are_installed() {
    let text = "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nrecord Pair : Type 0 where\n  fst : ℕ\n  snd : ℕ\n\nabbrev swap : Pair → Pair\nswap p = record { fst = p.snd; snd = p.fst }\n";
    let cold = recorded("M", text, &[]);
    assert!(
        cold.report
            .decls
            .iter()
            .all(|d| d.status == Status::Admitted),
        "{:?}",
        report_lines(&cold)
    );
    let warm = recorded("M", text, &slices(&packs(&cold)));
    assert_eq!(reused(&warm), ["ℕ", "Pair", "swap"]);
    assert_eq!(kernel_items(&warm), kernel_items(&cold));
    assert_eq!(exported(&warm), exported(&cold));
}

/// An admitted declaration's note comes back where the declaration now stands.
#[test]
fn a_note_moves_with_its_installed_declaration() {
    let text = "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nabbrev idle : Type 1\nidle = Type 0\n\nℕ-isSet : IsSet ℕ\nunfolding idle\nℕ-isSet = hlevel\n";
    let first = recorded("M", text, &[]);
    let noted = |f: &Finished| {
        let d = (f.report.decls.iter())
            .find(|d| d.name == "ℕ-isSet")
            .expect("it");
        assert_eq!(d.status, Status::Admitted, "{:?}", d.errors);
        assert!(d.notes[0].1.starts_with("`idle` is an"), "{:?}", d.notes);
        d.notes[0].0
    };
    let moved = format!("abbrev front : Type 1\nfront = Type 0\n\n{text}");
    let warm = recorded("M", &moved, &slices(&packs(&first)));
    assert!(reused(&warm).contains(&"ℕ-isSet"), "{:?}", reused(&warm));
    let scratch = recorded("M", &moved, &[]);
    assert_eq!(report_lines(&warm), report_lines(&scratch));
    assert_ne!(noted(&warm), noted(&first));
}

/// Modules without records: the kernel names are the recording run's, and a refused
/// `next_module` changes nothing, with records or without.
#[test]
fn modules_are_begun_the_same_with_and_without_records() {
    let text = format!("{FILE_N}\n{FILE_B}");
    // (`Nat` a second time and a bad name are refused before `not`, which stays `Bool`'s)
    let at: &'static [(&'static str, &'static str)] = &[("𝔹", "Bool"), ("not", "Nat")];
    MODULES_REFUSED.set(Vec::new());
    let bare = in_modules(at, || {
        through_the_entry("Nat", &text, &[], &mut NoModules).0
    });
    let cold = in_modules(at, || recorded("Nat", &text, &[]));
    assert_eq!(MODULES_REFUSED.take().len(), 2);
    assert!(bare.globals.lookup("Bool.not").is_some());
    assert_eq!(kernel_items(&bare), kernel_items(&cold));
    assert_eq!(report_lines(&bare), report_lines(&cold));
    assert_eq!(exported(&bare), exported(&cold));
    assert_eq!(
        (cold.records.iter())
            .map(|r| (r.module.as_str(), r.made))
            .collect::<Vec<_>>(),
        [("Nat", 2), ("Bool", 2)]
    );
    let warm = in_modules(at, || recorded("Nat", &text, &slices(&packs(&cold))));
    MODULES_REFUSED.set(Vec::new());
    assert_eq!(reused(&warm).len(), 4);
    assert_eq!(exported(&warm), exported(&bare));
}

/// The pack of a module the run never begins is neither used nor given back; what is installed is
/// on trust in every module of the entry.
#[test]
fn the_pool_goes_by_module() {
    let text = format!("{FILE_N}\n{FILE_B}");
    let at: &'static [(&'static str, &'static str)] = &[("𝔹", "Bool")];
    let handed = packs(&in_modules(at, || recorded("Nat", &text, &[])));
    let alone = recorded("Nat", FILE_N, &slices(&handed));
    assert_eq!(reused(&alone), ["ℕ", "add"]);
    assert_eq!(alone.records.len(), 1);
    let trusted = in_modules(at, || recorded("Nat", &text, &slices(&handed)));
    let report = crate::session::trust_but_for_idle_axioms(&trusted.globals);
    for name in ["Nat.add", "Bool.not"] {
        assert!(
            report.on_trust.iter().any(|n| &**n == name),
            "{name}: {report:?}"
        );
    }
}

/// `bytes` with the rows of the record that declares `name` rewritten by `how`.
fn with_rows_rewritten(bytes: &[u8], name: &str, how: &dyn Fn(String) -> String) -> Vec<u8> {
    with_record_rewritten(bytes, name, &|r| {
        r.rows = crate::records::Rows(
            serde_json::from_str(&how(r.rows.0.to_string())).expect("still JSON"),
        );
    })
}

/// `bytes` with the record that declares `name` changed by `how`.
fn with_record_rewritten(
    bytes: &[u8],
    name: &str,
    how: &dyn Fn(&mut crate::records::Record),
) -> Vec<u8> {
    let (pack, _) = crate::records::Pack::decode(bytes).expect("a pack");
    let mut forged = pack.emptied();
    let mut hit = 0;
    for r in pack.records() {
        let mut r = r.clone();
        if r.rows.names().contains(&name) {
            hit += 1;
            how(&mut r);
        }
        forged.put(r);
    }
    assert_eq!(hit, 1);
    forged.encode()
}

/// Wrong bytes. A record with no row for a name its group declares, or with no report at all, is
/// declined before anything enters. One whose items enter and whose rows then do not is declined
/// too, and the kernel withdraws the items. Each time the group is elaborated, and the run ends as a
/// run that was handed no records ends. The record that it makes of the group stands in the wrong
/// one's place in its bytes.
#[test]
fn a_record_that_does_not_fit_its_group() {
    let text = "abbrev one : Type 1\none = Type 0\n\nabbrev uses : Type 1\nuses = one\n";
    let good = packs(&recorded("M", text, &[])).remove(0);
    let scratch = recorded("M", text, &[]);

    let rowless = with_rows_rewritten(&good, "one", &|rows| {
        rows.replace("\"name\":\"one\"", "\"name\":\"other\"")
            .replace("\"scope_name\":\"one\"", "\"scope_name\":\"other\"")
    });
    let run = recorded("M", text, &[&rowless]);
    assert!(!reused(&run).contains(&"one"));
    assert_eq!(report_lines(&run), report_lines(&scratch));
    assert_eq!(kernel_items(&run), kernel_items(&scratch));
    assert_eq!(run.records[0].dropped, 0);

    let reportless = with_record_rewritten(&good, "one", &|r| {
        r.report = crate::records::ReportJson(serde_json::json!([]));
    });
    let run = recorded("M", text, &[&reportless]);
    assert!(!reused(&run).contains(&"one"));
    assert_eq!(report_lines(&run), report_lines(&scratch));
    assert_eq!(kernel_items(&run), kernel_items(&scratch));

    let misbound = with_rows_rewritten(&good, "one", &|rows| rows.replace("M.one", "M.absent"));
    assert_ne!(misbound, good);
    let run = recorded("M", text, &[&misbound]);
    assert_eq!(
        declined(&run, "one"),
        "its items were admitted but its rows did not enter: no definition M.absent after loading"
    );
    assert_eq!(reused(&run), ["uses"]);
    assert_eq!(report_lines(&run), report_lines(&scratch));
    assert_eq!(exported(&run), exported(&scratch));
    // (the kernel holds `M.one` once, and checked: what the record brought on trust has gone)
    assert_eq!(kernel_items(&run), kernel_items(&scratch));
    assert_eq!(on_trust(&run), ["M.uses"]);
    let records = &run.records[0];
    assert_eq!(
        (records.installed, records.made, records.dropped),
        (1, 1, 0)
    );
    let one = &run.report.group_records[0];
    assert_eq!(
        (one.name.as_str(), one.installed, one.admitted),
        ("one", false, true)
    );
    let next = recorded("M", text, &slices(&packs(&run)));
    assert_eq!(reused(&next), ["one", "uses"]);
    assert_eq!(kernel_items(&next), kernel_items(&scratch));
}

/// The same where the group declared several names and some of their rows had entered when the
/// rest did not: the rows that entered are taken out again, and the group is elaborated. What
/// stands below it is installed over it as over an installed group, a mention of a field by name
/// too.
#[test]
fn rows_that_stop_entering_half_way_are_taken_out_and_the_group_is_elaborated() {
    let text = "data B : Type 0 where\n  t : B\n\nrecord R : Type 0 where\n  f : B\n  g : B\n\nabbrev mk : R\nmk = record { f = t ; g = t }\n\nabbrev uses : B\nuses = mk.g\n\nabbrev via : B\nvia = R.g mk\n";
    let scratch = recorded("M", text, &[]);
    let good = packs(&scratch).remove(0);
    assert!(
        scratch
            .report
            .decls
            .iter()
            .all(|d| d.status == Status::Admitted)
    );
    // the LAST field's row names a projection that is not there
    let misbound = with_rows_rewritten(&good, "R", &|rows| rows.replace("M.R.g", "M.R.absent"));
    assert_ne!(misbound, good);
    let run = recorded("M", text, &[&misbound]);
    let status = |name: &str| {
        let d = run.report.decls.iter().find(|d| d.name == name).unwrap();
        (d.status, d.reused)
    };
    assert_eq!(status("R"), (Status::Admitted, false));
    let why = declined(&run, "R");
    assert!(
        why.starts_with("its items were admitted but its rows did not enter: ")
            && why.contains("M.R.absent"),
        "{why}"
    );
    for name in ["B", "mk", "uses", "via"] {
        assert_eq!(status(name), (Status::Admitted, true), "{name}");
    }
    assert_eq!(report_lines(&run), report_lines(&scratch));
    assert_eq!(exported(&run), exported(&scratch));
    // (the kernel holds each of the record's items once, and checked)
    assert_eq!(kernel_items(&run), kernel_items(&scratch));
    let of_r: Vec<String> = (on_trust(&run).into_iter())
        .filter(|n| n.starts_with("M.R"))
        .collect();
    assert_eq!(of_r, Vec::<String>::new());
    let records = &run.records[0];
    assert_eq!(
        (records.installed, records.made, records.dropped),
        (4, 1, 0)
    );
    let next = recorded("M", text, &slices(&packs(&run)));
    assert_eq!(reused(&next), ["B", "R", "mk", "uses", "via"]);
    assert_eq!(report_lines(&next), report_lines(&scratch));
    assert_eq!(kernel_items(&next), kernel_items(&scratch));
}

/// What each report says of its group's record ([`crate::session::DeclReport::record`]), case by case.
#[test]
fn a_report_says_what_became_of_its_group_s_record() {
    use crate::records::ReadKind;
    use crate::session::{NotUsed, RecordFrom, RecordUse};
    let of = |fin: &Finished, name: &str| {
        let d = fin.report.decls.iter().find(|d| d.name == name);
        d.unwrap_or_else(|| panic!("no report of {name}"))
            .record
            .clone()
    };
    let all = |fin: &Finished, want: RecordUse| {
        for d in &fin.report.decls {
            assert_eq!(d.record, want, "{}", d.name);
        }
    };
    let from = RecordFrom::CacheDirectory;
    let stale = |read, name: &str| RecordUse::NotInstalled {
        from,
        why: NotUsed::Stale {
            read,
            name: name.to_string(),
        },
    };
    let installed = || RecordUse::Installed { from };
    let text = "data B : Type 0 where\n  t : B\n\ndata C : Type 0 where\n  u : C\n\nabbrev A : Type 0\nA = B\n\nabbrev x : A\nx = t\n\nabbrev k : B\nk = t\n\nabbrev y : B\ny = k\n";

    // no records are taken: nothing is asked
    let (bare, _) = through_the_entry("M", text, &[], &mut NoModules);
    all(&bare, RecordUse::NotAsked);
    // none were handed over: the count stays 0, though the run makes records as it goes
    let cold = recorded("M", text, &[]);
    all(&cold, RecordUse::NotFound { given: 0 });
    let first = packs(&cold).remove(0);
    let other = packs(&recorded("N", "abbrev z : Type 1\nz = Type 0\n", &[])).remove(0);

    // installed, whatever else is handed over
    all(&recorded("M", text, &[&first]), installed());
    all(&recorded("M", text, &[&other, &first, &first]), installed());

    // A's text is another: no record matches it, of the six that were given; x, which unfolds A,
    // has a record whose read of A's body is stale; the rest are installed
    let body = recorded("M", &text.replace("A = B", "A = C"), &[&other, &first]);
    assert_eq!(of(&body, "A"), RecordUse::NotFound { given: 6 });
    assert_eq!(of(&body, "x"), stale(ReadKind::Body, "M.A"));
    assert_eq!(of(&body, "x").word(), "stale-body");
    for name in ["B", "C", "k", "y"] {
        assert_eq!(of(&body, name), installed(), "{name}");
    }
    // k's type is another: a scope read covers the type too (crate::incr::key::rhash)
    let scope = recorded(
        "M",
        &text.replace("abbrev k : B\nk = t", "abbrev k : C\nk = u"),
        &[&first],
    );
    assert_eq!(of(&scope, "y"), stale(ReadKind::Scope, "M.k"));
    let said = of(&scope, "y").sentence().unwrap();
    assert!(
        said.starts_with("how `M.k` resolves here, its type, its declared shape (")
            && said.ends_with(", or it is gone"),
        "{said}"
    );

    // a record that does not fit its group is declined, and the group elaborated
    let rowless = with_rows_rewritten(&first, "A", &|rows| {
        rows.replace("\"name\":\"A\"", "\"name\":\"other\"")
            .replace("\"scope_name\":\"A\"", "\"scope_name\":\"other\"")
    });
    let declined = recorded("M", text, &[&rowless]);
    let RecordUse::NotInstalled {
        from: RecordFrom::CacheDirectory,
        why: NotUsed::Declined(why),
    } = of(&declined, "A")
    else {
        panic!("{:?}", of(&declined, "A"))
    };
    assert_eq!(of(&declined, "A").sentence(), Some(why));
    assert_eq!(
        declined
            .report
            .decls
            .iter()
            .find(|d| d.name == "A")
            .unwrap()
            .status,
        Status::Admitted
    );

    // a group submitted twice meets its record again: the one handed over, or, in a run that was
    // handed none, the one that this run made. (Its name is taken, so the record is declined.)
    let k_twice = |earlier: &[&[u8]]| -> Vec<(RecordUse, &'static str)> {
        TWICE.set(Some("k"));
        let fin = recorded("M", text, earlier);
        TWICE.set(None);
        (fin.report.decls.iter())
            .filter(|d| d.name == "k")
            .map(|d| (d.record.clone(), d.record.word()))
            .collect()
    };
    let from_of = |r: &RecordUse| match r {
        RecordUse::NotInstalled { from, .. } => Some(*from),
        _ => None,
    };
    let warm = k_twice(&[&first]);
    assert_eq!(
        (warm.len(), &warm[0].0, warm[1].1),
        (2, &installed(), "declined")
    );
    assert_eq!(from_of(&warm[1].0), Some(from));
    let cold = k_twice(&[]);
    assert_eq!(
        (cold.len(), cold[0].1, cold[1].1),
        (2, "no-records", "declined")
    );
    assert_eq!(from_of(&cold[1].0), Some(RecordFrom::ThisRun));

    // one whose install fails after its items went in is declined too, and the group elaborated
    let misbound = with_rows_rewritten(&first, "A", &|rows| rows.replace("M.A", "M.absent"));
    let late = recorded("M", text, &[&other, &misbound]);
    assert_eq!(
        of(&late, "A"),
        RecordUse::NotInstalled {
            from,
            why: NotUsed::Declined(
                "its items were admitted but its rows did not enter: no definition M.absent after loading"
                    .to_string()
            )
        }
    );
    assert_eq!(of(&late, "A").word(), "declined");
    let a = late.report.decls.iter().find(|d| d.name == "A").unwrap();
    assert_eq!((a.status, a.reused), (Status::Admitted, false));
    assert_eq!(late.records[0].dropped, 0);
}

/// Every report of a group that gives several says the same of the group's record: a mutual block's
/// members, elaborated, installed, and elaborated over a stale
/// record.
#[test]
fn every_report_of_a_group_says_the_same_of_its_record() {
    use crate::records::ReadKind;
    use crate::session::{NotUsed, RecordFrom, RecordUse};
    let text = "data B : Type 0 where\n  t : B\n\nmutual\n  data E : Type 0 where\n    ez : E\n    es : O → E\n  data O : Type 0 where\n    os : E → O\n    ob : B → O\n\nabbrev mutual\n  evenE : E → B\n  evenE ez = t\n  evenE (es y) = oddO y\n  oddO : O → B\n  oddO (os x) = evenE x\n  oddO (ob b) = b\n";
    let said = |fin: &Finished| -> Vec<(String, RecordUse)> {
        (fin.report.decls.iter())
            .map(|d| (d.name.clone(), d.record.clone()))
            .collect()
    };
    let cold = recorded("M", text, &[]);
    let names: Vec<String> = said(&cold).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["B", "E", "O", "evenE", "oddO"]);
    for (name, r) in said(&cold) {
        assert_eq!(r, RecordUse::NotFound { given: 0 }, "{name}");
    }
    let first = packs(&cold).remove(0);
    let from = RecordFrom::CacheDirectory;
    for (name, r) in said(&recorded("M", text, &[&first])) {
        assert_eq!(r, RecordUse::Installed { from }, "{name}");
    }
    // B has one more constructor; three groups, so three records, though the pack is handed over twice
    let edited = text.replace("  t : B\n", "  t : B\n  t2 : B\n");
    for (name, r) in said(&recorded("M", &edited, &[&first, &first])) {
        let why = NotUsed::Stale {
            read: ReadKind::Scope,
            name: "M.B".to_string(),
        };
        match name.as_str() {
            "B" => assert_eq!(r, RecordUse::NotFound { given: 3 }),
            _ => assert_eq!(r, RecordUse::NotInstalled { from, why }, "{name}"),
        }
    }
}

/// One group submitted twice, whose declaration has a NUMBERED auxiliary (`<decl>.@<k>`, a shared part of
/// a compiled match): the second is rejected in words, in a debug build too.
#[test]
fn a_group_with_a_numbered_auxiliary_submitted_twice_is_rejected_in_words() {
    let text = "data N : Type 0 where\n  z : N\n  s : N → N\n\nabbrev half : N → N\nhalf z = z\nhalf (s z) = z\nhalf (s (s n)) = s (half n)\n";
    TWICE.set(Some("half"));
    let fin = recorded("M", text, &[]);
    TWICE.set(None);
    let both: Vec<_> = (fin.report.decls.iter())
        .filter(|d| d.name == "half")
        .collect();
    assert_eq!(both.len(), 2);
    assert_eq!(both[0].status, Status::Admitted);
    let numbered = |a: &crate::session::AuxReport| antt_text::names::numbered_by_antt(&a.name);
    assert!(
        both[0].auxiliary.iter().any(numbered),
        "the text no longer gives a numbered auxiliary, so it tests nothing here"
    );
    assert_eq!(both[1].status, Status::Rejected);
    assert_eq!(both[1].errors[0].kind.name(), "DuplicateDefinition");
    let words = &both[1].errors[0].message.finding();
    assert!(words.contains("`half` is declared twice"), "{words}");
}

/// A sealed definition submitted twice is refused for its own symbol, not for its module.
#[test]
fn a_sealed_definition_submitted_twice_is_refused_for_its_symbol() {
    TWICE.set(Some("one"));
    let fin = recorded(
        "M",
        "data N : Type 0 where\n  z : N\n\none : N\none = z\n",
        &[],
    );
    TWICE.set(None);
    let again = fin.report.decls.last().expect("the second");
    let words = again.errors[0].message.finding();
    assert!(words.contains("`M.@{one}` is already taken"), "{words}");
}

/// The part of the goal beside a refusal is that of the innermost term, also where an argument is inferred.
#[test]
fn the_part_of_the_goal_is_the_innermost_terms() {
    use crate::elab::error::Related;
    let head = "data N : Type 0 where\n  z : N\n  s : N → N\n\ndata Tr : N → Type 0 where\n  st : {b : N} → Tr (s b) → Tr b\n\n\
                axiom g : N → Tr (s z)\n\naxiom m : {b : N} → Tr (s b) → Tr (s b) → Tr b\n\nh : N → Tr z\n";
    for (body, part) in [
        ("st (st z)", "z"),
        ("st x", "x"),
        ("st (s z)", "s z"),
        ("st (g st)", "g st"),
        ("m (g x) z", "z"),
        ("st (st (λ y. y))", "λ y. y"),
    ] {
        let text = format!("{head}h x = {body}\n");
        let mut options = CheckOptions::on(UNLIMITED);
        let (of, place) = ("T.Tr".into(), crate::session::ArgumentPlace::FromTheEnd(0));
        (options.parts_of_the_goal).push(crate::session::WantedArgument { of, place });
        let c = crate::session::check_with(&text, "T", &mut crate::session::NoModules, options);
        let refused = &c.decls.last().expect("h").errors[0];
        let at = refused.related.iter().find_map(|it| match it {
            Related::PartOfTheGoal(it) => Some(it.at.text(&text)),
            _ => None,
        });
        assert_eq!(at, Some(part), "{body}");
    }
}

/// A record handed over that has gone stale is replaced by the one that this run makes. Met again,
/// that one is this run's.
#[test]
fn a_record_that_this_run_put_in_the_place_of_a_handed_one_is_this_run_s() {
    use crate::session::{NotUsed, RecordFrom, RecordUse};
    let text = "data B : Type 0 where\n  t : B\n\nabbrev k : B\nk = t\n";
    let first = packs(&recorded("M", text, &[])).remove(0);
    TWICE.set(Some("k"));
    let edited = text.replace("  t : B\n", "  t : B\n  u : B\n");
    let fin = recorded("M", &edited, &[&first]);
    TWICE.set(None);
    let k: Vec<&RecordUse> = (fin.report.decls.iter())
        .filter(|d| d.name == "k")
        .map(|d| &d.record)
        .collect();
    let [
        RecordUse::NotInstalled {
            from: RecordFrom::CacheDirectory,
            why: NotUsed::Stale { .. },
        },
        RecordUse::NotInstalled {
            from: RecordFrom::ThisRun,
            why: NotUsed::Declined(_),
        },
    ] = k[..]
    else {
        panic!("{k:?}")
    };
}

/// A run that installs nothing is as clean as the kernel's own report: a hole spoils both. Under
/// records that antt wrote it lists each installed group and is not clean, though the kernel's
/// report is. The entry lists them from the first on. A group whose record was declined is
/// elaborated, and is not listed, though the record's items had gone into the kernel.
#[test]
fn a_run_lists_the_groups_it_installed_and_is_clean_only_without_any() {
    let text = "data B : Type 0 where\n  t : B\n\nabbrev k : B\nk = t\n\nabbrev y : B\ny = k\n";
    let (bare, _) = through_the_entry("M", text, &[], &mut NoModules);
    let cold = recorded("M", text, &[]);
    for fin in [&bare, &cold] {
        assert!(fin.is_clean());
        assert!(fin.elaboration_from_records().is_empty());
        assert!(fin.elaboration_from_cache().is_empty());
    }
    let first = packs(&cold).remove(0);

    let warm = recorded("M", text, &[&first]);
    assert_eq!(warm.elaboration_from_records(), ["B", "k", "y"]);
    assert!(!crate::session::kernel::is_clean(
        &crate::session::trust_but_for_idle_axioms(&warm.globals)
    ));
    assert!(!warm.is_clean());

    // (`k` has one more space than when it was recorded, so no record matches it)
    INSTALLED_SO_FAR.set(Some(Vec::new()));
    let edited = recorded("M", &text.replace("k = t", "k =  t"), &[&first]);
    let so_far = INSTALLED_SO_FAR.take().expect("set above");
    let said = |i: usize| (so_far[i].0.as_str(), so_far[i].1.as_str());
    assert_eq!((said(0), said(1)), (("B", "B"), ("k", "B")));
    assert!(!edited.elaboration_from_records().contains(&"k"));
    assert!(!edited.is_clean());

    let misbound = with_rows_rewritten(&first, "k", &|rows| rows.replace("M.k", "M.absent"));
    let run = recorded("M", text, &[&misbound]);
    assert!(declined(&run, "k").starts_with("its items were admitted but"));
    assert_eq!(run.elaboration_from_records(), ["B", "y"]);
    let held = on_trust(&run);
    assert!(
        held.iter().any(|n| n == "M.y") && !held.iter().any(|n| n == "M.k"),
        "{held:?}"
    );

    let opts = CheckOptions {
        allow_holes: true,
        ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
    };
    let holed = "abbrev h : Type 1\nh = ?\n";
    let holed = driven(
        "M",
        holed,
        Some(&[]),
        &mut NoModules,
        None,
        None,
        opts,
        None,
    );
    let holed = holed.expect("drives").0;
    assert!(holed.elaboration_from_records().is_empty());
    assert!(
        !crate::session::kernel::is_clean(&crate::session::trust_but_for_idle_axioms(
            &holed.globals
        )) && !holed.is_clean()
    );
}

/// Each submit says whether its own group was installed. So does that of an `open`, which has no
/// report to say it. A group whose record was declined says no, though the record's items had gone
/// into the kernel. So does one that is turned away before anything is looked up, whatever the
/// group before it said.
#[test]
fn a_submit_says_whether_its_group_was_installed() {
    let text = "data B : Type 0 where\n  t : B\n\nrecord W : Type 0 where\n  f : B\n\nabbrev w : W\nw = record { f = t }\n\nopen w use f\n\nabbrev y : B\ny = f\n";
    let spoiling = |text: &str, earlier: Option<&[&[u8]]>, spoil: Spoil| {
        INSTALLED_SO_FAR.set(Some(Vec::new()));
        let records = earlier.map(|earlier| Records { earlier });
        let opts = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
        let fin = driven(
            "M",
            text,
            Some(&[]),
            &mut NoModules,
            spoil,
            None,
            opts,
            records,
        );
        let fin = fin.expect("drives").0;
        let said = INSTALLED_SO_FAR.take().expect("set above");
        let said: Vec<bool> = said
            .into_iter()
            .map(|(_, _, installed)| installed)
            .collect();
        (fin, said)
    };
    assert_eq!(spoiling(text, None, None).1, [false; 5]);
    let (cold, said) = spoiling(text, Some(&[]), None);
    assert_eq!(said, [false; 5]);
    let first = packs(&cold).remove(0);

    let (warm, said) = spoiling(text, Some(&[&first]), None);
    assert_eq!(said, [true; 5]);
    assert_eq!(warm.report.decls.len(), 4, "the `open` has no report");

    // (`w` has one more space than when it was recorded, so no record matches it)
    let (_, said) = spoiling(&text.replace("f = t", "f =  t"), Some(&[&first]), None);
    assert_eq!(said[..3], [true, true, false]);

    let misbound = with_rows_rewritten(&first, "w", &|rows| rows.replace("M.w", "M.absent"));
    let (late, said) = spoiling(text, Some(&[&misbound]), None);
    assert!(declined(&late, "w").starts_with("its items were admitted but"));
    assert_eq!(said, [true, true, false, true, true]);

    // (`w` names a constructor with no candidate: the entry refuses the group as malformed)
    let no_candidate: fn(&mut Scoped) = |g| {
        use crate::ast::{Head, Tm};
        rewrite_first(g, &|t| {
            matches!(t, Tm::Head(Head::Con(_))).then(|| Tm::Head(Head::Con(Vec::new())))
        })
    };
    let (_, said) = spoiling(text, Some(&[&first]), Some(("w", no_candidate)));
    assert_eq!(said[..3], [true, true, false]);
}

/// An import that was loaded from the cache directory is listed, and the run is not clean.
#[test]
fn a_run_lists_the_imports_it_took_from_the_cache() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/surface/libraries/incr/src/Top.antt");
    let src = std::fs::read_to_string(&path).expect("readable");
    let dir = std::env::temp_dir().join(format!("antt-entry-taken-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let run = || {
        let (module, mut modules) =
            crate::session::resolver_for(&path, antt_terms::StackBudget::UNLIMITED)
                .expect("a project");
        let cache = Some(crate::session::Cache {
            dir: dir.clone(),
            threads: 0,
        });
        let opts = CheckOptions {
            cache,
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        (driven(&module, &src, None, &mut *modules, None, None, opts, None).expect("drives")).0
    };
    let cold = run();
    assert!(cold.elaboration_from_cache().is_empty() && cold.is_clean());
    let warm = run();
    assert!(warm.imported.iter().all(|m| m.group_records.is_empty()));
    // (with only their record files left in the cache, each import's groups are installed)
    for f in std::fs::read_dir(&dir).expect("the cache").flatten() {
        if f.file_name().to_string_lossy().ends_with(".oantt") {
            std::fs::remove_file(f.path()).expect("removed");
        }
    }
    let from_records = run();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        from_records
            .imported
            .iter()
            .all(|m| !m.group_records.is_empty())
    );
    // (a program with no build id, as the tests are on Windows, keeps no built-in modules)
    let derive = crate::tests::has_a_build_id().then_some("Prim.Derive");
    let imports = ["incr.Base", "incr.Defs", "incr.Mid"];
    for fin in [&warm, &from_records] {
        assert_eq!(
            fin.elaboration_from_cache(),
            Vec::from_iter(derive.into_iter().chain(imports))
        );
        assert!(fin.elaboration_from_records().is_empty());
        assert!(
            !crate::session::kernel::is_clean(&crate::session::trust_but_for_idle_axioms(
                &fin.globals
            )) && !fin.is_clean()
        );
    }
}

/// A record that also holds rows, or a table of derived definitions, for an earlier group's items is
/// declined, and its group is elaborated. Each time the record of `g` brings them, and `R` and `w` have
/// no record. In the first case the rows make another argument of the field `f` implicit.
#[test]
fn a_record_with_rows_for_an_earlier_group_s_items_is_declined() {
    use serde_json::{Value, json};
    let text = "data B : Type 0 where\n  t : B\n\nrecord R : Type 0 where\n  f : {a : B} → (b : B) → Id B a t → B\n\nabbrev k : B\nk = t\n\nabbrev g : Type 1\ng = Type 0\n\nabbrev w : R → B\nw r = r.f t refl\n";
    let scratch = recorded("M", text, &[]);
    assert!((scratch.report.decls.iter()).all(|d| d.status == Status::Admitted));
    let (good, _) = crate::records::Pack::decode(&packs(&scratch)[0]).expect("a pack");
    let of = |name: &str, list: &str| -> Vec<Value> {
        let r = (good.records().iter()).find(|r| r.rows.names().first() == Some(&name));
        (r.expect("recorded").rows.0[list].as_array().unwrap()).clone()
    };
    // (a field's or constructor's row names its type's row by index among the record's rows:
    // added after the one row of `g`, the type's row is at index 1)
    let (mut misread, mut sort_and_con) = (of("R", "globals"), of("B", "globals"));
    misread[1]["kind"]["field"] = json!(1);
    sort_and_con[1]["kind"]["con"] = json!(1);
    assert_eq!(misread[1]["telescope"], json!([null, "a", null, null]));
    misread[1]["telescope"] = json!([null, null, "b", null]);
    let mut behind_another_name = of("R", "globals")[..1].to_vec();
    behind_another_name[0]["kernel"] = json!({"data": "M.nothing", "record": "M.R"});
    let mut field_first = vec![misread[1].clone(), misread[0].clone()];
    field_first[0]["kind"]["field"] = json!(2);
    for (list, extra, held) in [
        ("globals", misread, "M.R"),
        ("globals", behind_another_name, "M.R"),
        ("globals", field_first, "M.R.f"),
        ("globals", of("k", "globals"), "M.k"),
        ("globals", sort_and_con, "M.B"),
        ("derived", of("B", "derived"), "M.B"),
    ] {
        assert!(!extra.is_empty(), "{held}");
        let mut forged = good.emptied();
        for r in good.records() {
            let mut r = r.clone();
            match r.rows.names()[..] {
                ["R", ..] | ["w"] => continue,
                ["g"] => (r.rows.0[list].as_array_mut().unwrap()).extend(extra.clone()),
                _ => {}
            }
            forged.put(r);
        }
        let run = recorded("M", text, &[&forged.encode()]);
        assert_eq!(run.elaboration_from_records(), ["B", "k"], "{list} {held}");
        let g = run.report.decls.iter().find(|d| d.name == "g").unwrap();
        let crate::session::RecordUse::NotInstalled {
            why: crate::session::NotUsed::Declined(why),
            ..
        } = &g.record
        else {
            panic!("{list} {held}: {:?}", g.record)
        };
        assert!(why.contains(&format!("one describes `{held}`")), "{why}");
        assert_eq!(report_lines(&run), report_lines(&scratch), "{list} {held}");
        assert_eq!(kernel_items(&run), kernel_items(&scratch), "{list} {held}");
    }
}

/// A record with a place outside its group's own text is declined, and its group is elaborated. The
/// place is the name of `k`, for each kind of place that a report holds and for the site of a row
/// added for a definition that the record does bring; then the text's first byte.
#[test]
fn a_record_with_a_place_outside_its_group_s_text_is_declined() {
    use serde_json::json;
    let text = "data B : Type 0 where\n  t : B\n\nabbrev h : B\nh = ?\n\nabbrev k : B\nk = t\n";
    let run = |earlier: &[&[u8]]| {
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let records = Some(Records { earlier });
        let fin = driven(
            "M",
            text,
            Some(&[]),
            &mut NoModules,
            None,
            None,
            opts,
            records,
        );
        fin.expect("drives").0
    };
    let scratch = run(&[]);
    let good = packs(&scratch).remove(0);
    assert_eq!(run(&[&good]).elaboration_from_records(), ["B", "h", "k"]);
    // (a record's places are counted from its group's first byte)
    let k_from = |group: &str| {
        let k = text.find("k :").unwrap() - text.find(group).unwrap();
        json!([k, k + 1])
    };
    let derived = (scratch.globals.defs().iter().flatten())
        .find_map(|d| d.name.strip_prefix("M."))
        .expect("a definition derived for `B`");
    assert!(derived.starts_with("B."), "{derived}");
    type Forgery<'a> = &'a dyn Fn(&mut crate::records::Record);
    let forgeries: [(&str, Forgery<'_>); 6] = [
        ("h", &|r| r.report.0[0]["span"] = k_from("h :")),
        ("h", &|r| {
            r.report.0[0]["notes"] = json!([[k_from("h :"), "tactic", "a note"]])
        }),
        ("h", &|r| r.report.0[0]["goals"][0]["span"] = k_from("h :")),
        ("h", &|r| {
            r.report.0[0]["goals"][0]["waiting"] = json!([[k_from("h :"), "a name"]])
        }),
        ("B", &|r| {
            r.rows.0["globals"].as_array_mut().unwrap().push(json!({
                "name": derived, "scope_name": derived, "kind": "def", "span": k_from("B :"),
                "kernel": {"def": format!("M.{derived}")},
                "levels": [], "telescope": [], "determined": [], "module": [],
            }))
        }),
        // (a row that gives no place is read as placed at the text's first byte)
        ("k", &|r| {
            let rows = r.rows.0["globals"].as_array_mut().unwrap();
            rows.push(rows[0].clone());
            rows[1].as_object_mut().unwrap().remove("span");
        }),
    ];
    for (i, (declined, forgery)) in forgeries.into_iter().enumerate() {
        let run = run(&[&with_record_rewritten(&good, declined, forgery)]);
        assert!(!run.elaboration_from_records().contains(&declined), "{i}");
        assert_eq!(run.elaboration_from_records().len(), 2, "{i}");
        let d = (run.report.decls.iter()).find(|d| d.name == declined);
        let crate::session::RecordUse::NotInstalled {
            why: crate::session::NotUsed::Declined(why),
            ..
        } = &d.unwrap().record
        else {
            panic!("{i}: {d:?}")
        };
        assert!(why.contains("outside the group's own text"), "{i}: {why}");
        assert_eq!(report_lines(&run), report_lines(&scratch), "{i}");
        assert_eq!(kernel_items(&run), kernel_items(&scratch), "{i}");
    }
}

/// The writer makes no record with a row for an item admitted before its group. No group that antt
/// elaborates has such a row, so the test fills in `Before` by hand: it gives the rows of `a` and `b`
/// as one group's, and the definition `a` as admitted before that group.
#[test]
fn no_record_is_made_with_a_row_for_an_item_admitted_before_its_group() {
    use crate::incr::reuse::{Before, NoRecord, make_record};
    let check = |text| {
        check_with(
            text,
            "M",
            &mut NoModules,
            CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
        )
    };
    let text = "abbrev a : Type 1\na = Type 0\n\nabbrev b : Type 1\nb = Type 0\n";
    let (nothing, c) = (check(""), check(text));
    let rows = c.table.entered_since(nothing.table.mark());
    assert_eq!(rows.len(), 2);
    let made = make_record(
        antt_text::hash::Sha256::digest(b"a key"),
        Default::default(),
        &c.globals,
        &c.table,
        &crate::scope::GlobalTable::default(),
        &Before {
            items: vec![antt_terms::globals::ItemRef::Def(
                antt_terms::syntax::DefId(c.globals.defs().len() as u32 - 1),
            )],
            rows: nothing.table.mark(),
            decls: 0,
            promised: None,
        },
        &c.decls,
        c.table.get(rows[0]).site.file,
        crate::incr::key::Extent {
            unfolds: Vec::new(),
            bytes: (0, text.len() as u32),
            tickets: Vec::new(),
        },
        (crate::artifact::ItemEncoder::default(), &Default::default()),
        "M.",
        None,
    );
    let Err(NoRecord::NotReadBack(why)) = made else {
        panic!("a record, or another refusal")
    };
    assert!(
        why.contains("the row `a` stands for an item admitted before its group"),
        "{why}"
    );
}

/// A measurement, not a test: the files named in `ANTT_RECORDS_TIMING` (separated by `:`), each driven
/// through the entry with no records, recording, and then from its records.
#[test]
#[ignore = "a measurement"]
fn records_timing() {
    use crate::session::entry::Records;
    let files = std::env::var("ANTT_RECORDS_TIMING").expect("ANTT_RECORDS_TIMING");
    let cache = std::env::temp_dir().join(format!("antt-records-timing-{}", std::process::id()));
    for f in files.split(':') {
        let path = std::path::PathBuf::from(f);
        let src = std::fs::read_to_string(&path).expect("readable");
        let cache = cache.clone();
        antt_terms::with_large_stack(move |stack| {
            let opts = || CheckOptions {
                cache: Some(crate::session::Cache {
                    dir: cache.clone(),
                    threads: 0,
                }),
                ..CheckOptions::on(stack)
            };
            let run = |what: &str, records: Option<Records<'_>>| {
                let (module, mut modules) =
                    crate::session::resolver_for(&path, antt_terms::StackBudget::UNLIMITED)
                        .expect("a project");
                SUBMIT_TIME.set(std::time::Duration::ZERO);
                let started = std::time::Instant::now();
                let (fin, _, _, _) = driven(
                    &module,
                    &src,
                    None,
                    &mut *modules,
                    None,
                    None,
                    opts(),
                    records,
                )
                .expect("drives");
                let all = started.elapsed();
                let n = fin.report.decls.len();
                let reused = fin.report.decls.iter().filter(|d| d.reused).count();
                let admitted = (fin.report.decls.iter())
                    .filter(|d| d.status == Status::Admitted)
                    .count();
                let bytes = (fin.records.into_iter().next()).map(|r| r.bytes.expect("a pack"));
                eprintln!(
                    "TIMING {} {what}: submit {:.3}s whole {:.3}s decls {n} admitted {admitted} reused {reused} on_trust {} pack {}",
                    path.file_name().unwrap().to_string_lossy(),
                    SUBMIT_TIME.get().as_secs_f64(),
                    all.as_secs_f64(),
                    fin.globals.admitted_on_trust(),
                    bytes.as_ref().map_or(0, Vec::len),
                );
                bytes
            };
            run("warmup(imports cached)", None);
            for _ in 0..2 {
                run("no-records", None);
                let pack = run("recording-cold", Some(Records::default())).expect("bytes");
                run("warm", Some(Records { earlier: &[&pack] }));
            }
        });
    }
    let _ = std::fs::remove_dir_all(&cache);
}

mod imports;
mod pooled;

/// `text` driven as module `M` under `allow_holes`, with the packs `earlier`.
fn with_holes(text: &str, earlier: &[&[u8]]) -> crate::session::entry::Finished {
    let opts = CheckOptions {
        allow_holes: true,
        ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
    };
    let records = Some(crate::session::entry::Records { earlier });
    driven(
        "M",
        text,
        Some(&[]),
        &mut NoModules,
        None,
        None,
        opts,
        records,
    )
    .expect("drives")
    .0
}

/// A host may have data types declared with nothing derived. What needs no derived definition passes, and a record of one way does not serve the other.
#[test]
fn a_host_may_ask_for_no_derived_definitions() {
    let text = "data N : Type 0 where\n  z : N\n  s : N → N\n\n\
        mutual\n  data A : Type 0 where\n    a : A\n    up : A → A\n    ab : B → A\n\n  data B : Type 0 where\n    b : A → B\n\n\
        mutual\n  f : A → N\n  f a = z\n  f (up x) = s (f x)\n  f (ab y) = g y\n\n  g : B → N\n  g (b x) = f x\n\n\
        apart : (x : A) → Path A a (up x) → ⊥\napart x e = cc\n\none : (x y : A) → Path A (up x) (up y) → Path A x y\none x y e = cc\n\n\
        deep : A → N\ndeep (up (up x)) = deep x\ndeep _ = z\n\nsame : (x y : A) → Id A (up x) (up y) → Id A x y\nsame x y refl = refl\n\nnone : (x : A) → Id A a (up x) → ⊥\nnone x = elim [ ]\n\ndata F : A → Type 0 where\n  fs : (n : A) → F n → F (up n)\n\nback : (n : A) (i j : F n) → Id (F (up n)) (fs n i) (fs n j) → Id (F n) i j\nback n i j refl = refl\n\nnamed : IsSet A\nnamed = A.set_by_fields\n\nlevel : IsSet B\nlevel = hlevel\n";
    let run = |marked: bool, earlier: &[&[u8]]| {
        let mark: fn(&mut Scoped) = |it| it.ast.derive_nothing();
        let opts = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
        let records = Some(crate::session::entry::Records { earlier });
        let spoil = marked.then_some(("A", mark));
        let ran = driven(
            "M",
            text,
            Some(&[]),
            &mut NoModules,
            spoil,
            None,
            opts,
            records,
        );
        ran.expect("drives").0
    };
    let refused = |it: &crate::session::entry::Finished| {
        let all = it
            .report
            .decls
            .iter()
            .filter(|d| d.status != Status::Admitted);
        Vec::from_iter(all.map(|d| (d.name.clone(), d.errors[0].message.to_string())))
    };
    let (plain, marked) = (run(false, &[]), run(true, &[]));
    assert_eq!(refused(&plain), []);
    let said = refused(&marked);
    let names = Vec::from_iter(said.iter().map(|it| &*it.0));
    assert_eq!(names, ["deep", "named", "level"], "{said:?}");
    assert!((marked.report.decls.iter()).all(|it| it.status != Status::Skipped));
    let told = |it: &(String, String)| it.1.contains("asked for no derived definitions");
    assert!(said[..2].iter().all(told), "{said:?}");
    let [of_plain, of_marked] = [&plain, &marked].map(|it| packs(it).remove(0));
    assert_eq!(refused(&run(false, &[&of_marked])), []);
    assert_eq!(refused(&run(true, &[&of_plain])), said);
    assert_eq!(refused(&run(true, &[&of_marked])), said);
}

/// Under `allow_holes`: the record of a definition with a hole is given one more row, for a definition that
/// its body does not bring. The first row enters, and the table notes that its definition has no body,
/// before the added row fails. The record is declined, and nothing that it wrote is left: the run
/// comes to what a run without records comes to.
#[test]
fn a_record_declined_after_a_holed_row_entered_leaves_no_note_of_it() {
    let text = "abbrev h : Type 1\nh = ?\n\nabbrev k : Type 1\nk = h\n";
    let scratch = with_holes(text, &[]);
    let good = packs(&scratch).remove(0);
    let forged = with_record_rewritten(&good, "h", &|r| {
        let mut v = r.rows.0.clone();
        let gl = v["globals"].as_array_mut().expect("a globals list");
        let mut extra = gl[0].clone();
        extra["name"] = serde_json::json!("h2");
        extra["kernel"] = serde_json::json!({"def": "M.absent"});
        gl.push(extra);
        r.rows = crate::records::Rows(v);
    });
    assert_ne!(forged, good);
    let late = with_holes(text, &[&forged]);
    assert_eq!(report_lines(&late), report_lines(&scratch));
    assert_eq!(kernel_items(&late), kernel_items(&scratch));
}

/// What a group that is handed over as data may unfold is what a text in its place might: a
/// definition of another module only if that is marked `unfoldable` where it is declared. The test is the elaborator's,
/// so it holds whoever made the group: here the group of `p` is antt's own scope checker's, and the line is put on it
/// afterward, as a host's builder would put it ([`crate::build::Group::unfold`]), past the scope checker's own test.
#[test]
fn a_handed_over_group_unfolds_what_a_text_in_its_place_might() {
    /// `unfolding g`, for the definition `g` that the group's body mentions last.
    use serde_json::{Value, json};
    /// An error's matter, as the report writes it.
    fn matter_of(e: &crate::elab::error::ElabError) -> Value {
        let mut o = json!({});
        crate::report::terms_json(&mut o, &e.message);
        crate::report::matter_json(&mut o, &e.message, &|at| json!([at.start, at.end]));
        o["matter"].take()
    }
    fn unfold_the_last_mentioned(g: &mut Scoped) {
        let mentioned =
            (0..g.ast.len() as u32)
                .rev()
                .find_map(|k| match g.ast.get(crate::ast::TmRef(k)) {
                    crate::ast::Tm::Head(crate::ast::Head::Global(id, _)) => Some(*id),
                    _ => None,
                });
        let id = mentioned.expect("the body mentions a definition");
        g.sealing.unfolding.push((Span::new(0, 1), id));
    }
    let lib = || {
        let text = "pub data ℕ : Type 0 where\n  zero : ℕ\n\nunfoldable pub open-one : ℕ\nopen-one = zero\n\npub shut-one : ℕ\nshut-one = zero\n";
        MemoryModules([("L".to_string(), text.to_string())].into_iter().collect())
    };
    let line = [ImportLine {
        module: "L".into(),
        at: Span::new(4, 5),
    }];
    let run = |module: &str, name: &str| {
        let src = format!("from L use ℕ, {name}\n\np : ℕ\np = {name}\n");
        let spoil = Some(("p", unfold_the_last_mentioned as fn(&mut Scoped)));
        let (fin, _) = through_the_entry_spoiling(module, &src, &line, &mut lib(), spoil);
        let p = fin
            .report
            .decls
            .iter()
            .find(|d| d.name == "p")
            .expect("a report")
            .clone();
        (
            p.status,
            p.errors
                .first()
                .map_or(String::new(), |e| e.message.finding()),
            p.errors.first().map_or(Value::Null, matter_of),
        )
    };
    let admitted = (Status::Admitted, String::new(), Value::Null);
    assert_eq!(run("M", "open-one"), admitted);
    let (status, why, matter) = run("M", "shut-one");
    assert_eq!(status, Status::Rejected);
    // (the whole name and the module, which no word prints)
    assert_eq!(
        matter,
        json!({ "code": "unfolding-of-what-does-not-unfold-here", "definition": { "spelled": "shut-one", "whole": "L.shut-one", "module": "L" } })
    );
    assert!(
        why.starts_with(
            "`shut-one` cannot be unfolded here: use a lemma about it; or, if you can change where it is declared, mark it `unfoldable` there"
        ),
        "{why}"
    );
    // (a module that is filled below `L` by name stands below it)
    assert_eq!(run("L.Below", "shut-one"), admitted);
    // (the builder takes whatever id it is given: what is no definition is told so)
    let src = "from L use ℕ\n\np : Type 0\np = ℕ\n";
    let spoil = Some(("p", unfold_the_last_mentioned as fn(&mut Scoped)));
    let (fin, _) = through_the_entry_spoiling("M", src, &line, &mut lib(), spoil);
    let p = fin
        .report
        .decls
        .iter()
        .find(|d| d.name == "p")
        .expect("a report");
    let why = p
        .errors
        .first()
        .map_or(String::new(), |e| e.message.finding());
    assert_eq!(
        (p.status, why.as_str()),
        (
            Status::Rejected,
            "`ℕ` is not a definition: `unfolding` names definitions"
        )
    );
    assert_eq!(
        matter_of(&p.errors[0]),
        json!({ "code": "unfolding-of-no-definition", "item": { "spelled": "ℕ", "whole": "L.ℕ", "module": "L" } })
    );
}

/// A host's groups have no header that antt has read. The unfolding help gives another module's definition as it was declared, here not as
/// the text has it, and says that nothing has tested how the host can name it.
#[test]
fn the_unfolding_help_gives_a_host_the_declared_names() {
    let text = "pub data ℕ : Type 0 where\n  zero : ℕ\n\npub data P : ℕ → Type 0 where\n  mk : (n : ℕ) → P n\n\nunfoldable pub open-one : ℕ\nopen-one = zero\n";
    let mut lib = MemoryModules([("L".to_string(), text.to_string())].into_iter().collect());
    let line = [ImportLine {
        module: "L".into(),
        at: Span::new(4, 5),
    }];
    let src = "from L use ℕ, zero, P, mk, open-one as one\n\np : P one\np = mk zero\n";
    let (fin, _) = through_the_entry("M", src, &line, &mut lib);
    let p = (fin.report.decls.iter().find(|d| d.name == "p")).expect("a report");
    assert_eq!(p.status, Status::Rejected);
    let h = p.unfolding_help.as_deref().expect("help");
    assert_eq!(
        (h.as_declared, h.line.as_deref()),
        (true, Some("unfolding open-one")),
        "{h:?}"
    );
    assert!(
        (p.notes.iter())
            .any(|(_, n)| n.contains("An added name stands on that line as it was declared: ")),
        "{:?}",
        p.notes
    );
}

/// A host that wants no advice on a group's `unfolding` line gets the same refusal with no trial run, and the group beside it keeps its advice.
#[test]
fn a_group_that_wants_no_unfolding_help_is_refused_alike_and_not_run_again() {
    let text = "pub data ℕ : Type 0 where\n  zero : ℕ\n\npub data P : ℕ → Type 0 where\n  mk : (n : ℕ) → P n\n\nunfoldable pub one : ℕ\none = zero\n";
    let line = [ImportLine {
        module: "L".into(),
        at: Span::new(4, 5),
    }];
    let src =
        "from L use ℕ, zero, P, mk, one\n\np : P one\np = mk zero\n\nq : P one\nq = mk zero\n";
    let run = |spoil: Spoil| {
        let mut lib = MemoryModules([("L".to_string(), text.to_string())].into_iter().collect());
        through_the_entry_spoiling("M", src, &line, &mut lib, spoil)
            .0
            .report
            .decls
    };
    let helped = run(None);
    let unhelped = run(Some(("p", |g| g.sealing.no_help = true)));
    assert!(helped[0].unfolding_help.is_some(), "PREMISE");
    let found = |d: &crate::session::DeclReport| {
        let errors = d.errors.iter().map(|e| (e.span, e.message.finding()));
        (d.status, errors.collect::<Vec<_>>(), d.steps.elaboration)
    };
    assert_eq!(found(&unhelped[0]), found(&helped[0]));
    assert!(unhelped[0].unfolding_help.is_none() && unhelped[0].notes.is_empty());
    assert_eq!(unhelped[1].unfolding_help, helped[1].unfolding_help);
}

/// There too a call's refusal names what is sealed in a line.
#[test]
fn a_group_that_wants_no_unfolding_help_is_told_what_is_sealed() {
    let text = "pub data ℕ : Type 0 where\n  zero : ℕ\n\npub data P : ℕ → Type 0 where\n  mk : (n : ℕ) → P n\n\nunfoldable pub one : ℕ\none = zero\n";
    let line = [ImportLine {
        module: "L".into(),
        at: Span::new(4, 5),
    }];
    let src = "from L use ℕ, zero, P, one\n\np : P zero → P one\np h = assumption\n";
    for unhelped in [false, true] {
        let mut lib = MemoryModules([("L".to_string(), text.to_string())].into_iter().collect());
        let spoil: Spoil = unhelped.then_some(("p", |g| g.sealing.no_help = true));
        let ran = through_the_entry_spoiling("M", src, &line, &mut lib, spoil);
        let p = &ran.0.report.decls[0];
        let said = p.errors[0].words();
        assert!(p.unfolding_help.is_none(), "{said}");
        assert!(said.contains("may name them: `one`"), "{said}");
    }
}

/// The text below an `open` line is read by what the session says of the line ahead. A declaration whose own check finds another field there is refused, also
/// where a record of it was kept.
#[test]
fn an_open_line_is_held_to_what_was_said_of_it_ahead() {
    use crate::scope::{OpenedName, ScopedKind};
    let src = "data N : Type 0 where\n  z : N\n\nrecord L : Type 0 where\n  infixl 6 ◌∙◌\n  ◌∙◌ : N → N → N\n\n\
               f : L → N\nf m = z ∙ z\n  where\n    open m use ◌∙◌\n\n\
               record Listed : Type 0 where\n  m : L\n  open m use ◌∙◌\n  law : Id N (z ∙ z) z\n\n\
               record Starred : Type 0 where\n  m : L\n  open m use *\n  law : Id N (z ∙ z) z\n";
    fn another_field(g: &mut Scoped) {
        let no_row = |n: &mut OpenedName| n.ahead.as_mut().expect("it was asked").0 = None;
        match &mut g.kind {
            ScopedKind::Function { clauses, .. } => match &mut clauses[0].where_[0].kind {
                ScopedKind::Open { names, .. } => names.iter_mut().for_each(no_row),
                _ => unreachable!("the line"),
            },
            ScopedKind::Record(r) => {
                let line = r.field_opened[0].as_mut().expect("the line");
                line.names.iter_mut().for_each(no_row);
                line.ahead.iter_mut().for_each(|star| star.1 = None);
            }
            _ => unreachable!("a function or a record"),
        }
    }
    let run = |spoil: Spoil, earlier: &[&[u8]]| {
        let opts = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
        let records = Some(Records { earlier });
        let ran = driven(
            "M",
            src,
            Some(&[]),
            &mut NoModules,
            spoil,
            None,
            opts,
            records,
        );
        ran.expect("it scopes").0
    };
    let plain = run(None, &[]);
    assert!(plain.report.decls.iter().all(|d| d.errors.is_empty()));
    let kept = packs(&plain);
    for (name, code) in [
        ("f", "record-of-an-open-is-not-told"),
        ("Listed", "record-of-an-opened-field-is-not-told"),
        ("Starred", "record-of-an-opened-field-is-not-told"),
    ] {
        for earlier in [Vec::new(), slices(&kept)] {
            let spoiled = run(Some((name, another_field)), &earlier).report;
            let errors = spoiled.decls.iter().flat_map(|d| &d.errors);
            let codes: Vec<_> = errors
                .map(|e| e.message.matter().map(|m| m.code()))
                .collect();
            assert_eq!(codes, [Some(code)], "{name}");
        }
    }
}

/// A refusal that was recorded with no unfolding help is taken again by such a group, and not by one that wants the help.
#[test]
fn a_refusal_that_was_kept_with_no_help_does_not_serve_a_group_that_wants_it() {
    let src = "data N : Type 0 where\n  z : N\n\nabbrev Path : N → N → Type 0\nPath a b = (i : 𝕀) → N [ i = 0 ↦ a | i = 1 ↦ b ]\n\none : N\none = z\n\np : Path one z\np = search\n";
    let run = |unhelped: bool, earlier: &[&[u8]]| {
        let spoil: Spoil = unhelped.then_some(("p", |g| g.sealing.no_help = true));
        let opts = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
        let records = Some(Records { earlier });
        let ran = driven(
            "M",
            src,
            Some(&[]),
            &mut NoModules,
            spoil,
            None,
            opts,
            records,
        );
        ran.expect("drives").0
    };
    let kept = packs(&run(true, &[]));
    for unhelped in [true, false] {
        let again = run(unhelped, &slices(&kept));
        let p = again.report.decls.last().expect("reported");
        assert_eq!((p.reused, p.unfolding_help.is_none()), (unhelped, unhelped));
    }
}

/// Where a host wants no advice, a tactic that found no proof tries nothing more to add some. The record of that refusal does not serve a group that wants the advice.
#[test]
fn a_tactics_refusal_that_wants_no_advice_is_made_in_one_run() {
    let src = "data N : Type 0 where\n  z : N\n\ninfix 4 ◌≡◌\nabbrev ◌≡◌ : N → N → Type 0\na ≡ b = (i : 𝕀) → N [ i = 0 ↦ a | i = 1 ↦ b ]\n\naxiom Q : Type 0\naxiom P : N → Type 0\naxiom f : N → N\naxiom f-is : (a : N) → P a → f a ≡ z\n\nrecord R (a : N) : Type 0 where\n  one : Q\n  two : P (f a)\n\np : (a : N) → R a\np a = search (f-is)\n";
    let run = |unhelped: bool, earlier: &[&[u8]]| {
        let spoil: Spoil = unhelped.then_some(("p", |g| g.sealing.no_help = true));
        let opts = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
        let records = Some(Records { earlier });
        let ran = driven(
            "M",
            src,
            Some(&[]),
            &mut NoModules,
            spoil,
            None,
            opts,
            records,
        );
        ran.expect("drives").0
    };
    let told = |fin: &Finished| {
        let p = fin.report.decls.last().expect("reported");
        assert_eq!(p.status, Status::Rejected);
        let words = p.errors[0].words();
        (p.reused, words.contains("These fit the goal"))
    };
    let (helped, unhelped) = (run(false, &[]), run(true, &[]));
    assert_eq!(
        [told(&helped), told(&unhelped)],
        [(false, true), (false, false)]
    );
    let kept = packs(&unhelped);
    assert_eq!(told(&run(true, &slices(&kept))), (true, false));
    assert_eq!(told(&run(false, &slices(&kept))), (false, true));
}

/// In a group that wants no advice, `rw` still names the call that hides its endpoint.
#[test]
fn rw_names_the_call_that_hides_its_endpoint_where_no_advice_is_wanted() {
    let src = "data N : Type 0 where\n  z : N\n  s : N → N\n\naxiom P : N → Type 0\naxiom f : N → N\n\nabbrev pick : N → N → N\npick n z = f n\npick n (s k) = k\n\np : (n m : N) → Path N (f n) n → P m → P (pick n m)\np n m e x = rw e x\n";
    let spoil: Spoil = Some(("p", |g| g.sealing.no_help = true));
    let (fin, _) = through_the_entry_spoiling("M", src, &[], &mut NoModules, spoil);
    let words = fin.report.decls.last().expect("reported").errors[0].words();
    assert!(words.contains("put `pick` in the list"), "{words}");
}

/// The rows of a module that is made of handed-over groups say who may unfold what, as a text's do: from outside, a
/// definition that is not marked `unfoldable` cannot be unfolded.
#[test]
fn a_module_made_of_groups_says_what_may_be_unfolded() {
    let src = "pub shut : Type 1\nshut = Type 0\n\nunfoldable pub clear : Type 1\nclear = Type 0\n";
    let (fin, _) = through_the_entry("M", src, &[], &mut NoModules);
    let bit = |view: &crate::scope::ModuleExports, name: &str| view.named(name)[0].unfold;
    assert!(
        bit(&fin.exports, "shut") && bit(&fin.exports, "clear"),
        "from the module itself and below"
    );
    let outside = fin.exports.outside();
    assert_eq!(
        (bit(&outside, "shut"), bit(&outside, "clear")),
        (false, true)
    );
    // (what unfolds everywhere is kept from nobody's line)
    let (fin, _) = through_the_entry(
        "M",
        "abbrev pub ab : Type 1\nab = Type 0\n",
        &[],
        &mut NoModules,
    );
    assert!(bit(&fin.exports.outside(), "ab"));
    // a `mutual` block's mark stands on the block and speaks for its members
    for (mark, may) in [("unfoldable ", true), ("", false)] {
        let src = format!(
            "{mark}mutual\n  pub ev : Type 1\n  ev = Type 0\n  pub od : Type 1\n  od = Type 0\n"
        );
        let (fin, _) = through_the_entry("M", &src, &[], &mut NoModules);
        let outside = fin.exports.outside();
        assert_eq!(
            (bit(&outside, "ev"), bit(&outside, "od")),
            (may, may),
            "{mark}"
        );
    }
}

/// A host goes by the note at `()` to word its own help, so a term that it hands over keeps that note.
#[test]
fn a_hosts_term_keeps_the_note_at_empty_parentheses() {
    use crate::session::entry::GuestScope;
    for src in ["s.len()", "(x : s) → s.len()"] {
        let mut resolve = MemoryModules(Default::default());
        let mut entry =
            Entry::open("Host", &[], &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
        let mut names = NameTable::unbranded(src);
        let mut builder = entry.builder();
        let mut g = builder.group(&[], &[]);
        let at = Span::new(0, src.len());
        let refused =
            (entry.term(&mut names, &mut g, at, &GuestScope::default())).expect_err("no term");
        let said = refused.message.to_string();
        assert!(said.contains("the element of `Unit` is `tt`"), "{said}");
    }
}

/// A host's term may end anywhere: what is cut short is refused, with no panic.
#[test]
fn a_hosts_term_that_is_cut_short_is_refused() {
    use crate::session::entry::GuestScope;
    let src = "λ (a, b) {x = y}. let c : (i : 𝕀) → A [ i = 0 ↦ a | ∀ j. j = 1 ↦ b ] = hcom 0 1 tt [ i = 0 ↦ j. a ] in \
        do d ← elim (f ⦃x = y⦄ {0, u}) as (λ m. T) [ z ↦ [ a, b ] | s (n → h) ↦ record r { p = {! q !}; } ]; \
        coe 0 1 (k. A) (unfold g in com 0 1 (k. A) a [ ]).0 × record { p as w : Type (u ⊔ 1) }";
    let mut resolve = MemoryModules(Default::default());
    let mut entry =
        Entry::open("Host", &[], &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    for (end, _) in src.char_indices() {
        let mut names = NameTable::unbranded(&src[..end]);
        let mut builder = entry.builder();
        let (mut g, at) = (builder.group(&[], &[]), Span::new(0, end));
        (entry.term(&mut names, &mut g, at, &GuestScope::default())).expect_err("no term");
    }
}

/// What a host has at hand for its own ends is not thereby something that the text which it hands over may name. The entry imports `lib.Low`, as
/// a front end does for what it generates. A term of the user's text names `lib.Low.two` by its whole path: that is refused unless
/// the scope that the host gives with the term names the module. A front end leans on this to keep a user's text from what it generates.
#[test]
fn a_hosts_text_names_by_a_whole_path_only_what_its_scope_names() {
    use crate::session::entry::GuestScope;
    let files = [(
        "lib.Low".to_string(),
        "abbrev pub two : Type 1\ntwo = Type 0\n".to_string(),
    )];
    let mut resolve = MemoryModules(files.into_iter().collect());
    let lines = [ImportLine {
        module: "lib.Low".to_string(),
        at: Span::default(),
    }];
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "lib.Low.two";
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let at = Span::new(0, src.len());
    let mut g = builder.group(&[], &[]);
    let refused = (entry.term(&mut names, &mut g, at, &GuestScope::default()))
        .expect_err("no line of the scope names the module");
    const ONLY_IF: &str = "if `lib.Low` is a module, or a record or data type in one, its whole path can stand in a term only if a `use` line of this file names the module";
    assert_eq!(
        refused.message.to_string(),
        format!(
            "`lib.Low.two`: no module, record or data type `lib.Low` is in scope; {ONLY_IF}: add `use lib.Low`, and write `Low.two` or the path as it stands"
        )
    );
    // (where the name that the line would bring the module under means something else)
    let low = crate::build::Var::named(&mut names, &nm("Low"), Span::new(4, 7)).expect("a name");
    let taken = GuestScope {
        locals: vec![(nm("Low"), low)],
        ..GuestScope::default()
    };
    let mut g = builder.group(&[], &[]);
    let refused = (entry.term(&mut names, &mut g, at, &taken)).expect_err("as before");
    assert!(
        refused.message.to_string().ends_with(&format!(
            "{ONLY_IF}; `Low` means something else here, so choose a name that is free here, say `X`: add `use lib.Low as X`, and write `X.two` or the path as it stands"
        )),
        "{}",
        refused.message
    );
    let named = GuestScope {
        uses: super::leaves(&["lib.Low"]),
        ..GuestScope::default()
    };
    let mut g = builder.group(&[], &[]);
    let _ =
        (entry.term(&mut names, &mut g, at, &named)).expect("a line of the scope names the module");
    // (nothing is fetched for a host's term, so after `unfold` the refusal has no advice on paths)
    let src = "unfold lib.Low.two in Type 0";
    let (mut names, at) = (NameTable::unbranded(src), Span::new(0, src.len()));
    let mut g = builder.group(&[], &[]);
    let refused = (entry.term(&mut names, &mut g, at, &GuestScope::default()))
        .expect_err("no line of the scope names the module");
    assert_eq!(refused.message.to_string(), "`lib.Low.two` is not in scope");
}

/// A path that a host lends, with dots between its names and between its fields.
fn path<'t>(
    behind: Option<crate::session::entry::Lent<'t>>,
    names: &str,
    means: crate::session::entry::Lent<'t>,
    fields: &str,
) -> crate::session::entry::LentPath<'t> {
    crate::session::entry::LentPath {
        behind,
        names: names.split('.').map(nm).collect(),
        means,
        fields: fields.split_terminator('.').map(nm).collect(),
    }
}

/// A name or a path that a host refuses is refused with no advice, whatever an import has under its spelling. A variable hides it, a case binds it unless it hides a constructor, and it can't be lent too.
#[test]
fn a_host_refuses_names() {
    use crate::build::Var;
    use crate::matter::scope::{Finding, Unbound};
    use crate::session::entry::GuestScope;
    use crate::session::entry::Lent::{Local, Refused};
    let low = "pub data N : Type 0 where\n  z : N\n  s : N → N\n\npub data P : N → N → Type 0 where\n\nunfoldable pub a : N\na = z\n\npub g : N\ng = z\n\ninfixl 6 ◌+◌\npub ◌+◌ : N → N → N\nm + n = m\n\ninfixl 5 ◌by◌\npub ◌by◌ : N → N → N\nm by n = m\n";
    let mut resolve = MemoryModules([("L".to_string(), low.to_string())].into_iter().collect());
    let lines = [ImportLine::new("L", Span::default())];
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let refused = [
        "a",
        "s",
        "g",
        "x",
        "◌+◌",
        "tt",
        "Path",
        "Q.g",
        "L.g",
        "Tr",
        "V",
        "by",
        "L.◌+◌",
    ];
    let terms = [
        ("a", Some(0)),
        ("a.f", Some(0)),
        ("unfold a in z", Some(0)),
        ("first_of (assumption, simp (a))", Some(0)),
        ("[ 0 = 1 ↦ a ]", Some(0)),
        ("s z", Some(1)),
        ("g", Some(2)),
        ("x", None),
        ("z + z", Some(4)),
        ("tt", Some(5)),
        ("Path N z z", Some(6)),
        ("Q.g", Some(7)),
        ("L.g", Some(8)),
        ("unfold L.g in z", Some(8)),
        ("T.Tr", Some(9)),
        ("T.Tr.no", Some(9)),
        ("T.Tr.yes", None),
        ("a.yes", None),
        ("T.other", None),
        ("λ a. a", None),
        ("λ (s, b). s", None),
        ("Q.a", None),
        ("λ T. T.Tr", None),
        ("λ L. L.g", None),
        ("λ n. elim n [ z ↦ z | a ↦ a ]", None),
        ("λ n. elim n [ z ↦ z | s ↦ z ]", Some(1)),
        ("(z +◌)", Some(4)),
        ("(by)", Some(11)),
        ("V", Some(10)),
        ("L.a", None),
        ("x L.+ x", Some(12)),
        ("x Q.+ x", None),
        ("package.L.g", None),
        ("Prim.tt", None),
    ];
    let src = terms.map(|it| it.0).join("|");
    let src = format!("x T|{src}|P L.a package.L.g|?");
    let mut names = NameTable::unbranded(&src);
    let [x, t] = [("x", 0), ("T", 2)]
        .map(|(it, at)| Var::named(&mut names, &nm(it), Span::new(at, at + 1)).expect("a name"));
    let refused = (refused.into_iter().zip(0..))
        .map(|(it, nth)| path((it == "Tr").then_some(Local(t)), it, Refused(nth), ""));
    let lent = [
        path(Some(Local(t)), "Tr.yes", Local(t), ""),
        path(None, "a.yes", Local(t), ""),
    ];
    let scope = GuestScope {
        uses: super::leaves(&["L.{N, P, z, s, a, g, ◌+◌, ◌by◌}", "L as Q"]),
        locals: vec![(nm("x"), x), (nm("T"), t)],
        paths: refused.chain(lent).collect(),
        ..GuestScope::default()
    };
    let (mut builder, mut from) = (entry.builder(), 4);
    for (term, wanted) in terms {
        let at = Span::new(from, from + term.len());
        from += term.len() + 1;
        let read = entry.term(&mut names, &mut builder.group(&[], &[]), at, &scope);
        let found = read.err().map(|it| {
            if let Some(crate::matter::Matter::Scope(finding)) = it.message.matter()
                && let Finding::NotInScope { what } = &**finding
                && let Unbound::RefusedByTheHost { reason } = what.why
                && what.also.is_none()
                && it.message.finding() == it.message.to_string()
            {
                return reason;
            }
            panic!("{term}: {}", it.message)
        });
        assert_eq!(found, wanted, "{term}");
    }
    let (at, g) = (Span::new(0, 1), entry.named("L", &nm("g"))[0].global);
    let spellings = [nm("a"), nm("free")];
    let nothing = entry.mean_nothing(&mut names, at, &scope, &spellings);
    assert_eq!(nothing.ok(), Some(vec![false, true]));
    // (a goal writes no refused name or path)
    let mut with_a_hole = builder.group(&[], &[]);
    let [ty, hole] = ["P", "?"].map(|it| {
        let from = src.rfind(it).expect("there");
        let at = Span::new(from, from + src[from..].find('|').unwrap_or(1));
        (entry.term(&mut names, &mut with_a_hole, at, &scope)).expect("in scope")
    });
    with_a_hole.clause(crate::build::Lhs::Alias, hole, Vec::new(), at);
    let name = names.given(&nm("f"), "the host", at).expect("a name");
    let out = entry.submit(&names, &with_a_hole.function(name, ty).expect("closes"));
    let goal = out.reports[0].goals[0].goal.as_ref().expect("a type");
    assert_eq!(goal.glued, "P package.L.a package.L.g");
    let globals = vec![crate::scope::Import::lent(&nm("a"), g, None)];
    let lent_too = GuestScope { globals, ..scope };
    let read = entry.term(&mut names, &mut builder.group(&[], &[]), at, &lent_too);
    assert!(read.is_err());
}

/// A print in one term of a group does not use what a host has lent to another term.
#[test]
fn what_is_lent_to_one_term_is_not_printed_in_another() {
    use crate::build::Lhs;
    use crate::session::entry::{GuestScope, Lent::Global};
    let low = "pub data A : Type 0 where\n\npub K : Type 0 → Type 0\nK B = B\n\npub both : K A → K A → A\nunfolding K\nboth x y = x\n";
    let mut resolve = MemoryModules([("L".to_string(), low.to_string())].into_iter().collect());
    let lines = [ImportLine::new("L", Span::default())];
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let [a, k, both] = ["A", "K", "both"].map(|name| entry.named("L", &nm(name))[0].global);
    let src = "f g h i j|U.k A → A|λ x. x|(U.k A → A) → A|λ y. y _";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let scope = |lends: bool| GuestScope {
        globals: vec![crate::scope::Import::lent(&nm("A"), a, None)],
        paths: Vec::from_iter(lends.then(|| path(None, "U.k", Global(k), ""))),
        ..GuestScope::default()
    };
    for (name, lends, said) in [("f", true, "`U.k "), ("g", false, "`L.K ")] {
        let mut g = builder.group(&[], &[]);
        let [ty, body] = [("U.k A → A", true), ("λ x. x", lends)].map(|(term, lends)| {
            (entry.term(&mut names, &mut g, place(term), &scope(lends))).expect("in scope")
        });
        g.clause(Lhs::Alias, body, Vec::new(), place(name));
        let name = names.name(&nm(name), place(name)).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        let words = out.reports[0].errors[0].words().into_owned();
        assert!(words.contains(said), "{words}");
    }
    // (nor does what is said of a blank that is left open)
    for (name, lends, said) in [("h", true, "U.k "), ("i", false, "L.K ")] {
        let mut g = builder.group(&[], &[]);
        let [ty, body] = [("(U.k A → A) → A", true), ("λ y. y _", lends)].map(|(term, lends)| {
            (entry.term(&mut names, &mut g, place(term), &scope(lends))).expect("in scope")
        });
        g.clause(Lhs::Alias, body, Vec::new(), place(name));
        let name = names.name(&nm(name), place(name)).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        let ty = format!("{:?}", out.reports[0].obligations[0].ty);
        assert!(ty.contains(said) && ty.contains("U.k") == lends, "{ty}");
    }
    // (nor where one text, `_`, is read under both scopes)
    let mut g = builder.group(&[], &[]);
    let [ty, one, other] = [("A", false), ("_", true), ("_", false)]
        .map(|it| (entry.term(&mut names, &mut g, place(it.0), &scope(it.1))).expect("in scope"));
    let head = g.global(both, place("j"));
    let body = [one, other].into_iter().fold(head, |f, it| {
        g.app(f, crate::build::Argument::Explicit(it), place("j"))
    });
    g.clause(Lhs::Alias, body, Vec::new(), place("j"));
    let name = names.name(&nm("j"), place("j")).expect("a name");
    let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
    let types = out.reports[0].obligations.iter();
    let lent: Vec<bool> = (types.map(|it| format!("{:?}", it.ty).contains("U.k"))).collect();
    assert_eq!(lent, [true, false]);
}

/// So too a comparison that waited and is refused when the declaration ends, with what its sides compute to.
#[test]
fn what_is_lent_to_one_term_is_not_printed_in_a_late_refusal_of_another() {
    use crate::build::Lhs;
    use crate::session::entry::{GuestScope, Lent::Global};
    let low = "pub data A : Type 0 where\n  a : A\n\npub data N : Type 0 where\n  zero : N\n  suc : N → N\n\nabbrev pub S : N → Type 0\nS zero = A\nS (suc n) = A\n\npub s : (m : N) → S m\ns zero = a\ns (suc n) = a\n\npub c : A\nc = a\n\npub both : {F : N → Type 0} → F zero → ((n : N) → F n) → A\nboth t f = a\n";
    let mut resolve = MemoryModules([("L".to_string(), low.to_string())].into_iter().collect());
    let lines = [ImportLine::new("L", Span::default())];
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let id = |name: &str| entry.named("L", &nm(name))[0].global;
    let globals =
        ["A", "N", "s", "c", "both"].map(|it| crate::scope::Import::lent(&nm(it), id(it), None));
    let lent = id("S");
    let terms = ["(m : N) → U.s m → A", "λ m y. both c (λ n. s m)"];
    let src = format!("p|{}", terms.join("|"));
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(&src), entry.builder());
    let mut g = builder.group(&[], &[]);
    let [ty, body] = terms.map(|term| {
        let lends = term.contains("U.s");
        let scope = GuestScope {
            globals: globals.to_vec(),
            paths: Vec::from_iter(lends.then(|| path(None, "U.s", Global(lent), ""))),
            ..GuestScope::default()
        };
        (entry.term(&mut names, &mut g, place(term), &scope)).expect("in scope")
    });
    g.clause(Lhs::Alias, body, Vec::new(), place("p"));
    let name = names.name(&nm("p"), place("p")).expect("a name");
    let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
    let words = out.reports[0].errors[0].words().into_owned();
    assert!(words.contains("L.S m") && !words.contains("U.s"), "{words}");
}

/// What a host lends behind a thing is read behind whatever name means that thing, step by step, before a projection; a binder of the text hides it.
#[test]
fn a_host_lends_names_behind_a_variable() {
    use crate::build::{LamBind, Lhs, Var};
    use crate::session::entry::{GuestScope, Lent::Local};
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "a b c d e f g h k|T R S|T.no.way.0|N.row|N.row.deep.1|(λ (N : Type 0). N.row) T|T.row|T.row.in.0|U.row|(λ (T : Type 0). T.row) T|T.other|Type 0 → Type 0 → Type 0 × Type 0 → Type 0";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let [t, r, s] =
        ["T", "R", "S"].map(|x| Var::named(&mut names, &nm(x), place(x)).expect("a name"));
    let mut scope = GuestScope {
        locals: vec![(nm("T"), t), (nm("U"), t)],
        paths: vec![
            path(Some(Local(t)), "row", Local(r), ""),
            path(Some(Local(r)), "in", Local(s), ""),
            path(Some(Local(t)), "no.way", Local(s), ""),
            path(None, "N.row", Local(r), ""),
            path(None, "N.row.deep", Local(s), ""),
        ],
        ..GuestScope::default()
    };
    // `NAME : (T R : Type 0) (S : Type 0 × Type 0) → Type 0`, `NAME = λ T R S. TERM`
    let mut admitted = |name: &str, term: &str| {
        let (at, mut g) = (place(name), builder.group(&[], &[]));
        let stated = place("Type 0 → Type 0 → Type 0 × Type 0 → Type 0");
        let ty = (entry.term(&mut names, &mut g, stated, &GuestScope::default())).expect("a type");
        let body = (entry.term(&mut names, &mut g, place(term), &scope)).expect("in scope");
        let body = g.lam([t, r, s].map(LamBind::Name).into(), body, at);
        g.clause(Lhs::Alias, body, Vec::new(), at);
        let name = names.name(&nm(name), at).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        out.reports[0].status == crate::session::Status::Admitted
    };
    assert!(admitted("a", "T.row"));
    assert!(admitted("b", "T.row.in.0"));
    assert!(admitted("c", "U.row"));
    assert!(!admitted("d", "(λ (T : Type 0). T.row) T"));
    assert!(!admitted("e", "T.other"));
    assert!(admitted("k", "T.no.way.0"));
    assert!(admitted("f", "N.row"));
    assert!(admitted("h", "N.row.deep.1"));
    assert!(!admitted("g", "(λ (N : Type 0). N.row) T"));
    let mut alone = scope.clone();
    alone.paths.push(path(None, "Q", Local(s), ""));
    let mut g = builder.group(&[], &[]);
    assert!((entry.term(&mut names, &mut g, place("T.row"), &alone)).is_err());
    scope.paths.push(path(Some(Local(t)), "row", Local(s), ""));
    let mut g = builder.group(&[], &[]);
    let twice = entry.term(&mut names, &mut g, place("T.row"), &scope);
    assert!(twice.is_err());
}

/// Behind a declaration too. A refusal writes what is lent as the text does, and a name that is also a member of the type is refused.
#[test]
fn a_host_lends_names_behind_a_declaration_and_a_refusal_writes_them() {
    use crate::build::Lhs;
    use crate::session::entry::{GuestScope, Lent::Global};
    let low = "pub value : Type 1\nvalue = Type 0\n\npub its-row : Type 1\nits-row = Type 0\n\npub data D : Type 0 where\n  row : D\n";
    let files = [("lib.Low".to_string(), low.to_string())];
    let mut resolve = MemoryModules(files.into_iter().collect());
    let lines = [ImportLine {
        module: "lib.Low".to_string(),
        at: Span::default(),
    }];
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let table = entry.imports()[0].1.as_ref().expect("lib.Low");
    let [value, row, d, con] = ["value", "its-row", "D", "row"].map(|x| table.named(x)[0].global);
    let src = "a|T.row → T|λ x. x|D.row|D.other|T.ty.row|T.con|Unit.x|Unit {0}|Prim.Unit {0}";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let lent = |x: &str, g| crate::scope::Import::lent(&nm(x), g, None);
    let behind = |owner, x: &str| path(Some(Global(owner)), x, Global(row), "");
    let scope = GuestScope {
        globals: vec![lent("T", value), lent("D", d)],
        paths: vec![
            behind(value, "row"),
            behind(d, "row"),
            behind(d, "other"),
            path(Some(Global(value)), "ty", Global(d), ""),
            path(Some(Global(value)), "con", Global(con), ""),
            path(None, "Unit.x", Global(d), ""),
        ],
        ..GuestScope::default()
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let mut g = builder.group(&[], &[]);
    let [ty, body] = ["T.row → T", "λ x. x"]
        .map(|term| (entry.term(&mut names, &mut g, place(term), &scope)).expect("in scope"));
    g.clause(Lhs::Alias, body, Vec::new(), place("a"));
    let name = names.name(&nm("a"), place("a")).expect("a name");
    let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
    let said = out.reports[0].errors[0].words();
    assert!(
        said.contains("expected type `T`, but this has type `T.row`"),
        "{said}"
    );
    let mut read = |term| {
        let mut g = builder.group(&[], &[]);
        entry.term(&mut names, &mut g, place(term), &scope)
    };
    let both = read("D.row").expect_err("a member too").message.to_string();
    assert!(both.contains("`D.row` is ambiguous"), "{both}");
    assert!(read("T.ty.row").is_err() && read("Unit {0}").is_err());
    assert!(read("Unit.x").is_ok() && read("Prim.Unit {0}").is_ok());
    assert!(read("D.other").is_ok() && read("T.con").is_ok());
}

/// Which of these definitions the term read into `g` applies: as an operator, if it applies one, or else by name. (A head that is
/// only looked at for an operator stays in the arena, so it is not told for a term that has one.)
fn applied_in(g: &crate::build::Group<'_>, among: &[GlobalId]) -> Vec<GlobalId> {
    use crate::ast::{Head, Tm, TmRef};
    let ast = g.raw_ast_ref();
    let (mut operators, mut names) = (Vec::new(), Vec::new());
    for k in 0..ast.len() as u32 {
        match ast.get(TmRef(k)) {
            Tm::OpApp {
                op: Head::Global(id, _),
                ..
            } if among.contains(id) => operators.push(*id),
            Tm::Head(Head::Global(id, _)) if among.contains(id) => names.push(*id),
            _ => {}
        }
    }
    match operators.is_empty() {
        true => names,
        false => operators,
    }
}

/// `M` is a module with an operator, and a type behind which a host lends a path of the operator's spelling. In front of its
/// arguments `M.◌+◌` is what the host lends, so between them `M.+` must not be the module's operator (soundness record, row E278).
#[test]
fn a_lent_path_and_a_modules_operator_are_not_told_apart_by_position() {
    use crate::session::entry::{GuestBrings, GuestScope, GuestUse, Lent::Global};
    let files = [
        ("lib.N", "pub data N : Type 0 where\n  z : N\n"),
        (
            "lib.M",
            "from lib.N use N\n\ninfixl 6 ◌+◌\nabbrev pub ◌+◌ : N → N → N\na + b = a\n",
        ),
        (
            "lib.T",
            "from lib.N use N\n\npub data M : Type 0 where\n  m : M\n\npub other : N → N → N\nother a b = b\n",
        ),
    ];
    let mut resolve = MemoryModules(
        (files.into_iter())
            .map(|(n, s)| (n.to_string(), s.to_string()))
            .collect(),
    );
    let lines = ["lib.N", "lib.M", "lib.T"].map(|it| ImportLine::new(it, Span::default()));
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let named = |k: usize, x: &str| {
        let table = entry.imports()[k].1.as_ref().expect("a table");
        table.named(x)[0].global
    };
    let (z, ty, other) = (named(0, "z"), named(2, "M"), named(2, "other"));
    let own = named(1, "◌+◌");
    let src = "z M.+ z|M.◌+◌ z z";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let lent = |x: &str, g| crate::scope::Import::lent(&nm(x), g, None);
    let of = |path: &[&str], brings| {
        GuestUse::new(path.iter().map(|it| nm(it)).collect(), false, brings)
    };
    let module = of(&["lib", "M"], GuestBrings::Module { rename: None });
    let type_too = of(&["lib", "T", "M"], GuestBrings::Item { rename: None });
    let plain = GuestScope {
        uses: vec![module, type_too],
        globals: vec![lent("z", z)],
        ..GuestScope::default()
    };
    let behind = GuestScope {
        paths: vec![path(Some(Global(ty)), "◌+◌", Global(other), "")],
        ..plain.clone()
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let mut read = |term, scope: &GuestScope<'static>| {
        let mut g = builder.group(&[], &[]);
        let read = entry.term(&mut names, &mut g, place(term), scope);
        read.map(|_| applied_in(&g, &[own, other]))
    };
    let of_the_module = read("z M.+ z", &plain).expect("nothing is lent");
    assert_eq!(of_the_module, [own]);
    let lent = read("M.◌+◌ z z", &behind).expect("in front, what is lent");
    assert_eq!(lent, [other]);
    let said = read("z M.+ z", &behind).expect_err("two readings");
    let said = said.message.to_string();
    assert!(said.contains("`M.+` is ambiguous"), "{said}");
}

/// A later binder of the sequence is named like the module. The operator was written before it, so what the host lends behind the type
/// still counts, with and without parentheses around the binder.
#[test]
fn a_later_binder_does_not_hide_that_an_operators_name_is_lent() {
    use crate::session::entry::{GuestBrings, GuestScope, GuestUse, Lent::Global};
    let files = [
        ("lib.N", "pub data N : Type 0 where\n  z : N\n"),
        (
            "lib.M",
            "infixl 1 ◌+◌\nabbrev pub ◌+◌ : Type 0 → Type 0 → Type 0\na + b = a\n",
        ),
        (
            "lib.T",
            "pub data M : Type 0 where\n  m : M\n\npub other : Type 0 → Type 0 → Type 0\nother a b = b\n",
        ),
    ];
    let mut resolve = MemoryModules(
        (files.into_iter())
            .map(|(n, s)| (n.to_string(), s.to_string()))
            .collect(),
    );
    let lines = ["lib.N", "lib.M", "lib.T"].map(|it| ImportLine::new(it, Span::default()));
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let named = |k: usize, x: &str| {
        let table = entry.imports()[k].1.as_ref().expect("a table");
        table.named(x)[0].global
    };
    let (n, own, ty, other) = (
        named(0, "N"),
        named(1, "◌+◌"),
        named(2, "M"),
        named(2, "other"),
    );
    let terms = ["N M.+ (M : N) × N", "N M.+ ((M : N) × N)"];
    let src = terms.join("|");
    let of = |path: &[&str], brings| {
        GuestUse::new(path.iter().map(|it| nm(it)).collect(), false, brings)
    };
    let plain = GuestScope {
        uses: vec![
            of(&["lib", "M"], GuestBrings::Module { rename: None }),
            of(&["lib", "T", "M"], GuestBrings::Item { rename: None }),
        ],
        globals: vec![crate::scope::Import::lent(&nm("N"), n, None)],
        ..GuestScope::default()
    };
    let behind = GuestScope {
        paths: vec![path(Some(Global(ty)), "◌+◌", Global(other), "")],
        ..plain.clone()
    };
    let (mut names, mut builder) = (NameTable::unbranded(&src), entry.builder());
    let mut read = |term: &str, scope: &GuestScope<'static>| {
        let from = src.find(term).expect("it is there");
        let mut g = builder.group(&[], &[]);
        let at = Span::new(from, from + term.len());
        let read = entry.term(&mut names, &mut g, at, scope);
        read.map(|_| applied_in(&g, &[own, other]))
            .map_err(|refusal| refusal.message.to_string())
    };
    for term in terms {
        assert_eq!(read(term, &plain).expect("nothing is lent"), [own]);
        let said = read(term, &behind).expect_err("two readings");
        assert!(said.contains("`M.+` is ambiguous"), "{said}");
    }
}

/// The module has a prefix and an infix operator of one name, and the host lends only a path of the prefix one's spelling. Between
/// its arguments the infix one is read, and nothing competes with it; the prefix one is refused.
#[test]
fn a_lent_path_refuses_only_the_operator_that_it_is_spelled_like() {
    use crate::session::entry::{GuestBrings, GuestScope, GuestUse, Lent::Global};
    let files = [
        ("lib.N", "pub data N : Type 0 where\n  z : N\n"),
        (
            "lib.M",
            "from lib.N use N\n\ninfixl 6 ◌+◌\nabbrev pub ◌+◌ : N → N → N\na + b = a\n\ninfix 9 +◌\nabbrev pub +◌ : N → N\n+ a = a\n",
        ),
        (
            "lib.T",
            "from lib.N use N\n\npub data M : Type 0 where\n  m : M\n\npub other : N → N\nother a = a\n",
        ),
    ];
    let mut resolve = MemoryModules(
        (files.into_iter())
            .map(|(n, s)| (n.to_string(), s.to_string()))
            .collect(),
    );
    let lines = ["lib.N", "lib.M", "lib.T"].map(|it| ImportLine::new(it, Span::default()));
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let named = |k: usize, x: &str| {
        let table = entry.imports()[k].1.as_ref().expect("a table");
        table.named(x)[0].global
    };
    let (z, ty, other) = (named(0, "z"), named(2, "M"), named(2, "other"));
    let operators = [named(1, "◌+◌"), named(1, "+◌")];
    let src = "z M.+ z| M.+ z|z M.+ M.+ z";
    let of = |path: &[&str], brings| {
        GuestUse::new(path.iter().map(|it| nm(it)).collect(), false, brings)
    };
    let scope = GuestScope {
        uses: vec![
            of(&["lib", "M"], GuestBrings::Module { rename: None }),
            of(&["lib", "T", "M"], GuestBrings::Item { rename: None }),
        ],
        globals: vec![crate::scope::Import::lent(&nm("z"), z, None)],
        paths: vec![path(Some(Global(ty)), "+◌", Global(other), "")],
        ..GuestScope::default()
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let mut read = |from, to| {
        let mut g = builder.group(&[], &[]);
        let read = entry.term(&mut names, &mut g, Span::new(from, to), &scope);
        read.map(|_| applied_in(&g, &operators))
            .map_err(|refusal| (refusal.message.to_string(), refusal.at.start))
    };
    assert_eq!(read(0, 7).expect("the infix one"), [operators[0]]);
    // (the third text has both: the refusal points at the prefix one)
    for (from, to, at) in [(9, 14, 9), (15, 26, 21)] {
        let (said, start) = read(from, to).expect_err("two readings");
        assert!(said.contains("`M.+` is ambiguous"), "{said}");
        assert_eq!(start, at);
    }
}

/// In a pattern nothing that a host lends is read, so there `M.+` is the module's constructor, whatever is lent.
#[test]
fn in_a_pattern_no_lent_path_competes_with_a_modules_constructor() {
    use crate::session::entry::{GuestBrings, GuestScope, GuestUse, Lent::Global};
    let files = [
        (
            "lib.M",
            "infixl 6 ◌+◌\npub data S : Type 0 where\n  z : S\n  ◌+◌ : S → S → S\n",
        ),
        (
            "lib.T",
            "from lib.M use S\n\npub data M : Type 0 where\n  m : M\n\npub other : S → S → S\nother a b = b\n",
        ),
    ];
    let mut resolve = MemoryModules(
        (files.into_iter())
            .map(|(n, s)| (n.to_string(), s.to_string()))
            .collect(),
    );
    let lines = ["lib.M", "lib.T"].map(|it| ImportLine::new(it, Span::default()));
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let named = |k: usize, x: &str| {
        let table = entry.imports()[k].1.as_ref().expect("a table");
        table.named(x)[0].global
    };
    let (z, ty, other) = (named(0, "z"), named(1, "M"), named(1, "other"));
    let terms = ["elim z [ a M.+ b ↦ a | _ ↦ z ]", "z M.+ z"];
    let src = terms.join("|");
    let of = |path: &[&str], brings| {
        GuestUse::new(path.iter().map(|it| nm(it)).collect(), false, brings)
    };
    let scope = GuestScope {
        uses: vec![
            of(&["lib", "M"], GuestBrings::Module { rename: None }),
            of(&["lib", "T", "M"], GuestBrings::Item { rename: None }),
        ],
        globals: vec![crate::scope::Import::lent(&nm("z"), z, None)],
        paths: vec![path(Some(Global(ty)), "◌+◌", Global(other), "")],
        ..GuestScope::default()
    };
    let (mut names, mut builder) = (NameTable::unbranded(&src), entry.builder());
    let mut read = |term: &str| {
        let from = src.rfind(term).expect("it is there");
        let mut g = builder.group(&[], &[]);
        let read = entry.term(
            &mut names,
            &mut g,
            Span::new(from, from + term.len()),
            &scope,
        );
        read.map(drop)
            .map_err(|refusal| refusal.message.to_string())
    };
    read(terms[0]).expect("the constructor");
    let said = read(terms[1]).expect_err("two readings");
    assert!(said.contains("`M.+` is ambiguous"), "{said}");
}

/// A third module passes on both the type `M` and the module `M`. Behind `P.M` no path that a host lends behind the type is read,
/// so `P.M.◌+◌` and `P.M.+` are both the module's operator. Where the third module's `M` is brought by its own name, the type
/// is at hand with what is lent behind it, and the operator between the arguments is refused (row E278).
#[test]
fn a_third_module_that_passes_both_on_gives_an_operator_one_reading() {
    use crate::session::entry::{GuestBrings, GuestScope, GuestUse, Lent};
    let files = [
        ("lib.N", "pub data N : Type 0 where\n  z : N\n"),
        (
            "lib.M",
            "from lib.N use N\n\ninfixl 6 ◌+◌\nabbrev pub ◌+◌ : N → N → N\na + b = a\n",
        ),
        (
            "lib.T",
            "from lib.N use N\n\npub data M : Type 0 where\n  m : M\n\npub other : N → N → N\nother a b = b\n",
        ),
        ("lib.P", "pub from lib.T use M\npub use lib.M\n"),
    ];
    let mut resolve = MemoryModules(
        (files.into_iter())
            .map(|(n, s)| (n.to_string(), s.to_string()))
            .collect(),
    );
    let lines = ["lib.N", "lib.M", "lib.T", "lib.P"].map(|it| ImportLine::new(it, Span::default()));
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let named = |k: usize, x: &str| {
        let table = entry.imports()[k].1.as_ref().expect("a table");
        table.named(x)[0].global
    };
    let (z, ty, other) = (named(0, "z"), named(2, "M"), named(2, "other"));
    let own = named(1, "◌+◌");
    let src = "z P.M.+ z|P.M.◌+◌ z z|P.M.m|P.M.q z z|M.q z z|z M.+ z|M.◌+◌ z z";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let lent = |x: &str, g| crate::scope::Import::lent(&nm(x), g, None);
    let of = |path: &[&str], brings| {
        GuestUse::new(path.iter().map(|it| nm(it)).collect(), false, brings)
    };
    let third = of(&["lib", "P"], GuestBrings::Module { rename: None });
    let type_too = of(&["lib", "T", "M"], GuestBrings::Item { rename: None });
    let by_name = of(&["lib", "P", "M"], GuestBrings::Item { rename: None });
    let scope = |uses, operator| GuestScope {
        uses,
        globals: vec![lent("z", z)],
        paths: vec![
            path(Some(Lent::Global(ty)), "◌+◌", operator, ""),
            path(Some(Lent::Global(ty)), "q", Lent::Global(other), ""),
        ],
        ..GuestScope::default()
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let mut read = |term, scope: &GuestScope<'static>| {
        let mut g = builder.group(&[], &[]);
        let read = entry.term(&mut names, &mut g, place(term), scope);
        read.map(|_| applied_in(&g, &[own, other]))
            .map_err(|refusal| refusal.message.to_string())
    };
    // (a refused path, to tell whether it is read: a term that reads it is refused)
    for operator in [Lent::Global(other), Lent::Refused(7)] {
        let through = scope(vec![third.clone(), type_too.clone()], operator);
        let lent = read("M.q z z", &through).expect("behind the type's own name, what is lent");
        assert_eq!(lent, [other]);
        read("P.M.m", &through).expect("the type, through the third module");
        let said = read("P.M.q z z", &through).expect_err("no lent path behind `P.M`");
        assert!(said.contains("has no `q`"), "{said}");
        for term in ["P.M.◌+◌ z z", "z P.M.+ z"] {
            assert_eq!(read(term, &through).expect("the module's"), [own], "{term}");
        }
    }
    let module = of(&["lib", "P", "M"], GuestBrings::Module { rename: None });
    let brought = scope(vec![module, by_name], Lent::Global(other));
    let lent = read("M.◌+◌ z z", &brought).expect("in front, what is lent");
    assert_eq!(lent, [other]);
    let said = read("z M.+ z", &brought).expect_err("two readings");
    assert!(said.contains("`M.+` is ambiguous"), "{said}");
}

/// A host's list fills an omitted `⦃x⦄`, and leaves every other term as it is.
#[test]
fn a_host_lists_instances_for_a_term() {
    use crate::build::{LamBind, Lhs, Var};
    use crate::session::entry::Lent::{Global, Local};
    use crate::session::entry::{GuestBrings, GuestScope, GuestUse};
    let text = "pub data N : Type 0 where\n  z : N\n\npub record C (A : Type 0) : Type 0 where\n  pub tag : N\n\n\
                pub record Over : Type 1 where\n  pub K : Type 0\n  pub c : C K\n  pub run : ⦃c : C K⦄ → N\n\n\
                abbrev pub tag : (A : Type 0) ⦃c : C A⦄ → N\ntag A ⦃c⦄ = c.tag\n\ninstance pub at_n : C N\nat_n = record { tag = z }\n\npub twice : ⦃c : C N⦄ → N → ⦃c : C N⦄ → N\ntwice n = n\n\npub alone : ⦃c : C N⦄ → N\nalone = z\n\npub data D ⦃c : C N⦄ : Type 0 where\n  d0 : D\n";
    let mut modules = MemoryModules([("M".to_string(), text.to_string())].into_iter().collect());
    let lines = [ImportLine::new("M", Span::default())];
    let mut entry =
        Entry::open("Host", &lines, &mut modules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "g a b c d e f h k m n p q r s t u v ; tag g.K ⦃c = assumption⦄ ; λ {w}. assumption ; {! assumption !} ; Over → N ; tag g.K ; g.c.tag ; g.run ; tag N ; tag (g.K) ⦃c = g.c⦄ ; λ {y}. tag g.K ; {y : N} → Id N (tag N) y ; twice ⦃c = at_n⦄ (g.c.tag) ; alone ; let w = D.set_by_fields in g.c.tag ;";
    let place = |x: &str| {
        let at = src.find(&format!("{x} ")).expect("in the text");
        Span::new(at, at + x.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let over = Var::named(&mut names, &nm("g"), place("g")).expect("a name");
    let item = GuestBrings::Item { rename: None };
    let leaf = |x: &str| GuestUse::new(vec![nm("M"), nm(x)], false, item.clone());
    let bare = GuestScope {
        uses: ["N", "Over", "tag", "twice", "alone", "at_n", "D"]
            .map(leaf)
            .into(),
        locals: vec![(nm("g"), over)],
        ..GuestScope::default()
    };
    let listed = GuestScope {
        instances: vec![(Local(over), vec![nm("c")])],
        ..bare.clone()
    };
    let always = GuestScope {
        under_instances_always: true,
        ..listed.clone()
    };
    let at_n = entry.named("M", &nm("at_n"))[0].global;
    assert!(entry.is_an_instance(at_n));
    let named_and_listed = GuestScope {
        instances: vec![(Global(at_n), Vec::new())],
        ..bare.clone()
    };
    let named_always = GuestScope {
        under_instances_always: true,
        ..named_and_listed.clone()
    };
    for cut_off in ["λ {y}. tag g.K", "{y : N} → Id N (tag N) y"] {
        let mut g = builder.group(&[], &[]);
        let refused = entry.term(&mut names, &mut g, place(cut_off), &listed);
        let said = refused.expect_err("refused").message.to_string();
        assert!(said.contains("leaves out `⦃c⦄`"), "{said}");
    }
    let mut g = builder.group(&[], &[]);
    let refused = entry.term(&mut names, &mut g, place("λ {w}. assumption"), &listed);
    let said = refused.expect_err("refused").message.to_string();
    assert!(said.contains("calls a tactic"), "{said}");
    // whether it is admitted, and how many nodes the term has
    let mut read = |name: &str, term: &str, scope: &GuestScope<'static>| {
        let (at, mut g) = (place(name), builder.group(&[], &[]));
        let ty = (entry.term(&mut names, &mut g, place("Over → N"), &bare)).expect("a type");
        let from = g.nodes();
        let body = (entry.term(&mut names, &mut g, place(term), scope)).expect("in scope");
        let nodes = g.nodes() - from;
        let body = g.lam(vec![LamBind::Name(over)], body, at);
        g.clause(Lhs::Alias, body, Vec::new(), at);
        let name = names.name(&nm(name), at).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        // (the leaves that come with the term bring no instance, so no line is advised)
        for e in &out.reports[0].errors {
            assert!(!e.message.to_string().contains("`use` line"), "{e:?}");
        }
        (
            out.reports[0].status == crate::session::Status::Admitted,
            nodes,
        )
    };
    assert!(!read("a", "tag g.K", &bare).0);
    assert!(read("b", "tag g.K", &listed).0);
    assert_eq!(read("c", "g.c.tag", &listed), (true, 3));
    assert!(!read("d", "g.run", &listed).0);
    assert!(read("e", "g.run", &always).0);
    assert!(!read("f", "tag N", &bare).0);
    assert!(read("h", "tag N", &named_and_listed).0);
    assert!(read("m", "twice ⦃c = at_n⦄ (g.c.tag)", &named_and_listed).0);
    assert_eq!(read("n", "alone", &named_and_listed), (false, 1));
    assert!(read("p", "alone", &named_always).0);
    let derived = "let w = D.set_by_fields in g.c.tag";
    assert!(!read("u", derived, &bare).0);
    assert!(read("v", derived, &named_and_listed).0);
    let written = "tag (g.K) ⦃c = g.c⦄";
    assert_eq!(read("k", written, &listed), (true, 7));
    // (a tactic has the list, whatever else the term leaves out)
    let calls = "tag g.K ⦃c = assumption⦄";
    assert!(read("q", calls, &bare).1 < read("r", calls, &listed).1);
    let probe = "{! assumption !}";
    assert!(read("s", probe, &bare).1 < read("t", probe, &listed).1);
}

/// A goal in a term that is not read under the host's instances leaves none out: what is pasted may be read under them.
#[test]
fn a_goal_beside_a_hosts_list_writes_its_instances() {
    use crate::build::Lhs;
    use crate::session::entry::{GuestScope, Lent::Global};
    let text = "pub data N : Type 0 where\n  z : N\n\npub record C : Type 0 where\n  pub tag : N\n\npub data P : N → Type 0 where\n\n\
                pub tag : ⦃c : C⦄ → N\ntag = z\n\npub other : C\nother = record { tag = z }\n\n\
                pub data Q (c : C) : Type 0 where\n";
    let with_one = "f|⦃x : C⦄ → P (tag ⦃c = x⦄)|λ ⦃x⦄. ?";
    for (src, listed, shown) in [
        (with_one, false, "P tag"),
        (with_one, true, "P (tag ⦃c = x⦄)"),
        // (and a variable that the term can't write is kept off a path, as in a text)
        ("f|{M : C} → Q M → P M.tag|λ q. ?", false, "P (M).tag"),
    ] {
        let mut modules = MemoryModules([("M".into(), text.into())].into_iter().collect());
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(UNLIMITED)
        };
        let lines = [ImportLine::new("M", Span::default())];
        let mut entry = Entry::open("Host", &lines, &mut modules, opts).expect("opens");
        let [name, ty, body] = [0, 1, 2].map(|nth| {
            let part = src.split('|').nth(nth).expect("a part");
            let from = src.find(part).expect("there");
            Span::new(from, from + part.len())
        });
        let other = Global(entry.named("M", &nm("other"))[0].global);
        let scope = GuestScope {
            uses: super::leaves(&["M.{C, P, Q, tag}"]),
            instances: Vec::from_iter(listed.then(|| (other, Vec::new()))),
            ..GuestScope::default()
        };
        let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
        let mut g = builder.group(&[], &[]);
        let ty = (entry.term(&mut names, &mut g, ty, &scope)).expect("a type");
        let body = (entry.term(&mut names, &mut g, body, &scope)).expect("a hole");
        g.clause(Lhs::Alias, body, Vec::new(), name);
        let f = names.name(&nm("f"), name).expect("a name");
        let out = entry.submit(&names, &g.function(f, ty).expect("closes"));
        assert_eq!(out.reports[0].goals[0].goal_text(), shown);
    }
}

/// One `Var` or label used twice does not change what an omitted instance means. And a function under a generated name counts as private to the look-up, as its print is.
#[test]
fn a_name_that_a_host_uses_twice_moves_no_instance() {
    use crate::ast::BinderKind::Instance;
    use crate::build::{
        ArgPat, Argument, Bind, Blank, LamBind, Let, LetBind, Lhs, Pat, PatHead, Var,
    };
    use crate::session::Status::Admitted;
    use crate::session::entry::{GuestBrings, GuestScope, GuestUse};
    let text = "pub data N : Type 0 where\n  z : N\n\npub record C (A : Type 0) : Type 0 where\n  pub tag : N\n\n\
                abbrev pub tag : (A : Type 0) ⦃c : C A⦄ → N\ntag A ⦃c⦄ = c.tag\n\nabbrev pub any : (A : Type 0) → C A\nany A = record { tag = z }\n\n\
                pub data Box : Type 0 where\n  box : ⦃o : C N⦄ → Box\n";
    let mut modules = MemoryModules([("M".to_string(), text.to_string())].into_iter().collect());
    let lines = [ImportLine::new("M", Span::default())];
    let mut entry =
        Entry::open("Host", &lines, &mut modules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "o _ _ a b c d e f go ; C N → N ; N × N ; any N ; tag N ; tag Box ; C N ; C Box ; Box → Box → N ; Id N (tag N) z → N ; λ p. z ; N ;";
    let place = |x: &str| {
        let at = src.find(&format!("{x} ")).expect("in the text");
        Span::new(at, at + x.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let label = names.name(&nm("o"), place("o")).expect("a name");
    let o = Var::of(&names, label);
    let item = GuestBrings::Item { rename: None };
    let leaf = |x: &str| GuestUse::new(vec![nm("M"), nm(x)], false, item.clone());
    let scope = GuestScope {
        uses: ["N", "z", "C", "tag", "any", "Box"].map(leaf).into(),
        ..GuestScope::default()
    };
    macro_rules! term {
        ($g:expr, $text:expr) => {
            (entry.term(&mut names, &mut $g, place($text), &scope)).expect("in scope")
        };
    }
    // `(let instance o = any N in tag N, let o = any N in tag N)`, and with `instance` twice
    for (name, second, refused) in [
        ("a", LetBind::Name(o), true),
        ("b", LetBind::Instance(o), false),
    ] {
        let (at, mut g) = (place(name), builder.group(&[], &[]));
        let ty = term!(g, "N × N");
        let mut parts = Vec::new();
        for pat in [LetBind::Instance(o), second] {
            let (value, body, ty) = (term!(g, "any N"), term!(g, "tag N"), None);
            let parts_of = Let {
                pat,
                ty,
                value,
                body,
            };
            parts.push(g.let_(parts_of, at));
        }
        let body = g.tuple(parts, at);
        g.clause(Lhs::Alias, body, Vec::new(), at);
        let name = names.name(&nm(name), at).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        let said = out.refused.map(|it| it.message.to_string());
        assert_eq!(said.is_some(), refused, "{said:?}");
        assert!(said.is_none_or(|it| it.contains("binds both an instance")));
    }
    // `λ o. tag N` beside a `let instance o` that was made and dropped
    let (at, mut g) = (place("f"), builder.group(&[], &[]));
    let (value, body, ty, pat) = (term!(g, "any N"), term!(g, "N"), None, LetBind::Instance(o));
    let parts_of = Let {
        pat,
        ty,
        value,
        body,
    };
    drop(g.let_(parts_of, at));
    let (ty, body) = (term!(g, "C N → N"), term!(g, "tag N"));
    let body = g.lam(vec![LamBind::Name(o)], body, at);
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let name = names.name(&nm("f"), at).expect("a name");
    let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
    assert_ne!(out.reports[0].status, Admitted);
    // `c : ⦃o : C Box⦄ → N`, `c = go ⦃o = any N⦄ where go : ⦃o : C N⦄ → N; go = tag Box`
    let over = |ty| {
        vec![Bind::Named {
            name: o,
            kind: Instance,
            ty,
        }]
    };
    let (at, mut inner) = (place("go"), builder.group(&[], &[]));
    let (its, cod, body) = (
        term!(inner, "C N"),
        term!(inner, "N"),
        term!(inner, "tag Box"),
    );
    let ty = inner.pi(over(its), cod, at);
    inner.clause(Lhs::Alias, body, Vec::new(), at);
    let go = names.name(&nm("go"), at).expect("a name");
    let inner = inner.where_function(go, ty).expect("closes");
    let (at, mut g) = (place("c"), builder.group(&[], &[]));
    let (its, cod, given) = (term!(g, "C Box"), term!(g, "N"), term!(g, "any N"));
    let (ty, head) = (g.pi(over(its), cod, at), g.where_ref(go, at));
    let body = g.app(head, Argument::Instance(label, given), at);
    g.clause(Lhs::Alias, body, vec![inner], at);
    let name = names.name(&nm("c"), at).expect("a name");
    let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
    assert_eq!(out.reports[0].status, Admitted);
    // `d (box ⦃o = _⦄) (box ⦃o = _⦄) = tag N`: two fit
    let (at, mut g) = (place("d"), builder.group(&[], &[]));
    let (ty, body) = (term!(g, "Box → Box → N"), term!(g, "tag N"));
    let con = entry.named("M", &nm("box"))[0].global;
    let mut pats = Vec::new();
    for k in [2, 4] {
        let blank = Blank::at(&mut names, Span::new(k, k + 1)).expect("a blank");
        let field = ArgPat::instance(label, Pat::anon(blank));
        let pat = g.pat_con(PatHead::Con(vec![con]), vec![field], at);
        pats.push(ArgPat::explicit(pat));
    }
    let head_parts = vec![at];
    g.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
    let name = names.name(&nm("d"), at).expect("a name");
    let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
    let said = out.reports[0].errors[0].message.to_string();
    assert!(said.contains("two instances fit"), "{said}");
    // an instance under a generated name does not fill what a `pub` signature leaves out
    let (at, mut g) = (place("e"), builder.group(&[], &[]));
    let (ty, body) = (term!(g, "C N"), term!(g, "any N"));
    g.set_instance();
    g.set_abstract();
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let made = names.generated(&nm("it"), "this test", at).expect("a name");
    let out = entry.submit(&names, &g.function(made, ty).expect("closes"));
    assert_eq!(out.reports[0].status, Admitted);
    let mut g = builder.group(&[], &[]);
    let (ty, body) = (term!(g, "Id N (tag N) z → N"), term!(g, "λ p. z"));
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let name = names.name(&nm("e"), at).expect("a name");
    let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
    let said = out.reports[0].errors[0].message.to_string();
    assert!(said.contains("whose name was generated"), "{said}");
}

/// A field that a host names behind a variable is read as the projections that it stands for, before a field of that name, and is printed so. A binder of the text hides it.
#[test]
fn a_host_names_a_field_behind_a_variable() {
    use crate::build::{Bind, Lhs, Var};
    use crate::session::entry::{GuestScope, Lent::Local};
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let of_x = "record { entry : record { now : Type 0 × Type 0 }; old : Type 0 }";
    let src = format!(
        "a b c d e f g h x|{of_x}|x.old.0 → x.entry.now.0|x.old.0 → (x).old|(x).old → (x).old|x.old → x.old|λ y. y|λ x. x|λ x. x.old|λ y. ?|λ x. ?"
    );
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(&src), entry.builder());
    let x = Var::named(&mut names, &nm("x"), place("x")).expect("a name");
    let mut header = builder.module_group(&[]);
    let ty = entry.term(&mut names, &mut header, place(of_x), &GuestScope::default());
    let param = Bind::Named {
        name: x,
        kind: crate::ast::BinderKind::Explicit,
        ty: ty.expect("a type"),
    };
    let block = (header.module_header(vec![param], place("x"))).expect("a header");
    let mut scope = GuestScope {
        locals: vec![(nm("x"), x)],
        paths: vec![path(Some(Local(x)), "old", Local(x), "entry.now")],
        ..GuestScope::default()
    };
    let mut told = |name: &str, ty: &str, body: &str| {
        let mut g = builder.group(&[], &[&block]);
        let [ty, body] = [ty, body]
            .map(|term| (entry.term(&mut names, &mut g, place(term), &scope)).expect("in scope"));
        g.clause(Lhs::Alias, body, Vec::new(), place(name));
        let name = names.name(&nm(name), place(name)).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        let errors = out.reports[0].errors.iter().map(|e| e.words().into_owned());
        let listed = out.reports[0].goals.iter().flat_map(|goal| &goal.opened);
        (errors.chain(listed.map(|line| line.name.clone()))).collect::<String>()
    };
    assert_eq!(told("a", "x.old.0 → x.entry.now.0", "λ y. y"), "");
    assert_eq!(told("e", "x.old.0 → (x).old", "λ y. ?"), "x.old");
    assert_eq!(told("f", "x.old.0 → (x).old", "λ x. ?"), "");
    // (behind a bracket it is the value's own field, a type; the lent one is a pair)
    assert_eq!(told("g", "(x).old → (x).old", "λ y. y"), "");
    assert_ne!(told("h", "x.old → x.old", "λ y. y"), "");
    for (name, body, said) in [
        ("b", "λ y. y", "`(x).old`, but this has type `x.old.0`"),
        ("c", "λ x. x", "but this has type `x'.entry.now.0`"),
        ("d", "λ x. x.old", "`.old` projects from a record"),
    ] {
        let words = told(name, "x.old.0 → (x).old", body);
        assert!(words.contains(said), "{words}");
    }
    scope.paths.push(path(Some(Local(x)), "old", Local(x), ""));
    let mut g = builder.group(&[], &[&block]);
    assert!((entry.term(&mut names, &mut g, place("λ y. y"), &scope)).is_err());
}

/// A path that a host lends for fields of another thing is read as those projections and printed back, behind a parameter, a declaration or names alone. A binder hides it in the text and in a print.
#[test]
fn a_host_lends_a_path_for_fields_of_another_thing() {
    use crate::build::{Bind, Lhs, Var};
    use crate::session::entry::{GuestScope, Lent::Global, Lent::Local};
    let low = "pub record R : Type 1 where\n  pub m : Type 0 × Type 0\n  pub up : record { k : Type 0 }\n  pub own : Type 0\n\npub data D : Type 0 where\n\npub d : R\nd = record { m = (D, D); up = record { k = D }; own = D }\n";
    let files = [("lib.Low".to_string(), low.to_string())];
    let mut resolve = MemoryModules(files.into_iter().collect());
    let lines = [ImportLine::new("lib.Low", Span::default())];
    let opts = CheckOptions {
        allow_holes: true,
        ..CheckOptions::on(UNLIMITED)
    };
    let mut entry = Entry::open("Host", &lines, &mut resolve, opts).expect("opens");
    let low = std::sync::Arc::clone(entry.imports()[0].1.as_ref().expect("lib.Low"));
    let [r, data, d] = ["R", "D", "d"].map(|x| low.named(x)[0].global);
    let cases = [
        ("T.m.0 → b.m.0", "λ y. y", ""),
        ("T.k → T.Tr.up.k", "λ y. y", ""),
        ("Q.x.k → T.k", "λ y. y", ""),
        ("K.k → K.Tr.up.k", "λ y. y", ""),
        ("T.dk → Same.x.k", "λ y. y", ""),
        ("T.m.1 → T", "λ y. y", "`T`, but this has type `T.m.1`"),
        ("b.up.k → T", "λ y. y", "but this has type `T.k`"),
        ("Q.m.0 → T", "λ y. y", "but this has type `T.m.0`"),
        ("Q.up.k → T", "λ y. y", "but this has type `T.k`"),
        ("Same.x.k → T", "λ y. y", "but this has type `K.k`"),
        ("T.k → T", "λ T. T", "but this has type `Q.up.k`"),
        ("K.k → T", "λ K. K", "but this has type `(lib.Low.d).up.k`"),
        (
            "T.m.no → T",
            "λ y. y",
            "`.no`: the components of a `×` type",
        ),
        (
            "(T : Type 0) → T.k",
            "λ y. y",
            "`.k` projects from a record",
        ),
        ("(b).own → T", "λ y. y", "but this has type `(b).own`"),
        ("T → T", "λ y. ?", "K.k T.m T.k Q.up"),
        ("T → T", "λ K. ?", "T.m T.k Q.up"),
        ("T → T", "λ Q. ?", "K.k T.m T.k"),
        ("T → T", "λ T. ?", "K.k Q.up"),
    ];
    let written = cases.iter().map(|(ty, body, _)| format!("{ty}|{body}"));
    let src = format!("T b|Type 0|R|{}", written.collect::<Vec<_>>().join("|"));
    let place = |word: &str| {
        let from = src.find(&format!("|{word}")).expect(word) + 1;
        Span::new(from, from + word.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(&src), entry.builder());
    let [t, b] = [("T", 0), ("b", 2)]
        .map(|(x, at)| Var::named(&mut names, &nm(x), Span::new(at, at + 1)).expect("a name"));
    let lent = |x: &str, g| crate::scope::Import::lent(&nm(x), g, None);
    let mut scope = GuestScope {
        globals: vec![lent("R", r), lent("K", data)],
        ..GuestScope::default()
    };
    let mut header = builder.module_group(&[]);
    let params = [(t, "Type 0"), (b, "R")].map(|(name, ty)| Bind::Named {
        name,
        kind: crate::ast::BinderKind::Explicit,
        ty: (entry.term(&mut names, &mut header, place(ty), &scope)).expect("a type"),
    });
    let block = (header.module_header(params.into(), place("R"))).expect("a header");
    scope.locals = vec![(nm("T"), t), (nm("b"), b)];
    scope.paths = vec![
        path(Some(Local(t)), "Tr", Local(b), ""),
        path(Some(Local(t)), "m", Local(b), "m"),
        path(Some(Local(t)), "m", Local(b), "m"),
        path(Some(Local(t)), "k", Local(b), "up.k"),
        path(Some(Local(t)), "dk", Global(d), "up.k"),
        path(Some(Local(b)), "no", Local(t), ""),
        path(Some(Local(b)), "own", Global(data), "up"),
        path(None, "Q.x.k", Local(b), "up.k"),
        path(None, "Q.m", Local(b), "m"),
        path(None, "Q.up", Local(b), "up"),
        path(None, "Same.x", Global(data), ""),
        path(Some(Global(data)), "Tr", Global(d), ""),
        path(Some(Global(data)), "k", Global(d), "up.k"),
    ];
    let mut wrong = Vec::new();
    for (n, (ty, body, said)) in cases.into_iter().enumerate() {
        let mut g = builder.group(&[], &[&block]);
        let [ty, term] = [ty, body]
            .map(|term| (entry.term(&mut names, &mut g, place(term), &scope)).expect("in scope"));
        g.clause(Lhs::Alias, term, Vec::new(), place(body));
        let name = (names.given(&nm(&format!("f{n}")), "the host", place(body))).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        let errors = out.reports[0].errors.iter().map(|e| e.words().into_owned());
        let listed = out.reports[0].goals.iter().flat_map(|goal| &goal.opened);
        let told: Vec<_> = errors.chain(listed.map(|line| line.name.clone())).collect();
        let told = told.join(" ");
        let whole = said.is_empty() || body.ends_with('?');
        if told != said && (whole || !told.contains(said)) {
            wrong.push(format!("{n}: {told}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    scope.paths.push(path(Some(Local(t)), "m", Local(b), "up"));
    let mut g = builder.group(&[], &[&block]);
    assert!((entry.term(&mut names, &mut g, place("λ y. y"), &scope)).is_err());
}

/// What antt says of a host's term names a variable as that term's scope does, in a refusal and in a goal. Where the text binds the first name of a path, the variable is
/// told as not in scope.
#[test]
fn a_variable_that_a_host_lends_is_printed_by_the_lent_name() {
    use crate::build::{Bind, Lhs, Var};
    use crate::session::entry::{GuestScope, Lent::Global, Lent::Local};
    let low = "abbrev pub K : Type 0 → Type 1\nK B = (U : Type 0) → U → B\n\n\
               abbrev pub R : Type 0 → Type 1\nR B = record { U : Type 0 ; y : B }\n";
    let files = [("lib.Low".to_string(), low.to_string())];
    let mut resolve = MemoryModules(files.into_iter().collect());
    let lines = [ImportLine {
        module: "lib.Low".to_string(),
        at: Span::default(),
    }];
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let [k, r] =
        ["K", "R"].map(|it| entry.imports()[0].1.as_ref().expect("lib.Low").named(it)[0].global);
    let src = "a b c d e f g h|A.k A → A|Type 0 × Type 0|Type 0|U.row.0 → A|A.tr → A|λ x. x|λ U. U|λ A. A|λ x. ?|B → B × B|K U.row.0 → A|λ x. x.0|R U.row.0 → A";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let at = place("a");
    let row = Var::generated(&mut names, &nm("U"), "the host", at).expect("a name");
    let value = Var::given(&mut names, &nm("X1"), "the host", at).expect("a name");
    let bound = Var::generated(&mut names, &nm("g"), "the host", at).expect("a name");
    let mut header = builder.module_group(&[]);
    let params = [
        (row, "Type 0 × Type 0"),
        (value, "Type 0"),
        (bound, "Type 0"),
    ];
    let params = params.map(|(name, ty)| Bind::Named {
        name,
        kind: crate::ast::BinderKind::Explicit,
        ty: (entry.term(&mut names, &mut header, place(ty), &GuestScope::default()))
            .expect("a type"),
    });
    let block = header.module_header(params.into(), at).expect("a header");
    let scope = |name: &str| GuestScope {
        globals: vec![
            crate::scope::Import::lent(&nm("K"), k, None),
            crate::scope::Import::lent(&nm("R"), r, None),
        ],
        locals: vec![(nm(name), value)],
        paths: vec![
            path(Some(Local(value)), "tr", Local(bound), ""),
            path(Some(Local(value)), "k", Global(k), ""),
            path(None, "U.row", Local(row), ""),
        ],
        ..GuestScope::default()
    };
    let mut told = |name: &str, ty: (&str, &str), body: &str| {
        let mut g = builder.group(&[], &[&block]);
        let [ty, body] = [ty, (body, "A")].map(|(term, lent)| {
            (entry.term(&mut names, &mut g, place(term), &scope(lent))).expect("in scope")
        });
        g.clause(Lhs::Alias, body, Vec::new(), place(name));
        let name = names.name(&nm(name), place(name)).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        let lines = (out.reports[0].goals.iter()).flat_map(|goal| &goal.context);
        let lines = lines.map(|line| format!("{} {}; ", line.name, line.in_scope));
        let errors = out.reports[0].errors.iter().map(|e| e.words().into_owned());
        errors.chain(lines).collect::<String>()
    };
    for (name, ty, body, said) in [
        (
            "a",
            ("U.row.0 → A", "A"),
            "λ x. x",
            "expected type `A`, but this has type `U.row.0`",
        ),
        ("b", ("A.tr → A", "A"), "λ A. A", "but this has type `g`"),
        (
            "c",
            ("U.row.0 → A", "A"),
            "λ U. U",
            "but this has type `U'.0`",
        ),
        (
            "d",
            ("U.row.0 → A", "A"),
            "λ x. ?",
            "U.row true; A true; A.tr true; x true; ",
        ),
        ("e", ("B → B × B", "B"), "λ x. x", "expected type `A × A`"),
        (
            "f",
            ("K U.row.0 → A", "A"),
            "λ x. x.0",
            "(U' : Type 0) → U' → U.row.0",
        ),
        (
            "h",
            ("R U.row.0 → A", "A"),
            "λ x. x.0",
            "record {U as U' : Type 0; y : U.row.0}",
        ),
        // (another term of the group might not have `A`)
        ("g", ("A.k A → A", "A"), "λ x. x", "type `lib.Low.K A`"),
    ] {
        let words = told(name, ty, body);
        assert!(words.contains(said), "{words}");
        assert_eq!(
            words.contains("bound around this text"),
            "bc".contains(name),
            "{words}"
        );
    }
}

/// A term does not go through the rows of a module that its scope brings, taken at levels or not, and what is shown of it is written behind the module's name:
/// also where the two terms of a group have other scopes.
#[test]
fn a_hosts_term_does_not_go_through_the_modules_of_its_scope() {
    use crate::build::Lhs;
    use crate::scope::ROWS_WALKED;
    use crate::session::entry::GuestScope;
    let at_one = antt_text::show::Step::Levels(vec![Some(antt_terms::level::Level::constant(1))]);
    for (line, applied) in [
        ("", None),
        (
            "mod Low {u} where\n\n",
            Some((2, crate::ast::Passes::by([at_one]))),
        ),
    ] {
        let low = (0..500).map(|k| format!("abbrev pub t{k} : Type 1\nt{k} = Type 0\n\n"));
        let low = format!(
            "{line}{}pub record L : Type 0 where\n",
            low.collect::<String>()
        );
        let mut resolve = MemoryModules([("lib.Low".to_string(), low)].into_iter().collect());
        let lines = [ImportLine::new("lib.Low", Span::default())];
        let mut entry =
            Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
        let src = "L.t1|L.t2 → L.t2";
        let (ty, body) = (Span::new(0, 4), Span::new(5, src.len()));
        let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
        let scope = |leaves: &[&str]| {
            let mut uses = super::leaves(leaves);
            uses.iter_mut()
                .for_each(|it| it.applied.clone_from(&applied));
            GuestScope {
                uses,
                ..GuestScope::default()
            }
        };
        let (alone, beside) = (
            scope(&["lib.Low as L"]),
            scope(&["lib.Low as L", "lib.Low.{L}"]),
        );
        let mut walked = |k: usize| {
            let of_the_body = if k == 2 { &beside } else { &alone };
            ROWS_WALKED.set(0);
            let mut g = builder.group(&[], &[]);
            let of = entry.term(&mut names, &mut g, ty, &alone).expect("a type");
            let is = entry
                .term(&mut names, &mut g, body, of_the_body)
                .expect("a term");
            g.clause(Lhs::Alias, is, Vec::new(), ty);
            let f = names
                .given(&nm(&format!("f{k}")), "the host", ty)
                .expect("a name");
            let out = entry.submit(&names, &g.function(f, of).expect("closes"));
            let said = out.reports[0].errors[0].words();
            assert!(said.contains("`L.t1`"), "{said}");
            ROWS_WALKED.get()
        };
        walked(0);
        assert!(walked(1) < 250);
        assert!(walked(2) > 500);
    }
}

/// What antt shows of a host's term writes items as the term's scope does: by its leaves and by what it lends, and not by a name that means something else in
/// some term of the group, or that the module declares. What is shown is read in that scope. A record is taken only under the leaves that it was made under.
#[test]
fn a_goal_in_a_hosts_term_is_written_by_the_names_of_its_scope() {
    use crate::build::{LamBind, Lhs, Var};
    use crate::session::entry::{GuestScope, Records};
    const LOW: &str = "pub data N : Type 0 where\n  z : N\n\ninfixl 6 ◌+◌\npub ◌+◌ : N → N → N\na + b = a\n\npub data P : N → Type 0 where\n\n\
                       pub k : N\nk = z\n\nabbrev pub G : Type 0\nG = P (z + k)\n";
    // the goal's computed type, where the type `G` and the body `?` are read with these leaves, `k` is lent as `lent` and a variable is lent under the names `local`
    let goal = |[of_the_type, of_the_body]: [&str; 2],
                [lent, local]: [&str; 2],
                earlier: &[&[u8]],
                pasted: &str| {
        let files = [("lib.Low".to_string(), LOW.to_string())];
        let mut resolve = MemoryModules(files.into_iter().collect());
        let lines = [ImportLine::new("lib.Low", Span::default())];
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(UNLIMITED)
        };
        let records = Records { earlier };
        let mut entry =
            Entry::open_recording("Host", &lines, &mut resolve, opts, records).expect("opens");
        let k = entry.named("lib.Low", &nm("k"))[0].global;
        let src = format!("f|lib.Low.N → lib.Low.G|let g : package.lib.Low.G = ({pasted}) in g");
        let [name, ty, body] = [0, 1, 2].map(|nth| {
            let part = src.split('|').nth(nth).expect("a part");
            let from = src.find(part).expect("there");
            Span::new(from, from + part.len())
        });
        let (mut names, mut builder) = (NameTable::unbranded(&src), entry.builder());
        // (the module declares `e` first)
        let mut g = builder.group(&[], &[]);
        let [of_e, e_is] = [1, 0].map(|l| g.universe(crate::build::Level::num(l), name));
        g.clause(Lhs::Alias, e_is, Vec::new(), name);
        let e = names.given(&nm("e"), "the host", name).expect("a name");
        entry.submit(&names, &g.function(e, of_e).expect("closes"));
        let x = Var::generated(&mut names, &nm("x"), "the host", name).expect("a name");
        let scope = |leaves: &str, locals: bool| GuestScope {
            uses: super::leaves(&[leaves]),
            globals: vec![crate::scope::Import::lent(&nm(lent), k, None)],
            locals: Vec::from_iter(local.split(',').filter(|_| locals).map(|it| (nm(it), x))),
            ..GuestScope::default()
        };
        let mut g = builder.group(&[], &[]);
        let [ty, body] = [
            (ty, scope(of_the_type, false)),
            (body, scope(of_the_body, true)),
        ]
        .map(|(at, scope)| (entry.term(&mut names, &mut g, at, &scope)).expect("in scope"));
        let body = g.lam(vec![LamBind::Name(x)], body, name);
        g.clause(Lhs::Alias, body, Vec::new(), name);
        let f = names.name(&nm("f"), name).expect("a name");
        let out = entry.submit(&names, &g.function(f, ty).expect("closes"));
        assert!(out.reports[0].errors.is_empty(), "{:?}", out.reports[0]);
        let shown = out.reports[0].goals[0].goal.as_ref().expect("a type");
        let shown = shown.normal.clone().unwrap_or(shown.glued.clone());
        let mut done = entry.finish(&names);
        let pack = done.records.remove(0).bytes.expect("a pack");
        (shown, pack, out.installed)
    };
    let (all, few) = ("lib.Low.{P, z, ◌+◌}", "lib.Low.{z}");
    for (leaves, names, shown) in [
        ([all, all], ["c", "x"], "P (z + c)"),
        ([all, all], ["z", "x"], "P (lib.Low.z + z)"),
        ([all, all], ["c", "P"], "lib.Low.P (z + c)"),
        ([all, all], ["c", "c"], "P (z + lib.Low.k)"),
        ([all, all], ["c", "x,P"], "lib.Low.P (z + c)"),
        ([all, all], ["c", "x,c"], "P (z + lib.Low.k)"),
        (
            [all, "lib.Low.{z, ◌+◌}"],
            ["c", "x,lib"],
            "package.lib.Low.P (z + c)",
        ),
        ([all, few], ["c", "x"], "lib.Low.P (lib.Low.◌+◌ z c)"),
        ([few, all], ["c", "x"], "lib.Low.P (lib.Low.◌+◌ z c)"),
        (
            [all, "lib.Low.{P, z, ◌+◌ as ◌*◌}"],
            ["c", "x"],
            "P (lib.Low.◌+◌ z c)",
        ),
        (
            ["lib.Low.{P as e, z, ◌+◌}"; 2],
            ["c", "x"],
            "lib.Low.P (z + c)",
        ),
        (["lib.Low"; 2], ["c", "x"], "Low.P (Low.◌+◌ Low.z c)"),
        (
            ["lib.Low.{P as Q, ◌+◌ as ◌*◌}"; 2],
            ["c", "x"],
            "Q (lib.Low.z * c)",
        ),
    ] {
        assert_eq!(goal(leaves, names, &[], "?").0, shown);
        goal(leaves, names, &[], &format!("let h : {shown} = ? in h"));
    }
    let earlier = goal([all, all], ["c", "x"], &[], "?").1;
    for (leaves, shown, from_the_record) in [
        (all, "P (z + c)", true),
        (few, "lib.Low.P (lib.Low.◌+◌ z c)", false),
    ] {
        let again = goal([leaves; 2], ["c", "x"], &[&earlier], "?");
        assert_eq!((&*again.0, again.2), (shown, from_the_record));
    }
}

/// An item of the host's own module is shown in a term's goal by the name under which it is lent, and whole where the term means something else by its name.
/// A record that was made under another scope is not reused.
#[test]
fn an_own_item_is_shown_as_the_hosts_term_can_read_it() {
    use crate::build::Lhs;
    use crate::session::entry::{GuestScope, Records};
    let goal = |[own, leaf, lent]: [&str; 3], earlier: &[&[u8]]| {
        let low = "pub data N : Type 0 where\n\npub M : Type 1\nM = Type 0\n";
        let files = [("lib.Low".to_string(), low.to_string())];
        let mut resolve = MemoryModules(files.into_iter().collect());
        let lines = [ImportLine::new("lib.Low", Span::default())];
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(UNLIMITED)
        };
        let records = Records { earlier };
        let mut entry =
            Entry::open_recording("Host", &lines, &mut resolve, opts, records).expect("opens");
        let (mut names, mut builder) = (NameTable::unbranded("? f"), entry.builder());
        let at = Span::new(0, 1);
        let mut g = builder.group(&[], &[]);
        let [of, is] = [1, 0].map(|l| g.universe(crate::build::Level::num(l), at));
        g.clause(Lhs::Alias, is, Vec::new(), at);
        g.set_abstract();
        let own = names.given(&nm(own), "the host", at).expect("a name");
        let own = (entry.submit(&names, &g.function(own, of).expect("closes"))).minted[0].1;
        let lend = |it| crate::scope::Import::lent(&nm(it), own, None);
        let scope = GuestScope {
            uses: super::leaves(&[leaf]),
            globals: lent.split_whitespace().map(lend).collect(),
            ..GuestScope::default()
        };
        let mut g = builder.group(&[], &[]);
        let ty = g.global(own, at);
        let body = (entry.term(&mut names, &mut g, at, &scope)).expect("a hole");
        g.clause(Lhs::Alias, body, Vec::new(), at);
        let f = names.name(&nm("f"), Span::new(2, 3)).expect("a name");
        let out = entry.submit(&names, &g.function(f, ty).expect("closes"));
        let shown = out.reports[0].goals[0].goal.as_ref().expect("a type");
        let shown = shown.glued.to_string();
        let pack = entry.finish(&names).records.remove(0).bytes;
        (shown, pack.expect("a pack"), out.installed)
    };
    for (scope, shown) in [
        (["e", "lib.Low.{N}", "e"], "e"),
        (["e", "lib.Low.{N}", "u"], "u"),
        (["e", "lib.Low.{N}", "u e"], "e"),
        (["e", "lib.Low.{M as e}", "u"], "u"),
        (["e", "lib.Low.{M as e}", ""], "Host.e"),
        (["tt", "lib.Low.{N}", "tt"], "tt"),
        (["tt", "lib.Low.{N}", ""], "Host.tt"),
    ] {
        assert_eq!(goal(scope, &[]).0, shown, "{scope:?}");
    }
    let earlier = goal(["e", "lib.Low.{N}", ""], &[]).1;
    for (leaf, shown, from_the_record) in [
        ("lib.Low.{N}", "e", true),
        ("lib.Low.{M as e}", "Host.e", false),
    ] {
        let again = goal(["e", leaf, ""], &[&earlier]);
        assert_eq!((&*again.0, again.2), (shown, from_the_record));
    }
}

/// A recursive call is shown by the function's whole name where the host's term means something else by its own name, in a goal and in a refusal. A `where` function has no such name.
#[test]
fn a_function_that_is_being_declared_gives_way_to_what_a_hosts_term_brings() {
    use crate::build::{ArgPat, Argument, Lhs, Pat, PatHead, Var};
    use crate::session::entry::GuestScope;
    let low = "pub data N : Type 0 where\n  z : N\n  s : N → N\n\npub data P : N → Type 0 where\n\nabbrev pub Endo : Type 0\nEndo = N → N\n\npub g : N → N\ng n = n\n\npub takes : (n : N) → P n → N\ntakes n p = n\n";
    let said = |text: &'static str, leaf: &str, nested: bool| {
        let files = [("lib.Low".to_string(), low.to_string())];
        let mut resolve = MemoryModules(files.into_iter().collect());
        let lines = [ImportLine::new("lib.Low", Span::default())];
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(UNLIMITED)
        };
        let mut entry = Entry::open("Host", &lines, &mut resolve, opts).expect("opens");
        let (mut names, mut builder) = (NameTable::unbranded(text), entry.builder());
        let at = Span::new(0, 1);
        let [z, s, endo, takes] =
            ["z", "s", "Endo", "takes"].map(|it| entry.named("lib.Low", &nm(it))[0].global);
        let f = names.given(&nm("f"), "the host", at).expect("a name");
        let n = Var::given(&mut names, &nm("n"), "the host", at).expect("a variable");
        let scope = GuestScope {
            uses: super::leaves(&[leaf]),
            locals: vec![(nm("n"), n)],
            ..GuestScope::default()
        };
        let mut g = builder.group(&[], &[]);
        for recursive in [false, true] {
            let below = Vec::from_iter(recursive.then(|| ArgPat::explicit(Pat::var(n))));
            let con = PatHead::Con(vec![if recursive { s } else { z }]);
            let pats = vec![ArgPat::explicit(g.pat_con(con, below, at))];
            let mut body = g.constructor_ref(vec![z], at);
            if recursive {
                let (own, n, head) = (g.sibling(f, at), g.local(n, at), g.global(takes, at));
                let call = g.app(own, Argument::Explicit(n), at);
                let term = (entry.term(&mut names, &mut g, at, &scope)).expect("a term");
                body = g.app(head, Argument::Explicit(call), at);
                body = g.app(body, Argument::Explicit(term), at);
            }
            let head_parts = vec![at];
            g.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
        }
        let (mut ty, mut f) = (g.global(endo, at), f);
        if nested {
            let helper = g.where_function(f, ty).expect("closes");
            g = builder.group(&[], &[]);
            let body = g.where_ref(f, at);
            g.clause(Lhs::Alias, body, vec![helper], at);
            ty = g.global(endo, at);
            f = names.given(&nm("top"), "the host", at).expect("a name");
        }
        let out = entry.submit(&names, &g.function(f, ty).expect("closes"));
        let report = &out.reports[0];
        let goal = |it: &crate::report::Goal| it.goal.as_ref().expect("a type").glued.to_string();
        (report.goals.first()).map_or_else(|| report.errors[0].words().to_string(), goal)
    };
    assert_eq!(said("?", "lib.Low.{N, P}", false), "P (f n)");
    let taken = "lib.Low.{N, P, g as f}";
    assert_eq!(said("?", taken, false), "P (Host.f n)");
    assert_eq!(said("?", taken, true), "P (f n)");
    let refused = said("n", taken, false);
    assert!(
        refused.contains("expected type `P (Host.f n)`"),
        "{refused}"
    );
}

/// The refusal of the own module's path does not advise a name under which another item is lent.
#[test]
fn the_own_path_is_refused_by_what_is_lent_under_the_items_name() {
    use crate::session::entry::GuestScope;
    let mut resolve = MemoryModules(Default::default());
    let opts = CheckOptions::on(UNLIMITED);
    let mut entry = Entry::open("app.Host", &[], &mut resolve, opts).expect("opens");
    let (mut names, mut builder) = (NameTable::unbranded("app.Host.e"), entry.builder());
    let at = Span::new(0, 10);
    let own = ["e", "d"].map(|it| {
        let mut g = builder.group(&[], &[]);
        let [of, is] = [1, 0].map(|l| g.universe(crate::build::Level::num(l), at));
        g.clause(crate::build::Lhs::Alias, is, Vec::new(), at);
        let name = names.given(&nm(it), "the host", at).expect("a name");
        (entry.submit(&names, &g.function(name, of).expect("closes"))).minted[0].1
    });
    for (lent, advised) in own.into_iter().zip([true, false]) {
        let scope = GuestScope {
            globals: vec![crate::scope::Import::lent(&nm("e"), lent, None)],
            ..GuestScope::default()
        };
        let mut g = builder.group(&[], &[]);
        let refused = (entry.term(&mut names, &mut g, at, &scope)).expect_err("no such path");
        let said = refused.message.to_string();
        assert_eq!(said.contains("write `e`"), advised, "{said}");
    }
}

/// An own item's name is also taken by an earlier module's item and by an own record's field, each lent under its own name. An own constructor whose name is taken stands behind its type,
/// and an item of a `mod _` block is written whole, with the block's variable.
#[test]
fn an_own_name_is_taken_by_what_is_only_spelled_like_it() {
    use crate::ast::BinderKind::Explicit;
    use crate::build::{Argument, Bind, Level, Lhs, Var};
    use crate::session::entry::GuestScope;
    let low = "pub data N : Type 0 where\n  z : N\n\npub data P (A : Type 0) : A → Type 0 where\n";
    let files = [("lib.Low".to_string(), low.to_string())];
    let mut resolve = MemoryModules(files.into_iter().collect());
    let lines = [ImportLine::new("lib.Low", Span::default())];
    let opts = CheckOptions::on(UNLIMITED);
    let mut entry = Entry::open("First", &lines, &mut resolve, opts).expect("opens");
    let (mut names, mut builder) = (NameTable::unbranded("? y"), entry.builder());
    let (at, y_at) = (Span::new(0, 1), Span::new(2, 3));
    let [n, p] = ["N", "P"].map(|it| entry.named("lib.Low", &nm(it))[0].global);
    let y = Var::named(&mut names, &nm("y"), y_at).expect("a variable");
    let mut header = builder.module_group(&[]);
    let ty = header.universe(Level::num(0), at);
    let binds = vec![Bind::Named {
        name: y,
        kind: Explicit,
        ty,
    }];
    let block = header.module_header(binds, at).expect("closes");
    macro_rules! given {
        ($it:expr) => {
            names.given(&nm($it), "the host", at).expect("a name")
        };
    }
    // an abstract type `name`, under `blocks`
    macro_rules! shut {
        ($name:expr, $blocks:expr) => {{
            let mut g = builder.group(&[], $blocks);
            let (ty, is, name) = (
                g.universe(Level::num(0), at),
                g.global(n, at),
                given!($name),
            );
            g.clause(Lhs::Alias, is, Vec::new(), at);
            g.set_abstract();
            entry
                .submit(&names, &g.function(name, ty).expect("closes"))
                .minted[0]
                .1
        }};
    }
    // the goal of a hole whose type the closure builds, where `lent` is lent and the leaves are read
    let mut nth = 0;
    macro_rules! goal {
        ($blocks:expr, $leaves:expr, $lent:expr, $ty:expr) => {{
            let lend = |(it, g)| crate::scope::Import::lent(&nm(it), g, None);
            let scope = GuestScope {
                uses: super::leaves(&[$leaves]),
                globals: $lent.into_iter().map(lend).collect(),
                locals: Vec::from_iter((!$blocks.is_empty()).then(|| (nm("y"), y))),
                ..GuestScope::default()
            };
            let mut g = builder.group(&[], $blocks);
            let ty = $ty(&mut g);
            let body = (entry.term(&mut names, &mut g, at, &scope)).expect("a hole");
            g.clause(Lhs::Alias, body, Vec::new(), at);
            nth += 1;
            let f = given!(&format!("f{nth}"));
            let out = entry.submit(&names, &g.function(f, ty).expect("closes"));
            let shown = out.reports[0].goals[0].goal.as_ref().expect("a type");
            shown.glued.to_string()
        }};
    }
    type G<'g> = &'g mut crate::build::Group<'static>;
    let none: &[&crate::build::Module<'static>] = &[];
    let [earlier, alone] = [shut!("e", none), shut!("only", none)];
    entry.next_module("Second").expect("begins");
    let e = shut!("e", none);
    let own = |g: G<'_>| g.global(e, at);
    assert_eq!(
        goal!(none, "lib.Low.{N}", [("e", earlier)], own),
        "Second.e"
    );
    let it = |g: G<'_>| g.global(alone, at);
    assert_eq!(goal!(none, "lib.Low.{N}", [("only", alone)], it), "only");
    let mut g = builder.group(&[], none);
    let (sort, ty) = (g.universe(Level::num(0), at), g.global(n, at));
    let field = Var::given(&mut names, &nm("e"), "the host", at).expect("a field");
    g.field_decl(field, ty, None);
    let record = g.record(given!("R"), Vec::new(), sort).expect("closes");
    let record = entry.submit(&names, &record).minted[0].1;
    let field = entry.field(record, &nm("e")).expect("a field");
    assert_eq!(goal!(none, "lib.Low.{N}", [("e", field)], own), "Second.e");
    let mut g = builder.group(&[], none);
    let (d, c, sort) = (given!("D"), given!("z"), g.universe(Level::num(0), at));
    let end = g.sibling(d, at);
    g.constructor_decl(&[c], end);
    let minted = (entry.submit(&names, &g.data(d, Vec::new(), sort).expect("closes"))).minted;
    let (d, c) = (minted[0].1, minted[1].1);
    let at_c = |g: G<'_>| {
        let (head, d, c) = (
            g.global(p, at),
            g.global(d, at),
            g.constructor_ref(vec![c], at),
        );
        let head = g.app(head, Argument::Explicit(d), at);
        g.app(head, Argument::Explicit(c), at)
    };
    assert_eq!(goal!(none, "lib.Low.{P, z}", [("D", d)], at_c), "P D D.z");
    let b = shut!("b", &[&block]);
    let here = |g: G<'_>| g.global(b, at);
    let outside = |g: G<'_>| {
        let (head, n) = (g.global_from_outside(b, at), g.global(n, at));
        g.app(head, Argument::Explicit(n), at)
    };
    let (leaves, lent) = ("lib.Low.{N, z as b}", [("D", d)]);
    assert_eq!(goal!(&[&block], leaves, lent, here), "Second.b y");
    assert_eq!(goal!(&[&block], leaves, lent, outside), "Second.b N");
}

/// What a host lends as `T.f`, be it a data type or what has a name of its own, is read before the field `f` of `T`. So that field is printed `(T).f`, and every other bare.
#[test]
fn a_field_that_is_spelled_like_a_lent_name_is_printed_behind_a_bracket() {
    use crate::build::{Bind, Lhs, Var};
    use crate::session::entry::{GuestScope, Lent::Global, Lent::Local};
    let low = "pub record R : Type 1 where\n  pub f : Type 0\n\npub data D : Type 0 where\n";
    let files = [("lib.Low".to_string(), low.to_string())];
    let mut resolve = MemoryModules(files.into_iter().collect());
    let lines = [ImportLine::new("lib.Low", Span::default())];
    let opts = CheckOptions {
        allow_holes: true,
        ..CheckOptions::on(UNLIMITED)
    };
    let mut entry = Entry::open("Host", &lines, &mut resolve, opts).expect("opens");
    let low = std::sync::Arc::clone(entry.imports()[0].1.as_ref().expect("lib.Low"));
    let (r, d) = (low.named("R")[0].global, low.named("D")[0].global);
    let src = "a b c d e|R|(T).f → (T).f|λ x. ?";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let [t, u] =
        ["T", "U"].map(|x| Var::given(&mut names, &nm(x), "the host", place("a")).expect("a name"));
    let with_r = GuestScope {
        globals: vec![crate::scope::Import::lent(&nm("R"), r, None)],
        ..GuestScope::default()
    };
    let mut header = builder.module_group(&[]);
    let params = [t, u].map(|name| Bind::Named {
        name,
        kind: crate::ast::BinderKind::Explicit,
        ty: (entry.term(&mut names, &mut header, place("R"), &with_r)).expect("a type"),
    });
    let block = header
        .module_header(params.into(), place("a"))
        .expect("a header");
    for (name, lent, shown) in [
        ("a", None, "T.f"),
        ("b", Some(("f", Global(d))), "(T).f"),
        ("c", Some(("f", Local(u))), "(T).f"),
        ("d", Some(("f.g", Local(u))), "(T).f"),
        ("e", Some(("ff", Local(u))), "T.f"),
    ] {
        let scope = GuestScope {
            locals: vec![(nm("T"), t), (nm("U"), u)],
            paths: Vec::from_iter(lent.map(|(names, lent)| path(Some(Local(t)), names, lent, ""))),
            ..GuestScope::default()
        };
        let mut g = builder.group(&[], &[&block]);
        let [ty, body] = ["(T).f → (T).f", "λ x. ?"]
            .map(|term| (entry.term(&mut names, &mut g, place(term), &scope)).expect("in scope"));
        g.clause(Lhs::Alias, body, Vec::new(), place(name));
        let name = names.name(&nm(name), place(name)).expect("a name");
        let out = entry.submit(&names, &g.function(name, ty).expect("closes"));
        let goal = out.reports[0].goals[0].goal.as_ref().expect("a type");
        assert_eq!(goal.glued, shown);
    }
}

/// What a host lends or brings for a term under a name of the prelude's hides that, though no line of the module has it: the list that the prints ask has the name.
#[test]
fn a_group_lists_the_names_of_the_prelude_that_a_hosts_scope_covers() {
    use crate::session::entry::GuestScope;
    let low = "pub data Unit : Type 0 where\n\npub data Id : Type 0 where\n\nabbrev pub J◌ : Id → Id\nJ◌ = λ x. x\n";
    let files = [("lib.Low".to_string(), low.to_string())];
    let mut resolve = MemoryModules(files.into_iter().collect());
    let lines = [ImportLine::new("lib.Low", Span::default())];
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let id = entry.imports()[0].1.as_ref().expect("lib.Low").named("Id")[0].global;
    let scope = GuestScope {
        uses: super::leaves(&["lib.Low.{Unit, Id as Path, J◌}", "Prim.{Dec, Dec as tt}"]),
        globals: vec![crate::scope::Import::lent(&nm("Id"), id, None)],
        ..GuestScope::default()
    };
    let src = "f|Type 0";
    let (mut names, mut builder) = (NameTable::unbranded(src), entry.builder());
    let mut g = builder.group(&[], &[]);
    let mut term = || (entry.term(&mut names, &mut g, Span::new(2, 8), &scope)).expect("read");
    let (ty, body) = (term(), term());
    g.clause(crate::build::Lhs::Alias, body, Vec::new(), Span::new(0, 1));
    let name = names.name(&nm("f"), Span::new(0, 1)).expect("a name");
    let built = g.function(name, ty).expect("closes");
    let listed = built.scoped().opened.iter().map(|o| o.name.as_str());
    assert_eq!(
        listed.collect::<Vec<_>>(),
        ["Id", "J", "Path", "Unit", "tt"]
    );
}

/// A host is told which leading arguments of a row are implicit, and of a field those of its own type.
#[test]
fn a_host_is_told_the_implicit_arguments_of_a_row() {
    let text = "pub record R (A : Type 0) (a : A) : Type 1 where\n  pub plain : A → A\n  pub mixed : {B : Type 0} → B → {C : Type 0} → C → A\n  pub found : ⦃b : A⦄ → A\n\n\
                pub f : (A : Type 0) → {B : Type 0} → B → A → A\nf A b a = a\n";
    let mut modules = MemoryModules([("M".to_string(), text.to_string())].into_iter().collect());
    let lines = [ImportLine::new("M", Span::default())];
    let entry =
        Entry::open("Host", &lines, &mut modules, CheckOptions::on(UNLIMITED)).expect("opens");
    let id = |name: &str| entry.named("M", &nm(name))[0].global;
    let field = |name: &str| entry.field(id("R"), &nm(name)).expect("a field");
    let named = |name: &str| Some(crate::ast::ImplicitBinder::in_braces(name));
    for (row, told) in [
        (field("plain"), vec![]),
        (field("mixed"), vec![named("B"), None, named("C")]),
        (
            field("found"),
            vec![crate::ast::ImplicitBinder::of(
                crate::ast::BinderKind::Instance,
                "b",
            )],
        ),
        (id("f"), vec![None, named("B")]),
        (id("R"), vec![]),
    ] {
        assert_eq!(entry.implicit_arguments(row), Some(&told[..]));
    }
    assert_eq!(entry.implicit_arguments(GlobalId(u32::MAX)), None);
}

/// A host's term names `Prim.Derive` by its path with no line, since antt's prints do; `Prim.Axiom` wants its line.
#[test]
fn a_hosts_term_names_the_derivation_library_with_no_line() {
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "Prim.Derive.Or ⊥ ⊥|Prim.Axiom.Lem";
    let (mut names, bar) = (NameTable::unbranded(src), src.find('|').expect("a bar"));
    let mut g = entry.builder().group(&[], &[]);
    let read = [Span::new(0, bar), Span::new(bar + 1, src.len())]
        .map(|at| (entry.term(&mut names, &mut g, at, &Default::default())).is_ok());
    assert_eq!(read, [true, false]);
}

/// A host's term names the level parameters that the host lends it, in a block's header too, and no other.
#[test]
fn a_hosts_term_names_the_levels_that_are_lent() {
    use crate::build::{Bind, Lhs, Var};
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "A|Type a|Type b|A → A";
    let place = |word: &str| {
        let from = src.rfind(word).expect(word);
        Span::new(from, from + word.len())
    };
    let (mut names, at) = (NameTable::unbranded(src), Span::new(0, 1));
    let [a, b, f] = ["a", "b", "f"].map(|it| names.given(&nm(it), "the host", at).expect("a name"));
    let name = Var::named(&mut names, &nm("A"), at).expect("a name");
    let scope = crate::session::entry::GuestScope {
        levels: vec![(nm("b"), 1)],
        locals: vec![(nm("A"), name)],
        ..Default::default()
    };
    let mut builder = entry.builder();
    let outer = builder.module_group(&[a]).module_header(Vec::new(), at);
    let mut header = builder.module_group(&[b]);
    let mut read = |g: &mut _, word| entry.term(&mut names, g, place(word), &scope);
    let (kind, ty) = (
        crate::ast::BinderKind::Explicit,
        read(&mut header, "Type b").expect("lent"),
    );
    let inner = header.module_header(vec![Bind::Named { name, kind, ty }], at);
    let blocks = [outer, inner].map(|it| it.expect("closes"));
    let mut g = builder.group(&[a, b], &blocks.each_ref());
    let [ty, body] = ["Type b", "A → A"].map(|word| read(&mut g, word).expect(word));
    assert!(read(&mut g, "Type a").is_err());
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let submitted = entry.submit(&names, &g.function(f, ty).expect("closes"));
    assert_eq!(submitted.reports[0].status, Status::Admitted);
    let f = entry.exports().named("f")[0].global;
    assert_eq!(entry.level_names(f), Some(&["a".into(), "b".into()][..]));
}

/// What the scope checker notes in a term that a host hands over is told with the group that the term comes to stand in, as a file's group is told: here
/// that `?12` was read as a blank and not as a hole. It is told once for a group, of the terms that were read into that group
/// alone, its `where` blocks among them.
#[test]
fn what_is_noted_in_a_hosts_term_is_told_with_its_group() {
    use crate::build::Lhs;
    use crate::session::entry::GuestScope;
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "a b c d e w v|Type 1|let T : ?12 = Type 0 in T|let U : ?13 = Type 0 in U|Type 0|let X : ?14 = Type 0 in X|let Y : ?15 = Type 0 in Y|let Z : ?16 = Type 0 in Z|let S : ?17 = Type 0 in S";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let scope = GuestScope::default();
    let note = |word: &str| {
        format!(
            "`{word}` is no hole: antt reads it as `_`, with its arguments and projections, as it reads what a goal prints. For a hole, write `?`, or `?name` with a name that is not all digits"
        )
    };
    let notes = |s: &crate::session::entry::Submitted<'_>| {
        assert_eq!(
            s.reports[0].status,
            Status::Admitted,
            "{:?}",
            s.reports[0].errors
        );
        (s.reports[0].notes.iter())
            .map(|(_, said)| said.clone())
            .collect::<Vec<_>>()
    };
    // (read and never used)
    let mut unused = builder.group(&[], &[]);
    let _ = (entry.term(
        &mut names,
        &mut unused,
        place("let X : ?14 = Type 0 in X"),
        &scope,
    ))
    .expect("a term");
    // `b`'s term is read before `a` is submitted
    let mut a = builder.group(&[], &[]);
    let mut b = builder.group(&[], &[]);
    let ty = (entry.term(&mut names, &mut a, place("Type 1"), &scope)).expect("a type");
    let body = (entry.term(
        &mut names,
        &mut a,
        place("let T : ?12 = Type 0 in T"),
        &scope,
    ))
    .expect("a term");
    let b_ty = (entry.term(&mut names, &mut b, place("Type 1"), &scope)).expect("a type");
    let b_body = (entry.term(
        &mut names,
        &mut b,
        place("let U : ?13 = Type 0 in U"),
        &scope,
    ))
    .expect("a term");
    a.clause(
        Lhs::Alias,
        body,
        Vec::new(),
        place("let T : ?12 = Type 0 in T"),
    );
    let a = a
        .function(names.name(&nm("a"), place("a")).expect("a name"), ty)
        .expect("built");
    assert_eq!(notes(&entry.submit(&names, &a)), [note("?12")]);
    b.clause(
        Lhs::Alias,
        b_body,
        Vec::new(),
        place("let U : ?13 = Type 0 in U"),
    );
    let b = b
        .function(names.name(&nm("b"), place("b")).expect("a name"), b_ty)
        .expect("built");
    assert_eq!(notes(&entry.submit(&names, &b)), [note("?13")]);
    // a group with no such word has no note, and the term that was never used has left none behind for it
    let mut c = builder.group(&[], &[]);
    let ty = (entry.term(&mut names, &mut c, place("Type 1"), &scope)).expect("a type");
    let body = (entry.term(&mut names, &mut c, place("Type 0"), &scope)).expect("a term");
    c.clause(Lhs::Alias, body, Vec::new(), place("Type 0"));
    let c = c
        .function(names.name(&nm("c"), place("c")).expect("a name"), ty)
        .expect("built");
    assert_eq!(notes(&entry.submit(&names, &c)), Vec::<String>::new());
    // the word stands in a `where` block alone
    macro_rules! helper {
        ($name:literal, $text:literal) => {{
            let mut w = builder.group(&[], &[]);
            let ty = (entry.term(&mut names, &mut w, place("Type 1"), &scope)).expect("a type");
            let body = (entry.term(&mut names, &mut w, place($text), &scope)).expect("a term");
            w.clause(Lhs::Alias, body, Vec::new(), place($text));
            (w.where_function(names.name(&nm($name), place($name)).expect("a name"), ty))
                .expect("built")
        }};
    }
    let w = helper!("w", "let Y : ?15 = Type 0 in Y");
    let v = helper!("v", "let Z : ?16 = Type 0 in Z");
    let mut d = builder.group(&[], &[]);
    let ty = (entry.term(&mut names, &mut d, place("Type 1"), &scope)).expect("a type");
    let body = (entry.term(&mut names, &mut d, place("Type 0"), &scope)).expect("a term");
    d.clause(Lhs::Alias, body, vec![w], place("Type 0"));
    let d = d
        .function(names.name(&nm("d"), place("d")).expect("a name"), ty)
        .expect("built");
    assert_eq!(notes(&entry.submit(&names, &d)), [note("?15")]);
    // two such words in one group: it is told once, of the group's own term before its `where` block's
    let mut e = builder.group(&[], &[]);
    let ty = (entry.term(&mut names, &mut e, place("Type 1"), &scope)).expect("a type");
    let text = "let S : ?17 = Type 0 in S";
    let body = (entry.term(&mut names, &mut e, place(text), &scope)).expect("a term");
    e.clause(Lhs::Alias, body, vec![v], place(text));
    let e = e
        .function(names.name(&nm("e"), place("e")).expect("a name"), ty)
        .expect("built");
    assert_eq!(notes(&entry.submit(&names, &e)), [note("?17")]);
}

/// Builds and submits `name : ty = body`, both read by `Entry::term` in `scope`; gives the notes of its report.
macro_rules! hosts_declaration {
    ($entry:ident, $builder:ident, $names:ident, $place:ident, $name:literal, $ty:literal, $body:literal, $scope:expr) => {{
        let mut g = $builder.group(&[], &[]);
        let ty = ($entry.term(&mut $names, &mut g, $place($ty), $scope)).expect("a type");
        let body = ($entry.term(&mut $names, &mut g, $place($body), $scope)).expect("a term");
        g.clause(crate::build::Lhs::Alias, body, Vec::new(), $place($body));
        let g = g
            .function($names.name(&nm($name), $place($name)).expect("a name"), ty)
            .expect("built");
        let submitted = $entry.submit(&$names, &g);
        (submitted.reports[0].notes.iter())
            .map(|(_, said)| said.clone())
            .collect::<Vec<_>>()
    }};
}

/// One stretch of the host's text read into two groups: each group holds the word, and each is told.
#[test]
fn one_stretch_read_into_two_groups_is_told_with_each() {
    use crate::session::entry::GuestScope;
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "a b|Type 1|let T : ?12 = Type 0 in T";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let scope = GuestScope::default();
    // (both terms are read before either group is submitted)
    let mut a = builder.group(&[], &[]);
    let mut b = builder.group(&[], &[]);
    let text = "let T : ?12 = Type 0 in T";
    let a_ty = (entry.term(&mut names, &mut a, place("Type 1"), &scope)).expect("a type");
    let a_body = (entry.term(&mut names, &mut a, place(text), &scope)).expect("a term");
    let b_ty = (entry.term(&mut names, &mut b, place("Type 1"), &scope)).expect("a type");
    let b_body = (entry.term(&mut names, &mut b, place(text), &scope)).expect("a term");
    a.clause(crate::build::Lhs::Alias, a_body, Vec::new(), place(text));
    b.clause(crate::build::Lhs::Alias, b_body, Vec::new(), place(text));
    let a = a
        .function(names.name(&nm("a"), place("a")).expect("a name"), a_ty)
        .expect("built");
    let b = b
        .function(names.name(&nm("b"), place("b")).expect("a name"), b_ty)
        .expect("built");
    assert_eq!(entry.submit(&names, &a).reports[0].notes.len(), 1);
    assert_eq!(entry.submit(&names, &b).reports[0].notes.len(), 1);
}

/// What stands in two terms of one group is told once, as in a file's group. (The note is that `?12` is read as a blank.)
#[test]
fn what_stands_in_two_terms_of_a_hosts_group_is_told_once() {
    use crate::session::entry::GuestScope;
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "a|let U : ?12 = Type 1 in U|let T : ?12 = Type 0 in T";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let scope = GuestScope::default();
    let notes = hosts_declaration!(
        entry,
        builder,
        names,
        place,
        "a",
        "let U : ?12 = Type 1 in U",
        "let T : ?12 = Type 0 in T",
        &scope
    );
    assert_eq!(notes.len(), 1, "{notes:?}");
}

/// A host's text is read as a file's is: a printed blank under a projection is the blank.
#[test]
fn a_projected_blank_in_a_hosts_term_is_the_blank() {
    use crate::session::entry::GuestScope;
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "a|Type 1|let T : (?12).carrier = Type 0 in T";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut a = entry.builder().group(&[], &[]);
    let (scope, text) = (
        GuestScope::default(),
        place("let T : (?12).carrier = Type 0 in T"),
    );
    let ty = (entry.term(&mut names, &mut a, place("Type 1"), &scope)).expect("a type");
    let body = (entry.term(&mut names, &mut a, text, &scope)).expect("a term");
    a.clause(crate::build::Lhs::Alias, body, Vec::new(), text);
    let a = a
        .function(names.name(&nm("a"), place("a")).expect("a name"), ty)
        .expect("built");
    let submitted = entry.submit(&names, &a);
    assert_eq!(submitted.reports[0].status, Status::Admitted);
}

/// What was noted in a term goes with the group that the term was read into. If that group is dropped, no later group is told.
#[test]
fn a_read_whose_group_is_dropped_tells_no_later_group() {
    use crate::session::entry::GuestScope;
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "a|Type 1|let T : ?12 = Type 0 in T|Type 0";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let scope = GuestScope::default();
    let mut dropped = builder.group(&[], &[]);
    let _ = (entry.term(
        &mut names,
        &mut dropped,
        place("let T : ?12 = Type 0 in T"),
        &scope,
    ))
    .expect("a term");
    drop(dropped);
    let notes = hosts_declaration!(
        entry, builder, names, place, "a", "Type 1", "Type 0", &scope
    );
    assert_eq!(notes, Vec::<String>::new());
}

#[test]
fn what_a_host_made_and_placed_nowhere_is_not_in_its_group() {
    use crate::build::{Level, Lhs};
    let entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let (at, mut names) = (Span::new(0, 1), NameTable::unbranded("a"));
    let mut g = entry.builder().group(&[], &[]);
    let hole = g.hole(None, None, at);
    drop(g.unfold_in(vec![(at, crate::ast::GlobalId(0))], hole, at));
    let (ty, body) = (g.universe(Level::num(1), at), g.universe(Level::num(0), at));
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let name = names.name(&nm("a"), at).expect("a name");
    let built = g.function(name, ty).expect("closes");
    assert!(built.scoped().holes(names.toks()).is_empty());
}

/// What is noted in the telescope of a `mod _` block is told with the first group under the block, and not again with the second. What is noted in a
/// member of a `mutual` block is told with the block.
#[test]
fn a_hosts_telescope_is_told_once_and_a_mutual_blocks_members_with_the_block() {
    use crate::build::{Bind, Lhs, Var};
    use crate::session::entry::GuestScope;
    let mut entry =
        Entry::open("Host", &[], &mut NoModules, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "a b c d e f x y|Type 1|Type 0|let T : ?12 = Type 1 in T|let U : ?13 = Type 0 in U|let R : ?14 = Type 1 in R|let Q : ?15 = Type 0 in Q";
    let place = |word: &str| {
        let from = src.find(word).expect(word);
        Span::new(from, from + word.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let scope = GuestScope::default();
    let mut header = builder.module_group(&[]);
    let text = "let T : ?12 = Type 1 in T";
    let ty = (entry.term(&mut names, &mut header, place(text), &scope)).expect("a type");
    let x = Var::named(&mut names, &nm("x"), place("x")).expect("a name");
    let param = Bind::Named {
        name: x,
        kind: crate::ast::BinderKind::Explicit,
        ty,
    };
    let block = header
        .module_header(vec![param], place(text))
        .expect("a header");
    macro_rules! under_the_block {
        ($block:ident, $name:literal, $body:literal) => {{
            let mut g = builder.group(&[], &[&$block]);
            let ty = (entry.term(&mut names, &mut g, place("Type 1"), &scope)).expect("a type");
            let body = (entry.term(&mut names, &mut g, place($body), &scope)).expect("a term");
            g.clause(Lhs::Alias, body, Vec::new(), place($body));
            (g.function(names.name(&nm($name), place($name)).expect("a name"), ty)).expect("built")
        }};
    }
    let words = |s: &crate::session::entry::Submitted<'_>| {
        let of = |r: &crate::session::DeclReport| {
            (r.notes.iter())
                .map(|(_, said)| said.split(' ').next().expect("a word").to_string())
                .collect::<Vec<_>>()
        };
        s.reports.iter().map(of).collect::<Vec<_>>()
    };
    let (a, b) = (
        under_the_block!(block, "a", "Type 0"),
        under_the_block!(block, "b", "Type 0"),
    );
    assert_eq!(words(&entry.submit(&names, &a)), [vec!["`?12`"]]);
    assert_eq!(words(&entry.submit(&names, &b)), [Vec::<String>::new()]);
    let (c, d) = (
        under_the_block!(block, "c", "Type 0"),
        under_the_block!(block, "d", "let U : ?13 = Type 0 in U"),
    );
    let both = crate::build::mutual(&[], vec![c, d], false).expect("a block");
    assert_eq!(words(&entry.submit(&names, &both))[0], ["`?13`"]);
    // where the first group under a block has such a word of its own, that one is told, and the telescope's with the next group
    let mut header = builder.module_group(&[]);
    let text = "let R : ?14 = Type 1 in R";
    let ty = (entry.term(&mut names, &mut header, place(text), &scope)).expect("a type");
    let y = Var::named(&mut names, &nm("y"), place("y")).expect("a name");
    let param = Bind::Named {
        name: y,
        kind: crate::ast::BinderKind::Explicit,
        ty,
    };
    let block = header
        .module_header(vec![param], place(text))
        .expect("a header");
    let (e, f) = (
        under_the_block!(block, "e", "let Q : ?15 = Type 0 in Q"),
        under_the_block!(block, "f", "Type 0"),
    );
    assert_eq!(words(&entry.submit(&names, &e)), [vec!["`?15`"]]);
    assert_eq!(words(&entry.submit(&names, &f)), [vec!["`?14`"]]);
}

/// In a term that a host hands over no path goes down from a qualifier to a module below it, not even where the scope that
/// comes with the term names both modules: `Q.B.x` is refused there as it always was, and `lib.A.B.x` is how the lower module's item
/// is written. A file's own text reads the same path. So a front end's users gain no spelling that the front end has not seen.
#[test]
fn in_a_hosts_text_no_path_goes_down_from_a_qualifier() {
    use crate::session::entry::GuestScope;
    let files = [
        (
            "lib.A",
            "pub mod B\n\nabbrev pub top : Type 1\ntop = Type 0\n",
        ),
        ("lib.A.B", "abbrev pub x : Type 1\nx = Type 0\n"),
    ];
    let map = || (files.iter().map(|(n, s)| (n.to_string(), s.to_string()))).collect();
    // (the control: in a file's text, with the same two lines, the path is read)
    let file = "use lib.A as Q\nuse lib.A.B\n\nabbrev t : Type 1\nt = Q.B.x\n";
    let c = check_with(
        file,
        "lib.App",
        &mut MemoryModules(map()),
        CheckOptions::on(UNLIMITED),
    );
    assert!(c.accepted(), "{:?} {:?}", c.stopped, c.decls);
    let lines = ["lib.A", "lib.A.B"].map(|module| ImportLine {
        module: module.to_string(),
        at: Span::default(),
    });
    let mut resolve = MemoryModules(map());
    let mut entry =
        Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let src = "Q.B.x lib.A.B.x package.lib.A.B.x";
    let mut names = NameTable::unbranded(src);
    let mut builder = entry.builder();
    let both = GuestScope {
        uses: super::leaves(&["lib.A as Q", "lib.A.B"]),
        ..GuestScope::default()
    };
    let mut g = builder.group(&[], &[]);
    let refused =
        (entry.term(&mut names, &mut g, Span::new(0, 5), &both)).expect_err("no path goes down");
    assert_eq!(
        refused.message.to_string(),
        "`Q.B.x`: module `lib.A` has no `B` that can be named from here"
    );
    let mut g = builder.group(&[], &[]);
    let _ = (entry.term(&mut names, &mut g, Span::new(6, 15), &both))
        .expect("by its whole path, which a line names");
    // `package.` is read there too, and leads only where a whole path leads: into a module that a line of the scope names
    let mut g = builder.group(&[], &[]);
    let _ = (entry.term(&mut names, &mut g, Span::new(16, 33), &both))
        .expect("behind `package.`, by its whole path, which a line names");
    let upper_alone = GuestScope {
        uses: super::leaves(&["lib.A"]),
        ..GuestScope::default()
    };
    for at in [Span::new(6, 15), Span::new(16, 33)] {
        let mut g = builder.group(&[], &[]);
        let _ = (entry.term(&mut names, &mut g, at, &upper_alone))
            .expect_err("no line names the lower module");
    }
}

/// Before a dot a definition's name means the child of that name. A host's term cannot go down to it, and does not read the field in its place.
#[test]
fn in_a_hosts_text_a_definition_beside_a_child_is_not_projected_behind_a_path() {
    use crate::session::entry::GuestScope;
    for line in ["pub mod lim", "mod lim"] {
        let a = format!(
            "{line}\n\npub record R : Type 2 where\n  pub max : Type 1\n\nabbrev pub lim : R\nlim = record {{ max = Type 0 }}\n\nabbrev pub other : R\nother = lim\n"
        );
        let files = [
            ("lib.A", a.as_str()),
            ("lib.A.lim", "abbrev pub max : Type 2\nmax = Type 1\n"),
            ("lib.F", "pub use lib.A as AA\n"),
        ];
        let lines = ["lib.A", "lib.F"].map(|module| ImportLine {
            module: module.to_string(),
            at: Span::default(),
        });
        let files = files.iter().map(|(n, s)| (n.to_string(), s.to_string()));
        let mut resolve = MemoryModules(files.collect());
        let mut entry =
            Entry::open("Host", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
        let src = "Q.lim.max;lib.A.lim.max;package.lib.A.lim.max;F.AA.lim.max;(Q.lim).max;Q.other.max;lim.max";
        let mut names = NameTable::unbranded(src);
        let mut builder = entry.builder();
        let scope = GuestScope {
            uses: super::leaves(&["lib.A as Q", "lib.F", "lib.A.{lim}"]),
            ..GuestScope::default()
        };
        let mut from = 0;
        let read = src.split(';').map(|term| {
            let at = Span::new(from, from + term.len());
            from += term.len() + 1;
            let mut g = builder.group(&[], &[]);
            (entry.term(&mut names, &mut g, at, &scope).err()).map(|e| e.message.to_string())
        });
        let read: Vec<_> = read.collect();
        let refused = Vec::from_iter(read.iter().map(Option::is_some));
        assert_eq!(
            refused,
            [true, true, true, true, false, false, false],
            "{read:?}"
        );
        let said = "`Q.lim.max`: `Q.lim` is both a definition and the way to a module below `lib.A`. Before a dot it means the module, which can't be reached that way. For the field of the definition, write `(Q.lim).max`. For a name in that module, if it is `pub`, bring the name in by a `use` line";
        assert_eq!(read[0].as_deref(), Some(said));
    }
}

/// Behind a row a host's term below `lib.P` has the view from outside, where a file has its own. If `lib.P` has a private row beside a `pub` one of that spelling, the path is refused, and not read by
/// the one that is shown. By the module's own path, and from outside, it is read.
#[test]
fn in_a_hosts_text_a_row_with_a_private_twin_is_not_read_from_below() {
    use crate::session::entry::GuestScope;
    let files = [
        (
            "lib.K",
            "pub record R : Type 2 where\n  pub f : Type 1\n\npub data K : Type 0 where\n  c : K\n",
        ),
        (
            "lib.X",
            "abbrev pub f : Type 1\nf = Type 0\n\npub data X : Type 0 where\n  c : X\n",
        ),
        (
            "lib.P",
            "from lib.K use R as a, c\npub use lib.X as a\npub from lib.X use c\n",
        ),
        ("lib.Q", "pub use lib.P as pp\n"),
    ];
    for (host, leaves, term, read) in [
        ("lib.P.H", &["lib.Q"][..], "Q.pp.a.f", false),
        ("lib.P.H", &["lib.Q.pp"], "pp.a.f", false),
        ("lib.P.H", &["lib.Q"], "Q.pp.c", false),
        ("lib.P.H", &["lib.P"], "P.a.f", true),
        ("lib.H", &["lib.Q"], "Q.pp.c", true),
        ("lib.H", &["lib.Q"], "Q.pp.a.f", true),
        ("lib.P.H", &["lib.Q", "lib.P.{a}"], "Q.pp.a.f", true),
    ] {
        let lines = ["lib.P", "lib.Q"].map(|module| ImportLine {
            module: module.to_string(),
            at: Span::default(),
        });
        let files = files.iter().map(|(n, s)| (n.to_string(), s.to_string()));
        let mut resolve = MemoryModules(files.collect());
        let mut entry =
            Entry::open(host, &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
        let (mut names, mut builder) = (NameTable::unbranded(term), entry.builder());
        let scope = GuestScope {
            uses: super::leaves(leaves),
            ..GuestScope::default()
        };
        let mut g = builder.group(&[], &[]);
        let said = entry.term(&mut names, &mut g, Span::new(0, term.len()), &scope);
        let said = said.err().map(|e| e.message.to_string());
        let either = said
            .as_ref()
            .is_some_and(|it| it.contains("which is meant"));
        assert!(said.is_none() == read && either != read, "{term}: {said:?}");
    }
}

/// A type and a module of its characters in one entry are refused in either order, whether or not the type's name stands in the marks of an escape: the type, where the
/// module was begun first; the module, where the type is held already.
#[test]
fn a_type_and_a_module_of_its_characters_in_one_entry_are_refused_in_either_order() {
    for (name, module) in [("Bb", "A.Bb"), ("a_b", "A.a_b")] {
        let data = format!("data {name} : Type 0 where\n  b : {name}\n");
        let joined = format!("abbrev pub Below : Type 1\nBelow = Type 0\n\n{data}");
        let name: &'static str = Box::leak(name.to_string().into_boxed_str());
        let at: &'static [(&'static str, &'static str)] = Box::leak(Box::new([(name, "A")]));
        let fin = in_modules(at, || recorded(module, &joined, &[]));
        let the_type = (fin.report.decls.iter().find(|d| d.name == name)).expect("declared");
        assert_eq!(the_type.status, Status::Rejected, "{module}");
        MODULES_REFUSED.set(Vec::new());
        let module: &'static str = Box::leak(module.to_string().into_boxed_str());
        let at: &'static [(&'static str, &'static str)] = Box::leak(Box::new([("after", module)]));
        let fin = in_modules(at, || {
            recorded(
                "A",
                &format!("{data}\nabbrev after : Type 1\nafter = Type 0\n"),
                &[],
            )
        });
        let refused = MODULES_REFUSED.take();
        assert!(
            matches!(&refused[..], [why] if why.contains("is a data type or a record this session already holds")),
            "{module}: {refused:?}"
        );
        assert!(
            fin.globals.lookup(&format!("{module}.after")).is_none(),
            "{module}"
        );
    }
}

/// A host's own module lists what it declares and what it rests on, and not what its import leaves idle.
#[test]
fn a_hosts_entry_says_what_it_rests_on() {
    let text = "axiom pub ax : Type 0\n\naxiom pub idle : Type 0\n\npub t : Type 0\nt = ax\n";
    let mut lib = MemoryModules([("L".to_string(), text.to_string())].into_iter().collect());
    let line = [ImportLine {
        module: "L".into(),
        at: Span::new(4, 5),
    }];
    let src = "from L use t\n\naxiom own : Type 0\n\npub u : Type 0\nu = t\n";
    let (fin, _) = through_the_entry("M", src, &line, &mut lib);
    let names = |list: &[crate::session::RestedOn]| -> Vec<String> {
        list.iter().map(|a| a.whole_name()).collect()
    };
    assert_eq!(names(&fin.axioms_rested_on()), ["L.ax", "M.own"]);
    assert_eq!(names(&fin.report.rests_on), ["L.ax"]);
    assert_eq!(fin.axioms().len(), 3);
}

/// In its block a constructor that a snippet or a set names has the block's parameters, as in a file; one that a lent path names has none.
#[test]
fn a_snippet_names_a_constructor_of_its_block() {
    use crate::ast::BinderKind::Explicit;
    use crate::build::{Argument, Bind, Level, Lhs, Var};
    use crate::scope::Import;
    use crate::session::entry::{GuestScope, Lent::Global};
    let low = "pub data N : Type 0 where\n  z : N\n\npub drop : {A : Type 0} → A → N\ndrop x = z\n";
    let mut resolve = MemoryModules([("L".to_string(), low.to_string())].into_iter().collect());
    let lines = [ImportLine::new("L", Span::default())];
    let mut entry =
        Entry::open("M", &lines, &mut resolve, CheckOptions::on(UNLIMITED)).expect("opens");
    let terms = [
        ("N", "drop c", true),
        ("N", "let x = c in z", true),
        ("Dz", "c", false),
        ("Dz", "P.c", true),
        ("Dz", "D.made", true),
        ("D", "P.c", true),
        ("N", "drop P.c", false),
        ("Dz", "search only (S, w)", true),
        ("Id Dz f7 w", "refl", true),
        ("D", "search only S", true),
        ("Dz", "search only S", false),
        ("Id Dz P.c P.c", "?", false),
    ];
    let src = format!("@|{}|", terms.map(|it| [it.0, it.1].join("|")).join("|"));
    let place = |it: &str| {
        let from = src.find(&format!("|{it}|")).expect("it is there") + 1;
        Span::new(from, from + it.len())
    };
    let [n_ty, z] = ["N", "z"].map(|it| entry.named("L", &nm(it))[0].global);
    let (mut names, mut b, at) = (NameTable::unbranded(&src), entry.builder(), Span::new(0, 1));
    let name = Var::given(&mut names, &nm("n"), "host", at).expect("a name");
    let mut header = b.module_group(&[]);
    let (kind, ty) = (Explicit, header.global(n_ty, at));
    let block = (header.module_header(vec![Bind::Named { name, kind, ty }], at)).expect("a header");
    let [d, c, e, dz, w, s] =
        ["D", "c", "e", "Dz", "w", "S"].map(|it| names.given(&nm(it), "host", at).expect("a name"));
    let mut g = b.group(&[], &[&block]);
    for con in [c, e] {
        let end = g.sibling(d, at);
        g.constructor_decl(&[con], end);
    }
    let u = g.universe(Level::num(0), at);
    let made = entry.submit(&names, &g.data(d, Vec::new(), u).expect("closes"));
    let [d, c, e] = [0, 1, 2].map(|k| made.minted[k].1);
    let mut scope = GuestScope {
        uses: super::leaves(&["L.{N, z, drop}"]),
        globals: vec![
            Import::lent(&nm("c"), c, None),
            Import::lent(&nm("D"), d, None),
        ],
        paths: vec![
            path(None, "P.c", Global(c), ""),
            path(Some(Global(d)), "made", Global(c), ""),
        ],
        ..GuestScope::default()
    };
    let mut g = b.group(&[], &[&block]);
    let (f, x) = (g.global_from_outside(d, at), g.constructor_ref(vec![z], at));
    let (body, ty) = (
        g.app(f, Argument::Explicit(x), at),
        g.universe(Level::num(0), at),
    );
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let made = entry.submit(&names, &g.function(dz, ty).expect("closes"));
    (scope.globals).push(Import::lent(&nm("Dz"), made.minted[0].1, None));
    let mut g = b.group(&[], &[&block]);
    let body = g.constructor_ref(vec![e], at);
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let ty = (entry.term(&mut names, &mut g, place("Dz"), &scope)).expect("a type");
    let made = entry.submit(&names, &g.function(w, ty).expect("closes"));
    (scope.globals).push(Import::lent(&nm("w"), made.minted[0].1, None));
    let mut g = b.group(&[], &[&block]);
    let list = (entry.term(&mut names, &mut g, place("c"), &scope)).expect("a member");
    let made = entry.submit(&names, &g.ruleset(s, list).expect("closes"));
    (scope.globals).push(Import::lent(&nm("S"), made.minted[0].1, None));
    for (k, (ty_text, body, admitted)) in terms.into_iter().enumerate() {
        let (f, mut g) = (nm(&format!("f{k}")), b.group(&[], &[&block]));
        let term = (entry.term(&mut names, &mut g, place(body), &scope)).expect("a term");
        g.clause(Lhs::Alias, term, Vec::new(), at);
        let ty = (entry.term(&mut names, &mut g, place(ty_text), &scope)).expect("a type");
        let declared = names.given(&f, "host", at).expect("a name");
        let made = entry.submit(&names, &g.function(declared, ty).expect("closes"));
        let report = &made.reports[0];
        assert_eq!(report.status == Status::Admitted, admitted, "{body}");
        if k == 2 {
            let said = report.errors[0].words();
            assert!(said.contains("a path that the front end lends"), "{said}");
        }
        if body == "?" {
            let goal = report.goals[0].goal.as_ref().expect("a goal");
            assert_eq!(goal.glued, ty_text);
        }
        let it = made.minted.first().filter(|_| admitted);
        (scope.globals).extend(it.map(|it| Import::lent(&f, it.1, None)));
    }
}

/// Whether an `open` line stands in a `where` block of `group`.
fn opens_in_a_where_block(group: &crate::scope::Scoped) -> bool {
    use crate::scope::ScopedKind;
    match &group.kind {
        ScopedKind::Function { clauses, .. } => (clauses.iter().flat_map(|c| &c.where_))
            .any(|w| matches!(w.kind, ScopedKind::Open { .. }) || opens_in_a_where_block(w)),
        ScopedKind::Mutual(members) => members.iter().any(opens_in_a_where_block),
        _ => false,
    }
}
