// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The session's entry below the parser: a module is opened with its import lines, its declaration
//! groups are submitted one at a time, and it is finished into the report `antt check` prints.
//!
//! This is the conversation antt's own scope checker has with the session through
//! [`crate::scope::Admit`], made a public object for a front end that is not antt's parser: the
//! front end brings its own text and names ([`crate::names::NameTable`]) and a finished group
//! ([`Built`]), and gets back the ids minted for the group's declared names, which only then can a
//! later group mention. Every definition still enters through the kernel's front door, as in a
//! file check.
//!
//! A [`Built`] is made by the surface builder's closers ([`crate::build`]; [`Entry::builder`] gives
//! the module's builder).
//!
//! One entry can hold several modules, one after another ([`Entry::next_module`]).
//!
//! What it does not offer: a submitted group cannot be withdrawn; an antt module cannot import a
//! module made this way, and what an entry finishes stays in no session; and antt writes nothing
//! of such a module to its cache directory: no record pack there and no checked-module artifact,
//! so there is none to look for (the modules it imports are loaded and cached under the caller's
//! options, as a file's imports are).

use super::{
    Builtins, CheckOptions, DeclReport, DepGraph, Elaborated, Elaborating, EntryTables,
    ModuleOrigin, ModuleReport, Prelude, PreludeError, Resolve, SessionRefused, TestFault,
    elaborate_graph, prelude_over,
};
use crate::ast::ImplicitBinder;
use crate::build::Identity;
use crate::elab::around::Around;
use crate::elab::error::ElabError;
use crate::message::WhyNot;
use crate::names::{Name, NameRef, NameTable};
use crate::scope::{
    Admit, GlobalEntry, GlobalKind, GlobalTable, ModuleExports, ScopeError, Scoped, Toks,
};
use crate::span::Span;
use antt_terms::Globals;
use antt_text::atoms::Unmarked;
use std::sync::Arc;

/// One declaration group ready for the session. Its constructors are private to the crate, so a
/// tree put together by hand cannot be submitted: the surface builder's closers make one
/// ([`crate::build`]), and the crate's tests wrap what antt's own scope checker made
/// ([`Built::from_scoper`]). It is for the entry whose builder made it, and no other takes it. Two
/// are equal when their trees are, whoever made them.
#[derive(Clone, Debug)]
pub struct Built<'t> {
    group: Scoped,
    /// the entry whose builder made it. `None` for a `mutual` block of no member: no builder made it,
    /// and it holds nothing that one entry reads otherwise than another
    entry: Option<Identity>,
    table: crate::names::Mark<'t>,
}

impl<'t> PartialEq for Built<'t> {
    /// The trees are compared, by a loop (`scope/nested.rs`), and not whose they are.
    fn eq(&self, other: &Built<'t>) -> bool {
        self.group == other.group
    }
}

impl Eq for Built<'_> {}

/// A name that a pattern binds ([`Built::pattern_variables`]).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub struct PatternVariable {
    /// where the name is written; for a name that stands in no text, its anchor
    pub at: Span,
    /// without `« »`; `_` is not listed
    pub name: String,
    pub by: BoundBy,
}

/// What binds a [`PatternVariable`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum BoundBy {
    /// the left side of a case or of a clause, at a place where a constructor's name could stand; a path constructor's dimension has such a place too
    Match,
    /// `{x}` or `⦃x⦄` there
    Pun,
    /// `(x → h)` there, as its `x`
    Field,
    /// `(x → h)` there, as its `h`
    Hypothesis,
    /// a tuple's or a record's pattern after a `λ`, or before a `←`
    Lambda,
    /// a tuple's or a record's pattern of a `let`
    Let,
}

impl<'t> Built<'t> {
    /// The group as the elaborator takes it, for reading.
    pub fn scoped(&self) -> &Scoped {
        &self.group
    }

    /// The names that its patterns bind, those of its `where` blocks and members too, in the order of their places; equal ones at one place once. The scope in which a term was read ([`Entry::term`]) has decided
    /// by names alone what binds, so the list is final before the group is submitted, and no record or cached file changes it. It holds what the host built and what a plug-in had antt
    /// read inside a use of its syntax, but not what was read and dropped, nor the contents of a probe that do not scope.
    pub fn pattern_variables(&self, names: &NameTable<'_, 't>) -> Vec<PatternVariable> {
        self.group.pattern_variables(names.toks())
    }

    /// Of a data type, or a `mutual` block of them as a whole: it gets no derived definitions (spec §6.7), which take long for many types. What needs one is refused:
    /// their names, `hlevel` by fields, cycles in indices, and recursion but on a field of the constructor that is matched first. No text says this, so a print reads back with them, and notes that.
    pub fn derives_nothing(mut self) -> Built<'t> {
        self.group.ast.derive_nothing();
        self
    }

    /// A group antt's own scope checker made, to submit to `entry` (the tests drive an entry with it).
    #[cfg(test)]
    pub(crate) fn from_scoper(group: Scoped, entry: &Identity) -> Built<'t> {
        Built::from_builder(group, Some(entry.clone()))
    }

    /// (tests) [`NameRef::of_any_table`].
    #[cfg(test)]
    pub(crate) fn of_any_table<'u>(self) -> Built<'u> {
        Built::from_builder(self.group, self.entry)
    }

    /// A group one of the surface builder's closers finished, and the entry of the builder.
    pub(crate) fn from_builder(group: Scoped, entry: Option<Identity>) -> Built<'t> {
        Built {
            group,
            entry,
            table: std::marker::PhantomData,
        }
    }

    /// The entry whose builder made it, if one did.
    pub(crate) fn entry(&self) -> Option<&Identity> {
        self.entry.as_ref()
    }

    /// The group itself (a `mutual` block takes its members' apart to hold them).
    pub(crate) fn into_scoped(self) -> Scoped {
        self.group
    }

    /// What [`Entry::submit`] says of it if a builder of another entry than `entry` made it.
    fn of_another(&self, entry: &Identity) -> Option<ScopeError> {
        (self.entry.as_ref().is_some_and(|made| made != entry)).then(|| {
            Maker::FrontEnd.malformed(
                Span::at(0),
                "a builder of another entry made it, so its ids, its `mod _` block numbers and its nesting are not this entry's: make it with a builder of the entry that it is submitted to",
            )
        })
    }
}

/// The `module _` blocks of the groups that a session has been handed so far. A block is filled once: in a text the groups of a block stand together under its
/// header, and a second header is another block. So a group that enters a block again, after a group outside it, has no text, and its module no print that reads back.
#[derive(Default)]
struct BlocksSoFar {
    /// those that the last group stands in which this check let by, outermost first
    open: Vec<crate::scope::ModuleId>,
    /// those that a later group has left
    left: crate::hash::Set<crate::scope::ModuleId>,
}

impl BlocksSoFar {
    /// The next group is `group`. Whether it enters a block again that has been left: by a group before it, or by itself, where it lists the block under other blocks than the
    /// last group did. Then nothing is noted of it. (A `mutual` block of no member, which a text's fixity lines alone make, says nowhere which blocks it stands in, and the
    /// print holds none: it is passed over.)
    fn entered_again_by(&mut self, group: &Scoped) -> bool {
        if matches!(&group.kind, crate::scope::ScopedKind::Mutual(members) if members.is_empty()) {
            return false;
        }
        let under = group.blocks();
        let shared = (self.open.iter().zip(&under))
            .take_while(|(a, b)| a == b)
            .count();
        let left =
            |b: &crate::scope::ModuleId| self.left.contains(b) || self.open[shared..].contains(b);
        if under[shared..].iter().any(left) {
            return true;
        }
        self.left.extend(self.open.drain(shared..));
        self.open.extend_from_slice(&under[shared..]);
        false
    }

    /// The refusal of a group that does, by the first of its names that is a name of the lent table. (It is placed at the start of the text, as for a group of another entry's
    /// builder: nothing of the group has been held to anything yet.)
    fn refusal(tk: Toks<'_>, declared: &[Row]) -> ScopeError {
        let name = declared.first().map_or("a group".to_string(), |row| {
            format!("`{}`", crate::names::shown(tk.text(row.0)))
        });
        Maker::FrontEnd.malformed(
            Span::at(0),
            format_args!(
                "{name} enters a `mod _` block again, after a group outside that block or under other blocks than before; in a text the groups of a block stand together under its header: submit the groups of one block one after another, or make a second block with `module_group` and `module_header` and apply the first part's names to the second block's variables"
            ),
        )
    }
}

/// One import line of the module being opened: the module's whole name, and where the line stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportLine {
    /// The module's whole name, as the session names the module: over a project it begins with the library's name ([`crate::project::Project::name_of`]). It is data, and meets no
    /// scope: no alias, no `use` line and no child of the importing module bears on which module it means. A first segment that names no library which the importer's own may
    /// name is refused ([`crate::message::WhyNot::AtTheTop`], [`crate::message::WhyNot::NoSuchBeginning`]).
    pub module: String,
    pub at: Span,
}

impl ImportLine {
    /// The line of these fields. A host that makes one by this call, and not by a literal that names every field, is not broken when the type gets a field more.
    pub fn new(module: impl Into<String>, at: Span) -> ImportLine {
        ImportLine {
            module: module.into(),
            at,
        }
    }
}

/// What a leaf of a `use` line brings, which in a text the leaf's form says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafForm {
    /// a module, and nothing else: what a text writes as a path with no braces, `use a.b.c`
    Module,
    /// an item, and nothing else: what a text writes as a name in braces, `use a.b.{c}`
    Item,
}

/// One leaf of a `use` line, as data: what a text writes `[unfoldable] [pub] use path [as rename]`. (A text can gather leaves in
/// braces, `use a.b.{c, d as e}`: that is `a.b.c`, and `a.b.d` with the rename `e`, each of the form [`LeafForm::Item`].) It is read by the rules for a leaf that is written behind `package.`, and
/// makes the row of its module's table that a written leaf makes ([`crate::plugin::BuiltModule::uses`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseLine {
    /// The leaf's whole path, read as a file's path is.
    /// It begins at the libraries: its first segment is the name of the module's own library or of one that this declares as a dependency, or `Prim`. It meets
    /// no scope, so no child of the module, no other line and no declaration covers that name. No prefix `package.` is read in it: `package` is a
    /// segment like any other here. The longest beginning that is a module is the module, as for a written path of its `form`.
    /// What is left is the spelling of a row of that module's table; it may go on through rows, `Sub.x`, and end in a
    /// member, `T.con`. Where nothing is left, the leaf brings the module itself.
    pub path: String,
    /// the name that it gets here, if not the path's last segment
    pub rename: Option<Name>,
    /// marked `pub`: the row is for every module. Else it is for this module and those below it
    pub public: bool,
    /// marked `unfoldable`: whoever holds the row may unfold the definition that it denotes
    pub unfoldable: bool,
    /// where a refusal of it is reported
    pub at: Span,
    /// Whether it brings a module or an item. `None`: the host does not say, and the leaf brings a child of that name, or else whatever the table has under it: a module, an item, or both.
    pub form: Option<LeafForm>,
    /// The module to which so many names of the path lead is taken at these levels, as in `use (a.b {ℓ}).{c}`. They are over the level parameters of this module's own line.
    /// With [`crate::ast::Passes::same`] it is `use (a.b ..).{c}`: this module takes the parameters of `a.b`, has no line of its own, declares nothing, and names no level parameter on its other lines.
    /// [`crate::session::passed_on_below`] reads headers alone, so it takes no line that states a level for a way to what the line brings.
    pub applied: Option<(usize, crate::ast::Passes)>,
}

/// How many rows for modules a print goes down for one name: modules that pass one another on at two arguments each double the ways at every step.
const MOST_ROWS: usize = 256;

/// One leaf of a `use` tree that a HOST's own text holds, as data: what [`crate::plugin::use_tree_at`] reads. Nothing has been looked up for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestUse {
    /// The names of the leaf's whole path in order, those of the groups around it and then its own: `a`, `b`, `c` for the `c` of `a.b.{c, d}`. Of a glob, what stands before the
    /// `.*`; of a leaf that brings syntax, the path of the group that it stands in. A `package.` before the tree is no part of it ([`GuestUse::rooted`]).
    pub path: Vec<Name>,
    /// `package.` stands before the tree. The leaf means the same without it, since such a leaf meets no scope: only what antt says of the leaf repeats the word
    pub rooted: bool,
    pub brings: GuestBrings,
    /// for each name of `path`, where the beginning that ends with it ends in the host's text: from the start of the token that holds the name to the name's end. What is refused
    /// of a beginning is reported there. Of a leaf that brings syntax there is one place more, the last: that of the syntax's name. Empty, for a leaf that no text wrote
    pub places: Vec<Span>,
    /// where the name behind `as` stands
    pub rename_at: Option<Span>,
    /// [`UseLine::applied`], over the level parameters of the group that the term goes into
    pub applied: Option<(usize, crate::ast::Passes)>,
}

impl GuestUse {
    /// A leaf that no text wrote.
    pub fn new(path: Vec<Name>, rooted: bool, brings: GuestBrings) -> GuestUse {
        GuestUse {
            path,
            rooted,
            brings,
            places: Vec::new(),
            rename_at: None,
            applied: None,
        }
    }

    /// The leaf with the library's name in the stead of the mount with which its path begins ([`crate::project::Mount`]). `whole`: [`antt_text::show::Mounts::whole`], or what notes it.
    /// `Err`: a text wrote the name of a library that is mounted elsewhere.
    fn by_names(
        &self,
        mounts: &antt_text::show::Mounts,
        whole: impl Fn(&str) -> Option<(String, usize)>,
        from: &str,
    ) -> Result<GuestUse, crate::plugin::Refusal> {
        let module = match self.brings {
            GuestBrings::Item { .. } => self.path.len().saturating_sub(1),
            _ => self.path.len(),
        };
        let names = Vec::from_iter(self.path[..module].iter().map(Name::canonical));
        let (first, mounted) = (names.first().copied(), whole(&names.join(".")));
        let first = first.unwrap_or_default();
        if let Some(&at) = (self.places.first()).filter(|_| mounted.is_none() && mounts.hide(first))
        {
            let why = WhyNot::no_such_beginning(first, antt_text::show::first_name(from), true);
            let refused = crate::message::ImportRefused::new(first, Some(from), why);
            return Err(crate::plugin::Refusal::new(at, refused));
        }
        let Some((whole, taken)) = mounted else {
            return Ok(self.clone());
        };
        let library = Name::atom(antt_text::show::first_name(&whole));
        let library = library.expect("a library's name is one segment of a module's");
        let brings = match &self.brings {
            GuestBrings::Module { rename: None } if taken == self.path.len() => {
                let rename = self.path.last().cloned();
                GuestBrings::Module { rename }
            }
            brings => brings.clone(),
        };
        Ok(GuestUse {
            path: (std::iter::once(library).chain(self.path[taken..].iter().cloned())).collect(),
            places: self.places.iter().skip(taken - 1).copied().collect(),
            brings,
            applied: (self.applied.clone())
                .map(|(names, levels)| (names.saturating_sub(taken - 1), levels)),
            ..*self
        })
    }

    /// Its path, the names in their canonical spellings with dots between.
    pub(crate) fn whole(&self) -> String {
        (self.path.iter().map(Name::canonical).collect::<Vec<_>>()).join(".")
    }
}

/// What a leaf of a `use` tree brings, which its form says, and the name that it gets here, if not its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuestBrings {
    /// a path with no braces round it, `a.b.c [as d]`: a module
    Module { rename: Option<Name> },
    /// a name in braces, `a.b.{c [as d]}`: an item
    Item { rename: Option<Name> },
    /// `a.b.{syntax ⟦◌⟧ [as ⟪◌⟫]}`: the syntax `name` of the plug-in's module `a.b`. A syntax's name is no [`Name`]: it may hold a space, `quote {◌}`
    Syntax {
        name: String,
        rename: Option<String>,
    },
    /// `a.b.*`: every name of the module `a.b`. antt parses and formats the form, but only a file's header may use it: such a leaf is refused when it is read
    Glob,
}

impl UseLine {
    /// The leaf of these fields, which does not say its form ([`UseLine::of_form`]). A host that makes one by this call, and not by a literal that names every field, is not
    /// broken when the type gets a field more.
    pub fn new(
        path: impl Into<String>,
        rename: Option<Name>,
        public: bool,
        unfoldable: bool,
        at: Span,
    ) -> UseLine {
        UseLine {
            path: path.into(),
            rename,
            public,
            unfoldable,
            at,
            form: None,
            applied: None,
        }
    }

    /// Whether one of `lines` has the form `use (a.b ..)`.
    pub(crate) fn one_has_two_dots(lines: &[UseLine]) -> bool {
        (lines.iter().flat_map(|u| &u.applied)).any(|it| it.1.is_same())
    }

    /// The same leaf, which says that it brings a module, or an item.
    pub fn of_form(self, form: LeafForm) -> UseLine {
        UseLine {
            form: Some(form),
            ..self
        }
    }
}

/// Why a module could not be opened at all. One import that does not resolve is not among these:
/// its outcome is kept for the front end to report at its own import line ([`Entry::imports`]).
#[derive(Debug)]
pub enum OpenError {
    /// the session's term arena could not be reserved: the environment's refusal
    Refused(SessionRefused),
    /// the module's name is not one a module may have (why)
    Name(String),
    /// the built-in prelude failed to elaborate: antt's own fault
    Prelude(ElabError),
    /// the project file names native extensions that cannot be had (why: [`super::natives_of`])
    Project(String),
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenError::Refused(r) => r.fmt(f),
            OpenError::Name(why) => write!(f, "cannot open the module: {why}"),
            OpenError::Project(why) => f.write_str(why),
            OpenError::Prelude(e) => write!(
                f,
                "antt's built-in prelude failed to check, which is a bug in antt (please report this): {}",
                e.message.finding()
            ),
        }
    }
}

impl std::error::Error for OpenError {}

/// What one [`Entry::submit`] or [`Entry::submit_refused`] gives back.
#[derive(Debug)]
pub struct Submitted<'t> {
    /// The ids minted for the names the group declares: a rejected group's too (their rows are
    /// unadmitted, so that a later group that mentions one is told it depends on an unadmitted
    /// declaration).
    ///
    /// WHICH NAMES, from [`Entry::submit`]. Every name the group declares, but for these, of a group
    /// that `submit` refuses or rejects whole: a record's fields, the names that are
    /// not names of the table, and the constructors of a data type whose own name is not.
    ///
    /// So a front end can find a name missing though [`Submitted::refused`] is `None`: of a group
    /// rejected whole.
    ///
    /// IN WHICH ORDER, from [`Entry::submit`]. For a group that gets past the checks there, whatever
    /// becomes of it then (admitted, rejected, skipped, left with holes or unsolved, or taken from
    /// a record), but for the blocks named below: each declaration's own names (a data
    /// type, then its constructors; a record, then its fields), a `mutual` block's member by
    /// member.
    ///
    /// For a group that `submit` refuses or rejects whole, and for a `mutual` block whose members
    /// are not all data types or all functions, or do not spell the same list of level parameters:
    /// each declaration's own names (less what is left out above), as written.
    ///
    /// From [`Entry::submit_refused`]: the caller's own list, in its order, less the names that
    /// call leaves out.
    pub minted: Vec<(NameRef<'t>, crate::ast::GlobalId)>,
    /// The ids minted for the GENERATED names that the group declares by ([`NameTable::generated`]),
    /// in the order in which the group declares them, as `minted` gives the written and the given
    /// ones'. This is the one way to such a declaration: the module does not export it. (A
    /// `where`-function has no id, whatever declares it. Always empty from
    /// [`Entry::submit_refused`], whose [`Declared`] takes a [`NameRef`]: a written or given name.)
    pub generated: Vec<(crate::names::GeneratedRef<'t>, crate::ast::GlobalId)>,
    /// the reports of the declarations this group added, as `antt check` folds them
    pub reports: Vec<DeclReport>,
    /// `Some` if the session refused the group as malformed (the checks of [`Entry::submit`])
    /// before admitting anything of it, or, from [`Entry::submit_refused`], if some of what it was
    /// handed was unusable: a bug in whoever built the group, not the user's mistake. Or, with the
    /// kind `ResourceLimit`, because the group nests too deep for the stack that is left: nobody's
    /// bug. `None` for a group that was admitted, or that the elaborator or the kernel rejected.
    pub refused: Option<ScopeError>,
    /// Whether the session installed this group from a record, wholly or in part, and did not
    /// elaborate it: the group's own [`crate::incr::GroupRecord::installed`]. It is set for a group
    /// that has no report too (an accepted `open`). Always `false` from [`Entry::submit_refused`], and
    /// from an entry that a host opened: only a module that a plug-in fills reads records.
    pub installed: bool,
    /// Of an `open` whose value the session has typed: the field that each name of its list names.
    pub fields_opened: Option<crate::scope::FieldsOpened>,
}

/// The ids minted for a group's declared names, those of written and given names apart from those
/// of generated ones ([`Submitted::minted`], [`Submitted::generated`]).
#[allow(clippy::type_complexity)]
fn by_origin<'t>(
    names: &NameTable<'_, 't>,
    minted: Vec<(crate::token::TokIx, crate::ast::GlobalId)>,
) -> (
    Vec<(NameRef<'t>, crate::ast::GlobalId)>,
    Vec<(crate::names::GeneratedRef<'t>, crate::ast::GlobalId)>,
) {
    let (mut written, mut generated) = (Vec::new(), Vec::new());
    for (tok, g) in minted {
        match names.generated_ref(tok) {
            Some(n) => generated.push((n, g)),
            None => written.push((names.of_token(tok), g)),
        }
    }
    (written, generated)
}

/// A name a group the front end itself rejected would have declared ([`Entry::submit_refused`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declared<'t> {
    pub name: NameRef<'t>,
    pub kind: DeclaredKind,
    /// declared under `private` (or the front end's word for it): it stays out of the export set
    pub private: bool,
    /// the fixity declared for it in its block, if any: exported with the name
    pub fixity: Option<crate::ast::Fixity>,
}

/// What kind of thing a [`Declared`] name is, as for a group antt's own scope checker refused:
/// a constructor belongs to the sort entered just before it in the list (with no sort before it,
/// it is entered as a definition). Unlike there, a record's fields cannot be stated and are not entered: whoever
/// names one below is told that the record has no such field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredKind {
    Def,
    Sort,
    Con,
    Record,
}

/// A finished module.
pub struct Finished {
    /// the module's report: its declarations by place in the text, as a file's are, and that text
    pub report: ModuleReport,
    /// the reports of the modules its imports reach, dependencies first
    pub imported: Vec<ModuleReport>,
    /// as [`super::LibraryChecked::opened_for_nothing`], of what the imports brought in
    pub opened_for_nothing: Vec<ModuleReport>,
    /// the kernel session everything was admitted into. Each item in it has its content hashes
    /// (`antt_text::digest::Hashed`: two of a definition, one of a data or record declaration), by
    /// which what two runs put into the kernel can be compared item by item. Which binders are
    /// implicit, what is private and fixities are in no digest
    pub globals: Globals,
    /// the module's whole table ([`Entry::exports`]): a private name's row is there too, with `public: false`
    pub exports: ModuleExports,
    /// why an imported module's record pack could not be put in the cache directory, if one could
    /// not (a file check says this once per run)
    pub cache_unwritten: Option<String>,
    built_in_from_cache: Vec<String>,
    /// the entry's own axioms, each under the module that declares it
    own_axioms: Vec<super::ListedAxiom>,
    /// (tests) after [`Entry::open_recording`]: each module's records, in the order the modules were begun
    #[cfg(test)]
    pub(crate) records: Vec<ModuleRecords>,
}

impl Finished {
    /// Every item that the kernel holds, each with the items that it mentions directly
    /// ([`crate::items::KernelItems`]).
    pub fn kernel(&self) -> crate::items::KernelItems<'_> {
        crate::items::KernelItems::of(&self.globals)
    }
}

/// (tests) What [`Entry::open_recording`] is handed: packs that earlier runs finished with ([`ModuleRecords::bytes`]), of any modules.
#[cfg(test)]
#[derive(Clone, Copy, Default)]
pub(crate) struct Records<'a> {
    pub earlier: &'a [&'a [u8]],
}

/// (tests) One module's records as a run leaves them, with the counts of [`crate::incr::reuse::PackStats`].
#[cfg(test)]
pub(crate) struct ModuleRecords {
    pub module: String,
    /// [`crate::records::Pack::of_this_run`]
    pub bytes: Result<Vec<u8>, String>,
    pub installed: usize,
    pub made: usize,
    pub dropped: usize,
}

/// The rig of the tests that hold installed records to a fresh elaboration.
#[cfg(test)]
impl<'t> Entry<'t> {
    /// [`Entry::open`] for a run that installs what it can of `records`, as a check over a cache directory does, and leaves its own in
    /// [`Finished::records`].
    pub(crate) fn open_recording(
        module: &str,
        imports: &[ImportLine],
        resolve: &mut Resolve<'_>,
        opts: CheckOptions,
        records: Records<'_>,
    ) -> Result<Entry<'t>, OpenError> {
        let mut entry = Entry::open(module, imports, resolve, opts)?;
        entry.admit.recorder = crate::incr::Recorder::enabled();
        entry.recording = Some((crate::records::Pool::of(records.earlier), Vec::new()));
        entry.change_packs(Some(module));
        Ok(entry)
    }

    /// Sets the records of the module in hand aside, and takes up those of `next`.
    fn change_packs(&mut self, next: Option<&str>) {
        let Some((pool, done)) = &mut self.recording else {
            return;
        };
        done.extend(self.admit.pack.take().map(|pf| ModuleRecords {
            module: pf.pack.module().to_string(),
            bytes: pf.pack.of_this_run(),
            installed: pf.stats.installed,
            made: pf.stats.made,
            dropped: pf.stats.dropped,
        }));
        self.admit.pack = next.map(|module| crate::incr::reuse::PackFile {
            pack: pool.take(module),
            // (at no path: nothing saves it)
            ..crate::incr::reuse::PackFile::open(Default::default(), module, "").0
        });
    }
}

/// A module opened for submission. See the module's own documentation.
///
/// `'t` is its name table's ([`crate::names::Brand`]): every call that takes a table, a group or a name
/// takes that table's. So a second table does not compile in a later call either:
/// ```compile_fail,E0521
/// # use antt_elab::{build::Lhs, names::{NameTable, branded}, span::Span};
/// # use antt_elab::session::{CheckOptions, NoModules, entry::Entry};
/// # let x_name = antt_elab::names::Name::atom("x").unwrap();
/// # let at = Span::new(0, 1);
/// branded(|a| branded(|b| {
///     let (mut own, other) = (NameTable::new("x", a), NameTable::new("x", b));
///     let mut entry = Entry::open("M", &[], &mut NoModules, CheckOptions::on(antt_terms::StackBudget::UNLIMITED)).unwrap();
///     let mut g = entry.builder().group(&[], &[]);
///     let (ty, body) = (g.placeholder(at), g.placeholder(at));
///     g.clause(Lhs::Alias, body, Vec::new(), at);
///     let built = g.function(own.name(&x_name, at).unwrap(), ty).unwrap();
///     entry.submit(&own, &built);
///     entry.finish(&other);
/// }));
/// ```
/// With the one table it does:
/// ```no_run
/// # use antt_elab::{build::Lhs, names::{NameTable, branded}, span::Span};
/// # use antt_elab::session::{CheckOptions, NoModules, entry::Entry};
/// # let x_name = antt_elab::names::Name::atom("x").unwrap();
/// # let at = Span::new(0, 1);
/// # branded(|a| branded(|b| {
/// #     let (mut own, other) = (NameTable::new("x", a), NameTable::new("x", b));
/// #     let mut entry = Entry::open("M", &[], &mut NoModules, CheckOptions::on(antt_terms::StackBudget::UNLIMITED)).unwrap();
/// #     let mut g = entry.builder().group(&[], &[]);
/// #     let (ty, body) = (g.placeholder(at), g.placeholder(at));
/// #     g.clause(Lhs::Alias, body, Vec::new(), at);
/// #     let built = g.function(own.name(&x_name, at).unwrap(), ty).unwrap();
/// #     entry.submit(&own, &built);
/// entry.finish(&own);
/// # }));
/// ```
pub struct Entry<'t> {
    /// the state the module's groups are admitted into
    admit: Elaborating,
    /// the scope checker's table of globals for this module. (A file check keeps its table in the
    /// session and lends it with each group instead: [`refused`].)
    scope_globals: GlobalTable,
    module: String,
    prim_exports: Arc<ModuleExports>,
    /// `Prim.Derive` and `Prim.Cof`, which a term names with no line
    named_with_no_line: Vec<super::prelude::NativeModuleEntry>,
    cache_unwritten: Option<String>,
    imports: Imports,
    /// How many entries at the end of `imports` are modules of rows at which a stated leaf ends. The plug-in may ask for them. No leaf begins at them: a leaf goes through the row, where
    /// an item's member comes first
    at_rows: usize,
    /// what has been asked of the imports' tables, by the front end and by the scope checks of the terms that antt read for it
    /// ([`Entry::term`]): what the cached file of a module that its plug-in fills is held to ([`fill`])
    asked: crate::scope::Asked,
    imported: Vec<ModuleReport>,
    /// a node for each module that the import lines loaded, directly or through another, and for each that was begun: which modules there are, for whoever asks which of them
    /// declares an item ([`crate::elab::Table::module_of`]). `None` in an entry that a plug-in fills inside a file's check: there the table has what lies around the module
    nodes: Option<std::sync::Arc<crate::elab::around::Nodes>>,
    /// [`Finished::opened_for_nothing`]
    opened_for_nothing: Vec<ModuleReport>,
    /// the module's table so far: the names its submitted groups declared, private ones marked `public: false`,
    /// record fields left out, each with the fixity its group declared for it
    /// ([`crate::scope::Scoper::exports`] for a module made this way)
    exports: Vec<crate::scope::Import>,
    /// of those, what is not marked `unfoldable` ([`ModuleExports::sealed`])
    sealed: crate::hash::Set<crate::ast::GlobalId>,
    /// the stack budget the module's groups are checked under
    stack: antt_terms::StackBudget,
    /// (tests) after [`Entry::open_recording`]: the packs of the modules not begun yet, and the records of those that have ended
    #[cfg(test)]
    recording: Option<(crate::records::Pool, Vec<ModuleRecords>)>,
    /// the modules begun so far, in order, beginning with the one the entry was opened with
    begun: Vec<String>,
    /// for each of `begun`: how many rows `scope_globals` had when it was begun. All the entry's modules are one file to that table. Rows are added in order, and what
    /// `GlobalTable::rewind` takes out again was added within one module: so a row of this file is the module's that was begun last at or before it
    begun_from: Vec<u32>,
    /// for each of `begun`: how many reports there were when it was begun
    reports_from: Vec<usize>,
    /// the names of the rule sets that the module begun last has declared
    sets: Vec<String>,
    /// of an entry that a host opened: how many definitions, data declarations and records the kernel held when the imports were in, each
    /// definition held to its module's report by then ([`super::hold_the_rows_to_the_kernel`]). `None` for a module of a graph that its plug-in
    /// fills, whose run holds all its reports to the kernel at its end
    held_upto: Option<(usize, usize)>,
    /// the axioms that the entry's session accepts; read only of an entry that a host opened
    accepted: super::AcceptedAxioms,
    /// every begun module's name, every imported module's (loaded or not), and each dotted prefix of
    /// one: the names a data type or record may not have ([`Entry::clash`])
    namespaces: crate::hash::TextSet<String>,
    /// how many builders it has made ([`Entry::builder`])
    builders: std::cell::Cell<u32>,
    /// what tells it from every other entry: its builders, and what they make, hold shares
    identity: Identity,
    table: crate::names::Mark<'t>,
    /// the plug-ins that came with the resolver ([`crate::plugin`])
    plugins: crate::plugin::Plugins,
    /// the syntax that the module exports, if it is one that a plug-in fills ([`fill`]): a leaf given
    /// with a term of the module's own text may bring it in, with what the module exports so far
    /// ([`Entry::term`])
    own_syntax: Vec<String>,
    /// each `open` of a bare definition that was submitted and found right, or installed from a
    /// record that an earlier run made of it: the record and the definition ([`GuestOpen`])
    opens: Vec<(crate::ast::GlobalId, crate::ast::GlobalId)>,
    /// what was noted in the terms of groups that were submitted and have no report, as an `open` that is right has none: told with
    /// the next group that has one ([`Entry::noted_in`])
    noted: Vec<crate::scope::PatternRead>,
    /// what was noted in a module block's telescope and has been told, with the first group under the block that had a report
    told_of_telescopes: Vec<crate::scope::PatternRead>,
    /// which `module _` blocks the groups so far stand in and have left ([`Entry::submit`])
    blocks: BlocksSoFar,
    /// what the header of a module that a plug-in fills has made names of the module ([`Entry::bring`])
    header: Brought,
    /// The groups that were submitted, kept to be printed when the module has been filled ([`crate::print`]). `None` in every check: only
    /// [`super::print_modules`] has an entry keep them.
    printing: Option<crate::print::Kept>,
    /// The handles of the tickets that the front end's table has given out, as far as the entry has seen the table: it is lent with each call of
    /// [`Entry::submit`], [`Entry::submit_refused`] and [`Entry::term`], and a plug-in's dies with the plug-in's `fill`.
    handles: Vec<crate::span::Handle>,
}

/// The names of a module that it does not declare: what a text's header makes.
#[derive(Default)]
struct Brought {
    /// the rows that its `use` lines brought, in the order in which a text's table has them
    names: Vec<crate::scope::Import>,
    /// the rows that denote modules
    modules: Vec<crate::scope::ModuleRow>,
    /// the children that are given for the module ([`crate::session::Modules::children_given`])
    children: Vec<Unmarked<'static>>,
    /// of each `use` line that was read, in their order: whether it brought a module, and whether it brought an item ([`crate::scope::Scoper::use_line`])
    by_line: Vec<(bool, bool)>,
    /// [`crate::scope::Scoper::levels_of_another`]
    levels_of_another: Option<u32>,
}

/// The scope in which [`Entry::term`] reads a term: what antt's own text would have said in its
/// header and its binders, as data. What antt shows of the term's group writes names by it.
#[derive(Clone, Debug, Default)]
pub struct GuestScope<'t> {
    /// The leaves of `use` trees, read as the leaves of a file's `use` lines are, in order; but a leaf's first name is a library's, and a glob is refused. The
    /// module that a leaf's path leads to must be at hand: among the lines given to [`Entry::open`] or the module's stated imports, `Prim`, or where a leaf of
    /// [`crate::plugin::BuiltModule::reads`] leads. Where a plug-in fills a module that exports syntax, a leaf may also name that module: it finds the syntax, and what the module
    /// exports so far. The prelude is open besides, but for `tactics_not_lent`. What is refused of a leaf is reported at its places, and of one that has none at the term.
    pub uses: Vec<GuestUse>,
    /// names of the session that the host lends under spellings of its choice: what its earlier
    /// groups declared, say. Each is in scope as a declaration of the text's own block would be, so
    /// it hides an import of the same spelling. What it passes is read over the group's level parameters; a row of a table has it over its module's, so give it those first
    /// ([`crate::ast::Passes::at`])
    pub globals: Vec<crate::scope::Import>,
    /// the term variables that the host binds around the term, outermost first, each under the
    /// spelling that the term's text uses for it. What antt says of the term uses these names
    pub locals: Vec<(Name, crate::build::Var<'t>)>,
    /// dotted names that the host lends, and names that it binds and refuses ([`Lent::Refused`])
    pub paths: Vec<LentPath<'t>>,
    /// the record values that are open around the term
    pub opened: Vec<GuestOpen>,
    /// Record values that are open outside everything else. A field is in scope only under a spelling that means nothing else here: no name or module that `uses`
    /// bring, nothing lent or `opened`, no name of the prelude that is open, no library that the term may name, no part of an operator; and so for each part of the spelling, if it is an operator's. Any other is left out in silence, and a text that wants it writes a projection. Two of these
    /// that give one spelling are refused, as two of `opened` are.
    pub opened_outermost: Vec<GuestOpen>,
    /// Variables that the host hands to the plug-ins that build the term's uses of syntax, each under a key of the host's own choosing
    /// ([`crate::plugin::Scope::handed`]): what it binds around the term, lent to the text as well (`locals`) or not. The list is no part of the text's scope: no text sees
    /// it, no binder of the text's hides an entry, and a key need not be a name. Of several entries under one key the last counts. An entry may be a dimension or
    /// cofibration variable, which `locals` cannot hold; [`crate::build::Group::local`] takes those too. A use of one that nothing binds is refused when the group is submitted.
    pub handed: Vec<(String, crate::build::Var<'t>)>,
    /// Tactics of the prelude that are not open in the term, by their names. The term can still write `Prim.search`, or be lent the name by a leaf of `uses`. A name that the prelude
    /// lacks is passed over. antt's advice in such a term still writes a tactic by its bare name.
    pub tactics_not_lent: Vec<Name>,
    /// Tactics of the prelude that the term may not call, by their names: not open in it, and refused by whatever path, leaf or lent name it reaches them. It goes by names: what
    /// another tactic does inside (`search` also closes goals as `cc` and `omega` do; `simp` and `rw` seek side conditions as `search` does), the bare signs of cofibrations and what a plug-in builds are not held to it.
    pub tactics_refused: Vec<Name>,
    /// The level parameters that the term may name, each with its number as [`crate::build::Level::param`] counts. Goals and refusals show a level by the name that the group gives it, so lend that one.
    pub levels: Vec<(Name, u32)>,
    /// What may fill an omitted `⦃x⦄` in the term, beside the instances in the module's scope: each a lent thing with its projections. A set of instances is refused here: a line of the module brings it. A term that leaves out a `⦃x⦄` of
    /// something that it names, or that calls a tactic, is read under one `let instance` for each of these; any other is built as if the list were empty, and so is a bare name (prints there write the instances that they can name). A leaf of `uses` brings no candidate:
    /// list it here ([`Entry::is_an_instance`]). Give the whole term: under the `let`s nothing implicit is inserted after an argument that the host applies, and a data type's sort is no sort.
    /// One that needs them and has `{x}` or `⦃x⦄` among the binders that it begins with is refused: give its parts one by one.
    pub instances: Vec<(Lent<'t>, Vec<Name>)>,
    /// The term is read under `instances` whatever it is: for a `⦃x⦄` in the type of a record's field, which no name shows.
    pub under_instances_always: bool,
}

fn dotted(names: &[Name]) -> String {
    let names: Vec<&str> = names.iter().map(Name::canonical).collect();
    names.join(".")
}

/// What a name that a host lends means: a declaration of the session, a variable that the host binds around the term, or nothing that the term may use.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lent<'t> {
    Global(crate::ast::GlobalId),
    Local(crate::build::Var<'t>),
    /// The term may not write it (what the host binds around the term stays in reach of tactics, blanks and look-ups): a use is refused as [`crate::matter::scope::Unbound::RefusedByTheHost`], with this number (in a probe, under its hole). So is what begins with a refused path, unless a longer path is lent.
    /// With nothing `behind`, the path may be one name. That ranks as one of [`GuestScope::globals`]; a pattern binds it, but a case that writes it is refused if it hides a constructor or a `pattern abbrev`.
    /// A longer path hides nothing under its first name, and holds unless that is a variable. It is a spelling that is refused: a module's path to the same item is read. In [`GuestScope::instances`] it is passed over.
    Refused(u64),
}

/// A dotted name that means `means` with the projections `fields`, as Agda's `module T = Ord b` makes `T.cmp` mean `b.cmp`. Of several paths that fit, the
/// longest is read. A text goes on from it by what is lent behind `means` if there are no fields, and by projections. A constructor so named takes nothing of its blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LentPath<'t> {
    /// With `a`, the path is `T.names` for each `T`, a name by itself, that means `a`, so a binder that hides `T` hides it too; behind a module's path to the same
    /// item nothing lent is read. Where `a` is a type with a member of that name it is refused. Where `a` is
    /// a value it comes before a field `x`, which is still `(T).x`. With none, the path is `names`, two or more, and its first name is no term by itself.
    /// It is read where no variable and nothing lent or opened has that name, and it hides what `uses` and the prelude bring under it. (But see [`Lent::Refused`].)
    pub behind: Option<Lent<'t>>,
    pub names: Vec<Name>,
    pub means: Lent<'t>,
    pub fields: Vec<Name>,
}

/// `open value use {field [as rename], …}`, for a value of `record`: in the term's text each name stands for the field
/// projected from the value, with the fixity that the record declares for the field.
///
/// The host has submitted that `open` to the entry as a group before
/// ([`crate::build::Group::open_record`], the value a bare definition), and the session has found the
/// value to be of the record, or has installed the group from a record that an earlier run made of
/// it. [`Entry::term`] refuses a scope that opens anything else. Otherwise
/// a name could be read with one record's fixity and elaborate to a field of another's.
#[derive(Clone, Debug)]
pub struct GuestOpen {
    pub record: crate::ast::GlobalId,
    /// the value: a definition of the session. (A written `open` also takes a module's parameter,
    /// and projections from either. This takes neither yet.)
    pub value: crate::ast::GlobalId,
    /// the fields, by their names in the record (each a [`Brings::Item`])
    pub using: Vec<GuestItem>,
    /// where the host's text says so, or what stands for that: a refusal is reported there, or at
    /// the term if this is no range of the text; what is refused of a field that has a place of its
    /// own ([`GuestItem::name_at`]) is reported at that
    pub at: Span,
}

/// A [`LentPath`], with its names joined by dots.
struct Path<'t> {
    behind: Option<Lent<'t>>,
    names: String,
    means: Lent<'t>,
    fields: Vec<String>,
}

impl<'t> GuestScope<'t> {
    /// `term` under a `let instance` for each of [`Self::instances`].
    fn around(
        &self,
        names: &mut NameTable<'_, 't>,
        g: &mut crate::build::Group<'t>,
        mut term: crate::build::Node,
        at: Span,
    ) -> Result<crate::build::Node, crate::plugin::Refusal> {
        use crate::build::{Let, LetBind, Var};
        const BY: &str = "the host's list of instances";
        let (from, hint) = (g.nodes(), Name::atom("instance").expect("a name"));
        for (lent, fields) in self.instances.iter().rev() {
            let mut value = match *lent {
                Lent::Global(it) => g.global(it, at),
                Lent::Local(it) => g.local(it, at),
                Lent::Refused(_) => continue,
            };
            for field in fields {
                value = g.proj(value, names.given(field, BY, at)?, at);
            }
            let parts = Let {
                pat: LetBind::Instance(Var::generated(names, &hint, BY, at)?),
                ty: None,
                value,
                body: term,
            };
            term = g.let_(parts, at);
        }
        g.made_for_no_text(from);
        Ok(term)
    }

    fn lent_paths(&self) -> Vec<Path<'t>> {
        let path = |it: &LentPath<'t>| Path {
            behind: it.behind,
            names: dotted(&it.names),
            means: it.means,
            fields: (it.fields.iter().map(|f| f.canonical().to_string())).collect(),
        };
        self.paths.iter().map(path).collect()
    }

    /// For antt's prints in the group `g`, by names that mean these things to `scoper`: the `paths` that are lent, and the declarations that have something behind them; and one name for each
    /// lent variable: its binder's own, else another plain name, else a path. The first list also has the names of `prim` that the scope covers, and each further plain name of a variable; the third has those further names alone.
    fn written_behind(
        &self,
        paths: &[Path<'t>],
        (scoper, g): (&crate::scope::Scoper<'_, 't>, &crate::build::Group<'t>),
        prim: &ModuleExports,
    ) -> (
        Vec<crate::scope::OpenedHere>,
        Vec<(crate::ast::BinderId, String)>,
        Vec<String>,
    ) {
        use crate::scope::OpenedFrom;
        let mut locals: Vec<_> = (self.locals.iter())
            .filter_map(|(name, var)| {
                let own = scoper.guest_means(name.canonical(), *var)?;
                Some((!own, *var, name.canonical().to_string()))
            })
            .collect();
        locals.sort_by_key(|it| it.0);
        let reads = |names: &str, means: Lent<'t>, fields: &[String]| {
            scoper.lent_as(names).is_some_and(|it| {
                (it.read, it.means, it.fields, it.a_member)
                    == (names.split('.').count(), means, fields, None)
            })
        };
        let owns = |g| (paths.iter()).any(|it| it.behind == Some(Lent::Global(g)));
        let owners = (self.globals.iter().filter(|i| owns(i.global)))
            .map(|i| (Lent::Global(i.global), i.spelling.clone()));
        let usable = paths
            .iter()
            .filter(|it| !matches!(it.means, Lent::Refused(_)));
        let things =
            |of| (usable.clone()).filter(move |it| it.fields.is_empty() && it.behind == of);
        let alone = things(None).map(|it| (it.means, it.names.clone()));
        let heads: crate::hash::TextMap<String, _> =
            (locals.iter().map(|it| (it.2.clone(), it.1))).collect();
        let locals = (locals.into_iter()).map(|(_, var, name)| (Lent::Local(var), name));
        let is_read = |(lent, name): &(Lent<'t>, String)| reads(name, *lent, &[]);
        let mut known: Vec<_> = owners.chain(alone).filter(is_read).chain(locals).collect();
        let mut next = 0;
        while let Some((owner, written)) = known.get(next).cloned() {
            for it in things(Some(owner)) {
                let one = (it.means, format!("{written}.{}", it.names));
                if known.iter().all(|had| had.0 != it.means) && is_read(&one) {
                    known.push(one);
                }
            }
            next += 1;
        }
        // (a binder of the text hides the paths behind its name; a path is then given up in the whole term)
        let mut variables: Vec<_> = (known.iter())
            .filter_map(|(lent, name)| match (lent, name.split_once('.')) {
                (Lent::Global(_) | Lent::Refused(_), _) => None,
                (_, Some((first, _))) if scoper.has_bound(first) => None,
                (Lent::Local(var), _) => Some((var.id(), name.clone())),
            })
            .collect();
        variables.sort_by_key(|(id, name)| (*id, name.contains('.')));
        let mut others = Vec::new();
        variables.dedup_by(|(id, name), (first, shown)| {
            if id == first && name != shown && !name.contains('.') {
                others.push(name.clone());
            }
            id == first
        });
        let here = |name, head, labels, through| crate::scope::OpenedHere {
            name,
            head,
            labels,
            through,
            field: None,
            operator: false,
            fixity: None,
            bound_in_the_group: false,
            lent: true,
            under: 0,
        };
        // (The list also serves the prints outside this term, where the variable may be missing: so no declaration is written behind one, and a field only behind a parameter of the blocks.)
        let thing = |(lent, name): &(_, String)| {
            let head = match (*lent, name.split_once('.')) {
                (Lent::Global(_), Some((first, _))) if heads.contains_key(first) => {
                    OpenedFrom::Lent
                }
                (Lent::Global(g), _) => OpenedFrom::Global(g),
                (Lent::Local(_), Some(_)) => OpenedFrom::Lent,
                (Lent::Local(_), None) | (Lent::Refused(_), _) => return None,
            };
            Some(here(name.clone(), head, Vec::new(), None))
        };
        let mut listed: Vec<_> = known.iter().filter_map(thing).collect();
        let fields = |of| (paths.iter()).filter(move |it| !it.fields.is_empty() && it.behind == of);
        let behind = known.iter().flat_map(|(owner, written)| {
            fields(Some(*owner)).map(move |it| (format!("{written}.{}", it.names), it))
        });
        let mut named = crate::hash::TextSet::default();
        for (name, it) in behind.chain(fields(None).map(|it| (it.names.clone(), it))) {
            let first = heads.get(antt_text::show::first_name(&name));
            let through = first.map(|var| g.parameter(*var));
            let head = match it.means {
                _ if through == Some(None) || !reads(&name, it.means, &it.fields) => None,
                Lent::Global(g) => Some(OpenedFrom::Global(g)),
                Lent::Local(var) => g.parameter(var).map(OpenedFrom::Parameter),
                Lent::Refused(_) => None,
            };
            // (the first name for a field is the one that is written)
            let head = head.filter(|_| named.insert((it.means, &it.fields)));
            let head = head.unwrap_or(OpenedFrom::Lent);
            listed.push(here(name, head, it.fields.clone(), through.flatten()));
        }
        let taken = self.taken_behind(paths, scoper, &known, &listed);
        let unwritten = scoper.covered_for_a_guest(prim).into_iter().chain(taken);
        let unwritten = unwritten.chain(others.iter().cloned());
        listed.extend(unwritten.map(|name| here(name, OpenedFrom::Lent, Vec::new(), None)));
        (listed, variables, others)
    }

    /// What a reader takes for a lent name and `listed` does not have, behind the names of `known`, behind each name of a declaration, or refused behind nothing: a print writes a field that is so spelled `(x).f`.
    fn taken_behind(
        &self,
        paths: &[Path<'t>],
        scoper: &crate::scope::Scoper<'_, 't>,
        known: &[(Lent<'t>, String)],
        listed: &[crate::scope::OpenedHere],
    ) -> Vec<String> {
        let mut heads = known.to_vec();
        if (paths.iter()).any(|it| matches!(it.behind, Some(Lent::Global(_)))) {
            let brought = self.uses.iter().filter_map(|u| match &u.brings {
                GuestBrings::Item { rename } => rename.as_ref().or(u.path.last()),
                _ => None,
            });
            let names = (self.globals.iter().map(|i| i.spelling.as_str()))
                .chain(brought.map(Name::canonical));
            heads.extend(names.filter_map(|it| Some((scoper.lent_as(it)?.means, it.to_string()))));
        }
        let mut met: crate::hash::TextSet<_> = listed.iter().map(|it| it.name.clone()).collect();
        let behind = heads.iter().flat_map(|(head, written)| {
            (paths.iter().filter(|it| it.behind == Some(*head)))
                .map(move |it| format!("{written}.{}", it.names))
        });
        let read =
            |it: &&Path<'t>| (scoper.lent_as(&it.names)).is_some_and(|so| so.means == it.means);
        let refused = |it: &&Path<'t>| {
            it.behind.is_none() && matches!(it.means, Lent::Refused(_)) && read(it)
        };
        // (if a module's name begins it, that is given up: the print goes another way, or behind `package`)
        let refused = paths.iter().filter(refused).map(|it| {
            let first = antt_text::show::first_name(&it.names);
            match scoper.lent_as(first).is_some() || scoper.is_lent_alone(first) {
                true => it.names.clone(),
                false => first.to_string(),
            }
        });
        (behind
            .chain(refused)
            .filter(|name| met.insert(name.clone())))
        .collect()
    }

    /// The syntax that the leaves bring, as the lexer takes it.
    pub fn syntax(&self) -> Vec<crate::token::SyntaxImport> {
        let by_leaves = self.uses.iter().filter_map(|u| {
            let GuestBrings::Syntax { name, rename } = &u.brings else {
                return None;
            };
            // (a name that is no pair is refused with its leaf: `Scoper::guest_use`)
            let shape = crate::plugin::shape(rename.as_ref().unwrap_or(name))?;
            let names: Vec<_> = (u.path.iter()).map(|n| n.canonical()).collect();
            // (the places of the module's last name, and of the syntax's)
            let place =
                |back: usize| (u.places.iter().rev().nth(back).copied()).unwrap_or_default();
            Some(crate::token::SyntaxImport {
                word: shape.word.map(Into::into),
                open: shape.open.into(),
                close: shape.close.into(),
                module: names.join(".").into(),
                module_at: place(1),
                path: crate::token::ImportPath::Given,
                export: name.as_str().into(),
                item: u.rename_at.unwrap_or(place(0)),
            })
        });
        by_leaves.collect()
    }
}

/// `name [as rename]`, in the list of a [`GuestOpen`].
#[derive(Clone, Debug)]
pub struct GuestItem {
    pub brought: Brings,
    /// where the name stands, if the host's text writes it: what is refused of it is reported there, and
    /// otherwise at the place of the `open` ([`GuestOpen::at`])
    pub name_at: Option<Span>,
    /// where the rename stands, if the host's text writes it
    pub rename_at: Option<Span>,
}

impl GuestItem {
    /// The item that brings that, with no place of its own in the host's text.
    pub fn new(brought: Brings) -> GuestItem {
        GuestItem {
            brought,
            name_at: None,
            rename_at: None,
        }
    }
}

/// What a [`GuestItem`] brings, and the name that it gets here, if not its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brings {
    /// what the record declares under this name: a path of one name, and any other is refused
    Item {
        path: Vec<Name>,
        rename: Option<Name>,
    },
}

impl Brings {
    /// An item under its own name.
    pub fn item(name: Name) -> Brings {
        Brings::Item {
            path: vec![name],
            rename: None,
        }
    }

    /// The item's path, its names in their canonical spellings with dots between them.
    pub(crate) fn name(&self) -> String {
        let Brings::Item { path, .. } = self;
        (path.iter().map(Name::canonical).collect::<Vec<_>>()).join(".")
    }
}

impl<'t> Entry<'t> {
    /// Open `module`, by the name that its kernel items are to carry (a project's module:
    /// `<library>.<module>`, [`crate::project::Project::name_of`]): build the prelude, load and admit what `imports` name (antt modules, from
    /// source or, where [`CheckOptions::cache`] holds them, from their checked artifacts, as
    /// a file's imports are), and fix the limits, the native extensions and the cache from `opts`,
    /// which the caller made. The name is held to what [`Entry::next_module`] holds one to: it is
    /// refused ([`OpenError::Name`]) if the import lines reach a module of that name, or if it is, or
    /// lies under, the kernel name of a data type or a record that they
    /// brought. Over a project the name also says whose dependencies `imports` are held to: those of the library that `resolve` gave
    /// the name out for, else of the plug-in's library that it begins with, else of the library that the session was opened for.
    pub fn open(
        module: &str,
        imports: &[ImportLine],
        resolve: &mut Resolve<'_>,
        opts: CheckOptions,
    ) -> Result<Entry<'t>, OpenError> {
        crate::project::check_module_name(module).map_err(OpenError::Name)?;
        // (no editor's products for a module made this way, nor for its imports' loading)
        let opts = CheckOptions {
            record_info: false,
            whole_types: None,
            ..opts
        };
        let stack = opts.limits.stack;
        let mut scope_globals = GlobalTable::default();
        let (
            opts,
            Prelude {
                globals,
                mut table,
                prim,
                exports: prim_exports,
                axiom_exports,
                native_exports,
                signatures,
            },
        ) = match prelude_over(&mut scope_globals, (&opts, Some("")), resolve) {
            Ok(p) => p,
            Err(PreludeError::Refused(r)) => return Err(OpenError::Refused(r)),
            Err(PreludeError::Bug(e)) => return Err(OpenError::Prelude(e)),
            Err(PreludeError::Project(e)) => {
                return Err(OpenError::Project(e.message.finding().to_string()));
            }
        };
        table.prim = Some(prim);
        let builtins = Builtins {
            prim: Arc::clone(&prim_exports),
            axiom: axiom_exports,
            natives: native_exports,
        };
        let mut graph = DepGraph::empty(&opts);
        let lower = super::Lower::of_a_check(&opts, &table);
        graph.lies_over((&lower, false), opts.cache.as_ref(), resolve);
        let lines: Vec<(String, Span)> =
            (imports.iter()).map(|i| (i.module.clone(), i.at)).collect();
        graph.add_imports(&lines, module, resolve, opts.cache.as_ref());
        if graph.back_to_entry {
            return Err(OpenError::Name(format!(
                "module `{module}` is one that this entry's import lines reach, directly or through another import: give the module opened here another name"
            )));
        }
        let Elaborated {
            globals,
            mut table,
            modules,
            done,
            packs_unwritten,
            start_over,
            ..
        } = elaborate_graph(
            &mut graph,
            &mut scope_globals,
            globals,
            table,
            prim,
            &builtins,
            resolve,
            &opts,
            super::Road::Alone,
            None,
            &super::TestFault::default(),
        );
        graph.no_two_tie().map_err(OpenError::Refused)?;
        super::checks::was_not_given_up(start_over).map_err(OpenError::Refused)?;
        let rows = (modules.iter()).map(|m| (format!("{}.", m.name), m.decls.as_slice()));
        super::hold_the_rows_to_the_kernel(&globals, 0, rows);
        let held_upto = (
            crate::carried::mark(&globals)[0],
            table.items_so_far(&globals),
        );
        let accepted = opts.axioms.clone();
        let loaded = std::sync::Arc::clone(&graph.nodes);
        table.in_an_entry_over(std::sync::Arc::clone(&loaded));
        let idle = graph.here_for_nothing(graph.entry_imports());
        let (opened_for_nothing, modules): (Vec<ModuleReport>, Vec<ModuleReport>) =
            (modules.into_iter()).partition(|m| graph.index.get(&m.name).is_some_and(|&k| idle[k]));
        let available = graph.entry_available(module, &done, &builtins);
        let imports: Vec<(ImportLine, crate::scope::Loaded)> = (imports.iter())
            .map(|i| {
                let found = match super::had_by_name(|m| available.get(m), &i.module) {
                    Some(found) => found,
                    None if super::is_builtin_module(&i.module) => Err(no_extension_ships_it()),
                    // (Every other line has an edge ([`DepGraph::add_edges`]), and `Prim` and `Prim.Axiom` are always in the map. So this
                    // is a bug of antt's, and it panics because a reason here would end in an error that blames the host's text.)
                    None => panic!(
                        "internal error: an import line names module `{}`, which was neither loaded nor refused. This is a bug in antt. Please report this.",
                        i.module
                    ),
                };
                (i.clone(), found)
            })
            .collect();
        // (nothing of a module made this way goes to the cache directory: the session's options with
        // no cache of the module's own; its imports were loaded above, under the caller's cache)
        let own = CheckOptions {
            cache: None,
            ..opts
        };
        let admit = Elaborating::for_entry(
            EntryTables {
                globals,
                table,
                prim,
                signatures,
            },
            module,
            TestFault::default(),
            &own,
        );
        let mut entry = Entry {
            #[cfg(test)]
            recording: None,
            begun: Vec::new(),
            begun_from: Vec::new(),
            reports_from: Vec::new(),
            sets: Vec::new(),
            held_upto: Some(held_upto),
            accepted,
            namespaces: Default::default(),
            builders: Default::default(),
            identity: Identity::new(),
            table: std::marker::PhantomData,
            plugins: resolve.plugins(),
            own_syntax: Vec::new(),
            opens: Vec::new(),
            noted: Vec::new(),
            told_of_telescopes: Vec::new(),
            blocks: BlocksSoFar::default(),
            header: Default::default(),
            printing: None,
            handles: Vec::new(),
            admit,
            scope_globals,
            module: module.to_string(),
            prim_exports,
            named_with_no_line: super::prelude::named_with_no_line(&available),
            cache_unwritten: packs_unwritten,
            imports: imports.into_iter().collect(),
            at_rows: 0,
            asked: Default::default(),
            imported: modules,
            nodes: Some(loaded),
            opened_for_nothing,
            exports: Vec::new(),
            sealed: Default::default(),
            stack,
        };
        // (an imported module's name is one that no type here may have, as a begun module's is; so is
        // the name of one that failed to load, as for antt's scope checker, which asks the library)
        for m in &entry.imported {
            (entry.namespaces).extend(dotted_prefixes(&m.name).map(str::to_string));
        }
        entry.may_begin(module).map_err(OpenError::Name)?;
        entry.admit.table.home.mounts = graph.tree.mod_lines().mounts_for(module, resolve);
        entry.begin(module);
        Ok(entry)
    }

    /// End the module the groups so far were submitted in and begin `module`: the kernel names of
    /// the groups submitted from here on begin with its name.
    ///
    /// One entry can hold several modules this way, one after another, with no import lines
    /// between them: a later group mentions an earlier module's declarations by the ids
    /// [`Entry::submit`] gave, which are the session's. It is for a front end that joins several of
    /// its files into one text: a declaration then has the same kernel name in every text its file
    /// is joined into.
    /// The name table, the builder, the report and the export set stay the entry's one.
    ///
    /// Refused, with nothing changed: a name no module may have; one already begun in this entry
    /// (a module's groups come together); the name of a module the import lines loaded; and a
    /// name that is, or lies under, the kernel name of a data type or a record,
    /// submitted here or imported (in module `M` such an `S` owns the names `M.S.…`, so there is no module
    /// `M.S` beside it; [`Entry::submit`] refuses the declaration if the module came first).
    pub fn next_module(&mut self, module: &str) -> Result<(), String> {
        crate::project::check_module_name(module)?;
        self.may_begin(module)?;
        #[cfg(test)]
        self.change_packs(Some(module));
        self.begin(module);
        Ok(())
    }

    /// What [`Entry::next_module`] and [`Entry::open`] hold a module's name to, against what the session
    /// holds by then.
    fn may_begin(&self, module: &str) -> Result<(), String> {
        if self.begun.iter().any(|m| m == module) {
            return Err(format!(
                "module `{module}` was begun earlier in this entry: submit all of a module's declarations before beginning the next module"
            ));
        }
        if self.imported.iter().any(|m| m.name == module) {
            return Err(format!(
                "module `{module}` is one this entry's import lines loaded, directly or through another import: give the module begun here another name"
            ));
        }
        #[expect(
            clippy::disallowed_methods,
            reason = "asked between modules or groups, never inside a group's elaboration"
        )]
        let is_a_types = |p: &str| {
            let shelves = &self.admit.table.common;
            let shelved = || {
                shelves
                    .shelved(p)
                    .and_then(|g| Some((shelves.shelf(g)?, g)))
            };
            self.admit.globals.lookup_data(p).is_some()
                || shelved().is_some_and(|(shelf, g)| shelf.is_a_record(g))
        };
        let is_a_block = |p: &&str| self.nodes.as_ref().is_some_and(|it| it.is_a_block(p));
        if let Some(block) = dotted_prefixes(module).find(is_a_block) {
            return Err(format!(
                "module `{module}`: `{}` is a named block of a module that this session holds; rename the module",
                crate::names::shown(&block)
            ));
        }
        if let Some(owner) = dotted_prefixes(module).find(|p| is_a_types(p)) {
            return Err(format!(
                "module `{module}`: `{owner}` is a data type or a record this session already holds, and the names `{owner}.…` are its own; rename the module or the type",
                owner = crate::names::shown(&owner)
            ));
        }
        Ok(())
    }

    /// The groups submitted from here on are `module`'s.
    fn begin(&mut self, module: &str) {
        self.begun.push(module.to_string());
        self.begun_from.push(self.scope_globals.len() as u32);
        self.reports_from.push(self.admit.decls.len());
        self.sets.clear();
        // (each module has a text of its own)
        self.blocks = BlocksSoFar::default();
        self.admit.instances.truncate(self.admit.instances_brought);
        self.admit.instances_read.clear();
        self.admit.unscoped_instances.clear();
        self.namespaces
            .extend(dotted_prefixes(module).map(str::to_string));
        let prefix = format!("{module}.");
        // (A module of an import graph has its home from the graph. For any other, beneath it are what the import
        // lines loaded and the modules begun before it, whose items it can name.)
        if *self.admit.table.home.prefix != *prefix {
            let beneath = (self.imported.iter().map(|m| m.name.as_str()))
                .chain(self.begun.iter().map(String::as_str))
                .filter(|m| m.starts_with(&prefix))
                .map(|m| format!("{m}.").into())
                .collect();
            self.admit.table.home = antt_text::show::Home {
                prefix: prefix.as_str().into(),
                beneath,
                mounts: self.admit.table.home.mounts.clone(),
                ..Default::default()
            };
        }
        if let Some(nodes) = &self.nodes {
            nodes.keep(module, None, Vec::new(), std::iter::empty());
        }
        self.admit.kernel_prefix = prefix;
    }

    /// [`Finished::elaboration_from_records`] of the groups submitted so far. Each call walks them
    /// all: of the group just submitted, [`Submitted::installed`] says the same at once.
    pub(crate) fn elaboration_from_records(&self) -> Vec<&str> {
        installed_groups(&self.admit.group_reads)
    }

    /// [`Finished::elaboration_from_cache`]: settled when the entry was opened.
    pub fn elaboration_from_cache(&self) -> Vec<&str> {
        super::modules_from_cache(&self.admit.table.built_in_from_cache, &self.imported).collect()
    }

    /// [`Finished::plugins`]: settled when the entry was opened.
    pub fn plugins(&self) -> Vec<crate::plugin::Behind> {
        crate::plugin::behind(&self.imported)
    }

    /// [`Finished::is_clean`] of the run so far. While both lists are empty, each call walks every
    /// item that the kernel holds.
    pub fn is_clean(&self) -> bool {
        self.elaboration_from_records().is_empty()
            && self.elaboration_from_cache().is_empty()
            && super::kernel::is_clean(&super::trust_but_for_idle_axioms(&self.admit.globals))
    }

    /// (tests) What the session's options fix for every group key.
    #[cfg(test)]
    pub(crate) fn key_prefix(&self) -> &[u8] {
        &self.admit.key_prefix
    }

    /// The builder for this module's groups ([`crate::build`]), made with the stack budget the
    /// groups will be checked under, so that what it lets nest the check can follow. One serves the
    /// whole entry. What it makes is for this entry alone: no other takes it. Every call makes a new
    /// builder with `module _` block numbers of its own, so the blocks of two of them are told
    /// apart. Cache keys hold a block's number, so a front end that wants
    /// its records found again makes the same blocks with the same builder in every run. The first
    /// numbers 2³⁰ − 1 blocks, each of the next 127 numbers 2²³ − 1, and a later one none: a block
    /// past those is a `Misuse`, and is told as a limit.
    pub fn builder(&self) -> crate::build::Builder<'t> {
        let nth = self.builders.get();
        self.builders.set(nth.saturating_add(1));
        crate::build::Builder::nth(self.stack, nth, self.identity.clone())
    }

    pub(crate) fn stack(&self) -> antt_terms::StackBudget {
        self.stack
    }

    /// (tests) What tells it from every other entry, for [`Built::from_scoper`].
    #[cfg(test)]
    pub(crate) fn identity(&self) -> &Identity {
        &self.identity
    }

    /// The prelude's export set: each spelling with its id and fixity. It is open in every antt
    /// file; whether it is in a front end's own language is that front end's business. The
    /// built-in `Prim.Axiom` is not open: give it an import line like any other module. (No look at it is written down: it is the
    /// build's own, and a cached file is held to the build.)
    pub fn prelude(&self) -> &ModuleExports {
        &self.prim_exports
    }

    /// The export set of the import line that names `module`, or why it has none; `None` if no
    /// line given to [`Entry::open`] names it. It is handed to code that may go through it, so all that it says counts as
    /// looked at ([`crate::scope::Asked::hands_over`]).
    pub fn import(&self, module: &str) -> Option<&Result<Arc<ModuleExports>, String>> {
        let (_, found) = &self.imports.in_words[*self.imports.naming.get(module)?];
        if let Ok(table) = found {
            self.asked.hands_over(table);
        }
        Some(found)
    }

    /// Why the import line that names `module` has no export set, as data: [`Entry::import`] has its words. `None` if the line has a set or is still shut, and if no line given
    /// to [`Entry::open`] names `module`. Nothing counts as looked at: no table is handed out.
    pub fn refused(&self, module: &str) -> Option<&WhyNot> {
        let line = *self.imports.naming.get(module)?;
        (self.imports[line].1.as_ref().err()).filter(|_| !self.imports.shut.contains_key(&line))
    }

    /// Opens the module of the import line that names `module`, or (`None`) of every line, if it is still shut ([`Imports::shut`]).
    pub(crate) fn open_what_is_shut(&mut self, module: Option<&str>) {
        let shut = &mut self.imports.shut;
        let wanted: Vec<(usize, usize)> = match module {
            // (of a named block, its file)
            Some(module) => (module.rmatch_indices('.').map(|it| &module[..it.0]))
                .fold(self.imports.naming.get(module), |line, above| {
                    line.or_else(|| self.imports.naming.get(above))
                })
                .and_then(|line| shut.remove_entry(line))
                .into_iter()
                .collect(),
            None => std::mem::take(shut).into_iter().collect(),
        };
        if wanted.is_empty() {
            return;
        }
        let modules = wanted.iter().map(|it| it.1).collect();
        (self.admit).open_late(modules, &mut self.scope_globals);
        for (line, k) in wanted {
            let opened = &self.admit.opened_late;
            let Some(table) = opened.views.held().whole.get(&k).cloned().flatten() else {
                assert!(
                    self.admit.not_entered.is_some(),
                    "a fault in antt, not in your text: a module was opened, and its table is missing; please report this"
                );
                continue;
            };
            let table = match ModuleExports::seen_whole_from(&table.module, &self.module) {
                true => table,
                false => opened.seen_from_outside(&table),
            };
            self.imports.in_words[line].1 = Ok(Arc::clone(&table));
            self.imports.lines[line].1 = Ok(Arc::clone(&table));
            if let Some(may_cite) = &mut self.admit.may_cite {
                may_cite.take_in(table);
            }
        }
        if let Some(may_cite) =
            (self.admit.may_cite.as_mut()).filter(|_| self.imports.shut.is_empty())
        {
            let tables = self.imports.iter().filter_map(|(_, it)| it.as_ref().ok());
            (may_cite.tables, may_cite.has_all) = (tables.map(Arc::clone).collect(), true);
        }
    }

    /// The rows of that spelling in the export set of the import line that names `module`: several when constructors share
    /// it; none if the set has no such row, if the line has no set, or if no line given to [`Entry::open`] names `module`, or the module of which it is a named block. Only what the
    /// set says of the spelling counts as looked at, unless the set has syntax ([`crate::scope::Asked::named`]).
    pub fn named(&self, module: &str, spelling: &Name) -> Vec<&crate::scope::Import> {
        let ends = [module.len()]
            .into_iter()
            .chain(module.rmatch_indices('.').map(|it| it.0));
        let line = |end: usize| Some((self.line_naming(&module[..end])?.as_ref().ok(), end));
        let table = { ends }.find_map(line).and_then(|(table, end)| {
            module[end..]
                .split('.')
                .skip(1)
                .try_fold(table?, |table, name| {
                    let row = self.asked.module_named(table, &Unmarked::of(name))?;
                    (row.table.block_in > 0).then_some(&row.table)
                })
        });
        table.map_or(Vec::new(), |it| self.asked.named(it, spelling.canonical()))
    }

    /// How many level parameters the `module` line of `module` has, which an import line names. The module's file is held to that, and to which modules it passes on. To ask it of a part that shows no names stops the module.
    pub fn takes(&self, module: &str) -> Option<u32> {
        Some(self.asked.takes(self.line_naming(module)?.as_ref().ok()?))
    }

    /// The definition that takes the parameters of `module`, if its `module` line binds terms ([`crate::build::Group::arguments`]).
    pub fn parameters_of(&self, module: &str) -> Option<crate::ast::GlobalId> {
        let table = self.line_naming(module)?.as_ref().ok()?;
        Some((self.asked.named(table, crate::scope::PARAMETERS).first())?.global)
    }

    /// What the import line that names `module` loaded. Nothing is written down.
    fn line_naming(&self, module: &str) -> Option<&crate::scope::Loaded> {
        Some(&self.imports[*self.imports.naming.get(module)?].1)
    }

    /// The projection function of `record`'s field `name` (what `R.f` denotes), if it has one.
    /// Export sets leave fields out: they are reached only through their record.
    pub fn field(&self, record: crate::ast::GlobalId, name: &Name) -> Option<crate::ast::GlobalId> {
        self.looks().field_of(record, name.canonical())
    }

    /// Each import line given to [`Entry::open`], in that order, with the export set it loaded
    /// or why it has none. All that each set says counts as looked at, as for [`Entry::import`].
    pub fn imports(&self) -> &[(ImportLine, Result<Arc<ModuleExports>, String>)] {
        for table in self
            .imports
            .iter()
            .filter_map(|(_, found)| found.as_ref().ok())
        {
            self.asked.hands_over(table);
        }
        &self.imports.in_words
    }

    /// The scope checker's table of globals as it stands (for antt's own scope checker, which
    /// reads it as it goes).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "read by the tests' driver, which is antt's scope checker"
        )
    )]
    pub(crate) fn scope_table(&self) -> &GlobalTable {
        &self.scope_globals
    }

    /// [`crate::scope::Admit::fields_ahead`], for the tests' driver.
    #[cfg(test)]
    pub(crate) fn fields_ahead(
        &mut self,
        names: &NameTable<'_, 't>,
        so_far: &Scoped,
    ) -> Option<crate::scope::FieldsOpened> {
        (self.admit).fields_ahead(names.toks(), &mut self.scope_globals, so_far)
    }

    /// What the KERNEL holds for each of `reports`, which [`Entry::submit`] handed back: its item's name
    /// and hashes, its auxiliaries, and [`crate::report::KernelView::depends_on`], before any closure.
    /// `None` where the kernel holds no item for the declaration itself. The item is found by the
    /// declaring name and its place, and of two admitted declarations of one name at one place the later
    /// one's answers: give them a place each. Elaborated or installed from a record, it is the same.
    pub fn kernel_views(&self, reports: &[DeclReport]) -> Vec<Option<crate::report::KernelView>> {
        crate::report::kernel_views_of(
            &self.admit.globals,
            &self.admit.table,
            self.admit.file,
            reports,
        )
    }

    /// Every item that the kernel holds so far, each with the items that it mentions directly
    /// ([`crate::items::KernelItems`]).
    pub fn kernel(&self) -> crate::items::KernelItems<'_> {
        crate::items::KernelItems::of(&self.admit.globals)
    }

    /// The row of an id, if it is one. What a front end BUILDS may rest on its `name` and its `kind`, which a cached file of the module is
    /// held to, and not on its `site`, which moves with a comment line in the declaring module and which the cache does not hold. All of
    /// it may go into the words of a refusal.
    pub fn global(&self, g: crate::ast::GlobalId) -> Option<&GlobalEntry> {
        self.looks().whole_row(g)
    }

    /// Whether the declaration of the row `g` was admitted: not if it was refused or skipped, in this run or in a lower step of the build. Under
    /// [`super::CheckOptions::allow_holes`] one that stands by its signature counts as admitted. It counts as a look at the row.
    ///
    /// # Panics
    /// If it was submitted ahead and is not settled yet ([`crate::plugin::Filling::submit_ahead`]).
    pub fn is_admitted(&self, g: crate::ast::GlobalId) -> bool {
        assert!(
            !self.admit.is_promised(g),
            "is_admitted: the declaration was submitted ahead; call settle first"
        );
        self.global(g).is_some()
            && self.admit.table.whether_it_waits_or_not(g).kernel
                != crate::elab::KernelRef::Unadmitted
    }

    /// The leading arguments of the row `g`, up to the last implicit one: the binder of each implicit one, `None` for each explicit one. `None` if `g` is no row.
    /// A row under `module _` blocks begins with their parameters, as a use outside the blocks takes them. A constructor's arguments are its fields.
    /// A record field's are those of the field's own type. It counts as a look at the row.
    pub fn implicit_arguments(&self, g: crate::ast::GlobalId) -> Option<&[Option<ImplicitBinder>]> {
        let a_field = matches!(self.global(g)?.kind, GlobalKind::Field { .. });
        let mut all = &self.admit.table.whether_it_waits_or_not(g).telescope[..];
        if a_field {
            // (behind the record's parameters, which are all implicit there, and the record)
            all = all.splitn(2, Option::is_none).nth(1).unwrap_or_default();
        }
        Some(
            &all[..all
                .iter()
                .rposition(Option::is_some)
                .map_or(0, |last| last + 1)],
        )
    }

    /// The names of the level parameters of the row `g`, in order: those of its `module` line and blocks first; of a constructor, its type's. `None` if `g` is no row. It counts as a look at the row.
    pub fn level_names(&self, g: crate::ast::GlobalId) -> Option<&[String]> {
        self.global(g)?;
        Some(&self.admit.table.whether_it_waits_or_not(g).level_names)
    }

    /// How many levels a name of the row `g` can pass ([`crate::build::Group::global_at`]): those of the `module` line under which it was declared, or 0. It counts as a look at the row.
    pub fn levels_taken(&self, g: crate::ast::GlobalId) -> u32 {
        let blocks = |_| &self.admit.table.whether_it_waits_or_not(g).module.blocks;
        let first = self.global(g).map(blocks).and_then(|all| all.first());
        (first.filter(|it| it.0.module == crate::scope::ModuleId::OF_THE_LINE)).map_or(0, |it| it.1)
    }

    /// Whether the row `g` is marked `instance`, or is a set of instances. It counts as a look at the row.
    pub fn is_an_instance(&self, g: crate::ast::GlobalId) -> bool {
        self.global(g).is_some() && self.admit.table.whether_it_waits_or_not(g).instance
    }

    /// The scope checker's table as a front end reads it: each look leaves a mark, of which the module's cached file holds a read.
    fn looks(&self) -> crate::scope::Looks<'_> {
        crate::scope::Looks::new(&self.scope_globals, &self.admit.looked_at)
    }

    /// antt as the GUEST of the front end's text: the antt term written at `at`, a range of
    /// `names`' text, lexed, parsed and scoped by antt's own rules in `scope`, as a node of `g`. The
    /// mirror of [`crate::plugin::Plugin::build`]: a text, a place, a scope; a node. The host finds
    /// where the term ends ([`crate::plugin::body_end`]).
    ///
    /// Each use of imported syntax in the term calls its plug-in's `build`, which gets `g` as its
    /// group. HOISTING: `build` returns a use of a variable that it generates
    /// ([`crate::plugin::Scope::generated`], [`crate::build::Group::local`]) and leaves the variable with
    /// the group ([`crate::build::Group::hoist`]). The host takes those variables afterward
    /// ([`crate::build::Group::hoisted`]) and binds them around the node; the builder takes a use before
    /// its binder.
    ///
    /// The term's name tokens are added to `names`. antt's parser and scope checker probe the stack
    /// themselves, and a text nested too deep for the stack is an `Err`. The builder's bounds hold beside
    /// that, for what antt and a plug-in build in `g` as for what the front end builds there. A term that
    /// antt builds past the bound on nesting comes back `Ok`, and `g` then holds a
    /// [`crate::build::MisuseKind::TooDeep`], which its closer returns. In a group that held no misuse
    /// when antt was called, a misuse that is made while a plug-in builds a use of its syntax, a `TooDeep`
    /// included, is an `Err` instead and does not stay on `g`. In a group that held one, that one stays,
    /// and antt may answer `Ok`. antt does not yet count every kind of node that it makes (`build.rs`,
    /// "the scope checker's doors").
    /// After an `Err` the group can be gone on with. It holds nodes that nothing mentions, and whatever a
    /// plug-in gave it for the declaration before the refusal, which is not a plug-in's to do
    /// ([`crate::plugin::Scope::group`]). There is one exception: if a plug-in left another group in the
    /// place of `g`, that group holds a misuse ([`crate::build::MisuseKind::LeftByPlugin`], or one that
    /// it held before) and no closer takes it.
    /// A group that a builder of another entry made is refused, and nothing is written into it.
    ///
    /// NOTES. What antt's scope checker notes of how it read a word of the term ([`crate::scope::PatternRead`]: that `?12` is a blank and no
    /// hole, say) is kept with `g`, and [`Entry::submit`] tells it in the report of the group that `g` becomes or goes into.
    ///
    /// An unwinding that leaves this call (a plug-in's panic, say) leaves `g` hollow and `names` half
    /// grown: neither of them, nor the entry, is to be used again.
    ///
    /// A scope that lends a variable of another table does not compile:
    /// ```compile_fail,E0521
    /// # use antt_elab::{build::Var, names::{NameTable, branded}, span::Span};
    /// # use antt_elab::session::{CheckOptions, NoModules, entry::{Entry, GuestScope}};
    /// # let x_name = antt_elab::names::Name::atom("x").unwrap();
    /// # let at = Span::new(0, 1);
    /// branded(|a| branded(|b| {
    ///     let (mut own, mut other) = (NameTable::new("x", a), NameTable::new("x", b));
    ///     let mut entry = Entry::open("M", &[], &mut NoModules, CheckOptions::on(antt_terms::StackBudget::UNLIMITED)).unwrap();
    ///     let mut g = entry.builder().group(&[], &[]);
    ///     let lent = Var::named(&mut other, &x_name, at).unwrap();
    ///     let scope = GuestScope { locals: vec![(x_name.clone(), lent)], ..GuestScope::default() };
    ///     entry.term(&mut own, &mut g, at, &scope);
    /// }));
    /// ```
    /// With a variable of the table that comes with the term it does:
    /// ```no_run
    /// # use antt_elab::{build::Var, names::{NameTable, branded}, span::Span};
    /// # use antt_elab::session::{CheckOptions, NoModules, entry::{Entry, GuestScope}};
    /// # let x_name = antt_elab::names::Name::atom("x").unwrap();
    /// # let at = Span::new(0, 1);
    /// # branded(|a| branded(|b| {
    /// #     let (mut own, mut other) = (NameTable::new("x", a), NameTable::new("x", b));
    /// #     let mut entry = Entry::open("M", &[], &mut NoModules, CheckOptions::on(antt_terms::StackBudget::UNLIMITED)).unwrap();
    /// #     let mut g = entry.builder().group(&[], &[]);
    /// let lent = Var::named(&mut own, &x_name, at).unwrap();
    /// #     let scope = GuestScope { locals: vec![(x_name.clone(), lent)], ..GuestScope::default() };
    /// #     entry.term(&mut own, &mut g, at, &scope);
    /// # }));
    /// ```
    pub fn term(
        &mut self,
        names: &mut NameTable<'_, 't>,
        g: &mut crate::build::Group<'t>,
        at: Span,
        scope: &GuestScope<'t>,
    ) -> Result<crate::build::Node, crate::plugin::Refusal> {
        if *g.entry() != self.identity {
            self.hears_of_tickets(names.toks());
            return Err(ScopeError::of(
                Span::default(),
                crate::matter::scope::Finding::TermIntoAGroupOfAnotherEntry,
            )
            .into());
        }
        let prim = Arc::clone(&self.prim_exports);
        let from = g.nodes();
        let (n, lent, mut told, noted, walked) =
            self.in_the_scope(names, at, scope, |scoper, e| {
                let (group, n) = scoper.guest_term(e, g.lent());
                g.returned(group);
                g.made(from, crate::ast::Maker::Antt(at));
                // (nothing is said of a term that is refused, and it is no part of the module)
                let n = n?;
                let mut lent = scope.written_behind(&scope.lent_paths(), (scoper, g), &prim);
                let (mut told, used) = scoper.told_of_a_guest();
                told.taken.append(&mut lent.2);
                // (a module's name that begins a refused path is no way to write anything)
                let begins = |q: &str| {
                    (scope.paths.iter()).any(|it| {
                        it.behind.is_none()
                            && matches!(it.means, Lent::Refused(_))
                            && it.names.first().is_some_and(|first| first.canonical() == q)
                    })
                };
                lent.0
                    .extend(used.into_iter().filter(|it| !begins(&it.name)));
                told.qualifiers.retain(|it| !begins(&it.0));
                (told.names).retain(|it| it.0.split_once('.').is_none_or(|it| !begins(it.0)));
                (told.unlisted).retain(|it| !begins(antt_text::show::first_name(&it.text)));
                Ok((n, lent, told, scoper.take_patterns_read(), scoper.walked()))
            })?;
        // (where the scope has nothing under a name of the prelude, the term means the prelude's item, also if the module declares that name)
        #[expect(
            clippy::disallowed_fields,
            reason = "the build's own table: it goes with the build, which every cached file states"
        )]
        let preludes = prim.names.iter().map(|row| &row.spelling);
        #[expect(
            clippy::disallowed_methods,
            reason = "it decides how an own item is written, which Recorder::written lists with its answer"
        )]
        let twice = |name: &&String| {
            self.admit.table.declares_by_now(name)
                && told.says.spellings.binary_search(name).is_err()
        };
        told.taken.extend(preludes.filter(twice).cloned());
        let wraps = self.wants_its_instances(names.toks(), g, (&n, at), scope)?;
        let aside = !wraps && !scope.instances.is_empty();
        g.read_for_a_host((from, at, aside), lent.1, (lent.0, Arc::new(told)));
        g.note(noted);
        self.admit.led_into(walked);
        match wraps {
            true => scope.around(names, g, n, at),
            false => Ok(n),
        }
    }

    /// Whether `term` is to be read under the `let instance`s of [`GuestScope::instances`]. `Err`: it is, and cannot be.
    fn wants_its_instances(
        &self,
        tk: Toks<'_>,
        g: &crate::build::Group<'t>,
        (term, at): (&crate::build::Node, Span),
        scope: &GuestScope<'t>,
    ) -> Result<bool, ScopeError> {
        use crate::ast::{Arg, Head, LamBinder, Tm};
        if (scope.instances.iter()).all(|it| matches!(it.0, Lent::Refused(_))) {
            return Ok(false);
        }
        let (ast, root) = (g.raw_ast_ref(), g.raw_ref(term));
        // (each node with the names that are given to it in `⦃ ⦄`)
        let (mut todo, mut parts) = (vec![(root, Vec::new())], Vec::new());
        let (mut seen, mut left_out, mut calls) = (crate::hash::Set::new(), None, false);
        while let Some((node, mut given)) = todo.pop().filter(|_| left_out.is_none()) {
            let rows = match ast.get(node) {
                _ if !seen.insert(node) => continue,
                Tm::App(f, arg) => {
                    if let Arg::Explicit(a) | Arg::Named(_, a) = arg {
                        todo.push((*a, Vec::new()));
                    }
                    if let Arg::Named(label, _) = arg
                        && label.instance
                    {
                        given.push(tk.text(label.tok));
                    }
                    todo.push((*f, given));
                    continue;
                }
                Tm::Head(head) | Tm::OpApp { op: head, .. } => match head {
                    Head::Global(it, _) | Head::FromOutside(it) => std::slice::from_ref(it),
                    Head::Con(all) => all,
                    // (it takes the parameters of its type)
                    Head::Derived(it) => std::slice::from_ref(&it.sort),
                    _ => &[],
                },
                _ => &[],
            };
            // (a tactic may look up for a set's members, and takes the `let`s as hypotheses)
            calls |= matches!(ast.get(node), Tm::Tactic { .. });
            left_out = rows.iter().find_map(|row| {
                let (binders, mut given) = (self.implicit_arguments(*row)?, given.clone());
                binders.iter().flatten().filter(|x| x.instance).find(|x| {
                    let at = given.iter().position(|it| *it == x.name);
                    at.map(|at| given.swap_remove(at)).is_none()
                })
            });
            ast.children(node, &mut parts);
            todo.extend(parts.drain(..).map(|part| (part, Vec::new())));
        }
        let bare = matches!(ast.get(root), Tm::Head(_)) && !calls;
        if !scope.under_instances_always && (bare || left_out.is_none() && !calls) {
            return Ok(false);
        }
        let begins_so = |bs: &[LamBinder]| matches!(bs, [LamBinder::Implicit { .. }, ..]);
        if ast.binds_an_implicit(root) || matches!(ast.get(root), Tm::Lam(bs, _) if begins_so(bs)) {
            let named = |x: &ImplicitBinder| {
                crate::elab::named_bare_with_no_whole_name(&x.name).of_an_instance(true)
            };
            let left_out = left_out.map(named);
            let calls = calls && !scope.under_instances_always;
            let found =
                crate::matter::scope::Finding::InstancesAroundImplicitBinders { left_out, calls };
            return Err(ScopeError::of(at, found));
        }
        Ok(true)
    }

    /// Of each of `spellings`, whether it means nothing where the term at `at` is read in `scope`: whether a field so spelled of one more record in
    /// [`GuestScope::opened_outermost`] would be in scope there. For a host that makes what it lends only if the term can mean it. The term's own binders play no part
    /// ([`crate::plugin::names_in_term`] has those). What the scope's leaves read is kept as for [`Entry::term`], which refuses the same scopes. The term is parsed, and its names are not looked up.
    pub fn mean_nothing(
        &mut self,
        names: &mut NameTable<'_, 't>,
        at: Span,
        scope: &GuestScope<'t>,
        spellings: &[Name],
    ) -> Result<Vec<bool>, crate::plugin::Refusal> {
        self.in_the_scope(names, at, scope, |scoper, _| {
            Ok(spellings.iter().map(|it| !scoper.spoken_for(it)).collect())
        })
    }

    /// [`Self::read_in_the_scope`]. The host may drop a refusal, so one that another run need not repeat costs the module its file ([`crate::plugin::Refusal::sticks`]).
    fn in_the_scope<R>(
        &mut self,
        names: &mut NameTable<'_, 't>,
        at: Span,
        scope: &GuestScope<'t>,
        then: impl FnOnce(
            &mut crate::scope::Scoper<'_, 't>,
            crate::cst::ExprId,
        ) -> Result<R, crate::plugin::Refusal>,
    ) -> Result<R, crate::plugin::Refusal> {
        let read = self.read_in_the_scope(names, at, scope, then);
        match read.as_ref().err().filter(|it| it.sticks()) {
            Some(it) if it.kind == crate::scope::ScopeErrorKind::ResourceLimit => {
                self.admit.feels(crate::elab::error::Limit::Stack)
            }
            Some(_) => {
                let why = "antt met a bug of its own while it read a term";
                self.admit.reads_missing.get_or_insert(why.into());
            }
            None => {}
        }
        read
    }

    /// Parses the term at `at`, and hands it to `then` with a scope checker that has taken in `scope`.
    fn read_in_the_scope<R>(
        &mut self,
        names: &mut NameTable<'_, 't>,
        at: Span,
        scope: &GuestScope<'t>,
        then: impl FnOnce(
            &mut crate::scope::Scoper<'_, 't>,
            crate::cst::ExprId,
        ) -> Result<R, crate::plugin::Refusal>,
    ) -> Result<R, crate::plugin::Refusal> {
        use crate::plugin::Refusal;
        self.open_what_is_shut(None);
        let src = names.source();
        self.hears_of_tickets(names.toks());
        if !names.holds(at) {
            let found = crate::matter::scope::Finding::NoPlaceToReadATerm {
                start: at.start,
                end: at.end,
                of_a_module_that_is_built: true,
            };
            return Err(ScopeError::of(Span::default(), found).into());
        }
        let syntax = scope.syntax();
        let (stream, lines) = names.tokens_and_lines();
        let guests = crate::token::Guests::new(&self.plugins, self.stack);
        let parsed = || -> Result<_, Refusal> {
            let toks = crate::token::lex_stretch(src, at, &syntax, lines, guests)?;
            let toks = crate::layout::layout_term(src, toks)?;
            let parsed = crate::parse::parse_term(src, &toks, stream.end(), self.stack)?;
            Ok((toks, parsed))
        };
        // (A refusal may rest on a plug-in's word on where a use of its syntax ends. The leaves that hold this module to the exporter's table are read later, so every import's table counts.)
        let (toks, (tree, e)) = parsed().inspect_err(|_| {
            let tables = self.imports.iter().filter(|_| !syntax.is_empty());
            (tables.filter_map(|(_, found)| found.as_ref().ok()))
                .for_each(|table| _ = self.asked.all_of(table));
        })?;
        // (a term inside a body is lexed with the same syntax in force: `Scoper::syntax_term`)
        stream.syntax = syntax;
        stream.grow(toks);
        let mut available = crate::scope::LoadedModules::default();
        available.insert(
            super::PRIM_MODULE_NAME.to_string(),
            Ok(Arc::clone(&self.prim_exports)),
        );
        available.extend(self.named_with_no_line.iter().cloned());
        for (line, found) in &self.imports[..self.imports.len() - self.at_rows] {
            available.insert(line.module.clone(), found.clone());
        }
        // (A module that a plug-in fills lends its own syntax to the terms of its own text: a leaf may
        // name the module itself, and finds there its syntax and what it exports so far. A use of
        // the syntax may cite what it may cite in an importer's text: that, and what the module's
        // stated imports declare)
        if !self.own_syntax.is_empty() {
            let stated = (self.imports.iter()).filter_map(|(line, found)| {
                Some((line.module.clone(), Arc::clone(found.as_ref().ok()?)))
            });
            available.insert(
                self.module.clone(),
                Ok(Arc::new(ModuleExports {
                    syntax: self.own_syntax.clone(),
                    reach: crate::scope::Reach::new(stated.collect()),
                    ..self.exports()
                })),
            );
        }
        // (of one module the name below says all)
        let begun = match self.begun.len() {
            0 | 1 => Vec::new(),
            _ => (self.begun_from.iter().copied())
                .zip(self.begun.iter().cloned())
                .collect(),
        };
        let (table, globals) = (&self.admit.table, &self.admit.globals);
        let held_as = |g| super::admit::held_as(table, globals, g);
        let mut scoper = crate::scope::Scoper::new(
            src,
            stream,
            &tree,
            self.admit.file,
            &mut self.scope_globals,
            self.stack,
        )
        .with_loaded(Arc::new(available))
        .with_plugins(self.plugins.clone())
        .with_lines(lines)
        .named(self.begun.last().unwrap_or(&self.module))
        .with_modules_begun(begun)
        .with_mounts(self.admit.table.home.mounts.clone());
        scoper.lent_levels = &scope.levels;
        scoper.held_as = Some(&held_as);
        let not_open = [&scope.tactics_not_lent[..], &scope.tactics_refused].concat();
        super::import_prelude_but(&mut scoper, &self.prim_exports, &not_open);
        #[expect(
            clippy::disallowed_methods,
            reason = "the build's own table: it goes with the build, which every cached file states"
        )]
        let rows = |it: &Name| self.prim_exports.named(it.canonical());
        let refused = scope.tactics_refused.iter().flat_map(rows);
        scoper.tactics_refused = refused.map(|it| it.global).collect();
        let imported = scope.uses.iter().try_for_each(|u| {
            let noting = |path: &str| scoper.by_the_mounts(path);
            let u = u.by_names(&self.admit.table.home.mounts, noting, &self.module)?;
            scoper.guest_use(&u, at).map_err(Refusal::from)
        });
        let n = imported.and_then(|()| {
            // (first: a global or a field under a refused name is the host's error)
            for it in scope.lent_paths() {
                scoper.guest_path((it.behind, &it.names), (it.means, it.fields), at)?;
            }
            for i in &scope.globals {
                scoper.guest_global(i, at)?;
            }
            for (name, var) in &scope.locals {
                scoper.guest_local(name, *var, at)?;
            }
            for (key, var) in &scope.handed {
                scoper.guest_handed(key, *var, at)?;
            }
            for (opens, outermost) in [(&scope.opened, false), (&scope.opened_outermost, true)] {
                // (what yields is found before any of them is bound)
                let free = |item: &&GuestItem| !outermost || !scoper.is_spoken_for(item);
                let opens: Vec<GuestOpen> = (opens.iter())
                    .map(|open| GuestOpen {
                        using: open.using.iter().filter(free).cloned().collect(),
                        ..*open
                    })
                    .collect();
                for open in &opens {
                    let place = if open.at.holds_in(src) { open.at } else { at };
                    if !self.opens.contains(&(open.record, open.value)) {
                        return Err(ScopeError::of(
                            place,
                            crate::matter::scope::Finding::ScopeOpensWhatNoOpenHasShown,
                        )
                        .into());
                    }
                    scoper.guest_open(open, place, at)?;
                }
            }
            then(&mut scoper, e)
        });
        self.admit.asked_outside.extend(scoper.asked_outside());
        // (what was looked at on the way is no group's read, whether or not the term uses it, and whether or not it was refused)
        self.admit.looked_at.absorb(scoper.looked_at());
        let asked = scoper.asked();
        // (A line has brought in the module's own syntax. A use of it hands the plug-in the tables of the stated imports, as what the
        // module reaches, and the session holds no module to its own table.)
        if (asked.get(&self.module)).is_some_and(|views| views.iter().any(|view| view.walked)) {
            for table in self
                .imports
                .iter()
                .filter_map(|(_, found)| found.as_ref().ok())
            {
                self.asked.all_of(table);
            }
            // (and its own table, whose rows for modules hold those modules' tables. What they lack counts when the plug-in takes a table: `Scope::exports`)
            for row in &self.header.modules {
                self.asked.all_of(&row.table);
            }
        }
        self.asked.absorb(asked);
        drop(scoper);
        // (whatever came of it: the table's owner goes on to mint names of its own)
        names.tokens_mut().settle();
        n
    }

    /// Read the `use` lines `uses` of the module, which its plug-in gave as data, and take the rows that they make into the module's
    /// table. antt's own scope checker reads them, as the header of a text that has nothing else: so the rules, the words, the rows
    /// and their order are a text's. What it asked of other modules' tables, what it looked at and where the names led are kept as
    /// for a term ([`Entry::term`]). The modules that the lines' paths led to join the imports that are stated for the module.
    /// So do those that `reads` lead to, the leaves that are stated for the module's terms; each of these is read once, and brings nothing
    /// ([`Self::the_stated_leaves_are_read`]).
    /// `Err`: the first line that is refused, and the module for want of which it is, if that is why
    /// ([`crate::scope::Scoper::waits_on`]).
    fn bring(
        &mut self,
        uses: &[UseLine],
        reads: &[GuestUse],
        available: &Arc<crate::scope::LoadedModules>,
        told: ForTheHeader,
    ) -> Result<(), (crate::plugin::Refusal, Option<String>)> {
        let given_children: Vec<String> =
            (told.given_children.iter().map(|c| c.name.clone())).collect();
        self.header.children = (given_children.iter().map(|c| Unmarked::of(c).kept())).collect();
        if let Some(kept) = &mut self.printing {
            kept.told = Some(crate::print::Told {
                available: Arc::clone(available),
                private_links: told.private_links.clone(),
                homes: Arc::clone(&told.homes),
                mod_lines: told.mod_lines.clone(),
            });
        }
        if UseLine::one_has_two_dots(uses) {
            let amiss = |(_, it): &(usize, crate::ast::Passes)| !it.begins_below(0);
            if let Some(u) = uses.iter().find(|u| u.applied.iter().any(amiss)) {
                let why = "a line of this module is stated as `use a.b ..`, so no line may name a level parameter (a bug in the plug-in)";
                return Err((crate::plugin::Refusal::new(u.at, why.to_string()), None));
            }
        }
        let (toks, tree) = crate::parse_file("", self.stack).map_err(|e| (e.into(), None))?;
        let file = self.admit.file;
        let mut scoper =
            crate::scope::Scoper::new("", &toks, &tree, file, &mut self.scope_globals, self.stack)
                .with_loaded(Arc::clone(available))
                .with_private_links(told.private_links)
                .with_given_children(given_children)
                .with_homes(told.homes)
                .with_mod_lines_for_the_leaves(told.mod_lines.clone())
                .with_mounts(self.admit.table.home.mounts.clone())
                .with_plugins(self.plugins.clone())
                .named(&self.module);
        super::import_prelude(&mut scoper, &self.prim_exports);
        let mounts = &self.admit.table.home.mounts;
        let reads = &(reads.iter())
            .map(|u| u.by_names(mounts, |path| scoper.by_the_mounts(path), &self.module))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|refused| (refused, None))?;
        self.admit.asked_outside.extend(scoper.asked_outside());
        let mut by_line = Vec::new();
        let read = (uses.iter()).try_for_each(|u| scoper.use_line(u).map(|b| by_line.push(b)));
        self.header.by_line = by_line;
        // (so that what antt shows of the module writes an item as a text with this header would)
        let read = read.and_then(|()| scoper.the_stated_lines_are_read(&mut self.admit));
        let read = read.map_err(|e| (e.into(), scoper.waits_on().map(str::to_string)));
        self.asked.absorb(scoper.asked());
        self.admit.led_into(scoper.walked());
        fn beginnings(path: &str) -> impl Iterator<Item = &str> {
            std::iter::successors(Some(path), |b| Some(b.rsplit_once('.')?.0))
        }
        let mut had: crate::hash::TextSet<String> =
            (self.imports.iter().map(|(line, _)| line.module.clone())).collect();
        // (where the first line stands whose path begins so)
        let begun_at: crate::hash::TextMap<&str, Span> = (uses.iter().rev())
            .flat_map(|u| beginnings(&u.path).map(|b| (b, u.at)))
            .collect();
        for (module, table) in scoper.taken_from() {
            let module = module.characters();
            if had.insert(module.to_string()) {
                let line = ImportLine {
                    module: module.to_string(),
                    at: begun_at.get(module).copied().unwrap_or_default(),
                };
                self.imports.push((line, Ok(Arc::clone(table))));
            }
        }
        // What is stated for the terms: the longest beginning of each leaf's path that the loader made available, found or refused, as [`crate::scope::Scoper::words_of_a_leaf`] takes
        // it when a term comes with the leaf. No table is asked anything here.
        // (Of the lines too: a leaf may come with a term unstated, and go the way that a line went.)
        let of_lines = (uses.iter()).map(|u| (u.path.clone(), u.form == Some(LeafForm::Item)));
        let of_reads =
            (reads.iter()).map(|u| (u.whole(), matches!(u.brings, GuestBrings::Item { .. })));
        for (whole, an_item) in of_lines.chain(of_reads) {
            let whole = antt_text::atoms::canonical(&whole);
            // (and, of a path that goes through rows, the modules that have the rows)
            for (module, found) in beginnings(&whole).filter_map(|b| Some((b, available.get(b)?))) {
                if had.insert(module.to_string()) {
                    let joins = (ImportLine::new(module, Span::default()), found.clone());
                    self.imports.push(joins);
                }
                // (an item may be spelled like a child of its module)
                let past_it = an_item && module.len() == whole.len();
                if !past_it && found.as_ref().is_ok_and(|table| table.module == module) {
                    break;
                }
            }
        }
        // (after the table is made: making it may look at rows)
        let table = scoper.module_exports(self.module.clone());
        self.header.levels_of_another = scoper.levels_of_another();
        self.admit.looked_at.absorb(scoper.looked_at());
        drop(scoper);
        #[expect(
            clippy::disallowed_fields,
            reason = "the module's own table, in the making"
        )]
        let (names, modules) = (table.names.to_vec(), table.modules.to_vec());
        (self.header.names, self.header.modules) = (names, modules);
        read.and_then(|()| self.the_stated_leaves_are_read(reads, told.mod_lines))
    }

    /// Each leaf that is stated for the module's terms is read once, by itself, as it is read when a term comes with it ([`Entry::term`]). So a leaf with which no term comes is refused
    /// too: a module that is not there, a name that its module lacks, something private. It brings nothing into any scope. (What two leaves do to one another is seen only where a term
    /// comes with both: which leaves stand together is not stated. Nor is a leaf read here that leads into the module itself, where the module lends syntax.) What the reading asked of other modules' tables and what it looked at are kept, so that the module's checked file is held to them. Where
    /// the names led is not: that serves the warnings of a text's reader, and a filled module has none. The module of a row at which a leaf ends joins the imports ([`Entry::at_rows`]). `Err`: as [`Self::bring`]'s.
    fn the_stated_leaves_are_read(
        &mut self,
        reads: &[GuestUse],
        mod_lines: Option<Arc<super::tree::ModLines>>,
    ) -> Result<(), (crate::plugin::Refusal, Option<String>)> {
        if reads.is_empty() {
            return Ok(());
        }
        let (toks, tree) = crate::parse_file("", self.stack).map_err(|e| (e.into(), None))?;
        let mut available = crate::scope::LoadedModules::default();
        available.insert(
            super::PRIM_MODULE_NAME.to_string(),
            Ok(Arc::clone(&self.prim_exports)),
        );
        for (line, found) in self.imports.iter() {
            available.insert(line.module.clone(), found.clone());
        }
        let available = Arc::new(available);
        let mut read: crate::hash::TextMap<String, Vec<&GuestUse>> = Default::default();
        for u in reads {
            let whole = u.whole();
            let same =
                |s: &&GuestUse| (&s.path, &s.brings, s.rooted) == (&u.path, &u.brings, u.rooted);
            let alike = read.entry(whole.clone()).or_default();
            if alike.iter().any(same) {
                continue;
            }
            alike.push(u);
            // (A module that lends syntax lends it to its own terms too, and a leaf may name the module itself for that, or for what an earlier group declares ([`Entry::term`]). Such a leaf is
            // read only with a term: what the module has is known as it is filled. Of any other module a leaf that leads into itself is refused, here as with a term.)
            let plain = antt_text::atoms::canonical(&whole);
            let mut beginnings =
                std::iter::successors(Some(&*plain), |b| Some(b.rsplit_once('.')?.0));
            let into_itself =
                beginnings.find(|b| available.get(*b).is_some()) == Some(self.module.as_str());
            if into_itself && !self.own_syntax.is_empty() {
                continue;
            }
            let file = self.admit.file;
            let mut scoper = crate::scope::Scoper::new(
                "",
                &toks,
                &tree,
                file,
                &mut self.scope_globals,
                self.stack,
            )
            .with_loaded(Arc::clone(&available))
            .with_plugins(self.plugins.clone())
            .with_mod_lines_for_the_leaves(mod_lines.clone())
            .with_mounts(self.admit.table.home.mounts.clone())
            .named(&self.module);
            super::import_prelude(&mut scoper, &self.prim_exports);
            scoper.brings_nothing = true;
            let read = scoper.guest_use(u, Span::default()).map_err(|e| {
                (
                    crate::plugin::Refusal::from(e),
                    scoper.waits_on().map(str::to_string),
                )
            });
            self.admit.looked_at.absorb(scoper.looked_at());
            self.asked.absorb(scoper.asked());
            let at_a_row = match &u.brings {
                GuestBrings::Module { rename } if available.get(&*plain).is_none() => {
                    let name = rename.as_ref().or(u.path.last()).map(Name::canonical);
                    name.and_then(|name| scoper.module_brought_as(name))
                }
                _ => None,
            };
            drop(scoper);
            read?;
            if let Some(table) = at_a_row {
                let joins = (ImportLine::new(&*plain, Span::default()), Ok(table));
                self.imports.push(joins);
                self.at_rows += 1;
            }
        }
        Ok(())
    }

    /// For a test that builds or drives groups through an entry of its own: from here on the entry keeps what is submitted, to print it, as one
    /// that [`super::print_modules`] has filled does.
    #[cfg(test)]
    pub(crate) fn prints(&mut self) {
        self.printing = Some(Default::default());
    }

    /// For a test: the entry records the type at each node and name from here on, as an editor's session does of the file that it is
    /// asked about ([`super::CheckOptions::record_info`], which [`Entry::open`] takes out of its options).
    #[cfg(test)]
    pub(crate) fn records(&mut self) {
        self.admit.note_types = true;
    }

    /// What was recorded so far in an entry that [`Entry::records`].
    #[cfg(test)]
    pub(crate) fn recorded(&mut self) -> Vec<crate::elab::Info> {
        std::mem::take(&mut self.admit.info)
    }

    /// The print of an entry that [`Entry::prints`].
    #[cfg(test)]
    pub(crate) fn printed(&mut self) -> crate::print::Printed {
        let mut print = self
            .print_what_was_kept()
            .expect("the test asked for a print");
        // (as [`super::print_modules`] does when its session is over)
        let (globals, table) = (&self.admit.globals, &self.admit.table);
        let own = [(self.admit.file, self.module.as_str())];
        crate::print::Items::new(globals, table, own.into_iter(), self.stack, None)
            .lay_over(&mut print, &self.admit.info);
        print
    }

    /// Each declaration so far by its name, with what the kernel holds for it ([`Entry::kernel_views`]).
    #[cfg(test)]
    pub(crate) fn held_so_far(&self) -> Vec<(String, Option<crate::report::KernelView>)> {
        let names = self.admit.decls.iter().map(|d| d.name.clone());
        names.zip(self.kernel_views(&self.admit.decls)).collect()
    }

    /// What [`fill`] does with a built module's header, for a test that drives a text's declarations through an entry: the `use` lines
    /// are read, and the header is kept for the print.
    #[cfg(test)]
    pub(crate) fn headed(
        &mut self,
        children: Vec<super::Child>,
        uses: &[UseLine],
        available: &Arc<crate::scope::LoadedModules>,
    ) -> Result<(), crate::plugin::Refusal> {
        let told = ForTheHeader {
            private_links: Vec::new(),
            given_children: children.clone(),
            leading_nowhere: Vec::new(),
            homes: Default::default(),
            mod_lines: None,
            shut: Default::default(),
        };
        let read = self
            .bring(uses, &[], available, told)
            .map_err(|(refusal, _)| refusal);
        if let Some(kept) = &mut self.printing {
            kept.headed(&children, uses);
        }
        read
    }

    /// What the print asks about the row `g` ([`crate::print::Row`]).
    #[expect(
        clippy::disallowed_methods,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn row_for_the_print(
        admit: &Elaborating,
        scope_globals: &GlobalTable,
        g: crate::ast::GlobalId,
    ) -> crate::print::Row {
        use crate::elab::in_its_block;
        // (its names: a row that waits for its kernel item has them)
        let row = admit.table.whether_it_waits_or_not(g);
        let whole = admit.whole_name(g);
        // (what the kernel holds no name for: as it would have named it)
        let whole =
            whole.unwrap_or_else(|| format!("{}{}", row.home.as_deref().unwrap_or(""), row.name));
        crate::print::Row {
            own: (whole.ends_with(&row.name))
                .then(|| (whole.len() - in_its_block(&row.name, row.kind).len()) as u32),
            whole: whole.into(),
            kind: scope_globals.get(g).kind,
            pattern: row.pattern,
        }
    }

    /// The fixity that a record's body declares for the field of the row `field`.
    #[expect(
        clippy::disallowed_methods,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn fixity_for_the_print(
        scope_globals: &GlobalTable,
        field: crate::ast::GlobalId,
    ) -> Option<crate::ast::Fixity> {
        match scope_globals.get(field).kind {
            GlobalKind::Field { fixity, .. } => fixity,
            _ => None,
        }
    }

    /// The names of the constructors of the data type of the row `sort`.
    #[expect(clippy::disallowed_methods, reason = "as above")]
    fn constructors_of(table: &GlobalTable, sort: crate::ast::GlobalId) -> Vec<String> {
        let its = (table.all()).filter(|(_, e)| e.kind == GlobalKind::Con { sort });
        its.map(|(_, e)| e.name.to_string()).collect()
    }

    /// A comment on the group that is submitted next, for whoever reads the module's print ([`super::print_modules`]): each line of `words` stands there as a `--` line, right
    /// above the group, in the group's own `module _` blocks. Words of several calls stand in the calls' order. If the print leaves the group out, they stand above the line that says
    /// so; if no group follows, at the print's end. Nothing else in antt has them: no verdict, report, cache key or cached file. A check, which prints nothing, drops them.
    ///
    /// `Err`, and nothing is kept: `words` hold a character that no text of antt's may hold, in a comment either ([`antt_text::lexer::is_forbidden`]), so that no print with them
    /// could be read. A check answers the same.
    pub fn comment(&mut self, words: &str) -> Result<(), crate::plugin::Refusal> {
        if let Some(why) = words.chars().find_map(antt_text::lexer::forbidden) {
            let found = crate::matter::scope::Finding::CommentThatNoPrintCouldHold {
                why: crate::token::said_by_antt_text(&why),
            };
            return Err(ScopeError::of(Span::default(), found).into());
        }
        if let Some(kept) = &mut self.printing {
            kept.says(words);
        }
        Ok(())
    }

    /// Keeps `group`, which has passed the session's check, for the module's print, whatever its verdict. `refused`: those of its declarations that were rejected or skipped.
    fn print(
        &mut self,
        tk: Toks<'_>,
        group: &Scoped,
        minted: &[(crate::token::TokIx, crate::ast::GlobalId)],
        refused: Vec<String>,
    ) {
        // (a `mutual` block of none declares nothing, and `mutual` with nothing under it is no text)
        if matches!(&group.kind, crate::scope::ScopedKind::Mutual(members) if members.is_empty()) {
            return;
        }
        if let Some(kept) = &mut self.printing {
            let minted = (minted, self.admit.fields_opened.clone());
            kept.group(tk, group, minted, super::group_name(tk, group), refused);
        }
    }

    /// Has `print` add to the module's print what the session calls `declaration`. The print is a display: if a check of antt's own
    /// fails in it, that is added to `caught`, a line of the print says what is left out, and no verdict moves.
    fn printing(
        printing: &mut crate::print::Printing,
        caught: &mut Vec<crate::report::Caught>,
        declaration: &str,
        print: impl FnOnce(&mut crate::print::Printing),
    ) {
        let printed = std::panic::AssertUnwindSafe(|| print(printing));
        let Err(payload) = std::panic::catch_unwind(printed) else {
            return;
        };
        let what =
            super::bug_sentence(payload).unwrap_or_else(|limit| std::panic::resume_unwind(limit));
        let why = "antt's printer stopped; the report lists that among what was caught";
        printing.left_out(&format!("`{}`", crate::names::shown(declaration)), why);
        caught.push(crate::report::Caught {
            declaration: declaration.to_string(),
            during: crate::report::CaughtDuring::PrintingWhatWasBuilt,
            what,
        });
    }

    /// Notes for the print that a group which the session did not take is left out of it: by the first of the names that were entered
    /// for it, which later groups may cite. `under`: the `module _` blocks that it stands in, if they are known.
    fn print_leaves_out(
        &mut self,
        tk: Toks<'_>,
        minted: &[(crate::token::TokIx, crate::ast::GlobalId)],
        why: &'static str,
        under: Option<Vec<crate::scope::ModuleId>>,
    ) {
        let Some(kept) = &mut self.printing else {
            return;
        };
        let first = minted
            .first()
            .map(|(t, _)| crate::names::shown(tk.text(*t)).to_string());
        kept.left_out(
            first.map_or("a group".to_string(), |name| format!("`{name}`")),
            why,
            under,
        );
    }

    /// The print of the module in hand, from what was kept of it while it was filled; `None` if nothing was to be kept. It is written ([`Entry::write_what_was_kept`]) and
    /// then read by antt's own scope checker ([`Entry::read_otherwise`]). For a group that is read as something other than it was built a line stands
    /// ([`crate::print::How`]), and the whole is written and read again. One that the reader refuses stays, under a line that says
    /// so: whoever reads the print back hears of it anyway, and to leave it out would have the groups that cite it refused in their turn.
    fn print_what_was_kept(&mut self) -> Option<crate::print::Printed> {
        use crate::print::{How, Kind, Listed, OfTheWhole, Part, THE_MODULE};
        let mut kept = self.printing.take()?;
        kept.ends();
        let groups = (kept.parts.iter()).filter(|part| matches!(part, Part::Group { .. }));
        let mut ways: Vec<How> = vec![How::Written; groups.count()];
        self.settle_what_names_pass(&mut kept);
        let mut of_the_whole: Vec<OfTheWhole> = Vec::new();
        // A group that does not read back as it was built may owe that to a name that the print chose. So it is tried once more ([`How::Again`]): what it spelled is struck, and
        // all is written and read again under the next names of the supply. If that does not mend it, what was struck for it is free again, so
        // that nothing is respelled for its sake, and it has a second try, with its operators in prefix form ([`How::Prefix`]); after that it is left out, or written under a line ([`How::LeftOut`], [`How::Refused`]). For each group: what is
        // struck for it; how many tries it has had; and whether a reading has found it as it was built since.
        let mut struck: Vec<Vec<String>> = vec![Vec::new(); ways.len()];
        let (mut tried, mut mended) = (vec![0u8; ways.len()], vec![false; ways.len()]);
        let all_that_is_struck = |struck: &[Vec<String>]| -> crate::hash::TextSet<String> {
            struck.iter().flatten().cloned().collect()
        };
        // (A header that was refused as it was built is refused as it is read, maybe in the loader's words, which are no part of a print. Such a print is the header
        // and the line that says that the module stopped; why is in the module's report.)
        let stopped = (kept.parts.iter()).any(|part| matches!(part, Part::EndsEarly));
        let a_header_alone = stopped && ways.is_empty();
        let wants_a_line = |l: &Listed| !(a_header_alone && l.kind == Kind::Refused);
        let said_of_the_whole = |l: &Listed| match l.kind {
            Kind::NotRead => OfTheWhole::NotRead,
            _ if l.name == THE_MODULE => OfTheWhole::Refused(l.how.clone()),
            _ => OfTheWhole::Still(l.name.clone(), l.how.clone()),
        };
        for _ in 0..crate::print::most_rounds() {
            let all_struck = all_that_is_struck(&struck);
            let how = (&ways[..], &of_the_whole[..], &all_struck);
            let (mut print, caught, held) = self.write_what_was_kept(&kept, how);
            let spelled = print.spelled_by_group();
            let mut print = print.done();
            let listed = self.read_and_put_back(&kept, &held, &print.text);
            // what the next round is to do otherwise: what is left out stays so, what is written under other names too, and each refusal is heard anew
            let stays = |how: &How| match how {
                How::LeftOut => How::LeftOut,
                How::Again => How::Again,
                How::Prefix => How::Prefix,
                _ => How::Written,
            };
            let mut next: Vec<How> = ways.iter().map(stays).collect();
            let mut whole = Vec::new();
            mended.fill(true);
            // (A group that the reading went past is lost for another's sake, so other names of its own would mend nothing: it starts no try. While any group has its try, it
            // waits as it is.)
            let has_its_try = |l: &Listed| {
                !matches!(l.kind, Kind::NotRead | Kind::Lost)
                    && l.nth.is_some_and(|nth| tried[nth] < 2)
            };
            let one_has_its_try = listed.iter().any(has_its_try);
            for l in &listed {
                let (Some(nth), true) = (l.nth, l.kind != Kind::NotRead) else {
                    let said = said_of_the_whole(l);
                    if wants_a_line(l) && !whole.contains(&said) {
                        whole.push(said);
                    }
                    continue;
                };
                mended[nth] = false;
                if l.kind == Kind::Lost && one_has_its_try {
                    continue;
                }
                if tried[nth] == 0 && l.kind != Kind::Lost {
                    tried[nth] = 1;
                    struck[nth] = spelled.get(nth).cloned().unwrap_or_default();
                    next[nth] = How::Again;
                    continue;
                }
                // (other names did not mend it)
                if ways[nth] == How::Again && next[nth] == How::Again {
                    struck[nth].clear();
                    tried[nth] = 2;
                    next[nth] = How::Written;
                    if l.kind != Kind::Lost {
                        next[nth] = How::Prefix;
                        continue;
                    }
                }
                // (nor did the prefix form)
                if ways[nth] == How::Prefix && next[nth] == How::Prefix {
                    next[nth] = How::Written;
                }
                match (&next[nth], l.kind) {
                    // (it has its try in the next round)
                    (How::Again | How::Prefix, _) => {}
                    (_, Kind::SomethingElse) => next[nth] = How::LeftOut,
                    // (the first thing that is said of it)
                    (How::Written, _) => next[nth] = How::Refused(l.how.clone()),
                    _ => {}
                }
            }
            if next == ways && whole == of_the_whole {
                self.admit.caught.borrow_mut().extend(caught);
                print.read_otherwise = listed.into_iter().map(|l| (l.name, l.how)).collect();
                return Some(print);
            }
            (ways, of_the_whole) = (next, whole);
        }
        // The rounds are up. What the last reading asked for is done, and the outcome is read once more. What is still read otherwise, and has no line that says
        // so, gets one at the end: no `--` line moves a reading, so the list holds of the text with those lines.
        // (A group whose try no reading has borne out is written as it was at first, and what was struck for it is free again.)
        for (nth, how) in ways.iter_mut().enumerate() {
            if matches!(how, How::Again | How::Prefix) && !mended[nth] {
                (*how, struck[nth]) = (How::Written, Vec::new());
            }
        }
        let all_struck = all_that_is_struck(&struck);
        let how = (&ways[..], &of_the_whole[..], &all_struck);
        let (print, _, held) = self.write_what_was_kept(&kept, how);
        let listed = self.read_and_put_back(&kept, &held, &print.done().text);
        for l in &listed {
            let above = |nth: usize| ways[nth] == How::Refused(l.how.clone());
            let said = said_of_the_whole(l);
            if wants_a_line(l) && !l.nth.is_some_and(above) && !of_the_whole.contains(&said) {
                of_the_whole.push(said);
            }
        }
        let how = (&ways[..], &of_the_whole[..], &all_struck);
        let (print, caught, _) = self.write_what_was_kept(&kept, how);
        self.admit.caught.borrow_mut().extend(caught);
        let mut print = print.done();
        print.read_otherwise = listed.into_iter().map(|l| (l.name, l.how)).collect();
        Some(print)
    }

    /// [`Entry::read_otherwise`], with the table's rows as they were afterward. The reading is part of a display: if a check of antt's own fails in it, that is added to what
    /// was caught, the list says that the reading stopped, and no verdict moves.
    fn read_and_put_back(
        &mut self,
        kept: &crate::print::Kept,
        held: &[crate::print::Held],
        text: &str,
    ) -> Vec<crate::print::Listed> {
        use crate::print::{Kind, Listed, THE_MODULE};
        let rows = self.scope_globals.len();
        let read = std::panic::AssertUnwindSafe(|| self.read_otherwise(kept, held, text));
        let read = std::panic::catch_unwind(read);
        self.scope_globals.rewind(rows);
        read.unwrap_or_else(|payload| {
            let what = super::bug_sentence(payload)
                .unwrap_or_else(|limit| std::panic::resume_unwind(limit));
            let caught = crate::report::Caught {
                declaration: THE_MODULE.to_string(),
                during: crate::report::CaughtDuring::PrintingWhatWasBuilt,
                what,
            };
            // (each round reads anew, and stops at the same place)
            let mut all = self.admit.caught.borrow_mut();
            if !all.contains(&caught) {
                all.push(caught);
            }
            let how =
                "antt's reading of the print stopped; the report lists that among what was caught";
            vec![Listed {
                nth: None,
                name: THE_MODULE.to_string(),
                how: how.to_string(),
                kind: Kind::NotRead,
            }]
        })
    }

    /// Settles how names that pass levels or terms are written ([`crate::print::Applied`]): by the stated lines, by the lines that give terms, by lines of the print's own where that is wanted and
    /// a stated import yields what they pass, and else with the levels written out.
    #[expect(
        clippy::disallowed_fields,
        clippy::disallowed_methods,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn settle_what_names_pass(&self, kept: &mut crate::print::Kept) {
        use crate::print::{Line, Stands};
        use antt_terms::level::{Level, LevelParam};
        use antt_text::show::ROOT_WORD;
        let row = |g| self.admit.table.whether_it_waits_or_not(g);
        let row_of = |g| Entry::row_for_the_print(&self.admit, &self.scope_globals, g);
        let (line, all) = kept.under_the_line();
        let (levels, terms) = line.unwrap_or_else(|| (self.levels_of_the_line(), false));
        if all && terms {
            let so_named = |g| row(g).name == crate::scope::PARAMETERS;
            kept.applied.parameters = kept.parameters_first(&so_named);
        }
        let takes = kept.applied.parameters.is_some();
        let its_own = self.header.levels_of_another.is_none();
        kept.applied.as_a_line =
            (its_own && all && takes == terms && (terms || levels > 0)).then_some(levels);
        let in_view = |it: &crate::ast::Passes| {
            matches!(it.steps().first(), Some(antt_text::show::Step::Levels(_)))
                && it.begins_below(levels)
                || it.is_same()
        };
        let bounds = self.identity.bounds_of_the_line();
        let joined = |it: &crate::ast::Passes| crate::ast::over_bounds(it, &bounds);
        kept.join_with_the_bounds();
        let mut in_two_lines = Vec::new();
        for (k, leaf) in kept.uses.iter_mut().enumerate() {
            // (not of a line that was refused, or not read)
            let at = leaf
                .applied
                .take()
                .filter(|_| k < self.header.by_line.len());
            let applied = at.as_ref().map(|it| (it.0, joined(&it.1)));
            leaf.applied = applied.filter(|it| in_view(&it.1));
            let in_the_header = |it: &crate::ast::Passes| {
                it.levels().iter().flatten().all(|l| l.params_below(0))
                    || kept.applied.as_a_line.is_some()
            };
            let all = leaf.path.split('.').count();
            let stays =
                |(names, it): &(usize, _)| *names == all && (in_the_header(it) || !leaf.public);
            let goes_on = |(names, it): &(usize, _)| (1..all).contains(names) && in_the_header(it);
            let a_module = matches!(self.header.by_line.get(k), Some((true, _)));
            if a_module && leaf.applied.as_ref().is_some_and(goes_on) {
                in_two_lines.push(k);
            } else if a_module && at.is_some() && !leaf.applied.as_ref().is_some_and(stays) {
                let last = leaf.path.rsplit('.').next().unwrap_or_default();
                let name = leaf.rename.as_ref().map_or(last, Name::canonical);
                kept.applied.written_plain.push(name.to_string());
            }
        }
        if !kept.a_name_passes() && kept.terms_given().is_empty() && in_two_lines.is_empty() {
            return;
        }
        // (in a block a line takes no mark, so such a line is written with no levels)
        let marked =
            |public: bool, unfold: bool| (public || unfold) && kept.applied.as_a_line.is_none();
        let mut ways = Vec::new();
        for it in (self.header.names.iter()).filter(|it| !marked(it.public, it.unfold)) {
            ways.push((
                it.global,
                joined(&it.passes),
                it.spelling.clone(),
                it.fixity,
            ));
        }
        // (A text cannot apply a module and bring one below it in the same line. In a block such a line is written with no levels, so the names behind it pass none.)
        let below = |(k, leaf): &(usize, &UseLine)| {
            let names = leaf.path.split('.').count();
            leaf.form != Some(LeafForm::Item)
                && leaf.applied.as_ref().is_some_and(|it| it.0 < names)
                && !in_two_lines.contains(k)
        };
        let brings = |leaf: &UseLine, name: &str| match &leaf.rename {
            Some(rename) => rename.canonical() == name,
            None => leaf.path.rsplit('.').next() == Some(name),
        };
        let as_stated = |it: &&crate::scope::ModuleRow| {
            !marked(it.public, false)
                && !(kept.uses.iter().enumerate().filter(below))
                    .any(|(_, leaf)| brings(leaf, it.spelling.characters()))
        };
        for it in self.header.modules.iter().filter(as_stated) {
            let rows = it.table.names.chunk_by(|a, b| a.spelling == b.spelling);
            for its in rows.filter(|rows| rows.len() == 1).flatten() {
                let text = format!("{}.{}", it.spelling.characters(), its.spelling);
                ways.push((its.global, joined(&it.table.passes(its)), text, None));
            }
        }
        let mut taken = kept.names_bound(self.stack);
        let free = |text: &str| !taken.contains(antt_text::show::first_name(text));
        ways.retain(|it| in_view(&it.1) && it.1.all_given() && free(&it.2));
        let brought = self.prim_exports.names.iter().chain(&self.header.names);
        taken.extend(brought.map(|it| it.spelling.clone()));
        taken.extend(self.header.modules.iter().map(|it| it.spelling.to_string()));
        taken.extend(self.header.children.iter().map(Unmarked::to_string));
        let parts = taken.sorted().flat_map(|it| crate::elab::parts_of(it));
        taken.extend(Vec::from_iter(parts.map(str::to_string)));
        let imports = &self.imports[..self.imports.len() - self.at_rows];
        let mut lines = Vec::new();
        let mounts = &self.admit.table.home.mounts;
        // (how a path through `module` at `given` begins: a stated name, else the module's path, else a new line's name)
        let name_for =
            |(module, declared): (&str, &str),
             given: crate::ast::Passes,
             (lines, taken): (&mut Vec<Line>, &mut crate::hash::TextSet<String>)| {
                let stated = (self.header.modules.iter().filter(as_stated))
                    .find(|it| it.table.module == declared && joined(&it.table.taken_at) == given);
                if let Some(it) = stated {
                    return it.spelling.to_string();
                }
                if given.is_empty() {
                    let path = mounts.written(module);
                    return match taken.contains(antt_text::show::first_name(&path)) {
                        true => format!("{}{path}", crate::print::BEHIND_PACKAGE),
                        false => path.into_owned(),
                    };
                }
                let applied = Some((module.split('.').count(), given));
                let gives = |it: &&Line| *it.leaf.path == *module && it.leaf.applied == applied;
                if let Some(line) = lines.iter().find(gives) {
                    return line.name().to_string();
                }
                let begins =
                    |it: &str| it == ROOT_WORD || self.heads_a_whole_name(it) || mounts.hide(it);
                let last = module.rsplit('.').next().unwrap_or_default();
                let name = crate::print::first_free(last, &|it| taken.contains(it) || begins(it));
                let rename = (name != last).then(|| Name::of_canonical(&name).ok());
                let leaf = UseLine::new(module, rename.flatten(), false, false, Span::default());
                lines.push(Line {
                    leaf: UseLine { applied, ..leaf }.of_form(LeafForm::Module),
                    stands: Stands::Module(declared.into()),
                    brings: None,
                });
                taken.insert(name.clone());
                name
            };
        for &k in &in_two_lines {
            let leaf = &kept.uses[k];
            let (names, given) = leaf.applied.clone().expect("it is applied");
            let dot = leaf
                .path
                .match_indices('.')
                .nth(names - 1)
                .expect("it goes on");
            let (module, rest) = leaf.path.split_at(dot.0);
            let named = (module, self.module_at(module).unwrap_or(module));
            let name = name_for(named, given, (&mut lines, &mut taken));
            let stated = |it: &&UseLine| it.form != Some(LeafForm::Item) && brings(it, &name);
            let module = kept.uses.iter().find(stated).map_or(module, |it| &it.path);
            (kept.applied.through).push((k, format!("{name}{rest}"), module.to_string()));
        }
        let far = |g| {
            let mut tables = imports.iter().filter_map(|it| it.1.as_ref().ok());
            row(g).pattern
                || !tables.any(|table| {
                    let mut rows = table.named(&row(g).name).into_iter();
                    rows.any(|its| its.global == g && table.passes(its).is_empty())
                })
        };
        // (a field that passes terms stands behind its record)
        let mut wanted = kept.want_a_name(&far);
        let mut fields = Vec::new();
        for it in wanted.iter_mut().filter(|it| it.1.rows().next().is_some()) {
            if let GlobalKind::Field { record, .. } = row_of(it.0).kind {
                fields.push((std::mem::replace(&mut it.0, record), record, it.1.clone()));
            }
        }
        kept.applied.giving = self.lines_that_give_terms(kept, &wanted, (&mut ways, &mut taken));
        // (by import: what lies behind it, at its own levels)
        let afar = Vec::from_iter(imports.iter().map(|_| std::cell::OnceCell::new()));
        for (g, passes) in wanted.iter().cloned() {
            let bare =
                |it: &(_, _, String, _)| (it.0, &it.1) == (g, &passes) && !it.2.contains('.');
            let an_operator = antt_text::atoms::has_a_hole(&row(g).name);
            let has = |it: &(_, _, String, _)| (it.0, &it.1) == (g, &passes);
            if ways
                .iter()
                .any(|it| if an_operator { bare(it) } else { has(it) })
                || !in_view(&passes)
            {
                continue;
            }
            let terms = passes.rows().next().is_some();
            let yields = |k: usize, near: bool| {
                let (line, table) = &imports[k];
                let table = table.as_ref().ok().filter(|it| it.taken_at.is_empty())?;
                let names_it = || table.named(&row(g).name).iter().any(|it| it.global == g);
                (!near || names_it()).then_some(())?;
                let sought = (g, passes.clone());
                let (most, takes) = (if near { 0 } else { MOST_ROWS }, table.takes);
                let own = (0..takes).map(|k| Some(Level::param(LevelParam(k), 0)));
                let own = crate::ast::Passes::new(own.collect());
                let reached = |sought: &[&_]| {
                    let mut all = self.all_behind((table, most), own, sought);
                    all.sort_by_key(|it| it.item);
                    all
                };
                let nearby = std::cell::OnceCell::new();
                let reached = match near {
                    true => nearby.get_or_init(|| reached(&[&sought])),
                    false => afar[k].get_or_init(|| reached(&Vec::from_iter(&wanted))),
                };
                let reached = &reached[reached.partition_point(|its| its.item < g)..];
                (reached.iter().take_while(|its| its.item == g)).find_map(|its| {
                    let given = its.passes.given_for(takes, &passes)?;
                    let its = self
                        .behind((table, most), given.clone(), &[&sought])
                        .pop()?;
                    let module = (line.module.clone(), table.module.clone());
                    Some((module, (its.path, its.fixity, its.passes), given))
                })
            };
            // (first by an import's own row of the item's name)
            let found = ([true, false].into_iter())
                .find_map(|near| (0..imports.len()).find_map(|k| yields(k, near)));
            let Some(((module, declared), (rest, fixity, passes), given)) = found else {
                continue;
            };
            // (a line in braces would bring the mark too)
            if row(g).instance || row(g).pattern {
                let name = name_for((&module, &declared), given, (&mut lines, &mut taken));
                ways.push((g, passes, format!("{name}.{rest}"), None));
                continue;
            }
            let last = rest.rsplit('.').next().unwrap_or_default();
            let name = crate::print::first_free(last, &|it| taken.contains(it));
            // (at levels alone an operator keeps its name, or is written as a call)
            if an_operator && !terms && name != last {
                continue;
            }
            let rename = (name != last).then(|| Name::of_canonical(&name).ok());
            let path = format!("{module}.{rest}");
            let leaf = UseLine {
                applied: (!given.is_empty()).then(|| (module.split('.').count(), given)),
                ..UseLine::new(path, rename.flatten(), false, false, Span::default())
            };
            lines.push(Line {
                leaf: leaf.of_form(LeafForm::Item),
                stands: Stands::Global(crate::print::name_in_a_place(&row_of, g)),
                brings: Some((name.clone(), g, row(g).kind, fixity)),
            });
            taken.extend(crate::elab::parts_of(&name).map(str::to_string));
            taken.insert(name.clone());
            ways.push((g, passes, name, fixity));
        }
        let text = |it: &crate::ast::Passes| it.text(&|row| row.to_string());
        lines.sort_by_cached_key(|line: &Line| {
            let (names, passes) = line.leaf.applied.clone().unwrap_or_default();
            let module = Vec::from_iter(line.leaf.path.split('.').take(names)).join(".");
            (module, text(&passes), line.leaf.path.clone())
        });
        for (g, record, passes) in fields {
            if let Some(its) = ways.iter().find(|it| (it.0, &it.1) == (record, &passes))
                && let Some(own) = row_of(g).whole.strip_prefix(&*row_of(record).whole)
            {
                ways.push((g, its.1.clone(), format!("{}{own}", its.2), None));
            }
        }
        ways.sort_by_key(|it| (it.0, it.2.contains('.')));
        (kept.applied.ways, kept.applied.lines) = (ways, lines);
        let own = |g, passes: &crate::ast::Passes| {
            (row(g).module.take(passes)).then(|| row(g).level_names.len() - passes.levels().len())
        };
        kept.write_out_what_names_pass(&own, &|g| row(g).pattern);
    }

    /// The lines that give terms to a module. Each brings those of `wanted` that pass its terms, under names that are free where it holds; they join `ways` and `taken`.
    fn lines_that_give_terms(
        &self,
        kept: &crate::print::Kept,
        wanted: &[(crate::ast::GlobalId, crate::ast::Passes)],
        (ways, taken): (
            &mut Vec<crate::print::Way>,
            &mut crate::hash::TextSet<String>,
        ),
    ) -> Vec<crate::print::Giving> {
        use crate::print::Gives;
        let mounts = &self.admit.table.home.mounts;
        let paths = Vec::from_iter(self.imports.iter().map(|it| mounts.written(&it.0.module)));
        let begins_a_path = |word: &str| {
            [antt_text::show::ROOT_WORD, super::PRIM_MODULE_NAME].contains(&word)
                || self.heads_a_whole_name(word)
                || (paths.iter()).any(|it| antt_text::show::first_name(it) == word)
        };
        let (mut lines, mut named) = (
            Vec::new(),
            crate::hash::TextMap::<_, Vec<Vec<_>>>::default(),
        );
        for (by, blocks, to) in kept.terms_given() {
            let step = antt_text::show::Step::Terms(by.0);
            let sought = (wanted.iter()).filter(|it| it.1.steps().first() == Some(&step));
            let (sought, given) = (
                Vec::from_iter(sought),
                crate::ast::Passes::by([step.clone()]),
            );
            let all = self.modules_that_take(to, &kept.uses).into_iter();
            let all = all.map(|it| (self.behind((it.1, MOST_ROWS), given.clone(), &sought), it));
            let Some((found, (path, table))) = all.rev().max_by_key(|it| it.0.len()) else {
                continue;
            };
            // (lines in blocks that do not nest may bring the same name)
            let mut free = |path: &str| {
                let meets = |it: &Vec<_>| it.starts_with(&blocks) || blocks.starts_with(it);
                let near = |word: &str| named.get(word).is_some_and(|all| all.iter().any(meets));
                let busy = |word: &str| taken.contains(word) || near(word) || begins_a_path(word);
                let last = path.rsplit('.').next().unwrap_or_default();
                let name = crate::print::first_free(last, &busy);
                for word in crate::elab::parts_of(&name).chain([&*name]) {
                    (named.entry(word.to_string()).or_default()).push(blocks.clone());
                }
                name
            };
            // (a line in braces would bring an instance's mark too)
            let marked = |g| self.admit.table.whether_it_waits_or_not(g).instance;
            let gives = if found.is_empty() || found.iter().any(|it| marked(it.item)) {
                let name = free(&path);
                let behind = |it: crate::scope::Reached| {
                    (it.item, it.passes, format!("{name}.{}", it.path), None)
                };
                ways.extend(found.into_iter().map(behind));
                Gives::Module(name)
            } else {
                let named = found.into_iter().map(|it| {
                    let name = free(&it.path);
                    ways.push((it.item, it.passes, name.clone(), it.fixity));
                    (it.item, it.path, name)
                });
                Gives::Items(named.collect())
            };
            let module = (table.module.as_str().into(), path);
            lines.push(crate::print::Giving { by, module, gives });
        }
        taken.extend(named.into_sorted().map(|it| it.0));
        lines
    }

    /// Paths to the items of `sought` behind the module of `table`, where a line gives that module `given`. It goes down rows for modules only for what it still lacks,
    /// and through `most` of them at most.
    #[expect(
        clippy::disallowed_fields,
        clippy::disallowed_methods,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn all_behind(
        &self,
        (table, most): (&ModuleExports, usize),
        given: crate::ast::Passes,
        sought: &[&(crate::ast::GlobalId, crate::ast::Passes)],
    ) -> Vec<crate::scope::Reached> {
        let terms = |it: &crate::ast::Passes| {
            let steps = it.steps().iter().cloned();
            Vec::from_iter(steps.filter(|it| matches!(it, antt_text::show::Step::Terms(_))))
        };
        let items: crate::hash::Set<_> = sought.iter().map(|it| it.0).collect();
        let (mut found, mut met, mut lacking) = (Vec::new(), Vec::new(), sought.to_vec());
        let mut todo = std::collections::VecDeque::from([(String::new(), table, given)]);
        while let Some((path, table, given)) = todo.pop_front() {
            let at_given = |passes: &crate::ast::Passes| passes.at(table.takes_in_all(), &given);
            let rows = table.names.chunk_by(|a, b| a.spelling == b.spelling);
            let alone = rows.filter(|rows| rows.len() == 1).flatten();
            let before = found.len();
            for row in alone.filter(|row| items.contains(&row.global)) {
                found.push(crate::scope::Reached {
                    path: format!("{path}{}", row.spelling),
                    item: row.global,
                    fixity: row.fixity,
                    unfold: row.unfold,
                    passes: match self.looks().file_of(row.global) == table.file {
                        true => given.clone(),
                        false => at_given(&row.passes),
                    },
                });
            }
            let mut here = Vec::from_iter(&found[before..]);
            here.sort_by_key(|its| its.item);
            lacking.retain(|it| {
                let its = &here[here.partition_point(|its| its.item < it.0)..];
                !(its.iter().take_while(|its| its.item == it.0)).any(|its| its.passes == it.1)
            });
            for row in table.modules.iter() {
                let at = (&row.table.module, at_given(&row.table.taken_at));
                let on_the_way = |it: &&(_, _)| terms(&it.1).starts_with(&terms(&at.1));
                // (behind a plain row nothing passes the terms that were given)
                if (!at.1.is_empty() || terms(&given).is_empty())
                    && met.len() < most
                    && lacking.iter().any(on_the_way)
                    && table.item_beside(row).is_none()
                    && !met.contains(&at)
                {
                    met.push(at.clone());
                    todo.push_back((format!("{path}{}.", row.spelling), &row.table, at.1));
                }
            }
        }
        found
    }

    /// Of [`Self::all_behind`], the best path to each of `sought`, in the order of the paths.
    fn behind(
        &self,
        table: (&ModuleExports, usize),
        given: crate::ast::Passes,
        sought: &[&(crate::ast::GlobalId, crate::ast::Passes)],
    ) -> Vec<crate::scope::Reached> {
        let mut found = self.all_behind(table, given, sought);
        found.retain(|its| (sought.iter()).any(|it| (its.item, &its.passes) == (it.0, &it.1)));
        // (an operator's name first, which can write every form)
        found.sort_by_cached_key(|it| {
            let last = it.path.rsplit('.').next().unwrap_or_default();
            let plain = !crate::print::in_force(last, it.fixity);
            (plain, it.path.split('.').count(), it.path.clone())
        });
        let mut best: Vec<crate::scope::Reached> = Vec::new();
        for it in found {
            if !(best.iter()).any(|one| (one.item, &one.passes) == (it.item, &it.passes)) {
                best.push(it);
            }
        }
        best.sort_by(|a, b| a.path.cmp(&b.path));
        best
    }

    /// The modules whose [`crate::scope::PARAMETERS`] row is `takes`, each with the path by which a line names it: imports, and those that the imports pass on, the nearest first.
    #[expect(
        clippy::disallowed_fields,
        clippy::disallowed_methods,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn modules_that_take(
        &self,
        takes: crate::ast::GlobalId,
        uses: &[UseLine],
    ) -> Vec<(String, &Arc<ModuleExports>)> {
        let imported = self.imports.iter().filter_map(|it| it.1.as_ref().ok());
        let at_hand = imported.chain(self.header.modules.iter().map(|it| &it.table));
        let at_hand = at_hand.map(|it| (&it.module, String::new(), it));
        let mut todo = std::collections::VecDeque::from_iter(at_hand);
        let (mut met, mut all) = (crate::hash::TextSet::default(), Vec::new());
        while let Some((from, rows, table)) = todo.pop_front() {
            if (table.named(crate::scope::PARAMETERS).iter()).any(|it| it.global == takes) {
                all.push((self.path_for_a_line(from, uses) + &rows, table));
            }
            let plain = (table.modules.iter()).filter(|row| row.table.taken_at.is_empty());
            for row in plain.filter(|row| met.insert(&*row.table.module)) {
                todo.push_back((from, format!("{rows}.{}", row.spelling), &row.table));
            }
        }
        all
    }

    /// The whole name of the module to which `path` leads, from an import on and through rows.
    #[expect(clippy::disallowed_fields, reason = "this is the print")]
    fn module_at(&self, path: &str) -> Option<&str> {
        let cuts = path.rmatch_indices('.').map(|it| it.0);
        [path.len()].into_iter().chain(cuts).find_map(|cut| {
            let import = self.imports.iter().find(|it| it.0.module == path[..cut])?;
            let mut rows = path[cut..].split('.').skip(1);
            let table = rows.try_fold(import.1.as_ref().ok()?, |table, name| {
                let named = |row: &&crate::scope::ModuleRow| row.spelling == Unmarked::of(name);
                Some(&table.modules.iter().find(named)?.table)
            })?;
            Some(&*table.module)
        })
    }

    /// Whether the whole name of something that the module can reach begins with `name`.
    #[expect(
        clippy::disallowed_methods,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn heads_a_whole_name(&self, name: &str) -> bool {
        let table = &self.admit.table;
        !table.home.mounts.hide(name)
            && (table.module_named(&self.admit.globals, name)
                || table.home.prefix.split('.').next() == Some(name))
    }

    /// The path by which a line of the print names `module`. It goes through a row if it is by such a path alone that a line or a leaf comes to the module.
    fn path_for_a_line(&self, module: &str, uses: &[UseLine]) -> String {
        let to_it = |(_, found): &&(ImportLine, crate::scope::Loaded)| {
            found.as_ref().is_ok_and(|table| table.module == module)
        };
        let paths = (self.imports.iter().filter(to_it)).map(|(line, _)| &line.module);
        // (else by the stated line that brings it)
        let row = (self.header.modules.iter()).find(|row| row.table.module == module);
        let brings_it = |line: &&UseLine| {
            let last = line.path.rsplit('.').next().unwrap_or(&line.path);
            let name = line.rename.as_ref().map_or(last, Name::canonical);
            line.form != Some(LeafForm::Item)
                && row.is_some_and(|row| row.spelling == Unmarked::of(name))
        };
        let path = (paths.min_by_key(|path| *path != module))
            .or_else(|| Some(&uses.iter().find(brings_it)?.path));
        let path = path.map_or(module, String::as_str);
        self.admit.table.home.mounts.written(path).into_owned()
    }

    /// What was kept of the module in hand, written. `how`: each group's way, under the line that its refusal asks for; what a line at the end is to say of the text as a
    /// whole; and the spellings that are struck ([`crate::print::Printing::strikes`]). What was kept is walked
    /// under the header that the module states. If that leaves items of other modules with no name but their whole ones, or operators
    /// that cannot stand in operator form, `use` lines are chosen for them, with every name of the module's own known
    /// ([`crate::print::lines`]), and what was kept is walked again under the header with those lines; so too if the first walk met a section that it could not write. It is walked yet again while a walk finds a name
    /// that an earlier group wrote in the way of a later group's ([`crate::print::Printing::again`]). The last walk is the print.
    fn write_what_was_kept(
        &self,
        kept: &crate::print::Kept,
        how: HowToWrite<'_>,
    ) -> (
        crate::print::Printing,
        Vec<crate::report::Caught>,
        Vec<crate::print::Held>,
    ) {
        let (first, caught, mut held) =
            self.walk_for_the_print(kept, &[], &Default::default(), None, how);
        let (lines, texts) =
            self.lines_of_the_prints_own(&first, (&kept.uses, &kept.applied.written_plain));
        let mut early = crate::hash::Set::default();
        // (for an item with no way, the first walk did not look for a path through another module: `Pen::by_the_best_way`)
        let noted = first.noted();
        let owed = !noted.whole.is_empty() || noted.a_section_waits;
        let mut new = !lines.is_empty() || !texts.0.is_empty() || !texts.1.is_empty() || owed;
        let (mut print, mut caught) = (first, caught);
        // (Respelling one name may bring another in the way. The group of what is still hidden after the last walk is left out.)
        for _ in 0..crate::print::MOST_FURTHER_WALKS {
            let before = early.len();
            early.absorb_copies(&print.noted().in_the_way);
            if !new && early.len() == before {
                break;
            }
            new = false;
            let again = Some((&early, print.noted()));
            (print, caught, held) = self.walk_for_the_print(kept, &lines, &texts, again, how);
        }
        (print, caught, held)
    }

    /// The groups of `text`, the print of what was kept, that antt's own scope checker reads otherwise than they were built ([`crate::print::Net`]), each with
    /// how; and what the module's table then has otherwise ([`crate::print::tables_differ`]). `held`: of the groups that were kept, in their order, what came of writing each. The text is read as the module's own,
    /// with what the scope checker of its `use` lines was told ([`Entry::bring`]), and with every module that the entry has at hand counted as fetched for
    /// a whole path, as a loader fetches a text's. Nothing is elaborated, and nothing that the reading looks at or asks is kept. The caller takes
    /// the rows that it enters out again. (Beside [`super::read_by_names_alone`]: a refused group is left at its first refusal, since it is listed
    /// anyway; and no child counts as absent, since the header's children are given.)
    fn read_otherwise(
        &mut self,
        kept: &crate::print::Kept,
        held: &[crate::print::Held],
        text: &str,
    ) -> Vec<crate::print::Listed> {
        use crate::print::{AsBuilt, Held, Kind, Listed, Part, THE_MODULE};
        (self.admit.cx()).fault_here(super::FaultAt::Printing, THE_MODULE);
        let as_built = self.exports();
        // (a group that the session did not take has its rows too, and no print)
        let own: crate::hash::Set<crate::ast::GlobalId> =
            self.exports.iter().map(|row| row.global).collect();
        let of_the_whole = |how: String, limit: bool| Listed {
            nth: None,
            name: THE_MODULE.to_string(),
            how,
            kind: if limit { Kind::NotRead } else { Kind::Refused },
        };
        let (toks, tree) = match crate::parse_file(text, self.stack) {
            Ok(parsed) => parsed,
            Err(e) => {
                let limit = e.kind == crate::error::SyntaxErrorKind::ResourceLimit;
                return vec![of_the_whole(
                    format!("it does not parse: {}", e.message),
                    limit,
                )];
            }
        };
        let groups = kept.parts.iter().filter_map(|part| match part {
            Part::Group {
                group,
                minted,
                fields,
                name,
                ..
            } => Some((group, minted, fields, name)),
            Part::LeftOut(..) | Part::Said(_) | Part::EndsEarly => None,
        });
        let built: Vec<AsBuilt<'_>> = (groups.clone().zip(held).enumerate())
            .filter(|(_, (_, held))| **held != Held::No)
            .map(|(nth, ((group, minted, fields, name), _))| AsBuilt {
                group,
                minted,
                fields: fields.as_ref(),
                name,
                nth,
            })
            .collect();
        // which group of those that were kept declares each of the module's own items, and whether the print holds it
        let declared_by: crate::hash::Map<crate::ast::GlobalId, (usize, &str, bool)> =
            (groups.zip(held).enumerate())
                .flat_map(|(nth, ((_, minted, _, name), held))| {
                    let of = (nth, name.as_str(), *held != Held::No);
                    minted.iter().map(move |(_, g)| (*g, of))
                })
                .collect();
        let (told, available) = (kept.told.as_ref(), self.at_hand_for_the_print(kept));
        let mentioned = available.sorted().map(|(m, _)| m.clone()).collect();
        let file = self.admit.file;
        let leaves = tree.use_lines().flat_map(|line| line.leaves(false, false));
        let heads = leaves.filter_map(|leaf| {
            let mut through = kept.applied.through.iter();
            let (.., module) = through.find(|it| it.1 == leaf.whole(text, &toks))?;
            let nearer = super::tree::Nearer {
                path: module.clone(),
                item: None,
                a_module: true,
                covers_a_library: false,
            };
            (!leaf.rooted(text, &toks)).then_some((toks.span(leaf.path), nearer))
        });
        let heads = Arc::new(heads.collect());
        let mut scoper = crate::scope::Scoper::new(
            text,
            &toks,
            &tree,
            file,
            &mut self.scope_globals,
            self.stack,
        )
        .with_loaded(Arc::new(available))
        .with_mentioned(mentioned)
        .with_heads(heads)
        .with_private_links(told.map_or(Vec::new(), |t| t.private_links.clone()))
        .with_given_children(
            self.header
                .children
                .iter()
                .map(Unmarked::to_string)
                .collect(),
        )
        .with_homes(told.map_or_else(Default::default, |t| Arc::clone(&t.homes)))
        .read_once_with(told.and_then(|t| t.mod_lines.clone()).unwrap_or_default())
        .with_mounts(self.admit.table.home.mounts.clone())
        .with_plugins(self.plugins.clone())
        .named(&self.module);
        super::import_prelude(&mut scoper, &self.prim_exports);
        let mut net = crate::print::Net::new(built, kept.toks(), file, self.stack);
        let stopped = scoper.file(&tree.file, &mut net).err();
        let as_read = scoper.module_exports(self.module.clone());
        // (a refusal that names no declaration is told to no admitter: a fixity line's, say)
        let loose: Vec<(String, bool)> = (stopped.iter().chain(&scoper.errors))
            .map(|e| {
                let how = format!("{}{}", crate::print::REFUSES_IT, e.message.finding());
                (how, e.kind == crate::scope::ScopeErrorKind::ResourceLimit)
            })
            .collect();
        drop(scoper);
        let stopped = stopped.is_some();
        let mut otherwise = net.done(stopped);
        // (what was told to the net as a group's refusal is among these too)
        for (how, limit) in loose {
            if !otherwise.iter().any(|l| l.how == how) {
                otherwise.push(of_the_whole(how, limit));
            }
        }
        // The module's table. (Not where the reading stopped. A group that the print does not hold, or that is listed already, has no say; nor has the header where something is
        // said of the whole.)
        let of_the_header = !otherwise.iter().any(|l| l.nth.is_none());
        let listed: crate::hash::Set<usize> = otherwise.iter().filter_map(|l| l.nth).collect();
        let counts = |g: crate::ast::GlobalId| match declared_by.get(&g) {
            Some((nth, _, printed)) => *printed && !listed.contains(nth),
            None => of_the_header && !own.contains(&g),
        };
        let mut rows = match stopped {
            true => Vec::new(),
            false => crate::print::tables_differ(&as_built, &as_read, &counts, of_the_header),
        };
        if of_the_header && !stopped && as_built.takes_in_all().0 != as_read.takes_in_all().0 {
            let how = "as it is printed the module takes another number of levels";
            rows.push((None, how.to_string()));
        }
        for (of, how) in rows {
            let group = of.and_then(|g| declared_by.get(&g));
            otherwise.push(Listed {
                nth: group.map(|(nth, ..)| *nth),
                name: group.map_or(THE_MODULE, |(_, name, _)| name).to_string(),
                how,
                kind: Kind::SomethingElse,
            });
        }
        otherwise
    }

    /// The modules with which the print is read back. (Those that the lines' paths led to have joined the imports: the print's own lines go by those too.)
    #[expect(clippy::disallowed_fields, reason = "this is the print")]
    fn at_hand_for_the_print(&self, kept: &crate::print::Kept) -> crate::scope::LoadedModules {
        let around_an_entry = self.around_for_the_print();
        let around = (self.admit.table.around.as_ref()).or(around_an_entry.as_ref());
        let stated = (kept.told.iter()).flat_map(|t| t.available.sorted());
        let begun_at = &self.imports[..self.imports.len() - self.at_rows];
        let begun_at = begun_at.iter().map(|(l, found)| (&l.module, found));
        let mut all: crate::scope::LoadedModules = (stated.chain(begun_at))
            .map(|(m, found)| (m.clone(), found.clone()))
            .collect();
        // (At other levels an item behind a row that applies its module is written by its whole path, and a loader fetches the module if that path leads to it,
        // for which `way_to` says `None`.)
        let mut todo = Vec::from_iter(self.imports.iter().filter_map(|it| it.1.clone().ok()));
        while let Some(table) = todo.pop() {
            let tables = table.modules.iter().map(|row| &row.table).chain([&table]);
            for it in tables.filter(|it| !it.taken_at.is_empty()) {
                let leads = |around: &Around| around.way_to(&format!("{}._", it.module)).is_none();
                if all.get(&it.module).is_none() && around.is_none_or(leads) {
                    let taken_at = Default::default();
                    let plain = Arc::new(ModuleExports {
                        taken_at,
                        ..ModuleExports::clone(it)
                    });
                    all.insert(it.module.clone(), Ok(Arc::clone(&plain)));
                    todo.push(plain);
                }
            }
        }
        all
    }

    /// [`crate::elab::Table::around_an_entry`] of the module in hand.
    #[expect(clippy::disallowed_methods, reason = "this is the print")]
    fn around_for_the_print(&self) -> Option<Around> {
        let loaded = (self.imports.iter()).filter_map(|(_, t)| Some(&*t.as_ref().ok()?.module));
        self.admit.table.around_an_entry(&self.module, loaded)
    }

    /// One walk over what was kept of the module in hand: the print is told which names the prelude, the header's rows and `lines` bring, how
    /// the prelude's and the header's rows let other modules' items be written, and how `lines` do (`texts`); then the header is written, and each part in its
    /// turn. With it: what was caught on the way.
    #[expect(
        clippy::disallowed_fields,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn walk_for_the_print(
        &self,
        kept: &crate::print::Kept,
        lines: &[crate::print::Line],
        texts: &crate::print::Texts,
        again: Option<(&crate::hash::Set<crate::print::Early>, &crate::print::Noted)>,
        (ways, of_the_whole, struck): HowToWrite<'_>,
    ) -> (
        crate::print::Printing,
        Vec<crate::report::Caught>,
        Vec<crate::print::Held>,
    ) {
        use crate::print::{Part, Source, Stands};
        use antt_text::show::{Home, Start, Ways};
        let (admit, scope_globals) = (&self.admit, &self.scope_globals);
        let row_of = |g| Entry::row_for_the_print(admit, scope_globals, g);
        let plain = |row: &&crate::scope::Import| row.passes.is_empty();
        let items = self.header.names.iter().filter(plain).map(|row| Start {
            node: row_of(row.global).whole,
            text: row.spelling.as_str().into(),
            module: false,
        });
        let plain = |row: &&crate::scope::ModuleRow| row.table.taken_at.is_empty();
        let modules = self.header.modules.iter().filter(plain).map(|row| Start {
            node: row.table.module.as_str().into(),
            text: row.spelling.characters().into(),
            module: true,
        });
        // What the prelude brings, a tactic too, can be written bare, and behind `Prim`. An item that a stated line brings goes by that line's name and not by the
        // prelude's bare one. (`Prim` is no start for a module: no path leads through it to `Prim.Axiom` or to a native extension's module. A declaration of the
        // module's may hide a name of the prelude's, which [`Home::ways`] does not reckon with: the print asks at each place, `Pen::a_row_hides`.)
        let a_line_brings = |g| self.header.names.iter().any(|row| row.global == g);
        let of_the_prelude = self.prim_exports.names.iter().flat_map(|row| {
            let bare = (!a_line_brings(row.global)).then(|| row.spelling.clone());
            let behind = format!("{}{}", super::PRIM_PREFIX, row.spelling);
            bare.into_iter().chain([behind]).map(|text| Start {
                node: row_of(row.global).whole,
                text: text.into(),
                module: false,
            })
        });
        let (mut printing, mut caught) = (crate::print::Printing::default(), Vec::new());
        let home = Home {
            ways: Ways::new(items.chain(modules).chain(of_the_prelude).collect()),
            ..admit.table.home.clone()
        };
        printing.begins(home, &admit.covered);
        printing.strikes(struck);
        // (the names that the module's groups declare or open, but for generated ones, which the print spells as it likes)
        let toks = kept.toks();
        let given = |tok: &crate::token::TokIx| {
            !matches!(toks.origin(*tok), crate::names::Origin::Generated { .. })
        };
        printing.will_declare(kept.parts.iter().flat_map(|part| {
            match part {
                Part::Group { group, .. } => (group.declared_names().into_iter())
                    .chain(group.names_opened())
                    .filter(given)
                    .map(|tok| toks.text(tok).to_string())
                    .collect(),
                _ => Vec::new(),
            }
        }));
        if let Some((early, last)) = again {
            printing.again(early, last);
        }
        let prelude = self
            .prim_exports
            .names
            .iter()
            .map(|row| (Source::Prelude, row));
        let stated = self.header.names.iter().map(|row| (Source::Line, row));
        let marked = |g| admit.table.whether_it_waits_or_not(g).pattern;
        for (from, row) in prelude.chain(stated) {
            let kind = row_of(row.global).kind;
            match row.passes.is_empty() {
                true => printing.brings(from, &row.spelling, row.global, kind, row.fixity),
                false => printing.brings_applied(&row.spelling, row.global, kind),
            }
            printing.matches(&row.spelling, marked(row.global));
        }
        for line in lines {
            if let Some((name, g, kind, fixity)) = &line.brings {
                printing.brings(Source::Line, name, *g, *kind, *fixity);
                printing.matches(name, marked(*g));
            }
        }
        printing.applies(&kept.applied);
        for (name, g, kind, _) in kept.applied.lines.iter().flat_map(|it| &it.brings) {
            printing.brings_applied(name, *g, *kind);
        }
        for line in &kept.applied.giving {
            if let crate::print::Gives::Items(items) = &line.gives {
                for (g, _, name) in items {
                    printing.brings_applied(name, *g, row_of(*g).kind);
                    printing.matches(name, marked(*g));
                }
            }
        }
        for (g, text) in &texts.0 {
            printing.writes(*g, text);
        }
        printing.writes_together(&texts.1);
        // what each leaf brought: the rows under the name that it gives
        let brought = |leaf: &UseLine| {
            // (the path as the header read it: a host may write `«in»` for `in`)
            let path = crate::token::name_spelled(&leaf.path);
            let last = path.rsplit('.').next().unwrap_or(&path);
            let name = leaf.rename.as_ref().map_or(last, |name| name.canonical());
            let named = (self.header.names.iter())
                .filter(|row| row.spelling == name && leaf.form != Some(LeafForm::Module));
            let plain = Unmarked::of(name);
            let module = (self.header.modules.iter())
                .find(|row| row.spelling == plain && leaf.form != Some(LeafForm::Item));
            match (&named.map(|row| row.global).collect::<Vec<_>>()[..], module) {
                ([one], _) => Stands::Global(crate::print::name_in_a_place(&row_of, *one)),
                ([], Some(row)) => Stands::Module(row.table.module.as_str().into()),
                ([], None) => Stands::Label,
                (several, _) => crate::print::one_of(&row_of, several),
            }
        };
        // (A line that does not say its form is written in the form of what that very line brought. It may have brought a module and an item, and a text needs a line for
        // each.)
        let (stated, through): (Vec<UseLine>, Vec<_>) = (kept.uses.iter().enumerate())
            .flat_map(|(k, leaf)| {
                let of_form = |form| leaf.clone().of_form(form);
                let lines = match (leaf.form, self.header.by_line.get(k)) {
                    // (a module has no body to pass on: the word stays with the item's line)
                    (None, Some((true, true))) => vec![
                        UseLine {
                            unfoldable: false,
                            ..of_form(LeafForm::Module)
                        },
                        of_form(LeafForm::Item),
                    ],
                    (None, Some((true, false))) => vec![of_form(LeafForm::Module)],
                    (None, Some((false, true))) => vec![of_form(LeafForm::Item)],
                    _ => vec![leaf.clone()],
                };
                let through = kept.applied.through.iter().find(|it| it.0 == k);
                lines.into_iter().map(move |line| {
                    let through = through.filter(|_| line.form == Some(LeafForm::Module));
                    (line, through)
                })
            })
            .unzip();
        // (by the mounts; a library's own line brings it under its name)
        let names = |path: &str| path.split('.').count();
        let placed = |leaf: &UseLine| UseLine {
            path: admit.table.home.mounts.written(&leaf.path).into_owned(),
            applied: (leaf.applied.clone()).map(|(at, passes)| {
                let written = names(&admit.table.home.mounts.written(&leaf.path));
                (written + at - names(&leaf.path), passes)
            }),
            rename: (leaf.rename.clone()).or_else(|| {
                let elsewhere = admit.table.home.mounts.hide(&leaf.path);
                Name::atom(&leaf.path).ok().filter(|_| elsewhere)
            }),
            ..leaf.clone()
        };
        let written = stated
            .iter()
            .zip(&through)
            .map(|(leaf, through)| match through {
                Some((_, path, _)) => UseLine {
                    path: path.clone(),
                    applied: None,
                    ..leaf.clone()
                },
                None => placed(leaf),
            });
        let written = Vec::from_iter(written);
        let uses: Vec<_> = written.iter().zip(stated.iter().map(brought)).collect();
        let applied = (kept.applied.lines.iter()).map(|it| (placed(&it.leaf), &it.stands));
        let applied = Vec::from_iter(applied);
        let own: Vec<_> = (lines.iter().map(|line| (&line.leaf, &line.stands)))
            .chain(applied.iter().map(|it| (&it.0, it.1)))
            .map(|(leaf, stands)| (leaf, stands.clone()))
            .collect();
        let none = crate::token::Tokens::default();
        #[expect(
            clippy::disallowed_methods,
            reason = "the prelude's table, which moves only with the build"
        )]
        let of_prim = |name: &str| self.prim_exports.named(name)[0].global;
        let around_an_entry = self.around_for_the_print();
        let around = admit.table.around.as_ref().or(around_an_entry.as_ref());
        let at_hand = self.at_hand_for_the_print(kept);
        let at_hand: crate::hash::TextSet<&str> = (at_hand.sorted())
            .filter_map(|(_, found)| Some(&*found.as_ref().ok()?.module))
            .collect();
        let leads_down = |above: &str, below: &str| {
            let file = match around.map_or(0, |it| it.block_in(below)) {
                0 => below,
                bytes => &below[..bytes],
            };
            at_hand.contains(&file) && around.is_none_or(|it| it.leads_down(above, below))
        };
        let rows = crate::print::Rows {
            tk: Toks::new("", &none),
            row: &row_of,
            around,
            leads_down: &leads_down,
            fixity_of_a_field: &|_| None,
            has_constructor: &|_, _| false,
            shares_its_name: &|_| false,
            of_prim: &of_prim,
            stack: self.stack,
        };
        Entry::printing(&mut printing, &mut caught, "(module)", |printing| {
            let in_scope = |k: usize| through.get(k).is_some_and(Option::is_some);
            printing.header(&rows, &kept.children, &uses, &in_scope, &own);
        });
        // (the table is gone through once for a type)
        let constructors: std::cell::RefCell<crate::hash::Map<_, Vec<String>>> = Default::default();
        let has_constructor = |sort, name: &str| {
            let mut known = constructors.borrow_mut();
            let its =
                (known.entry(sort)).or_insert_with(|| Entry::constructors_of(scope_globals, sort));
            its.iter().any(|it| it == name)
        };
        #[expect(clippy::disallowed_methods, reason = "this is the print")]
        let shares_its_name = |g| match admit.table.whether_it_waits_or_not(g).kernel {
            crate::elab::KernelRef::Con(c) => admit.globals.items().con_name_shared(c),
            _ => false,
        };
        let rows = crate::print::Rows {
            tk: kept.toks(),
            row: &row_of,
            around,
            leads_down: &leads_down,
            fixity_of_a_field: &|field| Entry::fixity_for_the_print(scope_globals, field),
            has_constructor: &has_constructor,
            shares_its_name: &shares_its_name,
            of_prim: &of_prim,
            stack: self.stack,
        };
        let first = kept.parts.iter().find_map(|part| match part {
            Part::Group { group, minted, .. } => Some((&**group, &minted[..])),
            _ => None,
        });
        Entry::printing(&mut printing, &mut caught, "(module)", |printing| {
            printing.module_line(&rows, first);
        });
        // of the groups, in their order: what came of writing it
        let mut printed = Vec::new();
        for part in &kept.parts {
            match part {
                Part::Group {
                    group,
                    minted,
                    fields,
                    name,
                    refused,
                    said,
                } => {
                    let minted = (&minted[..], fields.as_deref().unwrap_or_default());
                    let mut held = crate::print::Held::No;
                    let how = &ways[printed.len()];
                    Entry::printing(&mut printing, &mut caught, name, |printing| {
                        admit.cx().fault_here(super::FaultAt::Printing, name);
                        held = printing.group(&rows, group, minted, (name, refused, said), how);
                    });
                    printed.push(held);
                }
                Part::LeftOut(what, why, under, said) => {
                    printing.not_taken(under.as_deref(), (what, why), said)
                }
                Part::Said(said) => printing.says_after_all(said),
                Part::EndsEarly => printing.ends_early(),
            }
        }
        for said in of_the_whole {
            printing.the_whole_does_not_read_back(said);
        }
        (printing, caught, printed)
    }

    /// The `use` lines that the print of the module in hand is to have beside those that the module states, after a first walk, and how the
    /// items that they are for are then written. An item gets a line if a `use` line of the module could come to it: through the table of an
    /// import that is stated for the module, by a row of that table, an item of that module's or one that it passes on; through the modules
    /// that the table has rows for; or, for a constructor or a field, behind its type. Of several paths the best is taken: by a row that gives the
    /// right to unfold, whose name can write the item's sections, from the item's own module, of the fewest names, of the fewest characters, the first in order.
    #[expect(
        clippy::disallowed_fields,
        clippy::disallowed_methods,
        reason = "for a display: nothing that is built or checked hangs on how the print spells a name"
    )]
    fn lines_of_the_prints_own(
        &self,
        first: &crate::print::Printing,
        (uses, plain): (&[UseLine], &[String]),
    ) -> (Vec<crate::print::Line>, crate::print::Texts) {
        use crate::ast::GlobalId;
        let noted = first.noted();
        // the constructors that share a name in the tree, but those of the module's own, and those for which the prelude or the stated header brings the name
        let prefix = &*self.admit.table.home.prefix;
        let means = |name: &str, g: GlobalId| {
            let rows = self.prim_exports.names.iter().chain(&self.header.names);
            rows.into_iter()
                .any(|row| row.spelling == name && row.global == g)
        };
        let own = |g: GlobalId| {
            Entry::row_for_the_print(&self.admit, &self.scope_globals, g)
                .whole
                .starts_with(prefix)
        };
        let mut shared: crate::hash::Map<GlobalId, String> = Default::default();
        for (name, all) in noted.shared.sorted() {
            for g in all.iter().filter(|g| !means(name, **g) && !own(**g)) {
                shared.entry(*g).or_insert_with(|| name.clone());
            }
        }
        // The items of which the tree has a section by itself that their name cannot write: the name also means a constructor's fellows (the tree has them together elsewhere, or stated lines
        // bring it for several), or it has no form for the section. Not an item with another name of its own that can write the section, and not the module's own, which no line can bring.
        let with_fellows = |g: &GlobalId| {
            first.shares_its_operator(*g) || noted.shared.sorted().any(|(_, all)| all.contains(g))
        };
        // (a name under which the tree has several is to be brought for them all, so it is nobody's own)
        let has_its_own = |g: &GlobalId, filled: &[bool]| {
            let shared = |own: &str| noted.shared.sorted().any(|(name, _)| name == own);
            first
                .operator_of_its_own(*g, filled)
                .is_some_and(|own| !shared(own))
        };
        let alone: Vec<&(GlobalId, Vec<bool>)> = (noted.alone_in_sections.sorted())
            .filter(|(g, filled)| {
                with_fellows(g) || first.is_known_by_a_name_with_no_form_for(*g, filled)
            })
            .filter(|(g, filled)| !own(*g) && !has_its_own(g, filled))
            .collect();
        if noted.whole.is_empty()
            && noted.operators.is_empty()
            && noted.looked_up.is_empty()
            && shared.is_empty()
            && noted.shared_and_hidden.is_empty()
            && alone.is_empty()
        {
            return Default::default();
        }
        let (admit, scope_globals) = (&self.admit, &self.scope_globals);
        let row_of = |g| Entry::row_for_the_print(admit, scope_globals, g);
        // a constructor or a field may have no row where its type has one
        let owner = |g: GlobalId| match scope_globals.get(g).kind {
            GlobalKind::Con { sort } => Some(sort),
            GlobalKind::Field { record, .. } => Some(record),
            _ => None,
        };
        let asked_for = |g: &GlobalId| {
            noted.whole.contains(g)
                || noted.operators.contains(g)
                || noted.looked_up.contains(g)
                || shared.contains_key(g)
                || alone.iter().any(|(one, _)| one == g)
        };
        let mut sought: crate::hash::Set<GlobalId> = Default::default();
        for g in (noted.whole.sorted())
            .chain(noted.operators.sorted())
            .chain(noted.looked_up.sorted())
            .chain(shared.sorted().map(|(g, _)| g))
            .chain(alone.iter().map(|(g, _)| g))
        {
            sought.insert(*g);
            sought.extend(owner(*g));
        }
        // (the module, the rest of the path, the fixity that the row gives, whether it gives the right to unfold), the best so far for each item
        type Path = (Arc<str>, String, Option<crate::ast::Fixity>, bool);
        let mut best: crate::hash::Map<GlobalId, Path> = Default::default();
        // (Into a plug-in's modules only for what has no other way: they can be very many. Last, from the modules that the stated lines bring, which a line may have reached through a row.)
        let imported = || self.imports.iter().filter_map(|(_, t)| t.as_ref().ok());
        let brought = self.header.modules.iter().map(|row| &row.table).collect();
        let turns: [(bool, Vec<_>); 3] = [
            (false, imported().collect()),
            (true, imported().collect()),
            (true, brought),
        ];
        let covered = |module: &str, rest: &str| {
            let names = (self.header.modules.iter()).filter(|row| row.table.module == module);
            let mut texts = names.map(|row| format!("{}.{rest}", row.spelling.characters()));
            texts.any(|text| admit.covered.contains(&text))
        };
        // (The last two turns also go through applied modules. A name that passes arguments serves only for unfolding, or before a constructor.)
        let takes_nothing = |g: &GlobalId| !noted.whole_in_a_term.contains(g);
        let by_any_name = [turns[1].clone(), turns[2].clone()].map(|turn| (turn, true));
        let plainly = turns.clone().map(|turn| (turn, false));
        for ((into_plugins, tables), last) in plainly.into_iter().chain(by_any_name) {
            let below = |from: &ModuleExports, row: &crate::scope::ModuleRow| {
                let its_block = row.table.home() == from.home();
                let goes = (into_plugins || self.plugins.leave_to_a_file(&row.table.module))
                    && (last || its_block || row.table.taken_at.is_empty());
                goes.then(|| Arc::clone(&row.table))
            };
            let has_a_way = |g: GlobalId| {
                best.contains_key(&g) || owner(g).is_some_and(|it| best.contains_key(&it))
            };
            let mut looked_for: crate::hash::Set<GlobalId> = Default::default();
            let lacks = |g: &GlobalId| !has_a_way(*g) && (!last || noted.shut.contains(g));
            looked_for.extend(sought.sorted().copied().filter(lacks));
            if looked_for.is_empty() {
                continue;
            }
            for table in tables {
                let module: Arc<str> = table.module.as_str().into();
                // (Behind a row of this table that shares its spelling with an item that has members, nothing is taken: which names a member covers is known
                // of the header's own pairs alone.)
                let paths = crate::scope::written_behind(
                    (&module, None),
                    (table, false),
                    &|_, _| (),
                    &below,
                    &|g| looked_for.contains(&g),
                    &|_, _| true,
                    None,
                );
                for b in paths {
                    let rest = b.path[module.len() + 1..].to_string();
                    if covered(&module, &rest)
                        || !(b.passes.is_empty() || last && takes_nothing(&b.item))
                    {
                        continue;
                    }
                    let whole = row_of(b.item).whole;
                    // (a row that gives the right to unfold first: the name may stand on an `unfolding` line; then one whose name can write the item's sections)
                    let rank = |module: &str, rest: &str, unfold: bool| {
                        let path = format!("{module}.{rest}");
                        let names = rest.split('.').count();
                        let formless = (alone.iter()).any(|(one, filled)| {
                            *one == b.item && !crate::print::has_a_form_for(rest, filled)
                        });
                        let length = (names, rest.chars().count());
                        (!unfold, formless, *whole != *path, length, path)
                    };
                    match best.get(&b.item) {
                        Some((m, r, _, u)) if rank(m, r, *u) <= rank(&module, &rest, b.unfold) => {}
                        _ => {
                            _ = best.insert(b.item, (Arc::clone(&module), rest, b.fixity, b.unfold))
                        }
                    }
                }
            }
        }
        // Constructors that the tree has under one name, for which the walk found no path, and of which one has no row to itself, or whose name is hidden at some place: the
        // first row that denotes just these. One that a member covers comes last, and is written by its whole path.
        let mut together: Vec<crate::print::Together> = Vec::new();
        let no_row = |g: &GlobalId| shared.contains_key(g) && !best.contains_key(g);
        for (_, all) in (noted.shared.sorted()).filter(|(name, all)| {
            (!name.contains('.') && all.iter().any(no_row)) || noted.shared_and_hidden.contains(all)
        }) {
            let mut rows = turns[1..].iter().flat_map(|it| &it.1).flat_map(|table| {
                let below =
                    |_: &ModuleExports, row: &crate::scope::ModuleRow| Some(Arc::clone(&row.table));
                let (at, any) = ((&*table.module, None), |_| true);
                let paths = crate::scope::written_behind(
                    at,
                    (table, true),
                    &|_, _| (),
                    &below,
                    &any,
                    &|_, _| true,
                    None,
                );
                let just_these = |row: &&[crate::scope::Reached]| {
                    row.len() == all.len() && row.iter().all(|it| all.contains(&it.item))
                };
                let rows = paths.chunk_by(|a, b| a.path == b.path).filter(just_these);
                let row = |row: &[crate::scope::Reached]| crate::print::Together {
                    all: all.clone(),
                    module: table.module.as_str().into(),
                    rest: row[0].path[table.module.len() + 1..].to_string(),
                };
                rows.map(row).collect::<Vec<_>>()
            });
            let first = rows.next();
            let free = (first.clone().into_iter().chain(rows))
                .find(|row| !covered(&row.module, &row.rest));
            together.extend(free.or(first));
        }
        let wanted = sought.sorted().filter(|g| asked_for(g)).filter_map(|g| {
            let row = row_of(*g);
            let behind_its_owner = || {
                let owner = owner(*g)?;
                let (module, rest, ..) = best.get(&owner)?;
                // (a field's row is named `R.f`, and `rest` already comes to the record, under whatever name a table gives it; a constructor's row is named `nil`)
                let own = &row.whole[row.own? as usize..];
                let after_the_owner = row.whole.strip_prefix(&*row_of(owner).whole);
                let own = after_the_owner
                    .and_then(|f| f.strip_prefix('.'))
                    .unwrap_or(own);
                Some((Arc::clone(module), format!("{rest}.{own}"), None, false))
            };
            let behind_its_type = !best.contains_key(g);
            let (module, rest, fixity, _) = best.get(g).cloned().or_else(behind_its_owner)?;
            // (a line would bring it under a name of its row's shape, which serves only if that can write the section)
            let alone_in_a_section = (alone.iter())
                .any(|(one, filled)| one == g && crate::print::has_a_form_for(&rest, filled));
            Some(crate::print::Wanted {
                item: *g,
                place: crate::print::name_in_a_place(&row_of, *g),
                whole: row.whole,
                kind: row.kind,
                module: (*module).into(),
                rest,
                behind_its_type,
                fixity,
                applied: noted.operators.contains(g),
                in_a_section: noted.in_sections.contains(g),
                alone_in_a_section,
                named: noted.whole.contains(g),
                shared: (shared.get(g).cloned())
                    .filter(|_| !together.iter().any(|row| row.all.contains(g))),
                looked_up: noted.looked_up.contains(g),
                instance: self.admit.table.whether_it_waits_or_not(*g).instance,
            })
        });
        let children = &self.header.children;
        let taken = |name: &str| {
            let as_a_module = Unmarked::of(name);
            first.has(name)
                || noted.own.contains(name)
                || children.contains(&as_a_module)
                || self
                    .header
                    .modules
                    .iter()
                    .any(|row| row.spelling == as_a_module)
        };
        // (A name that passes levels cannot write the module's items at other levels. It is left empty, so they get the whole path; a plain name sorts last and wins.)
        let is_plain = |row: &'_ crate::scope::ModuleRow| {
            let name = row.spelling.characters();
            row.table.taken_at.is_empty() || plain.iter().any(|it| it == name)
        };
        let mut stated: Vec<_> = (self.header.modules.iter())
            .map(|row| match is_plain(row) {
                true => (row.table.module.as_str(), row.spelling.characters()),
                false => (row.table.module.as_str(), ""),
            })
            .collect();
        stated.sort_by_key(|it| !it.1.is_empty());
        let header = crate::print::Header {
            stated: &stated,
            path: &|module| self.path_for_a_line(module, uses),
            taken: &taken,
            heads_a_whole_name: &|name| self.heads_a_whole_name(name),
            shared: &noted.shared.sorted().collect::<Vec<_>>(),
            means: &means,
        };
        crate::print::lines(wanted.collect(), &together, &header)
    }

    /// [`Entry::exports`] for a plug-in, which can then go through the table of each module that a row denotes: so all that each such
    /// table says counts as looked at ([`crate::scope::Asked::hands_over`]).
    pub(crate) fn exports_handed_over(&self) -> ModuleExports {
        for row in &self.header.modules {
            self.asked.hands_over(&row.table);
        }
        self.exports()
    }

    /// Submit one finished group. `names` is the table its names and spans point into: one table,
    /// over one text, for every group of the entry.
    ///
    /// Its report has what antt's scope checker noted in the terms that [`Entry::term`] read into it ([`Entry::noted_in`]).
    ///
    /// Before anything of it is admitted the group is held to what its maker cannot be trusted
    /// on ([`check_group`]). A group that fails is refused: nothing of it reaches the kernel, its
    /// usable names are entered unadmitted, it is reported rejected, and [`Submitted::refused`]
    /// says so. One that nests too deep for the stack that is left is refused in the same way.
    ///
    /// A group that a builder of another entry made is refused too, and nothing of it is read: none
    /// of its names is entered, and it is reported rejected under no name, at the start of the text.
    ///
    /// A `module _` block is filled once: the groups that stand in it are submitted one after another. A group that enters a block again, after a group outside that
    /// block or under other blocks than before, is refused as a malformed one is: no text writes a block in two parts, so its module would have no print that reads back.
    ///
    /// A group with a data type or a record whose kernel name is, or is
    /// a dotted prefix of, the name of a module begun in this entry or loaded by its import lines, or with a level parameter named
    /// `+` or `⊔` (the signs of level expressions), is rejected the same way, whole, as the text's mistake: `refused` stays `None`. So is one
    /// that declares a name which the module has already, by a `use` line of it or by a child that is given for it ([`Entry::bring`]).
    ///
    /// # Panics
    /// Under `allow_holes`, once the session has a hole: if antt cannot work out what a declaration
    /// rests on (one that stands has no admitted row at its declaring name's place; a report lists a
    /// helper that the kernel does not hold; a cycle in the kernel's mentions). We know no group
    /// that does it.
    ///
    /// An unwinding that leaves this call (the term arena full, say) may leave the group half
    /// entered: its names declared, their rows empty. The entry's tables are not vouched for after
    /// it, and the entry is not to be used again.
    ///
    /// Submitting a group with a table other than the one its names were made in does not compile:
    /// ```compile_fail,E0521
    /// # use antt_elab::{build::Lhs, names::{NameTable, branded}, span::Span};
    /// # use antt_elab::session::{CheckOptions, NoModules, entry::Entry};
    /// # let x_name = antt_elab::names::Name::atom("x").unwrap();
    /// # let at = Span::new(0, 1);
    /// branded(|a| branded(|b| {
    ///     let (mut own, other) = (NameTable::new("x", a), NameTable::new("x", b));
    ///     let mut entry = Entry::open("M", &[], &mut NoModules, CheckOptions::on(antt_terms::StackBudget::UNLIMITED)).unwrap();
    ///     let mut g = entry.builder().group(&[], &[]);
    ///     let (ty, body) = (g.placeholder(at), g.placeholder(at));
    ///     g.clause(Lhs::Alias, body, Vec::new(), at);
    ///     let built = g.function(own.name(&x_name, at).unwrap(), ty).unwrap();
    ///     entry.submit(&other, &built);
    /// }));
    /// ```
    /// With that table it does:
    /// ```no_run
    /// # use antt_elab::{build::Lhs, names::{NameTable, branded}, span::Span};
    /// # use antt_elab::session::{CheckOptions, NoModules, entry::Entry};
    /// # let x_name = antt_elab::names::Name::atom("x").unwrap();
    /// # let at = Span::new(0, 1);
    /// # branded(|a| branded(|b| {
    /// #     let (mut own, other) = (NameTable::new("x", a), NameTable::new("x", b));
    /// #     let mut entry = Entry::open("M", &[], &mut NoModules, CheckOptions::on(antt_terms::StackBudget::UNLIMITED)).unwrap();
    /// #     let mut g = entry.builder().group(&[], &[]);
    /// #     let (ty, body) = (g.placeholder(at), g.placeholder(at));
    /// #     g.clause(Lhs::Alias, body, Vec::new(), at);
    /// #     let built = g.function(own.name(&x_name, at).unwrap(), ty).unwrap();
    /// entry.submit(&own, &built);
    /// # }));
    /// ```
    pub fn submit(&mut self, names: &NameTable<'_, 't>, group: &Built<'t>) -> Submitted<'t> {
        self.submit_so(names, group, true)
    }

    /// [`crate::plugin::Filling::settle`]
    pub(crate) fn settle(&mut self, names: &NameTable<'_, 't>) {
        self.admit.settle(names.toks(), &mut self.scope_globals);
    }

    pub(crate) fn submit_so(
        &mut self,
        names: &NameTable<'_, 't>,
        group: &Built<'t>,
        verdict_is_wanted: bool,
    ) -> Submitted<'t> {
        self.hears_of_tickets(names.toks());
        if let Some(bug) = group.of_another(&self.identity) {
            return self.refused_whole(bug);
        }
        let before = self.admit.decls.len();
        let rows_before = self.admit.table.mark();
        let groups_before = self.admit.group_reads.len();
        let tk = names.toks();
        if self.blocks.entered_again_by(group.scoped()) {
            let (declared, _, _) = usable_rows(tk, declared_of(group.scoped()));
            let bug = BlocksSoFar::refusal(tk, &declared);
            let minted = refuse(
                &mut self.admit,
                tk,
                &mut self.scope_globals,
                (&declared, group.scoped().sealing.marks()),
                &bug,
            );
            self.print_leaves_out(tk, &minted, "it enters a `mod _` block again", None);
            self.export(tk, group.scoped(), &minted);
            let (minted, generated) = by_origin(names, minted);
            return Submitted {
                minted,
                generated,
                reports: self.admit.decls[before..].to_vec(),
                refused: Some(bug),
                installed: false,
                fields_opened: None,
            };
        }
        let (minted, refused) = match self.clash(tk, group.scoped()) {
            // (the text's mistake, not the front end's: rejected, and `refused` stays `None`)
            Some(err) => {
                let (declared, _, _) = usable_rows(tk, declared_of(group.scoped()));
                let minted = refuse(
                    &mut self.admit,
                    tk,
                    &mut self.scope_globals,
                    (&declared, group.scoped().sealing.marks()),
                    &err,
                );
                let under = Some(group.scoped().blocks());
                self.print_leaves_out(tk, &minted, "one of its names clashes", under);
                (minted, None)
            }
            None => {
                let (noted, of_telescopes) = self.noted_in(group.scoped());
                crate::scope::Admit::patterns_read(&mut self.admit, noted.clone());
                let scoped = group.scoped();
                // (printed while its types are recorded: [`crate::elab::shows::Elab::for_a_print`])
                self.admit.for_a_print = self.printing.is_some() && self.admit.note_types;
                self.admit.ahead.verdict_is_wanted =
                    verdict_is_wanted || !names.gives_back() || self.printing.is_some();
                let check = |it: &Self| {
                    let rows = Some((it.admit.privacy.as_ref(), &it.admit.table));
                    let (held_to, maker) = ((it.admit.may_cite.as_ref(), rows), Maker::FrontEnd);
                    let stack = it.admit.globals.limits().stack;
                    let fine = check_group(tk, &it.scope_globals, scoped, maker, held_to, stack)?;
                    if it.header.levels_of_another.is_some() {
                        return Err(ScopeError {
                            span: Span::default(),
                            message: "this module takes the parameters of another, as with `use a.b ..`, so it can declare nothing (a bug in the plug-in)".into(),
                            kind: Default::default(),
                        });
                    }
                    Ok(fine)
                };
                let mut checked = check(self);
                if checked.is_err() && !self.imports.shut.is_empty() {
                    self.open_what_is_shut(None);
                    checked = check(self);
                }
                let table = &mut self.scope_globals;
                let admitted = admit_checked(&mut self.admit, tk, table, scoped, checked);
                // (With no report there was nowhere to say it: the next group's report says it, as in a file. What a telescope drew
                // waits for the next group under its block, which has it in its own arena.)
                match self.admit.decls.len() == before {
                    true => {
                        self.noted = noted;
                        self.noted.retain(|p| !of_telescopes.contains(p));
                    }
                    false => self.told_of_telescopes.extend(of_telescopes),
                }
                match admitted.1.as_ref().map(|refusal| refusal.kind) {
                    None => {
                        let reports = &self.admit.decls[before..];
                        let refused = reports.iter().filter(|d| d.status.is_rejected());
                        let refused = refused.map(|d| d.name.clone()).collect();
                        self.print(tk, scoped, &admitted.0, refused)
                    }
                    // (the one refusal of the session's check that finds no fault with the group)
                    Some(crate::scope::ScopeErrorKind::ResourceLimit) => {
                        let under = Some(scoped.blocks());
                        self.print_leaves_out(tk, &admitted.0, crate::print::OUT_OF_STACK, under)
                    }
                    Some(_) => {
                        let under = Some(scoped.blocks());
                        self.print_leaves_out(tk, &admitted.0, "it is malformed", under)
                    }
                }
                admitted
            }
        };
        self.export(tk, group.scoped(), &minted);
        // (an `open` that is found wrong, or has a hole, is reported; one that is right is not)
        if let crate::scope::ScopedKind::Open {
            record: Some(record),
            openee,
            ..
        } = &group.scoped().kind
            && refused.is_none()
            && self.admit.decls.len() == before
            && let crate::ast::Tm::Head(crate::ast::Head::Global(value, _)) =
                group.scoped().ast.get(*openee)
            && !self.opens.contains(&(*record, *value))
        {
            self.opens.push((*record, *value));
        }
        if !self.admit.has_just_promised() {
            self.admit
                .settle_depends_on_holes(before, Some(rows_before));
        }
        let (minted, generated) = by_origin(names, minted);
        Submitted {
            minted,
            generated,
            reports: self.admit.decls[before..].to_vec(),
            refused,
            installed: (self.admit.group_reads[groups_before..].iter()).any(|g| g.installed),
            fields_opened: self.admit.fields_opened.take(),
        }
    }

    /// What the session is to tell with `group`, as a file's scope checker would ([`crate::scope::Admit::patterns_read`]): what waits from groups
    /// that had no report; what antt's scope checker noted in the terms that it read into the group ([`Entry::term`]), its `where` blocks
    /// and its `mutual` members among them; and what it noted in the telescopes of the blocks around the group, unless an earlier
    /// group has told that. One sentence is said once, and so is that `?0` was read as a blank; but a note that is told only beside a
    /// refusal at its own place is kept for each place. The second list: what of the first comes from telescopes.
    fn noted_in(
        &mut self,
        group: &Scoped,
    ) -> (
        Vec<crate::scope::PatternRead>,
        Vec<crate::scope::PatternRead>,
    ) {
        use crate::scope::ScopedKind;
        let (mut all, mut of_telescopes) = (std::mem::take(&mut self.noted), Vec::new());
        let mut todo = vec![group];
        while let Some(g) = todo.pop() {
            let (own, above) = g.ast.noted();
            all.extend(own.iter().cloned());
            for p in above {
                if !self.told_of_telescopes.contains(p) && !of_telescopes.contains(p) {
                    of_telescopes.push(p.clone());
                }
            }
            match &g.kind {
                ScopedKind::Function { clauses, .. } => {
                    todo.extend(clauses.iter().flat_map(|c| &c.where_));
                }
                ScopedKind::Mutual(members) => todo.extend(members),
                ScopedKind::Data(_)
                | ScopedKind::Record(_)
                | ScopedKind::Open { .. }
                | ScopedKind::Ruleset { .. } => {}
            }
        }
        all.extend(of_telescopes.iter().cloned());
        // (a note that is told only beside a refusal at its own place is kept for each place)
        let (mut sentences, mut of_a_blank) = (crate::hash::TextSet::default(), false);
        all.retain(|p| {
            p.there_only
                || match p.is_of_a_printed_blank() {
                    true => !std::mem::replace(&mut of_a_blank, true),
                    false => sentences.insert(p.said.clone()),
                }
        });
        // (one that gave way to the same sentence of the group's own is not told yet)
        of_telescopes.retain(|p| all.contains(p));
        (all, of_telescopes)
    }

    /// What of `group` is the text's mistake and not its maker's, if anything. A level parameter named
    /// `+` or `⊔`. A name that the module's header has made a name of the module already, or that a rule set shares with another declaration. The data type or record whose kernel name is a module
    /// begun in this entry or loaded by its import lines (`namespaces`), or a dotted prefix of one: its members'
    /// names `M.S.…` would be that module's. (antt's own scope checker refuses the same of a file
    /// whose library has a module `M.S` or one under it.)
    fn clash(&self, tk: Toks<'_>, group: &Scoped) -> Option<ScopeError> {
        if let Some(err) = level_sign(tk, group) {
            return Some(err);
        }
        let module = self.begun.last()?;
        let (declared, _, _) = usable_rows(tk, declared_of(group));
        // (as `Scoper::check_fresh` does for a text, except that a built module's constructor does not share a name with its header's)
        let taken = |name: &str| {
            use crate::matter::scope::MadeARow;
            if self.header.names.iter().any(|row| row.spelling == name) {
                return Some(MadeARow::AUseLineBringsIt);
            }
            let is_a_modules = |module: &Unmarked<'_>| crate::scope::takes_the_name(name, module);
            if (self.header.modules.iter()).any(|row| is_a_modules(&row.spelling)) {
                return Some(MadeARow::AUseLineBringsAModuleUnderIt);
            }
            (self.header.children.iter().any(is_a_modules)).then_some(MadeARow::TheLibraryHasAChild)
        };
        let mut rows =
            (declared.iter()).filter(|(_, kind, _)| !matches!(kind, GlobalKind::Field { .. }));
        if let Some((tok, made_by)) = rows.find_map(|(tok, ..)| Some((*tok, taken(tk.text(*tok))?)))
        {
            return Some(crate::scope::a_declaration_wants_a_name_that_is_a_row(
                tk.text(tok),
                made_by,
                tk.span(tok),
            ));
        }
        // (the kernel refuses a second item of one name, but it holds no rule set)
        let from = self.begun_from.last().copied().unwrap_or(0);
        let again = |(tok, kind, _): &&Row| {
            let mut own = (self.exports.iter().rev()).take_while(|row| row.global.0 >= from);
            !matches!(tk.origin(*tok), crate::names::Origin::Generated { .. })
                && match kind {
                    GlobalKind::Field { .. } => false,
                    GlobalKind::Set => own.any(|row| row.spelling == tk.text(*tok)),
                    _ => self.sets.iter().any(|set| set == tk.text(*tok)),
                }
        };
        if let Some((tok, ..)) = declared.iter().find(again) {
            return Some(crate::scope::declared_already(tk.text(*tok), tk.span(*tok)));
        }
        (declared.iter())
            .filter(|(_, kind, _)| matches!(kind, GlobalKind::Sort | GlobalKind::Record))
            .find(|(tok, _, _)| {
                let name = tk.text(*tok);
                self.namespaces.contains(&format!("{module}.{name}"))
            })
            .map(|(tok, _, _)| {
                let name = tk.text(*tok);
                ScopeError {
                    span: tk.span(*tok),
                    message: format!(
                        "`{name}`: a module named `{module}.{name}`, or under it, was begun earlier or imported, so a record or a data type `{name}` in module `{module}` would give `{module}.{name}.…` two readings (and colliding kernel names); rename one of them", name = crate::names::shown(&name)
                    ).into(),
                    kind: crate::scope::ScopeErrorKind::Scope,
                }
            })
    }

    /// Take what a submitted group declared into the module's table: every minted name but
    /// a generated one (a row is a spelling, and no text spells that name)
    /// and a record's fields (reached only through the record). A private member's row says `public: false`. Each has the fixity
    /// its group (for a `mutual` block: its member) declared for it. A group that was refused or
    /// rejected exports its names too, as antt's own scope checker does: they are declared, and
    /// unadmitted. So a name declared twice stands twice.
    ///
    /// Privacy is what [`Scoped::private`] says, on the group or on a `mutual` block's member: a
    /// front end sets it on every group it means to hide, groups of an enclosing private block
    /// included.
    fn export(
        &mut self,
        tk: Toks<'_>,
        group: &Scoped,
        minted: &[(crate::token::TokIx, crate::ast::GlobalId)],
    ) {
        // the declaring tokens of the private members, and every member's fixities, each paired
        // with its declaring token (`Scoper::fixities_for`)
        let mut private: Vec<crate::token::TokIx> = Vec::new();
        // (and of those that only this module and the modules below it may unfold)
        let mut sealed: Vec<crate::token::TokIx> = Vec::new();
        let mut fixities: Vec<(crate::token::TokIx, crate::ast::Fixity)> = Vec::new();
        // Whether other modules may name the group's definitions on a line: it is marked `unfoldable`, or it unfolds
        // everywhere, and then it is kept from nobody's line: the name is idle there, and a note says so. (A `mutual`
        // block's `Sealing` stands on the block and speaks for its members, whose own is the default and says nothing.)
        let speaks = matches!(
            group.kind,
            crate::scope::ScopedKind::Function { .. } | crate::scope::ScopedKind::Mutual(_)
        );
        if !(group.sealing.unfoldable || (speaks && group.sealing.everywhere())) {
            sealed.extend(group.declared_names());
        }
        // (a group, and whether a block round it is private)
        let mut todo: Vec<(&Scoped, bool)> = vec![(group, false)];
        while let Some((g, outer)) = todo.pop() {
            let hidden = outer || g.private;
            fixities.extend(g.fixities.iter().copied());
            match &g.kind {
                crate::scope::ScopedKind::Mutual(ms) => todo.extend(ms.iter().map(|m| (m, hidden))),
                _ if hidden => private.extend(g.declared_names()),
                _ => {}
            }
        }
        let takes =
            matches!(&group.kind, crate::scope::ScopedKind::Open { names, .. } if names.is_empty());
        for &(tok, id) in minted {
            #[expect(
                clippy::disallowed_methods,
                reason = "the rows that were just entered for the submitted group: the module's own"
            )]
            let Some(row) = self.scope_globals.entry(id) else {
                continue;
            };
            if matches!(row.kind, GlobalKind::Field { .. })
                || (matches!(tk.origin(tok), crate::names::Origin::Generated { .. })
                    && !(row.name == crate::scope::PARAMETERS && takes))
            {
                continue;
            }
            if sealed.contains(&tok) {
                self.sealed.insert(id);
            }
            if row.kind == GlobalKind::Set {
                self.sets.push(row.name.clone());
            }
            // (a private row is for the modules below this one, as a text's is: a plug-in's `P.c.X` stands below its `P`)
            self.exports.push(crate::scope::Import {
                own: Default::default(),
                passes: Default::default(),
                spelling: row.name.clone(),
                global: id,
                fixity: (fixities.iter().find(|(t, _)| *t == tok)).map(|(_, f)| *f),
                public: !private.contains(&tok),
                unfold: true,
            });
        }
    }

    /// The module's whole table so far, as a module below it would see it ([`ModuleExports::outside`] is what any other
    /// sees): sorted by spelling and
    /// then id, constructors that share a spelling as separate entries; of one spelling, what its `use` lines brought stands after
    /// what it declares, as in a text's table ([`crate::scope::Scoper::exports`]). (Sorted afresh at each call.)
    pub fn exports(&self) -> ModuleExports {
        let mut names = self.exports.clone();
        names.sort_by_key(|i| i.global.0);
        let its_own = self.header.levels_of_another.is_none();
        let bounds = its_own.then(|| self.identity.bounds_of_the_line());
        let bounds = bounds.unwrap_or_default();
        names.extend(self.header.names.iter().map(|it| crate::scope::Import {
            passes: crate::ast::over_bounds(&it.passes, &bounds),
            ..it.clone()
        }));
        let names = crate::scope::Exports::new(names);
        let mut modules = self.header.modules.clone();
        for row in modules.iter_mut().filter(|_| !bounds.is_empty()) {
            let taken_at = crate::ast::over_bounds(&row.table.taken_at, &bounds);
            if taken_at != row.table.taken_at {
                Arc::make_mut(&mut row.table).taken_at = taken_at;
            }
        }
        #[expect(
            clippy::disallowed_methods,
            reason = "of the rows of the module's own table: each is its own, or came out of another module's table by a `use` line, which asked for it"
        )]
        let namespaces = (self.scope_globals).namespaces(names.iter().map(|i| i.global));
        ModuleExports {
            module: self.module.clone(),
            whole: true,
            file: self.admit.file,
            names,
            modules: crate::scope::ModuleRows::new(modules),
            hidden: Default::default(),
            sealed: self.sealed.filtered(|_| true),
            namespaces,
            // (nothing that a filled module declares is spelled like a child of it)
            beside_a_child: Vec::new(),
            takes: self.levels_of_the_line(),
            taken_at: Default::default(),
            block_in: 0,
            syntax: Vec::new(),
            identity: String::new(),
            reach: Default::default(),
        }
    }

    /// How many level parameters the module's line has, or the module whose parameters it takes: none if the host has made no line.
    fn levels_of_the_line(&self) -> u32 {
        let line = (self.header.levels_of_another).or(self.identity.levels_of_the_line());
        line.unwrap_or(0)
    }

    /// Keeps the handles of the tickets that the front end's table has given out since the entry last saw it ([`Entry::handles`]).
    fn hears_of_tickets(&mut self, tk: Toks<'_>) {
        let all = &tk.tokens().handles;
        (self.handles).extend_from_slice(&all[self.handles.len().min(all.len())..]);
    }

    /// A group the front end itself rejected (a scope error of its own language): the names it
    /// would have declared are entered unadmitted and exported, so that later groups and importers
    /// can mention them and be told that they depend on an unadmitted declaration, and the group is
    /// reported rejected with `err`, under its first name, or under no name if `declared` is empty
    /// (the name itself was what the front end refused, say). A `Declared` whose name is not a name
    /// of `names` is left out, and a place of `err` outside the text is moved to its start: so are
    /// the constructors of a sort whose own name is left out. Those are bugs in the front end,
    /// which [`Submitted::refused`] then says.
    pub fn submit_refused(
        &mut self,
        names: &NameTable<'_, 't>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t> {
        self.refused_under(names, None, (declared, false), err)
    }

    /// [`Entry::submit_refused`] of a group that the front end had `begun` to build. All that is taken from it is its mark `pattern` and which `module _` blocks it stands in: in a print of
    /// the module the line that stands for the group then stands in those blocks, and not wherever the group before it left off.
    /// A group of another entry's builder says nothing of blocks.
    pub fn submit_refused_group(
        &mut self,
        names: &NameTable<'_, 't>,
        begun: &crate::build::Group<'t>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t> {
        let under = begun.blocks_for(&self.identity);
        self.refused_under(names, under, (declared, begun.is_a_pattern()), err)
    }

    fn refused_under(
        &mut self,
        names: &NameTable<'_, 't>,
        under: Option<Vec<crate::scope::ModuleId>>,
        (declared, marked): (&[Declared<'t>], bool),
        err: ScopeError,
    ) -> Submitted<'t> {
        let before = self.admit.decls.len();
        let tk = names.toks();
        self.hears_of_tickets(tk);
        let (rows, err, refused) = refused_inputs(tk, declared, err);
        let table = &mut self.scope_globals;
        let minted = refuse(&mut self.admit, tk, table, (&rows, (marked, false)), &err);
        self.print_leaves_out(tk, &minted, "its front end refused it", under);
        // (its names are declared all the same, as the scope checker declares a refused group's)
        for &(tok, id) in &minted {
            let Some(d) = declared.iter().find(|d| d.name.tok() == tok) else {
                continue;
            };
            self.exports.push(crate::scope::Import {
                own: Default::default(),
                passes: Default::default(),
                spelling: tk.text(tok).to_string(),
                global: id,
                fixity: d.fixity,
                public: !d.private,
                unfold: true,
            });
        }
        let (minted, generated) = by_origin(names, minted);
        Submitted {
            minted,
            generated,
            reports: self.admit.decls[before..].to_vec(),
            refused,
            installed: false,
            fields_opened: None,
        }
    }

    /// Refuse a whole call because of `bug`, a bug in the caller: enter no name and read no name table.
    /// `bug` is reported rejected under no name, at its own place, and is [`Submitted::refused`].
    fn refused_whole(&mut self, bug: ScopeError) -> Submitted<'t> {
        let before = self.admit.decls.len();
        reject_under_no_name(&mut self.admit, &bug);
        if let Some(kept) = &mut self.printing {
            kept.left_out(
                "a group".to_string(),
                "a builder of another entry made it",
                None,
            );
        }
        Submitted {
            minted: Vec::new(),
            generated: Vec::new(),
            reports: self.admit.decls[before..].to_vec(),
            refused: Some(bug),
            installed: false,
            fields_opened: None,
        }
    }

    /// End the module: its declarations settled and ordered by place as a file's are, with the
    /// text `names` is over, so that what prints a file's report prints this one. (`stopped` is set
    /// only if a name was asked of a part that may lack it, or of a module that was not had: a front end that stops reading its file says so itself.)
    pub fn finish(mut self, names: &NameTable<'_, 't>) -> Finished {
        self.admit.lists_all_that_was_caught();
        let stopped = self.admit.asked_in_vain(&self.asked.taken());
        let exports = self.exports();
        self.admit.table.table_made(&exports);
        #[cfg(test)]
        self.change_packs(None);
        // (a row does not say which of the entry's modules it is of: it counts for each)
        let mut rests_on = Vec::new();
        if let Some(from) = self.held_upto {
            let rows = (self.begun.iter()).map(|m| (format!("{m}."), self.admit.decls.as_slice()));
            super::hold_the_rows_to_the_kernel(&self.admit.globals, from.0, rows);
            let (begun, passed_on) = (&self.begun, self.admit.items_passed_on(&exports, None).0);
            let own = |of: &str| begun.iter().any(|m| m == of);
            rests_on = (self.admit).axioms_under_its_own(from.1, &own, &passed_on);
        }
        // (what the entry passes on whole is not among its items: C104)
        #[expect(
            clippy::disallowed_methods,
            reason = "what it tells are the public module rows of this entry's own table: the check records them as the module's imports, and a checked file's head states the same rows as its passes lines; settle_lists reads them again from the nodes and closes the list over the reports of the run on each load, so a saved list is never older than the modules it names (test: a_facade_names_what_its_whole_module_has_now_when_only_that_module_was_checked_again)"
        )]
        let passes = exports.modules_passed_on_whole();
        let rests_on = super::rests::with_what_is_passed_on_whole(
            &self.imported,
            &self.module,
            rests_on,
            &passes,
        );
        super::audit_what_came_on_trust(&self.admit.globals, &self.admit.table);
        let (all, from) = (&self.admit.decls, &self.reports_from);
        let upto = from.iter().skip(1).copied().chain([all.len()]);
        let mut own_axioms: Vec<_> = (self.begun.iter().zip(from.iter().zip(upto)))
            .flat_map(|(of, (&from, upto))| super::ListedAxiom::among(of, &all[from..upto]))
            .collect();
        own_axioms.sort_by_key(|it| it.at.start);
        let Entry {
            admit,
            module,
            imported,
            opened_for_nothing,
            cache_unwritten,
            accepted,
            #[cfg(test)]
            recording,
            ..
        } = self;
        let Elaborating {
            globals,
            mut decls,
            group_reads,
            file,
            caught,
            walked,
            table,
            ..
        } = admit;
        decls.sort_by_key(|d| d.span.start);
        let mut finished = Finished {
            #[cfg(test)]
            records: recording.map_or(Vec::new(), |(_, done)| done),
            report: ModuleReport {
                file,
                name: module,
                path: None,
                library: None,
                plugin: None,
                src: names.source().into(),
                decls,
                group_records: group_reads.into_iter().map(|it| it.in_order()).collect(),
                stopped,
                origin: ModuleOrigin::Source,
                checked_file: super::CheckedFile::NotFound,
                checked_file_at: None,
                file_written: false,
                over_a_file_in_part: false,
                limit_felt: None,
                caught: caught.into_inner(),
                walked,
                unused: Vec::new(),
                header_warnings: Vec::new(),
                tactic_calls: None,
                handles: names.toks().tokens().handles.clone(),
                rests_on,
                passes_whole: passes,
                rests_on_as_written: None,
                asked_for: true,
                not_accepted: Vec::new(),
            },
            imported,
            opened_for_nothing,
            globals,
            exports,
            cache_unwritten,
            built_in_from_cache: table.built_in_from_cache.clone(),
            own_axioms,
        };
        finished.report.not_accepted = accepted.lacks(finished.axioms_rested_on());
        finished
    }
}

impl Finished {
    /// Every axiom of the imported modules ([`super::axioms_of`]), then the entry's own, whether or not anything rests on it.
    pub fn axioms(&self) -> Vec<super::ListedAxiom> {
        let mut all = super::axioms_of(&self.imported);
        all.extend_from_slice(&self.own_axioms);
        all
    }

    /// The axioms that the entry declares and those that it rests on, in the order of [`super::axioms_rested_on`]. (That function would name all of `report`'s by the first module.)
    pub fn axioms_rested_on(&self) -> Vec<super::RestedOn> {
        let own = self.own_axioms.iter().map(|it| super::RestedOn {
            module: it.module.clone(),
            name: it.name.clone(),
        });
        let all = own.chain(self.report.rests_on.iter().cloned());
        Vec::from_iter(std::collections::BTreeSet::from_iter(all))
    }

    /// Every panic that this run caught while it elaborated, and went on from, each with the name of its module: the imported
    /// modules', then the entry's own, under the name of `report` ([`super::Checked::all_caught`]).
    pub fn all_caught(&self) -> Vec<(&str, &crate::report::Caught)> {
        (self.imported.iter().chain([&self.report]))
            .flat_map(|m| m.caught.iter().map(|c| (m.name.as_str(), c)))
            .collect()
    }

    /// The run's own groups that were installed from a record, wholly or in part, in the order
    /// submitted, by [`crate::incr::GroupRecord::name`]; records that antt itself wrote count too.
    /// The list does not bound what they reach: a later declaration is elaborated against an
    /// installed group's rows and bears no mark, and a report can carry another declaration's name.
    pub(crate) fn elaboration_from_records(&self) -> Vec<&str> {
        installed_groups(&self.report.group_records)
    }

    /// The built-in and imported modules whose elaboration was taken from the cache directory, dependencies
    /// first, by the rule of [`super::Checked::elaboration_from_cache`], which says what it leaves out.
    pub fn elaboration_from_cache(&self) -> Vec<&str> {
        super::modules_from_cache(&self.built_in_from_cache, &self.imported).collect()
    }

    /// The plug-ins that the run's verdicts rest on ([`crate::plugin::Behind`]): each that supplied a
    /// module that an import line of the entry reaches. A term read by [`Entry::term`] uses the syntax
    /// of those modules alone.
    pub fn plugins(&self) -> Vec<crate::plugin::Behind> {
        crate::plugin::behind(&self.imported)
    }

    /// Whether the run took nothing on anybody's word: the kernel checked all that it admitted and
    /// ran no native code ([`super::trust_but_for_idle_axioms`]), and the session elaborated every group and every
    /// imported module itself. (A plug-in does not make a run unclean,
    /// since what it builds is checked like written text: [`Finished::plugins`] lists them.)
    pub fn is_clean(&self) -> bool {
        self.elaboration_from_records().is_empty()
            && self.elaboration_from_cache().is_empty()
            && super::kernel::is_clean(&super::trust_but_for_idle_axioms(&self.globals))
    }
}

fn installed_groups(groups: &[crate::incr::GroupRecord]) -> Vec<&str> {
    (groups.iter().filter(|g| g.installed))
        .map(|g| g.name.as_str())
        .collect()
}

/// `A`, `A.B` and `A.B.C` for `A.B.C`.
fn dotted_prefixes(module: &str) -> impl Iterator<Item = &str> {
    (module.char_indices())
        .filter(|(_, c)| *c == '.')
        .map(|(i, _)| &module[..i])
        .chain([module])
}

/// Who made a group, for the words of a refusal.
#[derive(Clone, Copy)]
pub(super) enum Maker {
    /// antt's own scope checker, from a file antt read
    Antt,
    /// another front end
    FrontEnd,
}

impl Maker {
    /// The refusal of a malformed group: what is wrong, whose bug that is, and that it is not the
    /// user's mistake. `at` must be a place of the text (`Checks::bad` moves one that is not to
    /// the start).
    fn malformed(self, at: Span, what: impl std::fmt::Display) -> ScopeError {
        use crate::scope::ScopeErrorKind as Kind;
        let (message, kind) = match self {
            Maker::Antt => (
                crate::elab::error::blaming_antt(format_args!(
                    "antt's scope checker produced a malformed declaration ({what})"
                )),
                Kind::Internal,
            ),
            Maker::FrontEnd => (
                format!(
                    "the front end that read this file handed antt a malformed declaration ({what}). \
                     This is a bug in that front end, not in this file."
                ),
                Kind::Scope,
            ),
        };
        ScopeError {
            span: at,
            message: message.into(),
            kind,
        }
    }
}

/// One group of a front end's into the session. `table` is the [`Entry`]'s table of globals, and
/// `checked` what [`check_group`] says of the group. A group that it refuses touches nothing of the session: no kernel task, no record, no
/// key; its usable names are entered unadmitted and it is reported rejected ([`refuse`]), so the
/// caller goes on to the next group either way. Returns the ids minted, and the refusal if any.
fn admit_checked(
    admit: &mut Elaborating,
    tk: Toks<'_>,
    table: &mut GlobalTable,
    group: &Scoped,
    checked: Result<Fine, ScopeError>,
) -> (
    Vec<(crate::token::TokIx, crate::ast::GlobalId)>,
    Option<ScopeError>,
) {
    let mut header = None;
    if let Ok((binders, _)) = &checked {
        leave_out_what_it_takes(admit, tk, group);
        header = tell_of_its_terms(admit, tk, group);
        tell_what_it_binds(admit, tk, group, binders);
    }
    admit.group_is_built = true;
    let admitted = checked.map(|(_, walked)| {
        admit.next_walked = Some(walked);
        admit.admit(tk, table, group)
    });
    if let Some(header) = header {
        admit.table.header_back(header);
    }
    let err = match admitted {
        Ok(admitted) => match admitted {
            Ok(minted) => return (minted, None),
            // (admission reports a rejection under `Ok`; an `Err` must come before any row of the
            // group is entered, since `refuse` enters them)
            Err(err) => {
                debug_assert!(false, "admission does not refuse a group: {err:?}");
                err
            }
        },
        Err(err) => err,
    };
    // only the names that are names of the lent table: the refusal may be of one that is not
    let (declared, _, _) = usable_rows(tk, declared_of(group));
    let declared = (&declared[..], group.sealing.marks());
    (refuse(admit, tk, table, declared, &err), Some(err))
}

/// If antt read terms of `group` for the host, makes their scope the module's header until [`crate::elab::Table::header_back`], since a reader pastes what antt shows into such a term.
/// Gives the header to put back, or `None` if the group holds no such term.
fn tell_of_its_terms(
    admit: &mut Elaborating,
    tk: Toks<'_>,
    group: &Scoped,
) -> Option<crate::elab::HeaderAside> {
    use crate::scope::Admit;
    let (mut todo, mut told) = (vec![group], None::<Arc<crate::scope::Told>>);
    while let Some(g) = todo.pop() {
        for guest in g.ast.guests() {
            told = Some(match told {
                Some(so_far) if so_far != guest.told => {
                    Arc::new(Arc::unwrap_or_clone(so_far).and(&guest.told))
                }
                _ => Arc::clone(&guest.told),
            });
        }
        todo.extend(g.below());
    }
    let told = told?;
    let header = admit.table.header_aside();
    let kept = (
        std::mem::take(&mut admit.covered),
        std::mem::take(&mut admit.brought_as_path),
    );
    admit.header_brings(told.says.clone());
    admit.qualifiers_begin_with(&told.heads);
    admit.names_pass(told.passes.clone(), told.unlisted.clone());
    admit.brought(&told.names, &told.qualifiers, &told.covered);
    let start = |(text, declared): &(String, String)| antt_text::show::Start {
        node: admit.cx().kernel_name(declared).into(),
        text: text.as_str().into(),
        module: false,
    };
    let renamed = told.renamed.iter().map(start).collect();
    admit.table.home.ways = std::mem::take(&mut admit.table.home.ways).and(renamed);
    admit.patterns_brought(told.patterns.clone());
    admit.operators(&[], &told.operators);
    admit.covered = kept.0;
    admit.brought_as_path.extend(kept.1);
    let taken = told.taken.iter().map(|name| name.as_str().into()).collect();
    admit.table.home.ways = std::mem::take(&mut admit.table.home.ways).but_no_own_item_by(taken);
    admit.table.declarations_come_first();
    leave_out_what_it_takes(admit, tk, group);
    Some(header)
}

/// The words that the `open` lines in force bring. They come with a group that antt's scope checker made, and are in its key; a `mutual` block's members each carry them. A group that a
/// host hands over as data has only the paths that the host lends.
fn opened_for(group: &Scoped) -> impl Iterator<Item = &str> {
    let opened = match &group.kind {
        crate::scope::ScopedKind::Mutual(members) if !members.is_empty() => &members[0].opened,
        _ => &group.opened,
    };
    (opened.iter().filter(|o| o.by_an_open())).filter_map(|o| o.spelling())
}

/// Tells the session of a group that a host built what a text's scope checker tells it of a group ([`crate::scope::Admit::blocks_bind`], `binds`, `rebinds`): the spellings that
/// it binds. `binders`: [`check_group`]'s. A generated name and a `_` are no spelling to a reader, and hide nothing.
fn tell_what_it_binds(
    admit: &mut Elaborating,
    tk: Toks<'_>,
    group: &Scoped,
    binders: &[(crate::token::TokIx, bool)],
) {
    use crate::token::{Rw, TokKind};
    let spelled = |t: crate::token::TokIx| {
        tk.tokens().kind(t) != TokKind::Rw(Rw::Underscore)
            && tk.tokens().generated(t).is_none_or(|(_, g)| g.given)
    };
    let spelled = || binders.iter().filter(|(t, _)| spelled(*t));
    let around = spelled().filter(|(_, of_a_block)| *of_a_block);
    admit.blocks_bind(around.map(|(t, _)| tk.text(*t).to_string()).collect());
    let bound: std::collections::BTreeSet<&str> = spelled().map(|(t, _)| tk.text(*t)).collect();
    let opened = |word: &str| opened_for(group).any(|it| it == word);
    let hidden = |name: &&str| admit.table.hidden_by_a_variable(name, &opened);
    let rebound = bound.iter().flat_map(hidden).collect();
    admit.binds(crate::elab::Binds {
        names: bound.into_iter().map(str::to_string).collect(),
        ..Default::default()
    });
    admit.rebinds(rebound);
}

/// A text's header leaves out, for the whole file, each way whose first name an `open` line or a declaration anywhere in the file takes. Of a built module that is known
/// group by group: such a way is none from the line on, or from the declaration.
fn leave_out_what_it_takes(admit: &mut Elaborating, tk: Toks<'_>, group: &Scoped) {
    let mut declared = Vec::new();
    super::bare_names_declared(group, &mut declared);
    if let crate::scope::ScopedKind::Open { names, .. } = &group.kind {
        declared.extend(names.iter().map(|o| o.name));
    }
    let taken = (declared.iter().map(|name| tk.text(*name))).chain(opened_for(group));
    if let Some(left) = admit.table.home.ways.less_these(taken) {
        admit.table.home.ways = left;
    }
}

/// A name to enter unadmitted: its token, its kind, and (unused here) its signature's extent.
type Row = (crate::token::TokIx, GlobalKind, Option<Span>);

/// Of the names a refused group would declare, those that are names of the lent table, and how
/// many were left out for their own sake and how many with their sort: a sort whose own name is
/// not a name of the table takes its constructors with it (`enter_unscoped` gives a constructor
/// the last sort entered: they would join the sort before it, or become definitions).
pub(super) fn usable_rows(tk: Toks<'_>, rows: Vec<Row>) -> (Vec<Row>, usize, usize) {
    let usable =
        |t: crate::token::TokIx| t.ix() < tk.tokens().end() as usize && tk.is_a_place(tk.span(t));
    let mut out = Vec::with_capacity(rows.len());
    let (mut own, mut with_sort) = (0, 0);
    let mut sort_dropped = false;
    for row in rows {
        if matches!(row.1, GlobalKind::Sort) {
            sort_dropped = !usable(row.0);
        }
        if !usable(row.0) {
            own += 1;
        } else if matches!(row.1, GlobalKind::Con { .. }) && sort_dropped {
            with_sort += 1;
        } else {
            out.push(row);
        }
    }
    (out, own, with_sort)
}

/// What [`Entry::submit_refused`] makes of what a front end hands it: the rows to enter (a name
/// that is not a name of the lent table left out), the error with a place outside the text moved
/// to its start, and, if either happened, the refusal that tells the front end of its bug.
fn refused_inputs(
    tk: Toks<'_>,
    declared: &[Declared<'_>],
    err: ScopeError,
) -> (Vec<Row>, ScopeError, Option<ScopeError>) {
    let rows: Vec<_> = (declared.iter())
        .map(|d| {
            let kind = match d.kind {
                DeclaredKind::Def => GlobalKind::Def,
                DeclaredKind::Sort => GlobalKind::Sort,
                DeclaredKind::Record => GlobalKind::Record,
                // (its sort: the one entered just before it, `enter_unscoped`)
                DeclaredKind::Con => GlobalKind::Con {
                    sort: crate::ast::GlobalId(0),
                },
            };
            (d.name.tok(), kind, None)
        })
        .collect();
    let (rows, dropped, with_sort) = usable_rows(tk, rows);
    let moved = !tk.is_a_place(err.span);
    let err = if moved {
        ScopeError {
            span: Span::at(0),
            ..err
        }
    } else {
        err
    };
    let mut what = Vec::new();
    if dropped > 0 {
        what.push(format!(
            "{dropped} of the names it says the group declares {} not in the name table that came with the group (left out)",
            if dropped == 1 { "is" } else { "are" }
        ));
    }
    if with_sort > 0 {
        what.push(format!(
            "{with_sort} constructor{} of a type whose name was left out {} left out with it",
            if with_sort == 1 { "" } else { "s" },
            if with_sort == 1 { "was" } else { "were" }
        ));
    }
    if moved {
        what.push(
            "the place of its error is outside the text (reported at the start instead)"
                .to_string(),
        );
    }
    let refused = (!what.is_empty()).then(|| {
        Maker::FrontEnd.malformed(
            Span::at(0),
            format_args!(
                "in a group that front end itself refused: {}",
                what.join("; and ")
            ),
        )
    });
    (rows, err, refused)
}

/// An import line with the export set that it loaded, or why it has none, in words: as [`Entry::imports`] lends it.
type InWords = (ImportLine, Result<Arc<ModuleExports>, String>);

/// An entry's import lines, each with what it loaded.
#[derive(Default)]
struct Imports {
    lines: Vec<(ImportLine, crate::scope::Loaded)>,
    /// `lines` with each reason in antt's words: what [`Entry::import`] and [`Entry::imports`] lend
    in_words: Vec<InWords>,
    /// the first line that names a module, as it is written or as its export set calls itself
    naming: crate::hash::TextMap<String, usize>,
    /// The lines whose modules have not been opened yet, each with the module's number in the graph. What `lines` has for them is no answer.
    shut: std::collections::BTreeMap<usize, usize>,
}

impl Imports {
    fn push(&mut self, (line, found): (ImportLine, crate::scope::Loaded)) {
        let loaded = found.as_ref().ok().map(|table| &table.module);
        for name in std::iter::once(&line.module).chain(loaded) {
            self.naming.entry(name.clone()).or_insert(self.lines.len());
        }
        let in_words = found.as_ref().map(Arc::clone).map_err(WhyNot::words);
        self.in_words.push((line.clone(), in_words));
        self.lines.push((line, found));
    }
}

impl FromIterator<(ImportLine, crate::scope::Loaded)> for Imports {
    fn from_iter<I: IntoIterator<Item = (ImportLine, crate::scope::Loaded)>>(lines: I) -> Self {
        let mut all = Imports::default();
        lines.into_iter().for_each(|line| all.push(line));
        all
    }
}

impl std::ops::Deref for Imports {
    type Target = [(ImportLine, crate::scope::Loaded)];

    fn deref(&self) -> &Self::Target {
        &self.lines
    }
}

/// Why a host's line that names a module `Prim.Native.X` has nothing, where no extension ships such a module.
fn no_extension_ships_it() -> WhyNot {
    WhyNot::InWords {
        module: None,
        words: format!("not found: {}", crate::scope::NO_EXTENSION_SHIPS_IT),
        goes_on: true,
    }
}

/// Have its plug-in fill the module `text` with groups ([`crate::plugin::Plugin::fill`]): the second way
/// in which [`elaborate_graph`] fills a module, beside reading its text. `admit` is the module's state as
/// the loop has set it up, and comes back with the groups' reports in it ([`Filled`]).
///
/// The plug-in is served by an [`Entry`], so that it meets what a front end with a module of its own
/// meets. The entry lives for this call, and so does the module's name table, which is made here: the
/// module's state and the session's table of globals are moved into the entry and out again. `header`: what the loader knows for
/// the reading of the module's `use` lines. `printer`: the entry prints what is submitted ([`super::print_modules`]).
#[expect(
    clippy::too_many_arguments,
    reason = "what the loop has at hand for a module, each thing once"
)]
pub(super) fn fill(
    admit: Elaborating,
    scope_globals: &mut GlobalTable,
    text: &super::ModuleText,
    available: &Arc<crate::scope::LoadedModules>,
    header: ForTheHeader,
    prim_exports: &Arc<ModuleExports>,
    plugins: crate::plugin::Plugins,
    stack: antt_terms::StackBudget,
    printer: bool,
) -> Filled {
    let stated = (text.plugin.as_ref()).and_then(|s| s.built.as_ref());
    let (ahead, stretches) = stated.map_or((&[][..], &[][..]), |s| (&s.ahead, &s.stretches));
    let reads = stated.map_or(&[][..], |s| &s.reads);
    let (stated, uses) = stated.map_or((&[][..], &[][..]), |s| (&s.imports, &s.uses));
    let imports: Vec<_> = (stated.iter())
        .map(|(module, at)| {
            let line = ImportLine::new(&**module, *at);
            let found = match super::had_by_name(|m| available.get(m), &line.module) {
                Some(found) => found,
                None if super::is_builtin_module(&line.module) => Err(no_extension_ships_it()),
                // (every other stated import has an edge, and `Prim` and `Prim.Axiom` are always there)
                None => Err(WhyNot::whole(format!(
                    "internal error: module `{}` was stated as an import and was neither loaded nor refused. This is a bug in antt. Please report this.",
                    line.module
                ))),
            };
            (line, found)
        })
        .collect();
    // (as an import line that is refused stops a file)
    let is_shut = |line: &ImportLine| header.shut.get(&line.module);
    let failed =
        (imports.iter().filter(|it| is_shut(&it.0).is_none())).find_map(|(line, found)| {
            let refused = crate::message::ImportRefused {
                written: line.module.clone(),
                from: Some(text.name.clone()),
                mounts: admit.table.home.mounts.clone(),
                why: found.as_ref().err()?.clone(),
            };
            let antts_own = crate::matter::internal::Finding::StatedImportNeitherLoadedNorRefused {
                refused: Box::new(refused.clone()),
            };
            let refusal = crate::plugin::Refusal::new(line.at, refused);
            // (the one reason above that is antt's own)
            let refusal = match available.get(&line.module) {
                Some(_) => refusal,
                None if super::is_builtin_module(&line.module) => refusal,
                None => crate::plugin::Refusal {
                    kind: crate::scope::ScopeErrorKind::Internal,
                    message: crate::message::Message::of(antts_own),
                    ..refusal
                },
            };
            // (with the module for want of which the fill stops, if the loader had none to give)
            let wanting = matches!(available.get(&line.module), Some(Err(_)));
            Some((refusal, wanting.then(|| line.module.clone())))
        });
    let mut admit = admit;
    // (a stated import is a line that names a module)
    admit.led_into(
        (imports.iter())
            .filter_map(|(line, found)| {
                let module = match is_shut(line) {
                    Some((_, module)) => module.clone(),
                    None => found.as_ref().ok()?.module.clone(),
                };
                Some(crate::scope::Walked {
                    module: module.into(),
                    at: line.at,
                    by: crate::scope::Led::ByName,
                })
            })
            .collect(),
    );
    let (lines, mut imports) = (imports, Imports::default());
    for (at, (line, found)) in lines.into_iter().enumerate() {
        let Some((k, module)) = is_shut(&line) else {
            imports.push((line, found));
            continue;
        };
        let why = "its checked file could not be opened, so the check starts over";
        imports.push((line, Err(WhyNot::whole(why))));
        imports.shut.insert(at, *k);
        imports.naming.entry(module.clone()).or_insert(at);
    }
    crate::names::branded(|brand| {
        let mut entry = Entry {
            #[cfg(test)]
            recording: None,
            begun: Vec::new(),
            begun_from: Vec::new(),
            reports_from: Vec::new(),
            sets: Vec::new(),
            held_upto: None,
            accepted: Default::default(),
            namespaces: Default::default(),
            builders: Default::default(),
            identity: Identity::new(),
            table: std::marker::PhantomData,
            plugins: plugins.clone(),
            own_syntax: (text.plugin.as_ref())
                .map_or(Vec::new(), |supplied| supplied.syntax.clone()),
            opens: Vec::new(),
            noted: Vec::new(),
            told_of_telescopes: Vec::new(),
            blocks: BlocksSoFar::default(),
            header: Default::default(),
            printing: printer.then(Default::default),
            // (the stated lines' tickets are given out before the plug-in is handed the table)
            handles: ahead.to_vec(),
            admit,
            scope_globals: std::mem::take(scope_globals),
            module: text.name.clone(),
            prim_exports: Arc::clone(prim_exports),
            named_with_no_line: super::prelude::named_with_no_line(available),
            cache_unwritten: None,
            imports,
            at_rows: 0,
            asked: Default::default(),
            imported: Vec::new(),
            nodes: None,
            opened_for_nothing: Vec::new(),
            exports: Vec::new(),
            sealed: Default::default(),
            stack,
        };
        entry.begin(&text.name);
        let (mut children, header_homes) =
            (header.given_children.clone(), Arc::clone(&header.homes));
        children.retain(|child| !header.leading_nowhere.contains(&child.name));
        let failed = failed.or_else(|| entry.bring(uses, reads, available, header).err());
        if let Some(kept) = &mut entry.printing {
            kept.headed(&children, uses);
        }
        let (failed, waits_on) = failed.unzip();
        let tables = entry
            .imports
            .iter()
            .filter_map(|(_, found)| found.as_ref().ok());
        let shut = (entry.imports.shut.values()).map(|k| crate::scope::FileId(*k as u32 + 1));
        let may_cite = MayCite::new(
            (entry.admit.file, shut.collect()),
            tables.map(Arc::clone).collect(),
        );
        entry.admit.may_cite = Some(may_cite);
        // (the print goes through all their tables)
        if printer {
            entry.open_what_is_shut(None);
        }
        entry.admit.privacy = Some(Privacy::new(
            entry.admit.file,
            &text.name,
            Arc::clone(&header_homes),
        ));
        let filled = match (failed, plugins.of_module(&text.name)) {
            (Some(refused), _) => Err(refused),
            (None, Some(plugin)) => {
                let mut names = NameTable::new(&text.src, brand);
                ahead.iter().for_each(|handle| _ = names.place(*handle));
                let back = crate::names::Back::default();
                names.gives_back_to(&back);
                let filling = crate::plugin::Filling::new(&mut entry, stretches, &text.src);
                let filled = plugin.fill(&text.name, filling, names);
                let toks = back.lock().expect("no panic under this lock");
                let tk = Toks::new(&text.src, &toks);
                entry.admit.settle(tk, &mut entry.scope_globals);
                entry.admit.lists_all_that_was_caught();
                filled
            }
            (None, None) => Err(crate::plugin::Refusal {
                kind: crate::scope::ScopeErrorKind::Internal,
                ..crate::plugin::Refusal::new(
                    Span::default(),
                    crate::elab::error::blaming_antt(format_args!(
                        "module `{}` is to be filled by a plug-in, and the session has none for it",
                        text.name
                    )),
                )
            }),
        };
        let stopped = filled.err().map(|r| {
            // (A place outside the text is moved to its start. So is a ticket that the entry has not heard of: one that was asked for after
            // the plug-in's last call with its table.)
            let known = r.at.is_a_place_of(&text.src, entry.handles.len());
            let span = if known { r.at } else { Span::at(0) };
            ElabError::from(ScopeError {
                span,
                message: r.message,
                kind: r.kind,
            })
        });
        if let (Some(_), Some(kept)) = (&stopped, &mut entry.printing) {
            kept.ends_early();
        }
        let printed = entry.print_what_was_kept();
        let exports = entry.exports();
        let globals = crate::scope::Looks::new(&entry.scope_globals, &entry.admit.looked_at);
        if (entry.admit.may_cite.as_ref()).is_some_and(|it| it.wants_all(globals, &entry.asked)) {
            entry.open_what_is_shut(None);
        }
        *scope_globals = entry.scope_globals;
        if let Some(may_cite) = entry.admit.may_cite.take() {
            let globals = crate::scope::Looks::new(scope_globals, &entry.admit.looked_at);
            may_cite.write_down(globals, &entry.asked);
        }
        Filled {
            stopped,
            waits_on: waits_on.flatten(),
            exports,
            asked: entry.asked.taken(),
            admit: entry.admit,
            printed,
            handles: entry.handles,
        }
    })
}

/// What [`fill`] gives back.
pub(super) struct Filled {
    /// the module's state, with the groups' reports in it
    pub admit: Elaborating,
    /// the error that stopped the module, if one did
    pub stopped: Option<ElabError>,
    /// if it stopped because the loader had no such module to give: the module, as the stated import or the `use` line writes it
    /// ([`crate::scope::Scoper::waits_on`])
    pub waits_on: Option<String>,
    /// the module's whole table
    pub exports: ModuleExports,
    /// what was asked of other modules' tables on the way ([`crate::scope::Asked::taken`])
    pub asked: std::collections::BTreeMap<String, [crate::scope::AskedOfView; 2]>,
    /// the module's print, if the entry was given a printer
    pub printed: Option<crate::print::Printed>,
    /// [`ModuleReport::handles`]
    pub handles: Vec<crate::span::Handle>,
}

/// The fields of these names in [`Submitted`].
pub struct Minted<'t> {
    pub minted: Vec<(NameRef<'t>, crate::ast::GlobalId)>,
    pub generated: Vec<(crate::names::GeneratedRef<'t>, crate::ast::GlobalId)>,
    pub refused: Option<ScopeError>,
}

/// What the loader tells the scope checker that reads the `use` lines of a module whose lines are data ([`Entry::bring`]): that part of
/// what it tells a text's scope checker which bears on `use` lines.
pub(super) struct ForTheHeader {
    /// [`crate::scope::Scoper::with_private_links`]
    pub private_links: Vec<String>,
    /// [`crate::scope::Scoper::with_given_children`], each with whether it is `pub`
    pub given_children: Vec<super::Child>,
    /// those of them that are no module and have no child, if the module is printed: a text's `mod` line for one is refused, so the print has none
    pub leading_nowhere: Vec<String>,
    /// [`crate::scope::Scoper::with_homes`]
    pub homes: Arc<crate::hash::Map<crate::scope::FileId, String>>,
    /// [`crate::scope::Scoper::with_mod_lines_for_the_leaves`]
    pub mod_lines: Option<Arc<super::tree::ModLines>>,
    /// The stated imports whose modules are opened when the plug-in asks for them, as written: each module's number in the graph, and its name.
    pub shut: crate::hash::TextMap<String, (usize, String)>,
}

/// Which globals the groups of a module that its plug-in fills may cite ([`Elaborating::may_cite`]). The rule goes by the FILE that
/// declares the global, which is to be one of these:
/// 1. the module's own, the prelude's, or that of an import that is stated for the module;
/// 2. the file of a global that a row of a stated import's table denotes, in the view that the module has of that table. So
///    what a stated import passes on by `pub use`, through however many modules, may be cited where a text with the same import could name it;
/// 3. that of a module that a stated import's own text imports, where that import is a plug-in's module: uses of its syntax may cite that;
/// 4. the file of a MODULE that a row of a stated import's table denotes, and what that module's table shows in turn by the second
///    kind and by this one, and so on down. So after `pub use a.b` in the stated import `M`, what a text writes as `M.b.x` may be cited.
///
/// The second and fourth are LOOSER than what a text is held to. Once a row shows one name of a file, or denotes its module, every global
/// of that file may be cited, shown or not. That lets through the constructors, fields and members of a type that is passed on, which have no rows of their own. It
/// also lets through what no text could name: a public item that no table shows. (A PRIVATE item of another module is refused before this is asked:
/// [`Privacy`].) A plug-in is trusted.
///
/// A yes of the second, third or fourth kind rests on looks at tables, and no read of the group's holds them. So each is
/// noted as it is given, and is written down when the module is filled ([`MayCite::write_down`]). A no need not be: it refuses the
/// group, and no refusal is held by reads: it is worded anew, or kept under all that its module reaches.
///
/// The fourth kind is looked for only where the others say no, so a citation that the others let through pays nothing for it.
pub(super) struct MayCite {
    /// the tables of the imports that are stated for the module, in the order in which they are stated
    tables: Vec<Arc<ModuleExports>>,
    /// `false` while some are shut ([`Imports::shut`]): then `tables` has the others, in any order, and a no is no answer
    has_all: bool,
    /// the files of the first kind
    stated: crate::hash::Set<crate::scope::FileId>,
    /// the files of the third kind
    reached: crate::hash::Set<crate::scope::FileId>,
    /// the files of the second and the third kind of which a global was cited
    went_by: std::cell::RefCell<std::collections::BTreeSet<crate::scope::FileId>>,
    /// the files of the fourth kind of which a global was cited, each with the looks that led to it ([`MayCite::through_modules`])
    went_down: std::cell::RefCell<std::collections::BTreeMap<crate::scope::FileId, Looked>>,
}

/// Looks at tables, one after another: each is a table and the spelling of a row of it.
type Looked = Vec<(Arc<ModuleExports>, String)>;

/// What holds a tree that no scope check of antt's made to PRIVACY ([`Elaborating::privacy`]). Such a tree cites items by
/// their ids: the groups that a plug-in fills a module with, and what a plug-in builds for a use of its syntax in a text.
///
/// THE RULE. Another module's item may be cited only if privacy would let a text name it: its declaration is `pub`, and so is a field;
/// or the citing module is the item's own or stands below it. (A function that a `where` block binds has no row, and so no id.)
/// For what a plug-in builds for a use of syntax, the module that exports the syntax counts as a citing module too: the plug-in is handed that
/// module's view of what it imports ([`crate::plugin::Scope::exports`]). That passes every private item at or above the exporter.
///
/// No module's table of exports is asked. Whether a text's declaration is private stands in the elaborator's row of each name that it declares, and
/// `pub use` passes no private row on. An id that stands in the group's tree, or on its
/// `unfolding` line, has a read of its row, whose hash covers that mark and a field's. A no is a refusal, which no read holds.
///
/// It is NOT the whole of what a text is held to. A public item that no table shows this module passes here. [`MayCite`] goes by files, and is not
/// asked at all for a person's file.
pub(super) struct Privacy {
    /// the file of the module whose groups are checked
    own: crate::scope::FileId,
    /// that module's name
    here: String,
    /// the name of the module that each file is ([`crate::scope::Scoper::with_homes`]): of every module of the run's graph, opened or not. The built-in
    /// modules are not among them: what is private to one is refused to every module
    homes: Arc<crate::hash::Map<crate::scope::FileId, String>>,
}

impl Privacy {
    pub(super) fn new(
        own: crate::scope::FileId,
        here: &str,
        homes: Arc<crate::hash::Map<crate::scope::FileId, String>>,
    ) -> Privacy {
        Privacy {
            own,
            here: here.to_string(),
            homes,
        }
    }

    /// Why the item of the row `row` may not be cited, if it may not. `declared_private`: the mark in the elaborator's row.
    /// `exporter`: the module whose syntax the citing node was built for, if it was built for a use of syntax.
    fn refuses(
        &self,
        row: &GlobalEntry,
        declared_private: bool,
        exporter: Option<&str>,
    ) -> Option<String> {
        let hidden =
            declared_private || matches!(row.kind, GlobalKind::Field { public: false, .. });
        if !hidden || row.site.file == self.own {
            return None;
        }
        let home = self.homes.get(&row.site.file);
        let sees_all =
            |viewer: &str| home.is_some_and(|home| ModuleExports::seen_whole_from(home, viewer));
        if sees_all(&self.here) || exporter.is_some_and(sees_all) {
            return None;
        }
        // (a built-in module's file)
        let home = home.map_or("another module".to_string(), |home| {
            format!("`{}`", crate::names::shown(home))
        });
        Some(format!(
            "module `{}` cites `{}`, which is private to {home} and the modules below it: to be cited from here it wants `pub` where it is declared",
            crate::names::shown(&self.here),
            crate::names::shown(&row.name)
        ))
    }
}

/// [`Entry::write_what_was_kept`]'s `how`.
type HowToWrite<'a> = (
    &'a [crate::print::How],
    &'a [crate::print::OfTheWhole],
    &'a crate::hash::TextSet<String>,
);

/// Whether a walk over rows comes to `table` for the first time. A named block has the file of the module around it.
fn is_new(
    table: &ModuleExports,
    files: &mut crate::hash::Set<crate::scope::FileId>,
    blocks: &mut crate::hash::TextSet<String>,
) -> bool {
    match table.block_path() {
        Some(_) => blocks.insert(table.module.clone()),
        None => files.insert(table.file),
    }
}

impl MayCite {
    /// For the module whose file is `own`, with `tables` for its stated imports, but for those whose files are `shut`.
    fn new(
        (own, shut): (crate::scope::FileId, Vec<crate::scope::FileId>),
        tables: Vec<Arc<ModuleExports>>,
    ) -> MayCite {
        let stated: crate::hash::Set<_> = [own, super::PRIM_FILE]
            .into_iter()
            .chain(tables.iter().map(|t| t.file))
            .chain(shut.iter().copied())
            .collect();
        MayCite {
            has_all: shut.is_empty(),
            stated,
            reached: tables.iter().flat_map(|t| MayCite::reached_by(t)).collect(),
            went_by: Default::default(),
            went_down: Default::default(),
            tables,
        }
    }

    /// The table of a text that was shut.
    fn take_in(&mut self, table: Arc<ModuleExports>) {
        self.tables.push(table);
    }

    /// The tables that have a row for a global of one of `files`. None of `files` may be of the first kind: a table's own file is not looked for.
    #[expect(
        clippy::disallowed_methods,
        reason = "as for MayCite::rows: a yes that comes of it is noted and written down"
    )]
    fn showing(
        &self,
        files: &[crate::scope::FileId],
        file_of: impl Fn(crate::ast::GlobalId) -> crate::scope::FileId,
    ) -> impl Iterator<Item = &Arc<ModuleExports>> {
        self.tables.iter().filter(move |table| {
            let shows = |file| table.other_files(&file_of).binary_search(file).is_ok();
            files.iter().any(shows)
        })
    }

    /// `files`, less those that declare a global of a row that was asked for.
    fn not_asked_for(
        &self,
        mut files: std::collections::BTreeSet<crate::scope::FileId>,
        globals: crate::scope::Looks<'_>,
        asked: &crate::scope::Asked,
    ) -> std::collections::BTreeSet<crate::scope::FileId> {
        let all = Vec::from_iter(files.iter().copied());
        for table in self.showing(&all, |g| globals.file_of(g)) {
            for g in asked.has_asked_for(table) {
                files.remove(&globals.file_of(g));
            }
        }
        files
    }

    /// The files that are of the fourth kind by rows that were all asked for.
    #[expect(
        clippy::disallowed_fields,
        reason = "it follows only rows that were asked for"
    )]
    fn led_to(
        &self,
        globals: crate::scope::Looks<'_>,
        asked: &crate::scope::Asked,
    ) -> crate::hash::Set<crate::scope::FileId> {
        let (mut seen, mut todo) = (self.stated.clone(), self.tables.clone());
        let (mut all, mut blocks) = (crate::hash::Set::new(), crate::hash::TextSet::default());
        while let Some(table) = todo.pop() {
            for row in &table.modules {
                if asked.has_asked(&table, row.spelling.characters())
                    && is_new(&row.table, &mut seen, &mut blocks)
                {
                    let its = asked.has_asked_for(&row.table).into_iter();
                    all.extend(its.map(|g| globals.file_of(g)).chain([row.table.file]));
                    todo.push(Arc::clone(&row.table));
                }
            }
        }
        all
    }

    /// Whether [`MayCite::write_down`] could go by a table that is still shut: some citation was let through by no row that was asked for.
    fn wants_all(&self, globals: crate::scope::Looks<'_>, asked: &crate::scope::Asked) -> bool {
        !self.has_all
            && !(self.not_asked_for(self.went_by.borrow().clone(), globals, asked)).is_empty()
    }

    /// The looks by which `file` is of the fourth kind, if it is: the rows that denote modules, from a stated import's table down, and
    /// last, unless `file` is that of the last module itself, a row of that module's table that denotes a global of `file`. Of several
    /// ways the one with the fewest looks. Of those, one that ends in an item's row comes first; then the order of the stated imports and
    /// of the rows decides.
    #[expect(
        clippy::disallowed_fields,
        reason = "as for MayCite::rows: a yes that comes of it is noted and written down, look by look"
    )]
    fn through_modules(
        &self,
        file: crate::scope::FileId,
        file_of: impl Fn(crate::ast::GlobalId) -> crate::scope::FileId,
    ) -> Option<Looked> {
        // (level by level; a module is gone into once, by the first way that leads to it. The first kind has said no to the stated files)
        let (mut seen, mut blocks) = (self.stated.clone(), crate::hash::TextSet::default());
        let mut level: Vec<(Arc<ModuleExports>, Looked)> =
            (self.tables.iter().map(|t| (Arc::clone(t), Vec::new()))).collect();
        while !level.is_empty() {
            let mut next = Vec::new();
            for (table, looked) in &level {
                for row in &table.modules {
                    if !is_new(&row.table, &mut seen, &mut blocks) {
                        continue;
                    }
                    let mut looked = looked.clone();
                    looked.push((Arc::clone(table), row.spelling.to_string()));
                    if row.table.file == file {
                        return Some(looked);
                    }
                    next.push((Arc::clone(&row.table), looked));
                }
            }
            for (table, looked) in &mut next {
                if let Some(row) = table.names.iter().find(|row| file_of(row.global) == file) {
                    looked.push((Arc::clone(table), row.spelling.clone()));
                    return Some(std::mem::take(looked));
                }
            }
            level = next;
        }
        None
    }

    /// Every row of `tables` that denotes a global, with its table and the file that declares the global: table by table, and
    /// within a table in the order of the spellings.
    #[expect(
        clippy::disallowed_fields,
        reason = "it goes through the stated imports' tables. Nothing comes of that but a yes to a citation, which is noted (MayCite::lets_through) and written down (MayCite::write_down), or a refusal"
    )]
    fn rows<'t>(
        tables: &'t [Arc<ModuleExports>],
        globals: crate::scope::Looks<'t>,
    ) -> impl Iterator<
        Item = (
            &'t ModuleExports,
            &'t crate::scope::Import,
            crate::scope::FileId,
        ),
    > {
        tables.iter().flat_map(move |t| {
            (t.names.iter()).map(move |row| (&**t, row, globals.file_of(row.global)))
        })
    }

    /// The files of the modules that `table`'s module's own text imports, if it is a plug-in's module.
    #[expect(
        clippy::disallowed_fields,
        reason = "as for MayCite::rows: a yes that comes of it is noted and written down"
    )]
    fn reached_by(table: &ModuleExports) -> impl Iterator<Item = crate::scope::FileId> {
        table.reach.names().map(|(_, _, file)| file)
    }

    /// Whether a global that `file` declares may be cited. `file_of`: the file that declares a global.
    fn lets_through(
        &self,
        file: crate::scope::FileId,
        file_of: impl Fn(crate::ast::GlobalId) -> crate::scope::FileId,
    ) -> bool {
        if self.stated.contains(&file) {
            return true;
        }
        if self.went_by.borrow().contains(&file) || self.went_down.borrow().contains_key(&file) {
            return true;
        }
        if self.reached.contains(&file) || self.showing(&[file], &file_of).next().is_some() {
            self.went_by.borrow_mut().insert(file);
            return true;
        }
        let looked = self.has_all.then(|| self.through_modules(file, file_of));
        let Some(looked) = looked.flatten() else {
            return false;
        };
        self.went_down.borrow_mut().insert(file, looked);
        true
    }

    /// Sees to it that `asked`, the list of what was asked of other modules' tables on the filled module's behalf, holds each look by which
    /// a citation was let through.
    ///
    /// A file that is shown wants ONE row that denotes a global of it. What is recorded of a row's spelling has the name of what the row
    /// denotes, which says its module ([`crate::scope::Looks::file_of`]): so the yes stands while the record does. If such a row
    /// has been asked for already, nothing is added. That is so for every id that the plug-in has from a table of a stated import, from an item
    /// that it has from one, or from a term that antt read for it. So such a module is held to what was asked and to no other row, and its
    /// file keeps its bytes while other names come to be passed on. Otherwise the first such row counts as asked for. (Then the plug-in
    /// has the id from elsewhere. The file's bytes move if a row of that file comes that stands before.)
    ///
    /// Which modules a table reaches is under the hash of the whole table and under nothing else: so such a table counts whole.
    ///
    /// Nothing is added for a file to which rows lead that were all asked for, whichever kind let it through.
    fn write_down(self, globals: crate::scope::Looks<'_>, asked: &crate::scope::Asked) {
        let file_of = |g| globals.file_of(g);
        let (mut went_by, mut went_down) = (self.went_by.take(), self.went_down.take());
        if !(went_by.is_empty() && went_down.is_empty()) {
            let held = self.led_to(globals, asked);
            went_by.retain(|file| !held.contains(file));
            went_down.retain(|file, _| !held.contains(file));
        }
        let (shown, reached): (std::collections::BTreeSet<_>, _) = (went_by.into_iter())
            .partition(|file| self.showing(&[*file], file_of).next().is_some());
        let mut shown = self.not_asked_for(shown, globals, asked);
        let left = Vec::from_iter(shown.iter().copied());
        for table in self.showing(&left, file_of) {
            for (table, row, file) in MayCite::rows(std::slice::from_ref(table), globals) {
                if shown.remove(&file) {
                    asked.named(table, &row.spelling);
                }
            }
        }
        for table in &self.tables {
            if MayCite::reached_by(table).any(|file| reached.contains(&file)) {
                asked.all_of(table);
            }
        }
        // (What is recorded of a spelling says which module or global its rows denote, and whether they are `pub`. A look that was asked
        // already, as by a term that antt read for the plug-in, adds nothing.)
        for (table, spelling) in went_down.into_values().flatten() {
            asked.named(&table, &spelling);
        }
    }
}

/// Enter `declared` unadmitted and report the group rejected with `err`: under its first name, or,
/// if it has none, under no name, as a scope error outside any group is reported. `marked`: [`crate::scope::Sealing::marks`].
fn refuse(
    admit: &mut Elaborating,
    tk: Toks<'_>,
    table: &mut GlobalTable,
    (declared, marked): (&[Row], (bool, bool)),
    err: &ScopeError,
) -> Vec<(crate::token::TokIx, crate::ast::GlobalId)> {
    table.mark_ahead(declared, marked);
    let first = declared.first().map(|(t, _, _)| *t);
    if first.is_none() {
        reject_under_no_name(admit, err);
    }
    // (the file of the module in hand: not only a checked file's groups come here, but also those of
    // an imported module that imports syntax)
    let file = admit.file;
    admit.unscoped(tk, table, file, first, declared, err)
}

/// Report a group rejected with `err` under no name.
fn reject_under_no_name(admit: &mut Elaborating, err: &ScopeError) {
    let mut d = DeclReport::new(
        String::new(),
        crate::report::DeclKind::None,
        err.span,
        super::Status::Rejected,
    );
    d.errors = vec![err.clone().into()];
    admit.decls.push(d.settled());
}

/// For a FILE check (`check_entry_file`), whose groups antt's own scope checker hands to the
/// file's state directly: `Elaborating::admit` calls this first for each group. `None`: the group
/// passed [`check_group`] and is admitted as ever. `Some`: it failed, and was entered unadmitted
/// and reported rejected here ([`refuse`]); these are the ids for the scope checker to declare, and
/// the file's check goes on to its next group. It is a call that has returned before any
/// elaboration starts, so that no frame of the checks is on the stack when a declaration recurses:
/// a declaration refused at the stack budget stops where it stopped before the checks existed
/// (measured on one such program when this was written).
#[inline(never)]
pub(super) fn refused(
    admit: &mut Elaborating,
    tk: Toks<'_>,
    table: &mut GlobalTable,
    group: &Scoped,
    maker: Maker,
) -> Option<Vec<(crate::token::TokIx, crate::ast::GlobalId)>> {
    #[cfg(test)]
    let spoiled = spoiled_for_a_test(admit, tk, group);
    #[cfg(test)]
    let group = spoiled.as_ref().unwrap_or(group);
    let stack = admit.globals.limits().stack;
    let rows = Some((admit.privacy.as_ref(), &admit.table));
    let held_to = (admit.may_cite.as_ref(), rows);
    let err = check_group(tk, table, group, maker, held_to, stack).err()?;
    let (declared, _, _) = usable_rows(tk, declared_of(group));
    let declared = (&declared[..], group.sealing.marks());
    Some(refuse(admit, tk, table, declared, &err))
}

/// For the crate's tests of what a FILE check does with a malformed group: under the fault
/// `FaultAt::SpoiledGroup` the named group comes back with its first mention of a global moved
/// past the session's rows, as a bug in the scope checker might leave it.
#[cfg(test)]
fn spoiled_for_a_test(admit: &Elaborating, tk: Toks<'_>, group: &Scoped) -> Option<Scoped> {
    let first = group.declared_names().first().map(|t| tk.text(*t))?;
    if !admit.cx().faulted(super::FaultAt::SpoiledGroup, first) {
        return None;
    }
    let mut g = group.clone();
    let k = (0..g.ast.len() as u32)
        .find(|k| {
            matches!(
                g.ast.get(crate::ast::TmRef(*k)),
                crate::ast::Tm::Head(crate::ast::Head::Global(..))
            )
        })
        .expect("the test's group mentions a global");
    g.ast.replace(
        crate::ast::TmRef(k),
        crate::ast::Tm::Head(crate::ast::Head::global(crate::ast::GlobalId(u32::MAX - 7))),
    );
    Some(g)
}

/// What a front end's outermost loop needs of the session, so that its lowering can be tested
/// against [`testing::RecordingSession`] with no kernel behind it. [`Entry`] is the real one, and so
/// is what a plug-in fills a module through ([`crate::plugin::Filling`]). The
/// export sets a front end resolves spellings against ([`Entry::prelude`], [`Entry::imports`])
/// are not part of it: hand them to the lowering as data.
pub trait Session<'t> {
    /// [`Entry::submit`].
    fn submit(&mut self, names: &NameTable<'_, 't>, group: &Built<'t>) -> Submitted<'t>;
    /// [`Entry::submit_refused`].
    fn submit_refused(
        &mut self,
        names: &NameTable<'_, 't>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t>;
    /// [`Entry::submit_refused_group`]. (Provided: a session that prints nothing has no use for the group.)
    fn submit_refused_group(
        &mut self,
        names: &NameTable<'_, 't>,
        _begun: &crate::build::Group<'t>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t> {
        self.submit_refused(names, declared, err)
    }
    /// [`Entry::global`].
    fn global(&self, g: crate::ast::GlobalId) -> Option<&GlobalEntry>;
}

impl<'t> Session<'t> for Entry<'t> {
    fn submit(&mut self, names: &NameTable<'_, 't>, group: &Built<'t>) -> Submitted<'t> {
        Entry::submit(self, names, group)
    }

    fn submit_refused(
        &mut self,
        names: &NameTable<'_, 't>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t> {
        Entry::submit_refused(self, names, declared, err)
    }

    fn submit_refused_group(
        &mut self,
        names: &NameTable<'_, 't>,
        begun: &crate::build::Group<'t>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t> {
        Entry::submit_refused_group(self, names, begun, declared, err)
    }

    fn global(&self, g: crate::ast::GlobalId) -> Option<&GlobalEntry> {
        Entry::global(self, g)
    }
}

impl<'t> Session<'t> for crate::plugin::Filling<'_, 't> {
    fn submit(&mut self, names: &NameTable<'_, 't>, group: &Built<'t>) -> Submitted<'t> {
        crate::plugin::Filling::submit(self, names, group)
    }

    fn submit_refused(
        &mut self,
        names: &NameTable<'_, 't>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t> {
        crate::plugin::Filling::submit_refused(self, names, declared, err)
    }

    fn submit_refused_group(
        &mut self,
        names: &NameTable<'_, 't>,
        begun: &crate::build::Group<'t>,
        declared: &[Declared<'t>],
        err: ScopeError,
    ) -> Submitted<'t> {
        crate::plugin::Filling::submit_refused_group(self, names, begun, declared, err)
    }

    fn global(&self, g: crate::ast::GlobalId) -> Option<&GlobalEntry> {
        crate::plugin::Filling::global(self, g)
    }
}

/// For a front end's own tests.
pub mod testing {
    use super::{Built, Declared, GlobalEntry, Identity, Maker, Session, Submitted};
    use crate::names::NameTable;
    use crate::scope::{FileId, GlobalKind, GlobalTable, ScopeError, ScopedKind, Site};

    /// A session that elaborates nothing. It makes every check that the real one makes but one: that a
    /// name is no module begun or imported in the entry, or a dotted prefix of one
    /// ([`super::Entry::submit`]), because a [`Session`] can neither begin nor import a module. (It also refuses an `open` of a record
    /// that has no fields since it was refused, which the real one skips.) It mints the names
    /// that the real one would, in the real one's order ([`Submitted::minted`]). It keeps
    /// every group the checks passed. Ids are opaque: the real session's start after the prelude's
    /// and the imports' rows, and it enters rows of its own between and after a group's declared
    /// names, so a test never assumes a number or that ids are
    /// contiguous.
    pub struct RecordingSession<'t> {
        /// the budget of the thread that it is used on, as an entry has one
        stack: antt_terms::StackBudget,
        table: GlobalTable,
        /// the groups that the checks passed, in order
        pub submitted: Vec<Built<'t>>,
        /// the groups turned away, in order: what each would have declared, and why. A group that
        /// the checks refused or rejected whole has an empty list here; its names are in the table
        /// all the same. (For one rejected whole [`Submitted::refused`] is `None`, as it is from the
        /// real session: the mistake is the text's.)
        pub refused: Vec<(Vec<Declared<'t>>, ScopeError)>,
        /// as the real session's ([`Entry::submit`])
        blocks: super::BlocksSoFar,
        /// how many builders it has made
        builders: u32,
        /// what tells it from every entry and every other recording session
        identity: Identity,
    }

    impl<'t> RecordingSession<'t> {
        /// An empty session. `stack`: the budget under which it checks the groups and its builders
        /// build them, as the real session's.
        pub fn on_stack(stack: antt_terms::StackBudget) -> RecordingSession<'t> {
            RecordingSession {
                stack,
                table: Default::default(),
                submitted: Vec::new(),
                refused: Vec::new(),
                blocks: Default::default(),
                builders: 0,
                identity: Default::default(),
            }
        }

        /// A builder with block numbers of its own among this session's, as
        /// [`super::Entry::builder`] gives one. What it makes is for this session alone: an
        /// [`super::Entry`] refuses it, as this session refuses what an entry's builder made.
        pub fn builder(&mut self) -> crate::build::Builder<'t> {
            let nth = self.builders;
            self.builders = nth.saturating_add(1);
            crate::build::Builder::nth(self.stack, nth, self.identity.clone())
        }

        /// (tests) What tells it from every entry, for [`Built::from_scoper`].
        #[cfg(test)]
        pub(crate) fn identity(&self) -> &Identity {
            &self.identity
        }

        /// A row of the session's own before any group: a prelude's or an import's name for the
        /// test's export sets, so that ids the lowering resolves to are rows here.
        pub fn seed(&mut self, name: &str, kind: GlobalKind) -> crate::ast::GlobalId {
            self.table.push(GlobalEntry {
                name: name.to_string(),
                kind,
                site: Site {
                    file: FileId(u32::MAX),
                    span: crate::span::Span::at(0),
                },
            })
        }

        fn mint(
            &mut self,
            names: &NameTable<'_, 't>,
            rows: &[(crate::token::TokIx, GlobalKind, Option<crate::span::Span>)],
            refused: Option<ScopeError>,
        ) -> Submitted<'t> {
            let tk = names.toks();
            let (usable, _, _) = super::usable_rows(tk, rows.to_vec());
            let minted = crate::scope::enter_unscoped(tk, &mut self.table, FileId(0), &usable);
            let (minted, generated) = super::by_origin(names, minted);
            Submitted {
                minted,
                generated,
                reports: Vec::new(),
                refused,
                installed: false,
                fields_opened: None,
            }
        }
    }

    impl<'t> Session<'t> for RecordingSession<'t> {
        fn submit(&mut self, names: &NameTable<'_, 't>, group: &Built<'t>) -> Submitted<'t> {
            if let Some(err) = group.of_another(&self.identity) {
                self.refused.push((Vec::new(), err.clone()));
                return self.mint(names, &[], Some(err));
            }
            let g = group.scoped();
            if self.blocks.entered_again_by(g) {
                let (declared, _, _) = super::usable_rows(names.toks(), super::declared_of(g));
                let err = super::BlocksSoFar::refusal(names.toks(), &declared);
                self.refused.push((Vec::new(), err.clone()));
                return self.mint(names, &super::declared_of(g), Some(err));
            }
            // (rejected whole, as the text's mistake: `Submitted::refused` stays `None`, as in the
            // real session, which asks this first too)
            if let Some(err) = super::level_sign(names.toks(), g) {
                self.refused.push((Vec::new(), err));
                return self.mint(names, &super::declared_of(g), None);
            }
            if let Err(err) = super::check_group(
                names.toks(),
                &self.table,
                g,
                Maker::FrontEnd,
                (None, None),
                self.stack,
            ) {
                self.refused.push((Vec::new(), err.clone()));
                return self.mint(names, &super::declared_of(g), Some(err));
            }
            self.submitted.push(group.clone());
            // (a `mutual` block that the real session refuses on its syntax: the other order; and an
            // `open`, which declares nothing)
            if !super::super::declares_ahead(names.toks(), g) {
                return self.mint(names, &super::declared_of(g), None);
            }
            // what the real session enters for a group it goes on to elaborate, whether it then
            // admits or rejects it: each declaration's own names, a record's fields after the
            // record, member by member
            let con = GlobalKind::Con {
                sort: crate::ast::GlobalId(0),
            };
            let mut rows = Vec::new();
            let mut todo = vec![g];
            while let Some(g) = todo.pop() {
                match &g.kind {
                    ScopedKind::Mutual(ms) => todo.extend(ms.iter().rev()),
                    ScopedKind::Record(r) => {
                        rows.push((r.name, GlobalKind::Record, None));
                        // (the record's id: the next row)
                        #[expect(
                            clippy::disallowed_fields,
                            reason = "the session of the tests that elaborates nothing, over a table of its own: no cache"
                        )]
                        let record = crate::ast::GlobalId(
                            (self.table.entries.len() + rows.len() - 1) as u32,
                        );
                        for (k, (f, _)) in r.fields.iter().enumerate() {
                            let fixity = r.field_fixities.get(k).copied().flatten();
                            let kind = GlobalKind::Field {
                                record,
                                index: k as u32,
                                fixity,
                                public: r.field_public.get(k).copied().unwrap_or(true),
                                opened: r.opened(k),
                            };
                            rows.push((*f, kind, None));
                        }
                    }
                    ScopedKind::Data(d) => {
                        rows.push((d.name, GlobalKind::Sort, None));
                        rows.extend(
                            (d.cons.iter().flat_map(|c| c.names.iter())).map(|t| (*t, con, None)),
                        );
                    }
                    ScopedKind::Function { .. }
                    | ScopedKind::Open { .. }
                    | ScopedKind::Ruleset { .. } => {
                        rows.extend(super::declared_of(g));
                    }
                }
            }
            self.mint(names, &rows, None)
        }

        fn submit_refused(
            &mut self,
            names: &NameTable<'_, 't>,
            declared: &[Declared<'t>],
            err: ScopeError,
        ) -> Submitted<'t> {
            let (rows, err, refused) = super::refused_inputs(names.toks(), declared, err);
            self.refused.push((declared.to_vec(), err));
            self.mint(names, &rows, refused)
        }

        #[expect(
            clippy::disallowed_fields,
            reason = "the session of the tests that elaborates nothing, over a table of its own: no cache"
        )]
        fn global(&self, g: crate::ast::GlobalId) -> Option<&GlobalEntry> {
            self.table.entries.get(g.0 as usize)
        }
    }
}

/// The half of [`Entry::clash`] that is a function of the group alone: a level parameter named like a
/// sign of level expressions. (antt's own scope checker refuses the same; a token outside the table
/// is [`check_group`]'s to refuse.)
fn level_sign(tk: Toks<'_>, group: &Scoped) -> Option<ScopeError> {
    /// the level names of `group` and, of a `mutual` block, of its members (whose own they are:
    /// the wrapper lists only the enclosing modules')
    fn levels(group: &Scoped, out: &mut Vec<crate::token::TokIx>) {
        out.extend(&group.levels);
        if let crate::scope::ScopedKind::Mutual(ms) = &group.kind {
            ms.iter().for_each(|m| levels(m, out));
        }
    }
    let mut level_names = Vec::new();
    levels(group, &mut level_names);
    let in_table = |t: &&crate::token::TokIx| {
        t.ix() < tk.tokens().end() as usize && tk.is_a_place(tk.span(**t))
    };
    (level_names.iter().filter(in_table))
        .find_map(|t| Some((*t, crate::names::no_level_name(tk.text(*t))?)))
        .map(|(t, why)| ScopeError {
            span: tk.span(t),
            message: why,
            kind: crate::scope::ScopeErrorKind::Scope,
        })
}

/// The names a group declares, each with its kind, as [`crate::scope::enter_unscoped`] wants them
/// and as the scope checker gives them for a group it refused (`Scoper::group_names`): a data
/// declaration's sort and constructors; a record, not its fields.
pub(super) fn declared_of(group: &Scoped) -> Vec<(crate::token::TokIx, GlobalKind, Option<Span>)> {
    use crate::scope::ScopedKind;
    let con = GlobalKind::Con {
        sort: crate::ast::GlobalId(0),
    };
    match &group.kind {
        ScopedKind::Function { name, .. } => vec![(*name, group.sealing.kind(), None)],
        ScopedKind::Data(d) => std::iter::once((d.name, GlobalKind::Sort, None))
            .chain((d.cons.iter().flat_map(|c| c.names.iter())).map(|t| (*t, con, None)))
            .collect(),
        ScopedKind::Record(r) => vec![(r.name, GlobalKind::Record, None)],
        ScopedKind::Mutual(ms) => ms.iter().flat_map(declared_of).collect(),
        ScopedKind::Open { defines, .. } => (defines.iter())
            .map(|name| (*name, GlobalKind::Def, None))
            .collect(),
        ScopedKind::Ruleset { name, .. } => vec![(*name, GlobalKind::Set, None)],
    }
}

// ------------------------------------------------------------------ what the session checks

/// What the session holds a group to before it admits it: the facts about its own tables and
/// about the lent names that the group's maker cannot be trusted on, whoever made it: the surface
/// builder ([`crate::build`]) refuses some misuses as nodes are made, and this is the rest. antt's
/// own scope checker's groups pass through it too, so a failure there is a bug in antt and says
/// so.
///
/// Checked: the spans of nodes, clauses, faces, tubes, patterns and markers, and the name tokens
/// of binders, fields, patterns, holes, dimensions and declared names, lie in the lent text (a
/// range on character boundaries; a token the table has); every reference to another node, inside
/// the arena or held outside it, is a node of the group's arena, and no term is part of itself;
/// every global id, in a term or on an `unfolding` line, is a row, and
/// every member of a constructor's candidate set, in a head, an operator's head or a pattern,
/// is a constructor's row, and no two of a set are of one data type; a global
/// named outright, in a head or an operator's head, is not a constructor's row, nor a tactic's; a call of a tactic names a
/// tactic's row, one of its shapes, and as many arguments as the shape takes; a data type declares no
/// constructor name twice; a derived definition is named of a data type, and for one of its own
/// constructors; what an `open` names as its record type is one, and its list is not empty, names fields of that record, and brings no
/// name twice; the group lists at least as many
/// level names as the enclosing modules declare level parameters in all, an `open` and a `ruleset` no more than that, and every level parameter
/// index is below the length of that list; every mention of a member of the group not admitted yet
/// is by the token that declares it, is not of a record's field, and is of a `where`-function only in that function's own clauses;
/// every mention of a `where`-function names one of the clause it
/// stands in, declared before it, so none stands in the signature, and no token declares two `where`-functions, or one and a member; a `mutual` block's
/// members are functions
/// and data declarations and its wrapper holds nothing else; a record has one fixity entry per
/// field; an operator's head is not a hole with contents, and no name of an `open` is left
/// unrewritten; a generated name stands only as a binder's (no implicit one's, no record field's,
/// no product component's) or, if made by `NameTable::generated`, as a function's or a
/// `where`-function's; every use of a local
/// variable is bound by an enclosing binder; no name is made a binder inside its own binder's
/// scope; and a name that binds an instance does so wherever it binds in the group.
///
/// The last three are asked of the incremental key's walk, which knows which form binds what
/// (`incr/key.rs` `GroupKey::scoping_fault_and_binders`). The checks before them are work lists, except that
/// [`Checks::group`] recurses once for each `where` block nested in another. The key's walk
/// recurses as deep as the group nests. Both check `stack`; a group too deep for either is refused.
///
/// Not checked here: the arity of a clause's patterns (the compiler of matches reports clauses of
/// differing arity to the user).
fn check_group(
    tk: Toks<'_>,
    table: &GlobalTable,
    group: &Scoped,
    maker: Maker,
    (may_cite, rows): (Option<&MayCite>, Option<Rows<'_>>),
    stack: antt_terms::StackBudget,
) -> Result<Fine, ScopeError> {
    stack.check_thread();
    // (with the names of its clauses' `where`-functions, at any depth: one may call itself; a member
    // whose own token is outside the table is refused where it is declared)
    let n = tk.tokens().end() as usize;
    let members: crate::hash::Set<crate::token::TokIx> = (group.members().into_iter())
        .filter(|m| m.ix() < n && tk.is_a_place(tk.span(*m)))
        .collect();
    use crate::scope::ScopedKind;
    let (mut helpers, mut todo) = (Vec::new(), vec![group]);
    while let Some(g) = todo.pop() {
        match &g.kind {
            ScopedKind::Function { clauses, .. } => {
                for w in clauses.iter().flat_map(|c| &c.where_) {
                    helpers.extend(w.declared_names());
                    todo.push(w);
                }
            }
            ScopedKind::Mutual(members) => todo.extend(members),
            _ => {}
        }
    }
    helpers.sort_unstable();
    let checks = Checks {
        tk,
        table,
        members: &members,
        helpers: &helpers,
        inside: Default::default(),
        in_a_where_block: Default::default(),
        fields: match &group.kind {
            ScopedKind::Record(r) => r.fields.iter().map(|(t, _)| *t).collect(),
            _ => Vec::new(),
        },
        maker,
        may_cite,
        rows,
        by: Default::default(),
        stack,
    };
    checks.group(group, &[])?;
    // no token declares two where-functions, at whatever depth, or one and a member of the group: the elaborator finds one by that token
    if let Some(twice) = helpers.windows(2).find(|w| w[0] == w[1]) {
        return Err(checks.bad(
            tk.span(twice[0]),
            format_args!(
                "one `NameRef` declares the `where`-function `{}` more than once; mint a new `NameRef` for each declaration (at the same place, if one written function is built under several clauses)",
                crate::names::shown(tk.text(twice[0]))
            ),
        ));
    }
    let own = group.declared_names();
    if let Some(both) = own.iter().find(|it| helpers.binary_search(it).is_ok()) {
        return Err(checks.bad(
            tk.span(*both),
            format_args!(
                "one `NameRef` declares `{}` and a `where`-function in its group; mint a new `NameRef` for each declaration",
                crate::names::shown(tk.text(*both))
            ),
        ));
    }
    // the two scoping checks, asked of the walk that knows which form binds what (the incremental
    // key's, which is then never taken of a group that fails them)
    #[expect(
        clippy::disallowed_methods,
        reason = "the names of globals that stand in the group's tree, each of which has a read; the answer is a yes or a refusal"
    )]
    let name_of =
        |g: crate::ast::GlobalId| -> std::sync::Arc<str> { table.get(g).name.as_str().into() };
    use crate::incr::key::{GroupKey, NoKey};
    let (fault, binders, both_ways, walked) =
        GroupKey::scoping_fault_and_binders(tk, &name_of, group, stack);
    // (in a file only a plug-in's nodes can be at fault. Another front end binds what a plug-in left
    // for it to bind, so there the fault is taken for its own)
    if let (
        Maker::Antt,
        Some(
            NoKey::Unbound(_, at)
            | NoKey::UsesABlank(at)
            | NoKey::NoListOfArguments(at)
            | NoKey::BoundUnderItself(at),
        ),
    ) = (maker, fault)
    {
        *checks.by.borrow_mut() = plugin_around(group, at);
    }
    match fault {
        None if let Some(name) = both_ways => {
            if let Maker::Antt = maker {
                *checks.by.borrow_mut() = plugin_around(group, name);
            }
            Err(checks.bad(
                name,
                format_args!(
                    "the name at {} of this text binds both an instance (in `⦃ ⦄` or by `let instance`) and an ordinary variable; give the ordinary one a name of its own: from another place, by `Var::given` or by `Var::generated` (a plug-in: `Scope::given_var`)",
                    name.in_words()
                ),
            ))
        }
        None => Ok((binders, walked)),
        Some(NoKey::Unbound(id, at)) => Err(checks.bad(
            at,
            format_args!(
                "it uses a variable whose binder, {}, is not among the binders around that use",
                tk.described(id)
            ),
        )),
        Some(NoKey::UsesABlank(at)) => Err(checks.bad(
            at,
            format_args!(
                "it uses the variable of a written `_` (`Blank::var`), which nothing can mention: bind a name there instead (`Var::named`, `Var::given`, `Var::generated`)"
            ),
        )),
        Some(NoKey::NoListOfArguments(at)) => Err(checks.bad(
            at,
            "it uses the variable of `LetBind::Arguments` as a term, or `Var::gives` of another variable",
        )),
        Some(NoKey::BoundUnderItself(name)) => Err(checks.bad(
            name,
            format_args!(
                "it makes the name at {} of this text a binder twice, the second time inside the scope of the first; one `Var` may bind again only outside its own binder's scope",
                name.in_words()
            ),
        )),
        Some(NoKey::TooDeep(at)) => Err(checks.too_deep(at)),
    }
}

/// What [`check_group`] gives of a group that passes: its binders, what it refers to, and its extent ([`crate::incr::key::GroupKey::scoping_fault_and_binders`]).
type Fine = (Vec<(crate::token::TokIx, bool)>, crate::incr::key::KeyParts);

/// Of the plug-ins that made nodes of `group` or of the groups nested in it, the one whose use holds
/// the place `at`, the innermost such use: a plug-in names what it binds at places of its own body.
/// Else the first.
fn plugin_around(group: &Scoped, at: Span) -> Option<std::sync::Arc<crate::ast::ByPlugin>> {
    use crate::scope::ScopedKind;
    let (mut first, mut around, mut todo) = (None, None, vec![group]);
    while let Some(g) = todo.pop() {
        for by in g.ast.plugins() {
            first.get_or_insert(by);
            let (holds, len) = (
                by.at.start <= at.start && at.end <= by.at.end,
                by.at.end - by.at.start,
            );
            if holds && around.is_none_or(|(least, _)| len < least) {
                around = Some((len, by));
            }
        }
        match &g.kind {
            ScopedKind::Function { clauses, .. } => {
                todo.extend(clauses.iter().flat_map(|c| &c.where_))
            }
            ScopedKind::Mutual(members) => todo.extend(members),
            _ => {}
        }
    }
    around
        .map(|(_, by)| by)
        .or(first)
        .map(std::sync::Arc::clone)
}

/// [`Elaborating::privacy`], and the elaborator's table
type Rows<'a> = (Option<&'a Privacy>, &'a crate::elab::Table);

struct Checks<'a> {
    tk: Toks<'a>,
    table: &'a GlobalTable,
    /// the names the submitted group declares, each by the token that declares it: a `mutual`
    /// block's every member's, and its clauses' `where`-functions' at any depth
    members: &'a crate::hash::Set<crate::token::TokIx>,
    /// those of them that declare `where`-functions, in order
    helpers: &'a [crate::token::TokIx],
    /// those of `helpers` in whose own groups the check stands
    inside: std::cell::RefCell<Vec<crate::token::TokIx>>,
    /// the group in hand is a member of a clause's `where` block
    in_a_where_block: std::cell::Cell<bool>,
    /// those of `members` that declare the fields of a record
    fields: Vec<crate::token::TokIx>,
    maker: Maker,
    /// [`Elaborating::may_cite`]
    may_cite: Option<&'a MayCite>,
    rows: Option<Rows<'a>>,
    /// the plug-in that made what is being looked at, if one did: a fault found there is its own
    by: std::cell::RefCell<Option<std::sync::Arc<crate::ast::ByPlugin>>>,
    /// the calling thread's
    stack: antt_terms::StackBudget,
}

impl Checks<'_> {
    /// The refusal of a group that nests too deep for the stack that is left.
    fn too_deep(&self, span: Span) -> ScopeError {
        ScopeError {
            span,
            message: format!(
                "deep nesting: checking this declaration's structure needs more stack than is left here of \
                 the {} MiB the checker runs with (a limit of this build of the checker, not a judgment \
                 about the input; inputs close to it may pass on one build and not another)",
                self.stack.bytes() >> 20
            ).into(),
            kind: crate::scope::ScopeErrorKind::ResourceLimit,
        }
    }

    fn bad(&self, at: Span, what: impl std::fmt::Display) -> ScopeError {
        if let Some(by) = &*self.by.borrow() {
            return ScopeError {
                span: by.at,
                message: by
                    .blamed(format_args!("built a malformed term ({what})"))
                    .into(),
                kind: crate::scope::ScopeErrorKind::Scope,
            };
        }
        // (the place itself may be what is wrong: report at the start of the text then)
        let at = if self.tk.is_a_place(at) {
            at
        } else {
            Span::at(0)
        };
        self.maker.malformed(at, what)
    }

    fn span(&self, at: Span) -> Result<(), ScopeError> {
        if self.tk.is_a_place(at) {
            Ok(())
        } else {
            Err(self.bad(
                at,
                match at.placed() {
                    crate::span::Placed::Ticket(k) => format!(
                        "ticket {k} is none that the table has given out (`NameTable::place`)"
                    ),
                    _ => format!(
                        "bytes {}..{} are not a piece of the source text that starts and ends between characters",
                        at.start, at.end
                    ),
                },
            ))
        }
    }

    fn tok(&self, t: crate::token::TokIx) -> Result<(), ScopeError> {
        if t.ix() < self.tk.tokens().end() as usize {
            self.span(self.tk.span(t))
        } else {
            Err(self.bad(
                Span::at(0),
                format_args!(
                    "it uses name number {}, and the name table that came with it has only {} names",
                    t.0,
                    self.tk.tokens().end() as usize
                ),
            ))
        }
    }

    /// A name that antt finds by its spelling, or that declares what a generated name may not: it
    /// must be written or given. `role` says what the name stands as, for the refusal.
    fn label(&self, t: crate::token::TokIx, role: &str) -> Result<(), ScopeError> {
        self.tok(t)?;
        match self.tk.tokens().generated(t).filter(|(_, g)| !g.given) {
            None => Ok(()),
            Some((_, g)) => Err(self.bad(
                self.tk.span(t),
                format_args!(
                    "the generated name `{}` stands as {role}, which must be a written or a given name; a generated name can only name an explicit binder or declare a function or a `where`-function",
                    crate::names::shown(&g.text)
                ),
            )),
        }
    }

    /// The name that a function is declared by: a written or a given one, or one generated to
    /// declare by, whose text no text can declare.
    fn declaring(&self, t: crate::token::TokIx) -> Result<(), ScopeError> {
        self.tok(t)?;
        match self.tk.tokens().generated(t) {
            Some((_, g)) if !g.given && g.hint_len as usize == g.text.len() => Err(self.bad(
                self.tk.span(t),
                format_args!(
                    "`{}`, a name generated for a binder, declares a function: generate one to declare by (`NameTable::generated`)",
                    crate::names::shown(&g.text)
                ),
            )),
            _ => Ok(()),
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "every id that is asked about stands in the group's tree or on its `unfolding` line, so it has a read whose hash covers the row's name and kind; a no is a refusal; the files of other rows are read only to find the looks that MayCite writes down"
    )]
    fn global(&self, g: crate::ast::GlobalId, at: Span) -> Result<&GlobalEntry, ScopeError> {
        let row = (self.table.entry(g)).ok_or_else(|| {
            self.bad(
                at,
                format_args!(
                    "it refers to global number {}, and the session has only {}",
                    g.0,
                    self.table.len()
                ),
            )
        })?;
        // (What antt's own scope checker made of a text was held to privacy there, through the tables.)
        let by = self.by.borrow();
        if let Some((Some(privacy), rows)) = self.rows
            && (by.is_some() || matches!(self.maker, Maker::FrontEnd))
        {
            #[expect(
                clippy::disallowed_methods,
                reason = "the id stands in the group's tree or on its `unfolding` line, so the group has a read of the row, whose hash covers the mark; a no is a refusal. (No row yet: the group's own)"
            )]
            let declared_private = rows.filled(g).is_some_and(|row| row.private);
            let exporter = by.as_ref().map(|by| by.module.as_str());
            if let Some(why) = privacy.refuses(row, declared_private, exporter) {
                drop(by);
                return Err(self.bad(at, why));
            }
        }
        drop(by);
        let file_of = |g: crate::ast::GlobalId| self.table.file_of(g);
        match self.may_cite {
            Some(may_cite) if !may_cite.lets_through(row.site.file, file_of) => Err(self.bad(
                at,
                format_args!(
                    "it cites `{}`, which is declared in no module that this module's plug-in stated as an import",
                    crate::names::shown(&row.name)
                ),
            )),
            _ => Ok(row),
        }
    }

    /// Of the definition that lists a `use` line's arguments. No text names it, so it may be private, and of a module that was not stated; how the module comes to it is noted where it can be.
    #[expect(
        clippy::disallowed_methods,
        reason = "the id stands in the group's tree, so the group has a read of the row"
    )]
    fn is_a_row(&self, line: crate::ast::GlobalId) -> bool {
        let file_of = |g: crate::ast::GlobalId| self.table.file_of(g);
        let note = |row: &&GlobalEntry| {
            (self.may_cite.iter()).for_each(|it| _ = it.lets_through(row.site.file, file_of));
        };
        self.table.entry(line).inspect(note).is_some()
    }

    fn constructors(&self, cs: &[crate::ast::GlobalId], at: Span) -> Result<(), ScopeError> {
        if cs.is_empty() {
            return Err(self.bad(at, "a constructor's candidate set is empty"));
        }
        // (only the expected data type tells candidates apart, so of two of one type the second could never
        // be meant; no text puts two under one spelling: `crate::scope::enter_unscoped`)
        let mut of_sort = std::collections::BTreeMap::new();
        for c in cs {
            let row = self.global(*c, at)?;
            let GlobalKind::Con { sort } = row.kind else {
                return Err(self.bad(
                    at,
                    format_args!(
                        "`{}` stands in a constructor's candidate set and is not a constructor",
                        crate::names::shown(&row.name)
                    ),
                ));
            };
            match of_sort.insert(sort, (c, &row.name)) {
                None => {}
                Some((first, _)) if first == c => {
                    return Err(self.bad(
                        at,
                        format_args!(
                            "`{}` stands twice in one candidate set",
                            crate::names::shown(&row.name)
                        ),
                    ));
                }
                Some((_, first)) => {
                    return Err(self.bad(
                        at,
                        format_args!(
                            "`{}` and `{}` stand in one candidate set and are both constructors of `{}`; a candidate set holds at most one constructor of a data type",
                            crate::names::shown(first),
                            crate::names::shown(&row.name),
                            crate::names::shown(&self.global(sort, at)?.name)
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    fn member(&self, t: crate::token::TokIx, at: Span) -> Result<(), ScopeError> {
        self.tok(t)?;
        // (the elaborator finds a member by its token, whatever other token has its text)
        if !self.members.contains(&t) {
            return Err(self.bad(
                at,
                format_args!(
                    "`{}` is used as one of this group's own declarations, by a `NameRef` that declares nothing in the group; mention a member by the very `NameRef` that declares it",
                    crate::names::shown(self.tk.text(t))
                ),
            ));
        }
        if self.helpers.binary_search(&t).is_ok() && !self.inside.borrow().contains(&t) {
            return Err(self.bad(
                at,
                format_args!(
                    "`{}` is a `where`-function, and is mentioned as a sibling outside its own clauses; there it is mentioned by `Group::where_ref`, where it is in scope",
                    crate::names::shown(self.tk.text(t))
                ),
            ));
        }
        if self.fields.contains(&t) {
            return Err(self.bad(
                at,
                format_args!(
                    "`{}` is a field of the record that the group declares, and is mentioned as a sibling; in the types of the later fields it is a variable (`Group::local`)",
                    crate::names::shown(self.tk.text(t))
                ),
            ));
        }
        Ok(())
    }

    fn level(&self, l: &crate::ast::Level, nlevels: usize, at: Span) -> Result<(), ScopeError> {
        use crate::ast::Level;
        // (a work list: a front end may nest `+` and `⊔` as deep as it likes)
        let mut todo = vec![l];
        while let Some(l) = todo.pop() {
            match l {
                Level::Num(_) | Level::Blank => {}
                Level::Param(k) if (*k as usize) < nlevels => {}
                Level::Param(k) => {
                    return Err(self.bad(
                        at,
                        format_args!(
                            "it uses level parameter number {k}, counting from 0, and declares only {nlevels}"
                        ),
                    ));
                }
                Level::Plus(l, _) => todo.push(l),
                Level::Max(a, b) => todo.extend([&**a, &**b]),
            }
        }
        Ok(())
    }

    fn head(
        &self,
        h: &crate::ast::Head,
        (at, nlevels): (Span, usize),
        where_fns: &[crate::token::TokIx],
    ) -> Result<(), ScopeError> {
        use crate::ast::Head;
        if let Some(passes) = h.passes()
            && !(passes.all_given()
                && !passes.steps().contains(&antt_text::show::Step::Same)
                && (passes.levels().iter().flatten()).all(|l| l.params_below(nlevels as u32))
                && (passes.rows()).all(|row| self.is_a_row(crate::ast::GlobalId(row))))
        {
            let why = "a name is given a level that is missing, or that names a level parameter which this group lacks";
            return Err(self.bad(at, why));
        }
        if h.passes().is_some_and(|it| !it.has_no_later_let()) {
            let why = "a name takes its arguments from a `let` behind another step";
            return Err(self.bad(at, why));
        }
        if let Some(x) = h.passes().and_then(|it| it.binder()) {
            self.mention(crate::ast::BinderId::unpacked(x), at)?;
        }
        match h {
            // (the elaborator reads a constructor only as a candidate set, of one or more)
            Head::Global(g, _) | Head::FromOutside(g) => match self.global(*g, at)? {
                row if matches!(row.kind, GlobalKind::Con { .. }) => Err(self.bad(
                    at,
                    format_args!(
                        "`{}` is a constructor, and is named here the way a definition is; a constructor is named by its candidate set, of one if it is alone (`Group::constructor_ref`, `OpHead::Con`)",
                        crate::names::shown(&row.name)
                    ),
                )),
                row if matches!(row.kind, GlobalKind::Tactic(..)) => Err(self.bad(
                    at,
                    format_args!(
                        "`{}` is a tactic, and is named here the way a definition is; a tactic is no term, and only a call of it is (`Group::tactic`)",
                        crate::names::shown(&row.name)
                    ),
                )),
                row if row.kind == GlobalKind::Bundle => {
                    let name = crate::names::shown(&row.name).into_owned();
                    let what = format!("`{name}` names definitions to unfold, and is no term");
                    let bad = self.bad(at, what);
                    if matches!(self.maker, Maker::Antt) || self.by.borrow().is_some() {
                        return Err(bad);
                    }
                    // (an author can give a front end such a name, so the words are for the author)
                    let bundle = super::words::found::spelled(name);
                    let found = crate::matter::scope::Finding::BundleAsATerm { bundle };
                    Err(ScopeError::of(bad.span, found))
                }
                _ => Ok(()),
            },
            Head::Con(cs) => self.constructors(cs, at),
            Head::Sibling(t) => self.member(*t, at),
            Head::Where(t) => {
                self.tok(*t)?;
                if where_fns.contains(t) {
                    Ok(())
                } else {
                    Err(self.bad(
                        at,
                        format_args!(
                            "`{}` is used as a `where`-function here, by a `NameRef` that declares no `where`-function in scope at this point (a `where`-function sees those before it in its block, and names itself by `Group::sibling`)",
                            crate::names::shown(self.tk.text(*t))
                        ),
                    ))
                }
            }
            Head::Hole { name, .. } => name.map_or(Ok(()), |t| self.label(t, "a hole's name")),
            Head::Derived(it) => {
                let (sort, which) = (&it.sort, &it.which);
                let of = self.global(*sort, at)?;
                if of.kind != GlobalKind::Sort {
                    return Err(self.bad(
                        at,
                        format_args!(
                            "`{}` is given as the data type of a derived definition (`Group::derived`), and is not a data type",
                            crate::names::shown(&of.name)
                        ),
                    ));
                }
                let (crate::ast::Derived::Ap(c) | crate::ast::Derived::Tail(c, _)) = which else {
                    return Ok(());
                };
                self.constructors(std::slice::from_ref(c), at)?;
                // (the elaborator finds the lemma by the constructor's number in its own type)
                let con = self.global(*c, at)?;
                if con.kind == (GlobalKind::Con { sort: *sort }) {
                    Ok(())
                } else {
                    Err(self.bad(
                        at,
                        format_args!(
                            "a derived definition of `{}` is named for `{}`, which is not one of its constructors",
                            crate::names::shown(&of.name),
                            crate::names::shown(&con.name)
                        ),
                    ))
                }
            }
            Head::ProjOf { field, .. } => self.label(*field, "a field's name"),
            Head::Local(x) => self.mention(*x, at),
            Head::Placeholder => Ok(()),
            // (the scope checker rewrites every one before a group is finished)
            Head::Opened { .. } => Err(self.bad(
                at,
                "a name brought in by an `open` was left as it was read, not rewritten to a projection of the opened value",
            )),
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the mark and the row of a global that stands in the group's tree, which has a read; the answer is a yes or a refusal"
    )]
    fn pat_head(&self, h: &crate::ast::PatHead, at: Span) -> Result<(), ScopeError> {
        match h {
            crate::ast::PatHead::Con(cs) => self.constructors(cs, at),
            crate::ast::PatHead::Sibling(t) => self.member(*t, at),
            crate::ast::PatHead::Rest => Ok(()),
            crate::ast::PatHead::Def(g) | crate::ast::PatHead::As(g, _) => {
                let row = self.global(*g, at)?;
                // (a pattern headed by a refused definition is no fault here: its group is skipped, marked or not)
                let unadmitted = |row: &crate::elab::Global| {
                    row.kind == GlobalKind::Def && row.kernel == crate::elab::KernelRef::Unadmitted
                };
                let refused =
                    (self.rows).is_some_and(|(_, rows)| rows.filled(*g).is_some_and(unadmitted));
                match refused || self.table.is_a_pattern(*g) {
                    true => Ok(()),
                    false => Err(self.bad(
                        at,
                        format_args!(
                            "`{}` heads a pattern and is not marked `pattern`",
                            crate::names::shown(&row.name)
                        ),
                    )),
                }
            }
        }
    }

    fn pats(&self, ps: &[crate::ast::ArgPat]) -> Result<(), ScopeError> {
        use crate::ast::{ArgPat, Pat};
        // (a work list, not a recursion: patterns nest as deep as the program writes them)
        let mut todo: Vec<&Pat> = Vec::new();
        for p in ps {
            match p {
                ArgPat::Explicit(p) => todo.push(p),
                ArgPat::Named(t, p) => {
                    self.label(t.tok, "a named argument's name")?;
                    todo.push(p);
                }
            }
        }
        while let Some(p) = todo.pop() {
            match p {
                Pat::Var(t) | Pat::Anon(t) => self.tok(*t)?,
                Pat::Hyp(x, h) => {
                    self.tok(*x)?;
                    self.tok(*h)?;
                }
                Pat::Tuple(ps) => todo.extend(ps),
                Pat::Record(span, labels, ps) => {
                    self.span(*span)?;
                    self.labeled(labels, ps)?;
                    todo.extend(ps);
                }
                Pat::Con { con, span, pats } => {
                    self.span(*span)?;
                    self.pat_head(con, *span)?;
                    for p in pats {
                        match p {
                            ArgPat::Explicit(p) => todo.push(p),
                            ArgPat::Named(t, p) => {
                                self.label(t.tok, "a named argument's name")?;
                                todo.push(p);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn tuple_pats(&self, ps: &[crate::ast::TuplePat]) -> Result<(), ScopeError> {
        use crate::ast::TuplePat;
        let mut todo: Vec<&TuplePat> = ps.iter().collect();
        while let Some(p) = todo.pop() {
            match p {
                TuplePat::Name(t) | TuplePat::Anon(t) => self.tok(*t)?,
                TuplePat::Tuple(ps) => todo.extend(ps),
                TuplePat::Record(labels, ps) => {
                    self.labeled(labels, ps)?;
                    todo.extend(ps);
                }
            }
        }
        Ok(())
    }

    /// The labels of a record's pattern: as many as its parts, each a written or a given name.
    fn labeled<P>(&self, labels: &[crate::token::TokIx], parts: &[P]) -> Result<(), ScopeError> {
        if labels.len() != parts.len() {
            let how = "a record's pattern has not as many labels as parts";
            return Err(self.bad(Span::at(0), how));
        }
        (labels.iter()).try_for_each(|label| self.label(*label, "a field's name"))
    }

    fn binders(&self, bs: &[crate::ast::Binder]) -> Result<(), ScopeError> {
        for b in bs {
            match b.name {
                // (an implicit argument is given and matched by its binder's name)
                Some(t) if b.kind.is_implicit() => self.label(t, "an implicit binder's name")?,
                Some(t) => self.tok(t)?,
                None => {}
            }
            if let Some(at) = b.marker {
                self.span(at)?;
            }
        }
        Ok(())
    }

    /// A reference into the group's arena held outside it (a signature, a clause's body, a
    /// binder's type): it must be a node of that arena.
    fn root(&self, r: crate::ast::TmRef, ast: &crate::ast::Ast) -> Result<(), ScopeError> {
        if (r.0 as usize) < ast.len() {
            Ok(())
        } else {
            Err(self.bad(
                Span::at(0),
                format_args!(
                    "it refers to term number {}, and the group has {} terms",
                    r.0,
                    ast.len()
                ),
            ))
        }
    }

    fn roots<'r>(
        &self,
        rs: impl IntoIterator<Item = &'r crate::ast::TmRef>,
        ast: &crate::ast::Ast,
    ) -> Result<(), ScopeError> {
        rs.into_iter().try_for_each(|r| self.root(*r, ast))
    }

    /// The name tokens a formula binds (`∀ i. φ`).
    fn cof(&self, c: &crate::ast::Cof) -> Result<(), ScopeError> {
        use crate::ast::Cof;
        let mut todo = vec![c];
        while let Some(c) = todo.pop() {
            match c {
                Cof::Eq(r, s) => {
                    self.dim(*r)?;
                    self.dim(*s)?;
                }
                Cof::Var(x) => self.mention(*x, Span::at(0))?,
                Cof::And(a, b) | Cof::Or(a, b) => todo.extend([&**a, &**b]),
                Cof::Forall(t, body) => {
                    self.tok(*t)?;
                    todo.push(body);
                }
            }
        }
        Ok(())
    }

    fn dim(&self, r: crate::ast::Dim) -> Result<(), ScopeError> {
        match r {
            crate::ast::Dim::Var(x) => self.mention(x, Span::at(0)),
            crate::ast::Dim::Zero | crate::ast::Dim::One => Ok(()),
        }
    }

    /// A mention of the variable `x`. In a FILE, what a plug-in made mentions no variable whose name
    /// is written outside the use that it was called for: a body sees nothing of the text around it.
    /// (A written binder's id is its place, which anybody can state. In a host's group the host
    /// binds, and may share its variables with its plug-in.)
    fn mention(&self, x: crate::ast::BinderId, at: Span) -> Result<(), ScopeError> {
        let outside = matches!(self.maker, Maker::Antt)
            && (self.by.borrow().as_ref().zip(x.place()))
                .is_some_and(|(by, byte)| !(by.at.start..by.at.end).contains(&byte));
        match outside {
            true => Err(self.bad(
                at,
                format_args!(
                    "it mentions a variable from outside this use of the syntax, the one {x}"
                ),
            )),
            false => Ok(()),
        }
    }

    fn faces(&self, fs: &[crate::ast::Face]) -> Result<(), ScopeError> {
        fs.iter().try_for_each(|f| {
            self.span(f.cof_span)?;
            self.cof(&f.cof)
        })
    }

    fn tubes(&self, ts: &[crate::ast::Tube]) -> Result<(), ScopeError> {
        ts.iter().try_for_each(|t| {
            self.span(t.cof_span)?;
            self.cof(&t.cof)?;
            self.tok(t.dim)
        })
    }

    /// No term of the arena is part of itself: what walks a term by its parts would not come back.
    /// (References past the arena are another check's; they are skipped here.)
    fn acyclic(&self, ast: &crate::ast::Ast) -> Result<(), ScopeError> {
        let n = ast.len();
        // 0: not seen; 1: being walked (on the path from a root); 2: done
        let mut state = vec![0u8; n];
        let mut kids = Vec::new();
        // (node, whether its parts were pushed already)
        let mut path: Vec<(u32, bool)> = Vec::new();
        // (from the last node down: the scope checker pushes a term after its parts, so one walk
        // from a late node covers its whole tree)
        for root in (0..n).rev() {
            if state[root] != 0 {
                continue;
            }
            path.clear();
            path.push((root as u32, false));
            while let Some((k, entered)) = path.pop() {
                if entered {
                    state[k as usize] = 2;
                    continue;
                }
                match state[k as usize] {
                    2 => continue,
                    1 => {
                        let r = crate::ast::TmRef(k);
                        return Err(self.bad(ast.span(r), "a term is part of itself"));
                    }
                    _ => {}
                }
                state[k as usize] = 1;
                path.push((k, true));
                kids.clear();
                ast.children(crate::ast::TmRef(k), &mut kids);
                path.extend(
                    (kids.iter())
                        .filter(|c| (c.0 as usize) < n)
                        .map(|c| (c.0, false)),
                );
            }
        }
        Ok(())
    }

    /// Every node of the arena (reachable or not: a node nothing reaches is never read, and one
    /// that is must hold). `where_fns`: the `where`-functions a mention here may name.
    fn arena(
        &self,
        ast: &crate::ast::Ast,
        nlevels: usize,
        where_fns: &[crate::token::TokIx],
    ) -> Result<(), ScopeError> {
        use crate::ast::{Arg, LamBinder, LetPat, Tm};
        let n = ast.len() as u32;
        self.acyclic(ast)?;
        let makers = ast.makers();
        for k in 0..n {
            let r = crate::ast::TmRef(k);
            if let Some(by) = makers.get(k as usize) {
                *self.by.borrow_mut() = by.cloned();
            }
            let at = ast.span(r);
            self.span(at)?;
            let tm = ast.get(r);
            let mut dangling = None;
            tm.for_each_ref(&mut |c| {
                if c.0 >= n {
                    dangling = Some(c);
                }
            });
            if let Some(c) = dangling {
                return Err(self.bad(
                    at,
                    format_args!(
                        "a term refers to term number {}, and the group has {n} terms",
                        c.0
                    ),
                ));
            }
            if let &Tm::Let {
                pat: LetPat::Arguments(_),
                val: mut head,
                ..
            } = tm
            {
                while let Tm::App(f, _) = ast.get(head) {
                    head = *f;
                }
                let takes = |it: &str| {
                    (it.strip_suffix(crate::scope::PARAMETERS))
                        .is_some_and(|block| block.is_empty() || block.ends_with('.'))
                };
                if !matches!(ast.get(head), Tm::Head(crate::ast::Head::Global(g, passes))
                    if passes.is_empty() && takes(&self.global(*g, at)?.name))
                {
                    let why = "the value of `LetBind::Arguments` does not apply `Entry::parameters_of` a module";
                    return Err(self.bad(at, why));
                }
            }
            match tm {
                Tm::Head(h) => self.head(h, (at, nlevels), where_fns)?,
                Tm::App(_, Arg::Named(t, _)) => self.label(t.tok, "a named argument's name")?,
                Tm::App(_, Arg::Levels(ls)) => {
                    ls.iter().try_for_each(|l| self.level(l, nlevels, at))?
                }
                Tm::App(_, Arg::Explicit(_)) => {}
                Tm::OpApp { op, parts, .. } => {
                    // (an operator's head is walked by the elaborator too, and a hole's contents
                    // there are not among the parts `for_each_ref` lists)
                    if matches!(op, crate::ast::Head::Hole { contents: Some(_), .. }) {
                        return Err(self.bad(at, "an operator's head is a hole with contents"));
                    }
                    self.head(op, (at, nlevels), where_fns)?;
                    parts.iter().try_for_each(|p| self.span(*p))?;
                }
                Tm::Proj(_, t) => self.label(*t, "a field's name")?,
                Tm::Tactic {
                    tactic,
                    shape,
                    name_at,
                    args,
                    options,
                    own: _,
                } => {
                    self.span(*name_at)?;
                    let row = self.global(*tactic, at)?;
                    let GlobalKind::Tactic(shapes, declared) = row.kind else {
                        return Err(self.bad(
                            at,
                            format_args!(
                                "`{}` is called as a tactic (`Group::tactic`), but it is not one",
                                crate::names::shown(&row.name)
                            ),
                        ));
                    };
                    if shapes.get(*shape as usize).map(|s| s.arity()) != Some(args.len()) {
                        return Err(self.bad(
                            at,
                            format_args!(
                                "a call of the tactic `{}` names its shape number {shape}, counted from 0, and has {} argument(s); the tactic has {} shape(s), and a call has one argument for each place of its shape that is no word",
                                crate::names::shown(&row.name),
                                args.len(),
                                shapes.len()
                            ),
                        ));
                    }
                    for (k, (which, _)) in options.iter().enumerate() {
                        let twice = options[..k].iter().any(|(earlier, _)| earlier == which);
                        if twice || *which as usize >= declared.options.len() {
                            return Err(self.bad(
                                at,
                                format_args!(
                                    "a call of the tactic `{}` gives its option number {which}, counted from 0; the tactic has {} option(s), and a call gives each at most once",
                                    crate::names::shown(&row.name),
                                    declared.options.len()
                                ),
                            ));
                        }
                    }
                }
                Tm::Lam(bs, _) => {
                    for b in bs {
                        match b {
                            LamBinder::Name(t) | LamBinder::Anon(t) => self.tok(*t)?,
                            LamBinder::Implicit { field, name } => {
                                self.label(field.tok, "an implicit argument's name")?;
                                self.tok(*name)?;
                            }
                            LamBinder::Typed { name, .. } => self.tok(*name)?,
                            LamBinder::Tuple(ps) => self.tuple_pats(ps)?,
                            LamBinder::Record(labels, ps) => {
                                self.labeled(labels, ps)?;
                                self.tuple_pats(ps)?;
                            }
                            LamBinder::Annotated { labels, parts, .. } => {
                                if let Some(labels) = labels {
                                    self.labeled(labels, parts)?;
                                }
                                self.tuple_pats(parts)?;
                            }
                        }
                    }
                }
                // (a product's component is projected by its place, so its name is a binder and no label)
                Tm::Pi(bs, _) | Tm::Times(bs) => self.binders(bs)?,
                // (each is named, explicit and alone with its type, and has a label)
                Tm::RecTy(bs, labels) => {
                    (labels.iter()).try_for_each(|t| self.label(*t, "a field's name"))?;
                    for b in bs {
                        let plain = b.kind == crate::ast::BinderKind::Explicit && !b.repeats;
                        match b.name.filter(|_| plain && labels.len() == bs.len()) {
                            Some(t) => self.tok(t)?,
                            None => {
                                let how = "a field of a record type with no name is no named, explicit binder with a type of its own";
                                return Err(self.bad(at, how));
                            }
                        }
                    }
                }
                Tm::Ext(dims, _, fs) => {
                    dims.iter().try_for_each(|t| self.tok(*t))?;
                    self.faces(fs)?;
                }
                Tm::Sub(_, fs) | Tm::Sys(fs) => self.faces(fs)?,
                Tm::RecordLit(fs) | Tm::RecordUpdate(_, fs) => {
                    (fs.iter()).try_for_each(|(t, _)| self.label(*t, "a field's name"))?
                }
                Tm::Let { pat, .. } => match pat {
                    LetPat::Name(t) | LetPat::Instance(t) | LetPat::Arguments(t) => self.tok(*t)?,
                    LetPat::Tuple(ps) => self.tuple_pats(ps)?,
                    LetPat::Record(labels, ps) => {
                        self.labeled(labels, ps)?;
                        self.tuple_pats(ps)?;
                    }
                },
                Tm::Unfold(unfolding, _) => {
                    for (at, g) in unfolding {
                        self.span(*at)?;
                        self.global(*g, *at)?;
                    }
                }
                Tm::Type(l) => self.level(l, nlevels, at)?,
                Tm::Prf(c) | Tm::Cof(c) => self.cof(c)?,
                Tm::Dim(r) => self.dim(*r)?,
                Tm::Coe { dim, .. } => self.tok(*dim)?,
                Tm::Hcom { tubes, .. } => self.tubes(tubes)?,
                Tm::Com { dim, tubes, .. } => {
                    self.tok(*dim)?;
                    self.tubes(tubes)?;
                }
                Tm::Elim { cases, .. } => {
                    for c in cases {
                        self.span(c.con_span)?;
                        self.pat_head(&c.con, c.con_span)?;
                        self.pats(&c.pats)?;
                    }
                }
                Tm::ProjN(..)
                | Tm::Tuple(_)
                | Tm::I
                | Tm::F
                | Tm::Numeral(_)
                | Tm::Text(_)
                | Tm::Refused(_)
                | Tm::V(_)
                | Tm::Vin(_)
                | Tm::Vproj(_)
                | Tm::InS(_)
                | Tm::OutS(_)
                | Tm::Back(_)
                // (the session's own, made after this check)
                | Tm::Brought { .. }
                // (the scope checker's transients: never reached from a finished group's roots)
                | Tm::PatVar(_)
                | Tm::PatAnon(_)
                | Tm::PatHyp(..)
                | Tm::PatTuple(_)
                | Tm::PatNest(_) => {}
            }
        }
        self.by.take();
        Ok(())
    }

    /// Three rules that antt's scope checker holds a text to: no two level parameters share a name; a fixity is given once, for a name that the group declares or opens; a block's header
    /// names no level that comes after the block's.
    fn as_a_text_would_have_it(&self, g: &Scoped) -> Result<(), ScopeError> {
        use crate::ast::{Arg, Tm};
        use crate::scope::ScopedKind;
        let of_blocks = g.modules.iter().map(|it| it.2 as usize).sum::<usize>();
        let plain = g.levels.len() <= of_blocks && g.fixities.is_empty();
        if g.sealing.bundle && (g.sealing.unfolding.is_empty() || !plain) {
            let why = "a bundle lists nothing (`Group::unfold`), or has levels or a fixity";
            return Err(self.bad(Span::at(0), why));
        }
        let mut met = std::collections::BTreeSet::new();
        if let Some(t) = g.levels.iter().find(|t| !met.insert(self.tk.text(**t))) {
            let name = crate::names::shown(self.tk.text(*t));
            let why = format_args!("two level parameters are named `{name}`");
            return Err(self.bad(self.tk.span(*t), why));
        }
        let (mut declared, mut met) = (g.declared_names(), std::collections::BTreeSet::new());
        match &g.kind {
            ScopedKind::Open { names, .. } => declared.extend(names.iter().map(|it| it.name)),
            // (a field's fixity comes with the field)
            ScopedKind::Record(r) => declared = vec![r.name],
            _ => {}
        }
        if let Some((t, _)) =
            (g.fixities.iter()).find(|(t, _)| !declared.contains(t) || !met.insert(*t))
        {
            let name = crate::names::shown(self.tk.text(*t));
            let why = format_args!(
                "the fixity of `{name}` is given twice, or to a field (`Group::field_decl` takes that), or by a `NameRef` that this group neither declares nor opens"
            );
            return Err(self.bad(self.tk.span(*t), why));
        }
        let mut nlevels = 0;
        for (_, binders, own) in &g.modules {
            nlevels += *own as usize;
            let (mut todo, mut met) = (Vec::new(), crate::hash::Set::new());
            todo.extend(
                binders
                    .iter()
                    .map(|b| b.ty)
                    .filter(|_| nlevels < g.levels.len()),
            );
            while let Some(t) = todo.pop().filter(|t| (t.0 as usize) < g.ast.len()) {
                let levels = match g.ast.get(t) {
                    _ if !met.insert(t) => continue,
                    Tm::Type(l) => std::slice::from_ref(l),
                    Tm::App(_, Arg::Levels(ls)) => ls,
                    _ => &[],
                };
                let at = g.ast.span(t);
                if levels.iter().any(|l| self.level(l, nlevels, at).is_err()) {
                    let why = "the header of a `mod _` block names a level parameter that neither it nor a block around it declares";
                    return Err(self.bad(at, why));
                }
                g.ast.children(t, &mut todo);
            }
        }
        Ok(())
    }

    /// One group and the `where`-groups of its clauses. `outer_where`: the `where`-functions of
    /// the clauses this group stands under that were declared before it (a `where`-function may
    /// mention its clause's earlier ones).
    fn group(&self, g: &Scoped, outer_where: &[crate::token::TokIx]) -> Result<(), ScopeError> {
        use crate::scope::{ClauseLhs, ScopedKind};
        // (recurses once for each level of `where`-block nesting)
        if self.stack.exhausted() {
            let at = (g.declared_names().first())
                .filter(|t| t.ix() < self.tk.tokens().end() as usize)
                .map(|t| self.tk.span(*t));
            return Err(self.too_deep(
                at.filter(|at| self.tk.is_a_place(*at))
                    .unwrap_or(Span::at(0)),
            ));
        }
        (g.levels.iter()).try_for_each(|t| self.label(*t, "a level parameter's name"))?;
        (g.fixities.iter()).try_for_each(|(t, _)| self.label(*t, "the name in a fixity"))?;
        // (the `unfolding` line, a function's or a `mutual` block's: what it names is cited as what a term names is)
        for (at, unfolded) in &g.sealing.unfolding {
            self.span(*at)?;
            self.global(*unfolded, *at)?;
        }
        for (_, bs, _) in &g.modules {
            self.binders(bs)?;
            self.roots(bs.iter().map(|b| &b.ty), &g.ast)?;
        }
        let of_modules: u64 = g.modules.iter().map(|m| u64::from(m.2)).sum();
        if of_modules > g.levels.len() as u64 {
            return Err(self.bad(
                Span::at(0),
                format_args!(
                    "the `mod _` blocks around it declare {of_modules} level parameter(s) in all, and the group lists {} level name(s), its own and theirs together",
                    g.levels.len()
                ),
            ));
        }
        if matches!(self.maker, Maker::FrontEnd) {
            self.as_a_text_would_have_it(g)?;
        }
        if let Err(k) = g.ast.levels_at_least(g.levels.len()) {
            return Err(self.bad(
                Span::at(0),
                format_args!(
                    "the bound on level parameter number {k}, counting from 0, comes out of order, holds a blank, names no earlier parameter, or is too large"
                ),
            ));
        }
        let nlevels = g.levels.len();
        match &g.kind {
            ScopedKind::Function { name, ty, clauses } => {
                self.declaring(*name)?;
                self.root(*ty, &g.ast)?;
                self.roots(clauses.iter().map(|c| &c.body), &g.ast)?;
                // a mention of a where-function anywhere in the arena must name one of SOME clause
                // of this function; which clause's is checked per clause below, on what its body
                // and its where-groups reach
                let mut all: Vec<crate::token::TokIx> = outer_where.to_vec();
                for c in clauses {
                    all.extend(c.where_.iter().flat_map(|w| w.declared_names()));
                }
                self.arena(&g.ast, nlevels, &all)?;
                // (one slot per node for the walks below, marked per clause: clause k marks k + 1)
                let mut walked = vec![0u32; g.ast.len()];
                for (at, t) in where_mentions(&g.ast, *ty, &mut walked, u32::MAX) {
                    if !outer_where.contains(&t) {
                        return Err(self.bad(
                            at,
                            format_args!("`{}` is a `where`-function, and is not in scope in the signature of the function under whose clause it stands", crate::names::shown(self.tk.text(t))),
                        ));
                    }
                }
                for (k, c) in clauses.iter().enumerate() {
                    self.span(c.span)?;
                    if let ClauseLhs::Patterns { pats, head_parts } = &c.lhs {
                        self.pats(pats)?;
                        head_parts.iter().try_for_each(|p| self.span(*p))?;
                    }
                    // each where-group sees the clause's earlier ones; the body sees them all
                    let mut seen: Vec<crate::token::TokIx> = outer_where.to_vec();
                    for w in &c.where_ {
                        let (own, around) = (w.declared_names(), self.inside.borrow().len());
                        self.inside.borrow_mut().extend(&own);
                        let was = self.in_a_where_block.replace(true);
                        let checked = self.group(w, &seen);
                        self.in_a_where_block.set(was);
                        self.inside.borrow_mut().truncate(around);
                        checked?;
                        seen.extend(own);
                    }
                    let Some(stamp) = u32::try_from(k).ok().and_then(|k| k.checked_add(1)) else {
                        return Err(self.bad(c.span, "a function has too many clauses"));
                    };
                    for (at, t) in where_mentions(&g.ast, c.body, &mut walked, stamp) {
                        if !seen.contains(&t) {
                            return Err(self.bad(
                                at,
                                format_args!("`{}` is mentioned as a `where`-function in one clause, by the `NameRef` that declares it in another", crate::names::shown(self.tk.text(t))),
                            ));
                        }
                    }
                }
                Ok(())
            }
            ScopedKind::Data(d) => {
                self.label(d.name, "a data type's name")?;
                self.binders(&d.params)?;
                self.roots(d.params.iter().map(|b| &b.ty), &g.ast)?;
                self.root(d.ty, &g.ast)?;
                self.roots(d.cons.iter().map(|c| &c.ty), &g.ast)?;
                let mut cons = std::collections::BTreeSet::new();
                for t in d.cons.iter().flat_map(|c| c.names.iter()) {
                    self.label(*t, "a constructor's name")?;
                    if !cons.insert(self.tk.text(*t)) {
                        return Err(self.bad(
                            self.tk.span(*t),
                            format_args!(
                                "constructor `{}` is declared twice in this data type",
                                crate::names::shown(self.tk.text(*t))
                            ),
                        ));
                    }
                }
                self.arena(&g.ast, nlevels, outer_where)
            }
            ScopedKind::Record(r) => {
                self.label(r.name, "a record's name")?;
                self.binders(&r.params)?;
                self.roots(r.params.iter().map(|b| &b.ty), &g.ast)?;
                self.root(r.ty, &g.ast)?;
                self.roots(r.fields.iter().map(|(_, t)| t), &g.ast)?;
                for n in r.listed() {
                    for label in n.under.iter().chain([&n.field, &n.name]) {
                        self.label(*label, "a name in the list of an `open`")?;
                    }
                }
                let mut marks = r.field_opened.iter().zip(&r.field_public);
                (r.field_binders.iter()).try_for_each(|t| self.tok(*t))?;
                if r.field_opened.len() != r.fields.len()
                    || r.field_binders.len() != r.fields.len()
                    || marks.any(|(line, field)| {
                        (line.as_ref()).is_some_and(|l| {
                            l.public && !field || l.fixities.len() != l.names.len()
                        })
                    })
                {
                    return Err(self.bad(
                        self.tk.span(r.name),
                        format_args!(
                            "record `{}`: each field has one binder, and one entry for its `open` line, which is public only if the field is, and has one entry for a fixity with each name",
                            crate::names::shown(self.tk.text(r.name)),
                        ),
                    ));
                }
                if r.field_public.len() != r.fields.len() {
                    return Err(self.bad(
                        self.tk.span(r.name),
                        format_args!(
                            "record `{}` has {} fields, and its list of which are public has {} (one entry per field is expected)",
                            crate::names::shown(self.tk.text(r.name)),
                            r.fields.len(),
                            r.field_public.len()
                        ),
                    ));
                }
                if r.field_fixities.len() != r.fields.len() {
                    return Err(self.bad(
                        self.tk.span(r.name),
                        format_args!(
                            "record `{}` has {} fields, and its list of the fields' fixities has {} (one entry per field is expected)",
                            crate::names::shown(self.tk.text(r.name)),
                            r.fields.len(),
                            r.field_fixities.len()
                        ),
                    ));
                }
                (r.fields.iter()).try_for_each(|(t, _)| self.label(*t, "a field's name"))?;
                self.arena(&g.ast, nlevels, outer_where)
            }
            ScopedKind::Mutual(ms) => {
                // (what the scope checker's `mutual` builds: functions and data declarations, the
                // wrapper with nothing of its own; a block of fixity lines alone is empty)
                if !g.ast.is_empty() || !g.modules.is_empty() {
                    return Err(self.bad(
                        Span::at(0),
                        "a `mutual` block holds terms or module parameters itself, outside its members",
                    ));
                }
                for m in ms {
                    if !matches!(m.kind, ScopedKind::Function { .. } | ScopedKind::Data(_)) {
                        return Err(self.bad(
                            Span::at(0),
                            "a `mutual` block has a member that is neither a function nor a data declaration",
                        ));
                    }
                    // (a declared name's anchor is a place too)
                    for t in m.declared_names() {
                        if t.ix() < self.tk.tokens().end() as usize {
                            self.span(self.tk.span(t))?;
                        }
                    }
                    self.group(m, outer_where)?;
                }
                Ok(())
            }
            // (an `open` line of a `where` block stands under its function's levels)
            ScopedKind::Ruleset { .. } | ScopedKind::Open { .. }
                if nlevels as u64 > of_modules && !self.in_a_where_block.get() =>
            {
                Err(self.bad(
                    Span::at(0),
                    "the group of a `ruleset` or an `open` lists more level names than its `mod _` blocks declare; neither can have level parameters of its own",
                ))
            }
            ScopedKind::Ruleset { name, list } => {
                self.declaring(*name)?;
                self.root(*list, &g.ast)?;
                self.arena(&g.ast, nlevels, outer_where)
            }
            ScopedKind::Open {
                record,
                openee,
                names,
                defines,
            } => {
                if let Some(name) = defines {
                    self.declaring(*name)?;
                }
                for n in names {
                    for field in n.under.iter().chain([&n.field]) {
                        self.label(*field, "a field's name in the list of an `open`")?;
                    }
                    self.label(n.name, "an opened name")?;
                }
                self.root(*openee, &g.ast)?;
                // (no names: the arguments of a `use` line)
                let Some(first) = names.first() else {
                    return self.arena(&g.ast, nlevels, outer_where);
                };
                let Some(record) = record else {
                    // (whether the value's type has the fields is the session's to say)
                    let mut brought = std::collections::BTreeSet::new();
                    let twice = (names.iter()).find(|n| !brought.insert(self.tk.text(n.name)));
                    if let Some(n) = twice {
                        return Err(self.bad(
                            self.tk.span(n.name),
                            format_args!(
                                "an `open` brings the name `{}` twice",
                                crate::names::shown(self.tk.text(n.name))
                            ),
                        ));
                    }
                    return self.arena(&g.ast, nlevels, outer_where);
                };
                let opened = self.global(*record, self.tk.span(first.name))?;
                if opened.kind != GlobalKind::Record {
                    return Err(self.bad(
                        self.tk.span(first.name),
                        format_args!(
                            "`{}` is named as the record type of an `open`, and is not a record type",
                            crate::names::shown(&opened.name)
                        ),
                    ));
                }
                #[expect(
                    clippy::disallowed_methods,
                    reason = "asked at every submit, whether or not a record serves the group; a no is a refusal, and a yes decides nothing of what is elaborated"
                )]
                // (A record's fields are entered after it. One that was not admitted may have none: the elaborator then skips the `open`.)
                let has_field = |name: &str| {
                    (self.rows.and_then(|(_, rows)| rows.filled(*record)))
                        .is_some_and(|row| row.kernel == crate::elab::KernelRef::Unadmitted)
                        || (self.table.from(*record)).any(|(_, e)| {
                            matches!(e.kind, GlobalKind::Field { record: r, .. } if r == *record)
                                && e.name == name
                        })
                };
                let mut brought = std::collections::BTreeSet::new();
                for n in names {
                    let outermost = *n.under.first().unwrap_or(&n.field);
                    let (field, name) = (self.tk.text(outermost), self.tk.text(n.name));
                    if !has_field(field) {
                        return Err(self.bad(
                            self.tk.span(outermost),
                            format_args!(
                                "record `{}` has no field `{}`, which an `open` lists",
                                crate::names::shown(&opened.name),
                                crate::names::label(field)
                            ),
                        ));
                    }
                    if !brought.insert(name) {
                        return Err(self.bad(
                            self.tk.span(n.name),
                            format_args!(
                                "an `open` brings the name `{}` twice",
                                crate::names::shown(name)
                            ),
                        ));
                    }
                }
                self.arena(&g.ast, nlevels, outer_where)
            }
        }
    }
}

/// The mentions of `where`-functions that `root` reaches in `ast`: where, and which.
fn where_mentions(
    ast: &crate::ast::Ast,
    root: crate::ast::TmRef,
    seen: &mut [u32],
    stamp: u32,
) -> Vec<(Span, crate::token::TokIx)> {
    use crate::ast::{Head, Tm};
    let (mut out, mut stack, mut kids) = (Vec::new(), vec![root], Vec::new());
    // (each node once per clause: a term may be shared between two places. `seen` is the
    // function's, one slot per node, marked with the clause's own number)
    while let Some(r) = stack.pop() {
        if std::mem::replace(&mut seen[r.0 as usize], stamp) == stamp {
            continue;
        }
        match ast.get(r) {
            Tm::Head(Head::Where(t))
            | Tm::OpApp {
                op: Head::Where(t), ..
            } => out.push((ast.span(r), *t)),
            _ => {}
        }
        kids.clear();
        ast.children(r, &mut kids);
        stack.extend(kids.iter().copied());
    }
    out
}
