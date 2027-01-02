// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What an error says, as data: a list of typed parts, which whoever shows the
//! error spells in its own syntax. [`antt_syntax`] is antt's. A part is English words, a term, a term of which only the beginning is shown, a place
//! in the text, an import that is advised, the refusal of an import, a notion of antt's syntax that a sentence names, a clause about antt's own print of two terms, a string not yet split into parts, or such a string that gives a hint.
//! A part has no `Display`: a term stays a term until its message is spelled.

use crate::span::{Handle, LineMap, Span};

/// One part of what an error says.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Part {
    /// English and its punctuation, backticks included, with no syntax of any language in it
    Words(std::borrow::Cow<'static, str>),
    /// A term or a type, copied out of the arena with its names chosen
    Term(std::sync::Arc<antt_text::show::Term>),
    /// A term of which the sentence wants a reminder and not the whole: antt's own spelling shows at most so many bytes of its print, and then `…`.
    /// The part holds the whole term: a front end cuts its own print as it sees fit, and the report lists the term whole.
    Clipped(std::sync::Arc<antt_text::show::Term>, u32),
    /// A place in the same text as the error's own span: for an error in a module's report, the
    /// module's text
    Place(Place),
    /// A line that the message advises to add to the file, which brings in a module or some of its names ([`Import`]). antt spells it as a `use` line. A front end whose
    /// files import otherwise spells it its own way ([`antt_syntax::message_spelling`]), or says that the module cannot be imported there. (Boxed: see below.)
    Import(Box<Import>),
    /// The refusal of an import: the sentence that says why a module which a `use` line or a host's import line names cannot be had, or does not give what the line asks of it
    /// ([`ImportRefused`]). antt spells it in its own words, which speak of libraries, `mod` lines and plug-ins. A front end whose authors know none of those goes by the data, and says it
    /// in their terms ([`antt_syntax::message_spelling`]). (Boxed: see below.)
    ImportRefused(Box<ImportRefused>),
    /// A module that stands in the way of a path in a term, or on a line that names a thing by a path, with why the file cannot have it ([`NotHad`]). (Boxed: see below.)
    NotHad(Box<NotHad>),
    /// A thing of antt's own syntax that the sentence names in passing, as "a `use` line" ([`Notion`]). antt spells it in its own words. A front end whose files have another thing in
    /// its place spells that ([`antt_syntax::message_spelling`]), and need not look for antt's words in a sentence.
    Notion(Notion),
    /// A clause about antt's own print of two terms: where the two first differ as printed, or what
    /// they compute to. It quotes pieces of that print, so a front end that prints terms its own way
    /// leaves it out.
    AsPrinted(String),
    /// Words and antt's syntax in one string, from code not yet split into parts
    Unsorted(String),
    /// A hint that says what to write or do, kept among what was found and not set apart with [`Message::advise`], so that the one line
    /// stays as it was. One string of words and antt's syntax. It is printed where it stands on one line, and first in lines
    /// ([`crate::report::laid_out`]).
    ToDo(String),
    /// A hint that may not bear on this refusal: it names something that the text mentions, that the printed terms show, or that a type is stuck on. In lines it comes
    /// after what is known. (Boxed: see below.)
    MayDo(Box<MayDo>),
}

/// [`Part::Notion`]: what is named. The article or the word before it ("a", "no", "this") stands in the words around the part.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Notion {
    /// A line of a file that imports: antt's "`use` line", or with `plural` "`use` lines".
    ImportLine { plural: bool },
}

impl Notion {
    /// one line that imports
    pub const IMPORT_LINE: Notion = Notion::ImportLine { plural: false };

    /// antt's own words for it.
    pub fn words(self) -> &'static str {
        match self {
            Notion::ImportLine { plural: false } => "`use` line",
            Notion::ImportLine { plural: true } => "`use` lines",
        }
    }
}

impl From<Notion> for Part {
    fn from(notion: Notion) -> Part {
        Part::Notion(notion)
    }
}

impl From<Notion> for Parts {
    fn from(notion: Notion) -> Parts {
        Part::from(notion).into()
    }
}

/// [`Part::Import`]'s line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Import {
    /// the module's whole path, as the session names the module. (Where a text that a front end hands over names a path that no line brings, antt does not know the module:
    /// it is then that path.)
    pub module: String,
    /// the path by which antt's line names the module, from a library's name on: the whole path, or that of a row which passes the module on
    pub path: String,
    /// antt's line writes `package.` before `path`: in the file that the line is advised for, something nearer than the libraries is spelled like the path's first name.
    /// Whoever makes an import leaves it false, but for a host's leaf behind `package.` and a line that a print supposes: it is settled in one place, when the file has been read (`Message::spell_the_imports`)
    pub behind_package: bool,
    /// `path` is text as an author wrote it, with whatever marks it has, and antt's line repeats it as it is. It may apply the module, `(a.b {ℓ} t)`, or be `(a.b …)`, where the author is to
    /// write the arguments: the line drops these parentheses. (For antt's own line; a front end goes by `module`.)
    pub path_is_text: bool,
    /// the names that the line brings in, `from M use a`, each as the module's table spells it ([`crate::names::Name::of_canonical`] reads it; a front end that pastes it into antt's
    /// text writes it by [`crate::names::written`], which escapes `in`). One may be a path of such names, `N.s`: the member `s` of the item `N`, which is brought in as `s`; it is cut at its
    /// dots. None: the line brings in the module itself, `use M`
    pub names: Vec<String>,
    /// `use M as X`: the name under which the line brings the module in. It is a stand-in, `X` or `…`: the sentence around it says that the author chooses a name that is free
    pub renamed: Option<String>,
    /// The name under which the line brings the module in, where antt states that: a name, as the leaf that was refused has it, and no stand-in. antt's line says `as N` unless that is the last name of
    /// `path` already: `use L.Mid.AA`, where `L.Mid` passes `L.A` on as `AA`, has `AA` here. `None`: the line brings names, or says no more than its path. (Never beside `renamed`.)
    pub module_as: Option<String>,
    /// `from M use a as b`: the new name of the one name that the line brings in, as a table spells it
    pub name_as: Option<String>,
    /// the line is marked `pub`
    pub public: bool,
    /// the line is marked `unfoldable`
    pub unfoldable: bool,
}

impl Import {
    /// `from module use name`
    pub fn of(module: &str, name: &str) -> Import {
        Import {
            names: vec![name.to_string()],
            ..Import::module(module)
        }
    }

    /// `use module`
    pub fn module(module: &str) -> Import {
        Import {
            module: module.to_string(),
            path: module.to_string(),
            behind_package: false,
            path_is_text: false,
            names: Vec::new(),
            renamed: None,
            module_as: None,
            name_as: None,
            public: false,
            unfoldable: false,
        }
    }

    /// `from path use names` or `from path {levels} use names`: a line that a print supposes.
    pub(crate) fn supposed(
        path: &str,
        levels: Option<&str>,
        behind_package: bool,
        names: Vec<String>,
    ) -> Import {
        let line = Import {
            names,
            behind_package,
            ..Import::module(path)
        };
        let written = match behind_package {
            true => crate::names::written_behind_package(path),
            false => crate::names::written(path).into_owned(),
        };
        match levels {
            Some(levels) => line
                .by_the_path_as_written(&format!("({written} {})", crate::names::braces(levels))),
            None => line,
        }
    }

    /// With the module named by `path` in antt's line ([`Self::path`]).
    #[must_use]
    pub fn by_the_path(mut self, path: &str) -> Import {
        self.path = path.to_string();
        self
    }

    /// [`Self::by_the_path`] for a path as an author wrote it ([`Self::path_is_text`]).
    #[must_use]
    pub fn by_the_path_as_written(mut self, text: &str) -> Import {
        self.path_is_text = true;
        self.by_the_path(text)
    }

    /// `use module as name`, for a stand-in ([`Self::renamed`])
    #[must_use]
    pub fn renamed(mut self, name: &str) -> Import {
        self.renamed = Some(name.to_string());
        self
    }

    /// The line brings the module in under `name`, a name ([`Self::module_as`])
    #[must_use]
    pub fn module_as(mut self, name: &str) -> Import {
        self.module_as = Some(name.to_string());
        self
    }

    /// `from module use name as new` ([`Self::name_as`])
    #[must_use]
    pub fn name_as(mut self, new: &str) -> Import {
        self.name_as = Some(new.to_string());
        self
    }

    /// `[unfoldable] [pub] use …`
    #[must_use]
    pub fn marked(mut self, public: bool, unfoldable: bool) -> Import {
        (self.public, self.unfoldable) = (public, unfoldable);
        self
    }
}

/// The names at the top of a module's own scope, as its text shows them: its children, the names that the leaves of its header bring, and what it declares. At the head of a `use` path
/// such a name means no library: the loader reads it in the module's scope (`session::tree::Tree::find_all`), and a declaration spelled like the first name of a line that means a
/// library is refused. It answers the one question that is asked of a `use` line which antt itself proposes for the text ([`OwnScope::spell`]).
/// (Public because [`crate::scope::Admit`] is handed one. Only antt makes and asks it.)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnScope(Vec<String>, antt_text::show::Mounts);

impl OwnScope {
    /// That has the names `names`, each plain, as a module's name is kept.
    pub(crate) fn of(names: impl IntoIterator<Item = String>) -> OwnScope {
        let mut names: Vec<String> = names.into_iter().collect();
        names.sort_unstable();
        names.dedup();
        OwnScope(names, Default::default())
    }

    /// For a text for which libraries stand at `mounts`.
    pub(crate) fn among(self, mounts: &antt_text::show::Mounts) -> OwnScope {
        OwnScope(self.0, mounts.clone())
    }

    fn placed(&self, path: &str) -> String {
        self.1.written(path).into_owned()
    }

    /// `path` as the text writes it, if it goes through a named block of the text, whose whole name is among the names: from the block's name on.
    fn begun_at_a_block(&self, path: &str) -> Option<String> {
        let ends = path.match_indices('.').map(|it| it.0).chain([path.len()]);
        let is_one =
            |end: &usize| (self.0.binary_search_by(|it| it.as_str().cmp(&path[..*end]))).is_ok();
        let name = path[..ends.skip(1).find(is_one)?].rfind('.')? + 1;
        Some(crate::names::written(&path[name..]).into_owned())
    }

    /// Whether `first`, as the first name of a `use` path of the text with no `package.` before it, would not be read among the libraries.
    /// (`first` may come with the marks of an escape, as a text writes it; the names are kept without them.)
    pub(crate) fn covers(&self, first: &str) -> bool {
        let first = antt_text::atoms::canonical(first);
        (self.0.binary_search_by(|name| name.as_str().cmp(&first))).is_ok()
    }

    /// The path `path`, from a library's name on, as a new `use` line of the text writes it: behind `package.` exactly where the text's own scope covers its first name.
    pub(crate) fn written(&self, path: &str) -> String {
        if let Some(short) = self.begun_at_a_block(path) {
            return short;
        }
        let path = &self.placed(path);
        match self.covers(path.split('.').next().unwrap_or(path)) {
            true => crate::names::written_behind_package(path),
            false => crate::names::written(path).into_owned(),
        }
    }

    /// Has the refusal `why` of a path of the text say how the module is written there, where it says that ([`WhyNot::AtTheTop`]).
    pub(crate) fn spell_refusal(&self, why: &mut WhyNot) {
        if let WhyNot::AtTheTop {
            library,
            came: PathCame::Plain,
            behind_package,
            ..
        } = why
        {
            *behind_package = self.covers(antt_text::show::first_name(&self.placed(library)));
        }
    }

    /// Has antt's line for `import` written so. (A path that is an author's own text is repeated as it is.)
    pub(crate) fn spell(&self, import: &mut Import) {
        if let Some(short) = (self.begun_at_a_block(&import.path)).filter(|_| !import.path_is_text)
        {
            (import.path, import.path_is_text) = (short, true);
        }
        if !import.path_is_text {
            import.path = self.placed(&import.path);
        }
        let first = import.path.split('.').next().unwrap_or(&import.path);
        import.behind_package = !import.path_is_text && self.covers(first);
    }
}

impl From<Import> for Part {
    fn from(import: Import) -> Part {
        Part::Import(Box::new(import))
    }
}

impl From<Import> for Parts {
    fn from(import: Import) -> Parts {
        Part::from(import).into()
    }
}

/// [`Part::NotHad`]: the loader looked for `module` because a text holds a path through it, and the file cannot have it. No `use` line is refused: the path is.
///
/// An error whose message holds one is marked by the reason, where that says nothing against any text (`From<ScopeError> for ElabError`): with the limit that stopped the module, or as a bug
/// of antt's. So a right text that names such a module is not judged.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NotHad {
    /// the module's whole name
    pub module: String,
    pub why: WhyNot,
    pub said: SaidOfAModule,
    /// as [`ImportRefused::mounts`]
    pub mounts: antt_text::show::Mounts,
}

/// How antt's sentence tells of a [`NotHad`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaidOfAModule {
    /// "the module `M` cannot be had: …"
    CannotBeHad,
    /// "module `M` is private to …", "module `M`: …" ([`WhyNot::said_of`])
    ByItsName,
}

impl NotHad {
    /// antt's words.
    pub fn words(&self) -> String {
        let (module, why) = (self.mounts.written(&self.module), self.why.by(&self.mounts));
        match self.said {
            SaidOfAModule::CannotBeHad => format!(
                "the module `{}` cannot be had: {}",
                crate::names::written(&module),
                why.words()
            ),
            SaidOfAModule::ByItsName => why.said_of(&module),
        }
    }
}

impl From<NotHad> for Part {
    fn from(not_had: NotHad) -> Part {
        Part::NotHad(Box::new(not_had))
    }
}

impl From<NotHad> for Parts {
    fn from(not_had: NotHad) -> Parts {
        Part::from(not_had).into()
    }
}

/// [`Part::ImportRefused`]'s refusal: of a `use` line, or of an import line that a host states as data.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ImportRefused {
    /// the module as the line names it: the beginning of the `use` path at which the walk down the tree of modules ended, or the name that a host's line states. It may be short
    /// (`A.B` for `lib.A.B` in the library `lib`), and has no marks of an escape (`esc.of` for `esc.«of»`). With [`WhyNot::NoSuchName`] it goes on through the rows that denote modules, up to
    /// the module that has no such name. For the whole path, as far as antt knows it: [`WhyNot::module`]
    pub written: String,
    /// the module that the line stands in, by its whole name. `None`: a text that was given no name; and the lexer's and the formatter's refusal, which are not told it
    pub from: Option<String>,
    pub why: WhyNot,
    /// where libraries are mounted for that module: antt's words write each module as its text does
    pub mounts: antt_text::show::Mounts,
}

impl ImportRefused {
    /// A maker, for whoever builds one outside antt: see [`WhyNot::private`] and the makers beside it.
    pub fn new(written: &str, from: Option<&str>, why: WhyNot) -> ImportRefused {
        ImportRefused {
            written: written.to_string(),
            from: from.map(str::to_string),
            why,
            mounts: Default::default(),
        }
    }

    /// antt's sentence.
    pub fn words(&self) -> String {
        match &self.why {
            WhyNot::NoSuchBeginning { first, .. } if self.mounts.hide(first) => format!(
                "module `{}`: that library is mounted here, at `{}`, so its name cannot be written",
                crate::names::shown(first),
                crate::names::shown(&self.mounts.written(first))
            ),
            why => why.by(&self.mounts).with_the_remedy(self.finding()),
        }
    }

    /// antt's sentence without what it advises ([`WhyNot::remedy`]): for a front end that gives its own advice after it. (Not [`Message::finding`], which is all that a message found, this
    /// sentence's advice too.)
    pub fn finding(&self) -> String {
        let why = self.why.by(&self.mounts);
        let finding = why.finding();
        match &why {
            // (These two are said of the module that was had, and go on from its name. The first names it as the line does: its own path may be private.)
            // (the first is a part of a finding, which states each name with its escape)
            WhyNot::NoSuchName { .. } => {
                let written = self.mounts.written(&self.written);
                format!("module `{}` {finding}", crate::names::shown(&written))
            }
            WhyNot::NotPassedOn { module, .. } => {
                format!("module `{}` {finding}", crate::names::shown(module))
            }
            // (these two repeat a first name as it was written)
            WhyNot::NoSuchBeginning { .. } | WhyNot::AtTheTop { .. } => {
                format!("module `{}`: {finding}", crate::names::shown(&self.written))
            }
            _ => {
                let written = self.mounts.written(&self.written);
                format!("module `{}`: {finding}", crate::names::shown(&written))
            }
        }
    }
}

impl From<ImportRefused> for Part {
    fn from(refused: ImportRefused) -> Part {
        Part::ImportRefused(Box::new(refused))
    }
}

impl From<ImportRefused> for Parts {
    fn from(refused: ImportRefused) -> Parts {
        Part::from(refused).into()
    }
}

/// The message that is this refusal and no more. It comes with its matter, `matter::scope::Finding::ImportRefused`, whoever makes it.
impl From<ImportRefused> for Message {
    fn from(refused: ImportRefused) -> Message {
        Message::of(crate::matter::scope::Finding::ImportRefused {
            refused: Box::new(refused),
            by_a_glob: None,
        })
    }
}

/// Why a module cannot be had by whoever names it, or does not give what a line asks of it. The loader finds most of these out ([`crate::session::Modules::resolve`], the tree
/// of modules, the graph of imports) and hands them to the scope checker ([`crate::scope::Available`]); the scope checker finds the rest at the line. Each field that holds a path holds it whole, as the
/// session names the module. [`WhyNot::words`] has antt's words for each, and [`WhyNot::goes_on`] says how they join the module's name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum WhyNot {
    /// The module `parent.child` is there, and is private to `parent` and the modules below it.
    Private {
        parent: String,
        child: String,
        /// the module from which the words say that it is to be named. `None`: they say "from elsewhere", as of an import that a host states
        named_from: Option<String>,
        /// the host gives the children of `parent` ([`crate::session::Modules::children_given`]), so there is no `mod` line to mark `pub`
        children_given: bool,
    },
    /// `parent` has no child `child`. Said of a module that is named whole, as a host names one.
    NoSuchChild {
        parent: String,
        child: String,
        /// as [`WhyNot::Private`]'s
        children_given: bool,
    },
    /// The path's first name is nothing in the importer's own scope (a child of it, a module that a `use` line of it brings), no module at the top of `library`, the importer's own
    /// library, which would be told otherwise, and no library that the importer may name: its own, or one that its library declares as a dependency.
    NoSuchBeginning {
        first: String,
        library: String,
        /// the host gives the children of the library's root
        children_given: bool,
        /// the text writes `package.` before the path, so that the importer's own scope was not asked
        behind_package: bool,
    },
    /// The path's first name is `first`, a module at the top of `library`, the importer's own library. It is in scope in the text of that library's root alone, whose child it is: a first
    /// name is read in the importer's own scope and then among the libraries. From the importer the module is `library.first`.
    AtTheTop {
        first: String,
        library: String,
        /// how the path came to antt, by which antt's words go
        came: PathCame,
        /// In the importer's text something nearer than the libraries is spelled like `library`, so that from there the module is written `package.library.first`. It is settled
        /// where an advised line's is ([`Import::behind_package`]): when the text has been read. Until then, and of a path that came as data, which meets no scope: false
        behind_package: bool,
    },
    /// The path names a module that no library can have, for the reason `why` ([`crate::project::Project::usable_module`]): so `c.c.M`, a module at the top of `c` that is spelled like
    /// `c` itself.
    NotUsable { why: String },
    /// `parent` is a module with children and no text, and the path goes on below it with `child`. That is no child of it that can be had, and no name of it either: a module with no
    /// text has none.
    NeitherChildNorName {
        parent: String,
        child: String,
        /// why `parent.child` cannot be read, in the resolver's or the plug-in's own words. `None`: `parent` has no such child
        of_the_child: Option<String>,
        /// why `parent` has no text, in the resolver's or the plug-in's own words
        of_the_parent: String,
    },
    /// The line brings syntax from `parent.child`, and `parent` has no such child.
    NoChildToGiveSyntax { parent: String, child: String },
    /// The line brings syntax, and no plug-in is registered for `root`, the first name of the path as it is written.
    NoPlugin { root: String },
    /// To import `module` here would close a cycle of imports. `on` has the modules on it, by their whole names, each before the one that it imports: the first is `module`, and the last is
    /// the importer, whose import of `module` would close the cycle. None stands twice. Where `module` reaches the importer by several ways, `on` is one of them. `words` name all of
    /// them, or the two ends alone.
    Cycle {
        module: String,
        words: String,
        on: Vec<String>,
        /// `module` alone is on the cycle, and its header declares its children: a path to a child that has no `mod` line ends in such a cycle
        may_lack_a_mod_line: bool,
    },
    /// `module` was found, and its check stopped before its end: at an error of its own, or at an import whose check had stopped. `bottom` says where it began. However long the chain of
    /// imports between the two, the reason holds the error once, and every importer on the chain shares it. So a refusal for this reason always passes on the error
    /// of another module than the one that it stands in: `bottom.module()`, whose own report has it.
    Stopped {
        module: String,
        by: StoppedBy,
        bottom: std::sync::Arc<Bottom>,
    },
    /// `module` was had, and has no `name` that the importer can name. It need not be the module that the line's path begins with: the path may go on through a row that denotes a
    /// module (`pub use lib.B as BB`). `name` is as antt keeps a name: [`crate::names::written`] writes it as a text does.
    NoSuchName { module: String, name: String },
    /// A `pub use` line names `module`, which is `parent.child` and private to `parent`.
    NotPassedOn {
        module: String,
        parent: String,
        child: String,
    },
    /// antt met a limit of the run on its way to `module`, and does not know whether it can be had. Nothing is found wrong with the line or with any text: a file that stops here was
    /// not judged, and neither was what imports it.
    AtALimit {
        module: String,
        limit: crate::elab::error::Limit,
        words: String,
    },
    /// Any other reason, in words alone: antt's own, or those of a resolver or a plug-in ([`WhyNot::in_the_words_of_a_resolver`]).
    InWords {
        /// the module's whole name, where the resolver gave the path one
        module: Option<String>,
        words: String,
        /// [`WhyNot::goes_on`]
        goes_on: bool,
    },
}

/// How a path came to antt ([`WhyNot::AtTheTop`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathCame {
    /// in a text, with nothing before it: `use Top.{x}`
    Plain,
    /// in a text, behind `package.`: `use package.Top.{x}`
    BehindPackage,
    /// as data, from a host or a plug-in: a stated `use` line or import
    AsData,
}

/// Where a chain of stopped imports began ([`WhyNot::Stopped`]): the module, and the error that stopped it. That is an error of its own, or a cause of its own beside a stopped import
/// (`session::not_importable`).
///
/// An error holds a message, a message may hold the refusal of an import or a module that bars a path ([`NotHad`]), and the reason of either holds a `Bottom`. So that this goes two levels deep and no deeper, whoever builds the values
/// (with no `unsafe`), the fields are private and [`Bottom::new`] alone fills them (`tools/recursion-audit/allowed.txt` rests on that). To write one by hand does not compile:
/// ```compile_fail,E0451
/// # fn f(b: antt_elab::message::Bottom) {
/// let _ = antt_elab::message::Bottom { module: String::new(), ..b };
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Bottom {
    module: String,
    error: crate::elab::error::ElabError,
}

impl Bottom {
    /// The chain of stops began in `module`, with `stopped`. The held error is a fresh one, which keeps of `stopped` its kind, its place, the limit that raised it and its message (a host's handle with it), and
    /// nothing else in which a part can stand. In the message each refusal of an import that was itself stopped is put into antt's words, and so is each stopped module that bars a path. (Such a
    /// refusal stands there where the module has a cause of its own beside it.) The held message has no matter ([`Message::matter`]), since a matter can hold parts. By the three together the held error holds no `Bottom` in its turn. All else that `stopped` has, the module's own report has.
    pub fn new(module: &str, stopped: &crate::elab::error::ElabError) -> Bottom {
        let message = stopped.message.with_stopped_imports_in_words();
        let error = crate::elab::error::ElabError::new(stopped.kind.clone(), stopped.span, message);
        Bottom {
            module: module.to_string(),
            error: error.limited_by(stopped.limit),
        }
    }

    /// The module's whole name.
    pub fn module(&self) -> &str {
        &self.module
    }

    /// The error that stopped it ([`Bottom::new`] says what of it). Its span is a place in that module's text.
    pub fn error(&self) -> &crate::elab::error::ElabError {
        &self.error
    }

    /// [`ElabError::words`](crate::elab::error::ElabError::words) of the error. (A function of its own, and not written out in [`WhyNot::finding`]: it is the one step in the cycle of
    /// the functions that render words which `tools/recursion-audit/allowed.txt` can name by itself.)
    fn words(&self) -> String {
        self.error.words().into_owned()
    }
}

/// What stopped the check of a module ([`WhyNot::Stopped`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoppedBy {
    /// an error in its text, or in an import of it
    Errors,
    /// a limit of the run: nothing was found wrong
    ALimit,
    /// a bug of antt's
    ABug,
}

impl StoppedBy {
    /// What stopped a module whose check ended at the error `stopped`, by that error's marks: a limit, if it names one (`ElabError::limit`); else a bug of antt's, if its kind is one that
    /// only a bug produces ([`ElabError::blames_antt`](crate::elab::error::ElabError::blames_antt)); else errors.
    pub fn of(stopped: &crate::elab::error::ElabError) -> StoppedBy {
        match stopped.limit {
            Some(_) => StoppedBy::ALimit,
            None if stopped.blames_antt() => StoppedBy::ABug,
            None => StoppedBy::Errors,
        }
    }
}

/// Whether `words`, which a resolver or a plug-in hands over as a string, finish a sentence that a module's name begins: "is …", "has …" and "not found …" do. Of antt's own reasons
/// each variant knows ([`WhyNot::goes_on`]); only of words from outside is the first word asked, and only here.
fn begin_with_a_verb(words: &str) -> bool {
    ["is ", "has ", "not found"]
        .iter()
        .any(|verb| words.starts_with(verb))
}

/// What the child `child` of the module `parent` wants, to be one that everybody can name. `children_given`: as [`WhyNot::Private`]'s.
pub(crate) fn wants_pub(parent: &str, child: &str, children_given: bool) -> String {
    let parent = crate::names::written(parent);
    match children_given {
        // (there is no header to mend)
        true => format!(
            "it must be given as a `pub` child of `{parent}`, whose children are not declared by `mod` lines: the program that embeds antt gives them (`Plugin::children`)"
        ),
        false => format!(
            "it wants `pub mod {}` in `{parent}`",
            crate::names::written(child)
        ),
    }
}

/// Makers, for whoever builds a reason outside antt, as a front end's tests do. A maker keeps its signature when its variant gains a field, so a caller still compiles, where a literal
/// that names every field would not.
impl WhyNot {
    /// [`OwnScope::spell_refusal`], by the scope that `scope` gives, which is asked for only if the refusal says how the module is written.
    pub(crate) fn spell_for<'s>(&mut self, scope: &dyn Fn() -> &'s OwnScope) {
        if matches!(self, WhyNot::AtTheTop { .. }) {
            scope().spell_refusal(self);
        }
    }

    /// [`WhyNot::Private`]
    pub fn private(
        parent: &str,
        child: &str,
        named_from: Option<&str>,
        children_given: bool,
    ) -> WhyNot {
        WhyNot::Private {
            parent: parent.to_string(),
            child: child.to_string(),
            named_from: named_from.map(str::to_string),
            children_given,
        }
    }

    /// [`WhyNot::NoSuchBeginning`]
    pub fn no_such_beginning(first: &str, library: &str, children_given: bool) -> WhyNot {
        WhyNot::NoSuchBeginning {
            first: first.to_string(),
            library: library.to_string(),
            children_given,
            behind_package: false,
        }
    }

    /// [`WhyNot::AtTheTop`]
    pub fn at_the_top(first: &str, library: &str, came: PathCame) -> WhyNot {
        WhyNot::AtTheTop {
            first: first.to_string(),
            library: library.to_string(),
            came,
            behind_package: false,
        }
    }

    /// [`WhyNot::NotUsable`]
    pub fn not_usable(why: &str) -> WhyNot {
        WhyNot::NotUsable {
            why: why.to_string(),
        }
    }

    /// [`WhyNot::NoChildToGiveSyntax`]
    pub fn no_child_to_give_syntax(parent: &str, child: &str) -> WhyNot {
        WhyNot::NoChildToGiveSyntax {
            parent: parent.to_string(),
            child: child.to_string(),
        }
    }

    /// [`WhyNot::NoPlugin`]
    pub fn no_plugin(root: &str) -> WhyNot {
        WhyNot::NoPlugin {
            root: root.to_string(),
        }
    }

    /// [`WhyNot::NoSuchName`]
    pub fn no_such_name(module: &str, name: &str) -> WhyNot {
        WhyNot::NoSuchName {
            module: module.to_string(),
            name: name.to_string(),
        }
    }

    /// [`WhyNot::Stopped`], with `by` worked out from `bottom`'s error ([`StoppedBy::of`]). antt's own reasons always agree with that: a module hands its import's `bottom` up only where the
    /// same cause stopped both.
    pub fn stopped(module: &str, bottom: std::sync::Arc<Bottom>) -> WhyNot {
        WhyNot::Stopped {
            module: module.to_string(),
            by: StoppedBy::of(bottom.error()),
            bottom,
        }
    }

    /// Whether a checked file is held to this reason, by what it states of the paths that failed (`not-had`). A reason that is not listed here stops a text that goes on from it.
    /// `InWords` is listed though one such reason, that a module has not had its turn yet, is not so held; no path of a text is known to meet it.
    pub(crate) fn a_file_is_held_to_it(&self) -> bool {
        matches!(
            self,
            WhyNot::Private { .. }
                | WhyNot::NoSuchChild { .. }
                | WhyNot::NoSuchBeginning { .. }
                | WhyNot::AtTheTop { .. }
                | WhyNot::NotUsable { .. }
                | WhyNot::NeitherChildNorName { .. }
                | WhyNot::Cycle { .. }
                | WhyNot::InWords { .. }
        )
    }

    /// [`WhyNot::NotPassedOn`]
    pub fn not_passed_on(module: &str, parent: &str, child: &str) -> WhyNot {
        WhyNot::NotPassedOn {
            module: module.to_string(),
            parent: parent.to_string(),
            child: child.to_string(),
        }
    }
}

impl WhyNot {
    /// This reason, with each module as a text writes it for which libraries are mounted so. It is for words: [`WhyNot::words`] of it says what antt says.
    pub fn by(&self, mounts: &antt_text::show::Mounts) -> WhyNot {
        let mut why = self.clone();
        if mounts.is_empty() {
            return why;
        }
        let modules = match &mut why {
            WhyNot::Private {
                parent, named_from, ..
            } => [Some(parent), named_from.as_mut()],
            WhyNot::NoSuchChild { parent, .. }
            | WhyNot::NeitherChildNorName { parent, .. }
            | WhyNot::NoChildToGiveSyntax { parent, .. } => [Some(parent), None],
            WhyNot::AtTheTop { library, .. } => [Some(library), None],
            WhyNot::NoSuchName { module, .. } => [Some(module), None],
            WhyNot::NotPassedOn { module, parent, .. } => [Some(module), Some(parent)],
            WhyNot::Stopped { module, bottom, .. } => {
                let below = &mut std::sync::Arc::make_mut(bottom).module;
                [Some(module), Some(below)]
            }
            WhyNot::Cycle {
                module, words, on, ..
            } => {
                let written = |it: &String| crate::names::written(&mounts.written(it)).to_string();
                let all = Vec::from_iter(on.iter().chain([&*module]).map(written));
                *words = format!("{}{}", crate::session::A_CYCLE, all.join(" → "));
                [None, None]
            }
            // (these name no module, or name it in a resolver's words)
            WhyNot::NoSuchBeginning { .. }
            | WhyNot::NotUsable { .. }
            | WhyNot::NoPlugin { .. }
            | WhyNot::AtALimit { .. }
            | WhyNot::InWords { .. } => [None, None],
        };
        for module in modules.into_iter().flatten() {
            *module = mounts.written(module).into_owned();
        }
        why
    }

    /// A reason of antt's own that is a sentence by itself.
    pub(crate) fn whole(words: impl Into<String>) -> WhyNot {
        WhyNot::InWords {
            module: None,
            words: words.into(),
            goes_on: false,
        }
    }

    /// A reason in the words of a resolver or of a plug-in, of the module `module` if the path was given a name. They come as a string ([`crate::session::Modules::read`],
    /// [`crate::plugin::Plugin::module`]), so how they join the module's name is not known, and goes by their first word ([`begin_with_a_verb`]).
    pub fn in_the_words_of_a_resolver(module: Option<&str>, words: String) -> WhyNot {
        WhyNot::InWords {
            module: module.map(str::to_string),
            goes_on: begin_with_a_verb(&words),
            words,
        }
    }

    /// antt's words for the reason, as they stand after "module `M`: ": what is wrong ([`WhyNot::finding`]) and then what to do about it ([`WhyNot::remedy`]).
    pub fn words(&self) -> String {
        self.with_the_remedy(self.finding())
    }

    /// `finding`, which says what is wrong, and then [`WhyNot::remedy`], if there is one: after a colon, but in [`WhyNot::NoPlugin`]'s sentence after a semicolon, as it was always written.
    fn with_the_remedy(&self, finding: String) -> String {
        let joint = match self {
            WhyNot::NoPlugin { .. } => "; ",
            _ => ": ",
        };
        match self.remedy() {
            Some(remedy) => format!("{finding}{joint}{remedy}"),
            None => finding,
        }
    }

    /// What antt advises to do about it, where its words set that apart. It speaks of `mod` lines, or of the program that embeds antt: a front end whose authors know neither gives
    /// its own advice after [`WhyNot::finding`].
    pub fn remedy(&self) -> Option<String> {
        match self {
            WhyNot::Private {
                parent,
                child,
                named_from,
                children_given,
            } => {
                let from = match named_from {
                    Some(from) => format!("`{}`", crate::names::written(from)),
                    None => "elsewhere".to_string(),
                };
                let wants = wants_pub(parent, child, *children_given);
                Some(format!("to be named from {from} {wants}"))
            }
            WhyNot::NoSuchChild {
                parent,
                child,
                children_given,
            } => Some(wants_pub(parent, child, *children_given)),
            WhyNot::NotPassedOn { parent, child, .. } => Some(format!(
                "{}, or `use` here without `pub`",
                wants_pub(parent, child, false)
            )),
            WhyNot::Cycle {
                may_lack_a_mod_line: true,
                ..
            } => Some(
                "the path leads back to the module that writes it. If it names a child, add that child's `mod` line to that module's header; the module's own items need no `use` line".to_string(),
            ),
            WhyNot::NoPlugin { .. } => Some(
                "check or format this file with the program that embeds antt together with that plug-in (antt's docs/surface-syntax.md, on imported syntax)".to_string(),
            ),
            _ => None,
        }
    }

    /// What is wrong, in antt's words, without [`WhyNot::remedy`].
    pub fn finding(&self) -> String {
        // (A module's name is stated as a text must write it: one spelled like a keyword has its marks, `«package»`.)
        let written = |name: &str| crate::names::written(name).into_owned();
        match self {
            WhyNot::Private { parent, .. } => {
                format!(
                    "is private to `{}` and the modules below it",
                    written(parent)
                )
            }
            WhyNot::NoSuchChild {
                parent,
                child,
                children_given: true,
            } => format!(
                "module `{}` has no child `{}`, so it is no module",
                written(parent),
                written(child)
            ),
            WhyNot::NoSuchChild { .. } => "no `mod` line names it, so it is no module".to_string(),
            WhyNot::NoSuchBeginning {
                first,
                behind_package: true,
                ..
            } => format!(
                "not found: `package.` must be followed by a library's name, and `{}` is neither this library's name nor that of a library that it declares as a dependency. For a child of this module, or a module that a `use` line of it brings, leave `package.` out",
                written(first)
            ),
            WhyNot::NoSuchBeginning { first, .. } => format!(
                "not found: `{}` is no child of the module that writes it and no module that a `use` line of it brings, and it is neither this library's name nor that of a library that it declares as a dependency",
                written(first)
            ),
            WhyNot::AtTheTop {
                first,
                library: own,
                came,
                behind_package,
            } => {
                let whole = format!("{own}.{first}");
                let (first, own) = (written(first), written(own));
                match came {
                    PathCame::Plain => format!(
                        "`{first}` is a module at the top of the library `{own}`, and is not in scope here: a path's first name is read among this module's own `mod` children and what its `use` lines bring, and then among the libraries. From here it is `{}`",
                        match behind_package {
                            true => crate::names::written_behind_package(&whole),
                            false => written(&whole),
                        }
                    ),
                    PathCame::BehindPackage => format!(
                        "`package.` must be followed by a library's name, and `{first}` is neither `{own}` nor a library that `{own}` declares as a dependency. The module `{first}` of `{own}` is written `{}`",
                        crate::names::written_behind_package(&whole)
                    ),
                    PathCame::AsData => format!(
                        "a path that is handed over as data begins at the libraries, and `{first}` is none that `{own}` may name: its own name, or a library that it declares as a dependency. The module `{first}` of `{own}` itself is `{}`",
                        written(&whole)
                    ),
                }
            }
            WhyNot::NotUsable { why } => format!("is not a usable module — {why}"),
            WhyNot::NeitherChildNorName {
                parent,
                child,
                of_the_child,
                of_the_parent,
            } => {
                let (parent, child) = (written(parent), written(child));
                let no_child = match of_the_child {
                    Some(why) => why.clone(),
                    None => format!("`{parent}` has no such child"),
                };
                format!(
                    "{no_child}; nor is `{child}` a name of module `{parent}`, which has no text: {of_the_parent}"
                )
            }
            WhyNot::NoChildToGiveSyntax { parent, child } => format!(
                "module `{}` has no child `{}`, and only a module has syntax to give",
                written(parent),
                written(child)
            ),
            WhyNot::NoPlugin { root } => format!(
                "this import brings syntax, which only a plug-in's module exports, and no plug-in is registered for `{}` here",
                written(root)
            ),
            WhyNot::Stopped { module, by, bottom } => {
                let words = bottom.words();
                let stopped = match by {
                    StoppedBy::Errors => format!("has errors ({words})"),
                    StoppedBy::ALimit => {
                        format!("could not be checked, because a limit was met ({words})")
                    }
                    StoppedBy::ABug => {
                        format!("could not be checked, because of a bug in antt ({words})")
                    }
                };
                match *module == bottom.module {
                    true => stopped,
                    false => format!(
                        "rests on module `{}`, which {stopped}",
                        written(&bottom.module)
                    ),
                }
            }
            WhyNot::NoSuchName { name, .. } => format!(
                "has no `{}` that can be named from here",
                crate::names::shown(name)
            ),
            WhyNot::NotPassedOn { parent, .. } => format!(
                "is private to `{}` and the modules below it, so `pub use` cannot pass it on",
                written(parent)
            ),
            WhyNot::Cycle { words, .. }
            | WhyNot::AtALimit { words, .. }
            | WhyNot::InWords { words, .. } => words.clone(),
        }
    }

    /// Whether the words finish a sentence that the module's name begins, "module `M` is private to …", and so can follow the name with no colon. Else they are a sentence by
    /// themselves. (The sentence of a `use` line keeps its colon all the same: [`ImportRefused::finding`].)
    pub fn goes_on(&self) -> bool {
        match self {
            WhyNot::Private { .. }
            | WhyNot::NoSuchBeginning { .. }
            | WhyNot::NotUsable { .. }
            | WhyNot::NoSuchName { .. }
            | WhyNot::NotPassedOn { .. } => true,
            WhyNot::NoSuchChild { .. }
            | WhyNot::AtTheTop { .. }
            | WhyNot::NoChildToGiveSyntax { .. }
            | WhyNot::NoPlugin { .. }
            | WhyNot::Cycle { .. }
            | WhyNot::AtALimit { .. } => false,
            WhyNot::Stopped { module, by, bottom } => {
                *by == StoppedBy::Errors && *module == bottom.module
            }
            // (it begins with the resolver's words, where it has them)
            WhyNot::NeitherChildNorName { of_the_child, .. } => {
                of_the_child.as_deref().is_some_and(begin_with_a_verb)
            }
            WhyNot::InWords { goes_on, .. } => *goes_on,
        }
    }

    /// "module `M` is private to …", or "module `M`: import cycle: …" ([`WhyNot::goes_on`]).
    pub fn said_of(&self, module: &str) -> String {
        let join = if self.goes_on() { " " } else { ": " };
        format!(
            "module `{}`{join}{}",
            crate::names::written(module),
            self.words()
        )
    }

    /// The whole path of the module that is meant, as far as antt knows it. Where the module is not there, it is the path that it would have.
    pub fn module(&self) -> Option<String> {
        match self {
            WhyNot::AtTheTop { first, library, .. } => Some(format!("{library}.{first}")),
            WhyNot::Private { parent, child, .. }
            | WhyNot::NoSuchChild { parent, child, .. }
            | WhyNot::NeitherChildNorName { parent, child, .. }
            | WhyNot::NoChildToGiveSyntax { parent, child } => Some(format!("{parent}.{child}")),
            WhyNot::Cycle { module, .. }
            | WhyNot::AtALimit { module, .. }
            | WhyNot::Stopped { module, .. }
            | WhyNot::NoSuchName { module, .. }
            | WhyNot::NotPassedOn { module, .. } => Some(module.clone()),
            WhyNot::InWords { module, .. } => module.clone(),
            WhyNot::NoSuchBeginning { .. } | WhyNot::NotUsable { .. } | WhyNot::NoPlugin { .. } => {
                None
            }
        }
    }

    /// The limit of the run for want of which the module cannot be had, if that is the reason: antt met it on the way to the module, or it stopped the module or one that it rests on.
    /// Nothing is then found wrong with any text.
    pub fn limit(&self) -> Option<crate::elab::error::Limit> {
        match self {
            WhyNot::AtALimit { limit, .. } => Some(*limit),
            WhyNot::Stopped {
                by: StoppedBy::ALimit,
                bottom,
                ..
            } => bottom.error().limit,
            _ => None,
        }
    }

    /// Whether a bug of antt's stopped the module, or one that it rests on.
    pub fn is_a_bug_of_antts(&self) -> bool {
        matches!(
            self,
            WhyNot::Stopped {
                by: StoppedBy::ABug,
                ..
            }
        )
    }

    /// The report's name for the kind of reason (s7 §7.2).
    pub fn name(&self) -> &'static str {
        match self {
            WhyNot::Private { .. } => "private",
            WhyNot::NoSuchChild { .. } => "no-such-child",
            WhyNot::NoSuchBeginning { .. } => "no-such-beginning",
            WhyNot::AtTheTop { .. } => "at-the-top",
            WhyNot::NotUsable { .. } => "not-usable",
            WhyNot::NeitherChildNorName { .. } => "neither-child-nor-name",
            WhyNot::NoChildToGiveSyntax { .. } => "no-child-to-give-syntax",
            WhyNot::NoPlugin { .. } => "no-plugin",
            WhyNot::Cycle { .. } => "cycle",
            WhyNot::AtALimit { .. } => "limit",
            WhyNot::Stopped { .. } => "stopped",
            WhyNot::NoSuchName { .. } => "no-such-name",
            WhyNot::NotPassedOn { .. } => "not-passed-on",
            WhyNot::InWords { .. } => "in-words",
        }
    }
}

/// [`Part::MayDo`]'s hint.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MayDo {
    /// one string of words and antt's syntax, as [`Part::ToDo`]'s
    pub hint: String,
    /// the definitions, by their whole names, that the hint advises to unfold, which a trial run can test
    /// ([`Message::a_trial_bore_the_hint_out`]); none, if it advises something else
    pub unfolds: Vec<String>,
    /// the hint says of definitions that they do not unfold where the refusal was made, or goes by that (the one on `omega`'s proofs). It is taken out again where that is found not to bear on
    /// the refusal, or where a note says the same ([`Message::drop_the_hints_on_unfolding`])
    pub on_unfolding: bool,
    /// this is `Clause::DoNotUnfold`'s hint on native operations, which can go alone ([`Message::drop_the_hint_on_native_operations`])
    pub on_natives: bool,
}

// Parts are built in stack frames before they go into a list. A variant that needs more than a string is boxed.
const _: () = assert!(size_of::<Part>() <= 4 * size_of::<usize>());
// (what a message holds beside what was found lies behind one pointer)
const _: () = assert!(size_of::<Message>() <= 4 * size_of::<usize>());

impl Part {
    /// [`antt_text::show::Term::shows_a_call_that_was_read`], of a term.
    pub fn shows_a_call_that_was_read(&self) -> bool {
        matches!(self, Part::Term(t) | Part::Clipped(t, _) if t.shows_a_call_that_was_read())
    }

    /// [`antt_text::show::Term::plain`], of a term: for whoever reads the print in the term's stead.
    #[must_use]
    pub fn plain(&self) -> Part {
        match self {
            Part::Term(t) if t.reads_otherwise_plainly() => Part::Term(t.plain().clone().into()),
            Part::Clipped(t, most) if t.reads_otherwise_plainly() => {
                Part::Clipped(t.plain().clone().into(), *most)
            }
            other => other.clone(),
        }
    }

    /// For a note, under which no `use` line stands: [`Self::plain`], if the term supposes one.
    #[must_use]
    pub fn with_whole_paths(&self) -> Part {
        match self {
            Part::Term(t) | Part::Clipped(t, _) if t.supposes_a_line() => self.plain(),
            other => other.clone(),
        }
    }

    /// The text of this part in a note: [`Self::with_whole_paths`], spelled.
    pub fn in_a_note(&self) -> String {
        antt_syntax::part(&self.with_whole_paths()).into_owned()
    }

    /// This part as a reminder of at most `most` bytes: a term as a [`Part::Clipped`]; words that stand for a term which is not shown, cut here and now.
    #[must_use]
    pub fn clipped(self, most: u32) -> Part {
        let cut = |text: &str| antt_syntax::clipped(text, most as usize);
        match self {
            Part::Term(term) => Part::Clipped(term, most),
            Part::Words(text) => Part::Words(cut(&text).into()),
            Part::Unsorted(text) => Part::Unsorted(cut(&text)),
            other => other,
        }
    }

    /// The term that this part quotes, unclipped. None of one that is clipped to less than a line: that only reminds of what was written, as in `cc`'s list of equations.
    pub(crate) fn quoted_whole(&self) -> Option<Part> {
        match self {
            Part::Term(_) => Some(self.clone()),
            Part::Clipped(term, most) if *most as usize > crate::report::BY_SHAPE.width => {
                Some(Part::Term(term.clone()))
            }
            _ => None,
        }
    }

    /// antt's own print of this part, for antt to look at ([`Print`]).
    pub fn print(&self) -> Print {
        Print(match self {
            Part::Term(t) | Part::Clipped(t, _) if t.reads_otherwise_plainly() => {
                antt_syntax::part(&self.plain()).into_owned()
            }
            _ => antt_syntax::part(self).into_owned(),
        })
    }
}

/// antt's own print of a part, for antt itself to look at: to measure it, to hold it against another print, to look into it.
///
/// It is no piece of a message. It has no `Display` and is no [`Parts`], and neither has a [`Part`] a `Display`: so a `format!` that is handed a term does not
/// compile, and what a message quotes stays a part until the message is spelled ([`m!`](crate::m) keeps it). A term that was made into a string on the way is one that no front end can
/// spell in its own syntax and no report can list. (This stops an accidental `format!`. A `String` is still a part, and
/// a whole [`Message`] still has a `Display`.)
///
/// It is the PLAIN print ([`Part::plain`]). antt holds prints against each other, measures them and looks into them to choose its words, and
/// what it chooses so must not hang on how a stuck eliminator is displayed. A part that stays a part until its message is spelled ([`antt_syntax::parts`]) shows the call.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Print(String);

impl std::ops::Deref for Print {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl Print {
    /// The print as a string, for what holds strings and is no error's message: a note, a key of the report.
    pub fn into_text(self) -> String {
        self.0
    }
}

/// What a tactic that looked for a call in vain says where the goal, as printed, shows a call that the term does not hold.
pub const A_CALL_THAT_WAS_READ: &str = ". (A clause has fired here, so the recursive call that it left is really the function's eliminator. It is printed as the call, but this tactic does not see a call there. Give the lemma its arguments)";

/// [`A_CALL_THAT_WAS_READ`] where every lemma has its arguments already.
pub const A_CALL_THAT_WAS_READ_NO_ADVICE: &str = ". (A clause has fired here, so the recursive call that it left is really the function's eliminator. It is printed as the call, but this tactic does not see a call there)";

/// A place in a text. antt prints it as a line and a column. A front end that handed antt an excerpt
/// of a larger file can map the range ([`Place::at`]) back and print the place in that file.
///
/// Or the place of what a host built, which stands in no text: a ticket ([`crate::names::NameTable::place`]). antt invents no line and column
/// for it. The host knows it by its own handle ([`crate::session::ModuleReport::placed`] of [`Place::at`]), and prints it in its own way
/// ([`antt_syntax::message_placing`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    at: Span,
    /// the line of the range's start, counted from 1; 0 for a ticket
    line: u32,
    /// its column, counted from 1 in code points
    column: u32,
}

impl Place {
    /// The place `at`, a range of `src` on character boundaries, or a ticket; `lines` is `src`'s map.
    pub fn new(src: &str, lines: &LineMap, at: Span) -> Place {
        let (line, column) = match at.placed() {
            crate::span::Placed::Ticket(_) => (0, 0),
            _ => lines.line_col(src, at.start),
        };
        Place {
            at,
            line: line as u32,
            column: column as u32,
        }
    }

    /// Where `token` stands.
    pub(crate) fn of(token: &crate::token::Token) -> Place {
        Place {
            at: token.span,
            line: token.line + 1,
            column: token.col + 1,
        }
    }

    /// The range, in bytes of the text.
    pub fn at(&self) -> Span {
        self.at
    }

    /// The range `at` of `src`, which antt writes `3:1–3:20`: two places with a dash between. The first has the whole range; the second
    /// is empty and stands at the range's end, one past its last character.
    /// A ticket is one place.
    pub fn range(src: &str, lines: &LineMap, at: Span) -> Parts {
        if let crate::span::Placed::Ticket(_) = at.placed() {
            return crate::m![Place::new(src, lines, at)];
        }
        let end = Span {
            start: at.end,
            end: at.end,
        };
        crate::m![Place::new(src, lines, at), "–", Place::new(src, lines, end)]
    }
}

impl Part {
    /// This part, a term that is shown because it did not pass its check, with nothing left out that the surface language can write
    /// (`antt_text::show::Term::in_full_with_whole_operators_kept`).
    #[must_use]
    pub fn of_a_term_that_failed_its_check(self) -> Part {
        match self {
            Part::Term(term) => Part::Term(term.in_full_with_whole_operators_kept().into()),
            other => other,
        }
    }

    /// This part, if it is a term, with nothing left out that the surface language can write (`antt_text::show::Term::with_every_implicit_written`).
    #[must_use]
    pub fn with_every_implicit_written(self) -> Part {
        match self {
            Part::Term(term) => Part::Term(term.with_every_implicit_written().into()),
            other => other,
        }
    }

    /// [`Self::with_every_implicit_written`], and with no fold (`antt_text::show::Term::with_no_fold`).
    #[must_use]
    pub(crate) fn in_full(self) -> Part {
        match self {
            Part::Term(term) => {
                Part::Term(term.with_every_implicit_written().with_no_fold().into())
            }
            other => other,
        }
    }

    /// The net under the rules by which a print leaves something out. `one` and
    /// `other` are held against each other in one message, and `alike` says whether two prints fail to show the difference that the
    /// message is about. If the two are alike as they are, and are not alike in full, they are replaced by those fuller prints: so two
    /// constructors of one spelling come out behind their types. If a rule has a hole, the reader gets a longer message in place of two
    /// texts that read alike. The net does not reach what an exception leaves out: a full print leaves
    /// that out as well, since the surface language cannot write it.
    pub fn tell_apart(one: &mut Part, other: &mut Part, alike: impl Fn(&Part, &Part) -> bool) {
        if !alike(one, other) {
            return;
        }
        let full = [&*one, &*other].map(|part| part.clone().in_full());
        if !alike(&full[0], &full[1]) {
            [*one, *other] = full;
        }
    }
}

impl From<String> for Part {
    fn from(unsorted: String) -> Part {
        Part::Unsorted(unsorted)
    }
}

impl From<antt_text::show::Term> for Part {
    fn from(term: antt_text::show::Term) -> Part {
        Part::Term(term.into())
    }
}

impl From<Place> for Part {
    fn from(place: Place) -> Part {
        Part::Place(place)
    }
}

/// A run of parts: what [`m!`](crate::m) makes.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Parts(Vec<Part>);

impl Parts {
    pub fn as_slice(&self) -> &[Part] {
        &self.0
    }

    /// [`Message::spell_the_imports`], of these parts.
    pub(crate) fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s OwnScope) {
        use crate::matter::Datum;
        for part in &mut self.0 {
            match part {
                Part::Import(import) => import.spell_the_imports(scope),
                Part::ImportRefused(refused) => refused.spell_the_imports(scope),
                Part::NotHad(not_had) => not_had.why.spell_for(scope),
                _ => {}
            }
        }
    }

    pub fn push(&mut self, more: impl Into<Parts>) {
        self.0.extend(more.into().0);
    }

    /// Whether these print as nothing: there is no part, or each is an empty string.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|part| match part {
            Part::Words(text) => text.is_empty(),
            Part::AsPrinted(text) | Part::Unsorted(text) | Part::ToDo(text) => text.is_empty(),
            Part::MayDo(may) => may.hint.is_empty(),
            Part::Term(_)
            | Part::Clipped(..)
            | Part::Place(_)
            | Part::Import(_)
            | Part::ImportRefused(_)
            | Part::NotHad(_)
            | Part::Notion(_) => false,
        })
    }

    /// `items` with `between` between each two: what `join` is for strings.
    pub fn joined(items: impl IntoIterator<Item = Parts>, between: &str) -> Parts {
        let mut all = Parts::default();
        for (k, item) in items.into_iter().enumerate() {
            if k > 0 {
                all.push(between);
            }
            all.push(item);
        }
        all
    }

    /// These, with each run of strings not yet split made one string, and empty ones left out: for a comparison of what two runs of parts say, to which it is nothing where one
    /// such string ends and the next begins. No other class of part is joined.
    pub(crate) fn with_strings_joined(&self) -> Parts {
        let mut joined: Vec<Part> = Vec::new();
        for part in &self.0 {
            match (joined.last_mut(), part) {
                (_, Part::Unsorted(more)) if more.is_empty() => {}
                (Some(Part::Unsorted(text)), Part::Unsorted(more)) => text.push_str(more),
                _ => joined.push(part.clone()),
            }
        }
        Parts(joined)
    }

    /// These without `prefix`, if the first of them is a string not yet split, or one that gives a hint, that begins with it. It looks at
    /// the first part alone. So unlike a string's `strip_prefix` it gives `None` for an empty run and for one that begins with a term or a
    /// place, whatever `prefix` is.
    pub(crate) fn strip_prefix(&self, prefix: &str) -> Option<Parts> {
        let (first, rest) = self.0.split_first()?;
        let first = match first {
            Part::Unsorted(first) => Part::Unsorted(first.strip_prefix(prefix)?.to_string()),
            Part::ToDo(first) => Part::ToDo(first.strip_prefix(prefix)?.to_string()),
            Part::MayDo(may) => Part::MayDo(Box::new(MayDo {
                hint: may.hint.strip_prefix(prefix)?.to_string(),
                unfolds: may.unfolds.clone(),
                on_unfolding: may.on_unfolding,
                on_natives: may.on_natives,
            })),
            _ => return None,
        };
        let mut left = Parts::from(first);
        left.0.extend_from_slice(rest);
        Some(left)
    }
}

impl From<Part> for Parts {
    fn from(part: Part) -> Parts {
        Parts(vec![part])
    }
}

impl From<Place> for Parts {
    fn from(place: Place) -> Parts {
        Part::Place(place).into()
    }
}

impl From<&Part> for Parts {
    fn from(part: &Part) -> Parts {
        part.clone().into()
    }
}

impl From<&Parts> for Parts {
    fn from(parts: &Parts) -> Parts {
        parts.clone()
    }
}

impl From<String> for Parts {
    fn from(unsorted: String) -> Parts {
        Part::Unsorted(unsorted).into()
    }
}

impl From<&str> for Parts {
    fn from(unsorted: &str) -> Parts {
        unsorted.to_string().into()
    }
}

/// What stands between one piece of advice and the next ([`Message::advise`]).
pub(crate) fn then() -> Part {
    words(antt_syntax::THEN)
}

/// `text` as words: for English made at run time, and for a front end's own message.
pub fn words(text: impl Into<std::borrow::Cow<'static, str>>) -> Part {
    Part::Words(text.into())
}

/// The pieces given, in order, as [`Parts`](crate::message::Parts): what `format!` is for a string. A piece
/// is a part, a reference to one, a run of parts, or a string, which is not yet split into parts.
#[macro_export]
macro_rules! m {
    ($($piece:expr),+ $(,)?) => {{
        let mut parts = $crate::message::Parts::default();
        $(parts.push($piece);)+
        parts
    }};
}

/// A limit of the run that whoever runs antt may set. The limit's own sentence calls it by its name, "the step limit" or "the memory
/// limit", and names no flag: how it is set is for the program that runs antt to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunLimit {
    Steps,
    Memory,
}

impl RunLimit {
    pub const ALL: [RunLimit; 2] = [RunLimit::Steps, RunLimit::Memory];
}

/// What an error says: what was found and, apart from it, what to write instead;
/// and which limits of the run it speaks of raising. A host's own refusal may hold the host's name for
/// it as well ([`Message::hosts`]).
#[derive(Clone, Debug, Default)]
pub struct Message {
    found: Parts,
    /// (boxed to keep every error that holds a message small)
    more: Option<Box<More>>,
}

/// Two messages are equal if they say the same. The host's handle says nothing: antt "never compares, orders or hashes one" ([`Handle`]), so a refusal is the same
/// refusal with a handle, with another, and with none. It follows that a message which holds nothing beside what was found is the same whether it has an empty box or no box.
impl PartialEq for Message {
    fn eq(&self, other: &Message) -> bool {
        let nothing = More::default();
        let [mine, theirs] = [self, other].map(|m| m.more.as_deref().unwrap_or(&nothing));
        // (each field is named, so that one which is added later has to be looked at here)
        let More {
            plainly,
            advice,
            perhaps,
            raising,
            host: _,
            typed: _,
        } = mine;
        self.found == other.found
            && *plainly == theirs.plainly
            && *advice == theirs.advice
            && *perhaps == theirs.perhaps
            && *raising == theirs.raising
    }
}

impl Eq for Message {}

/// What a message holds beside what was found. (It has no equality of its own: [`Message`]'s leaves the handle out.)
#[derive(Clone, Debug, Default)]
struct More {
    /// the strings among the parts that were made of prints in which eliminators are shown as calls, each with what it reads with none shown
    /// ([`Message::plain`]); an empty reading: the string is left out
    plainly: Vec<(String, String)>,
    advice: Option<Parts>,
    /// [`Message::advice_may_not_bear`]
    perhaps: bool,
    /// [`Message::raising`], by [`RunLimit::ALL`]'s order
    raising: [bool; 2],
    /// [`Message::hosts`]
    host: Option<Handle>,
    typed: Typed,
}

/// How many LOOKS [`Message::audit`] has taken in this process (one for each spelling of a message that it holds to its matter: a message that is spelled thrice counts
/// thrice), and how many of those at a message with something added: so that its silence can be told from its not having looked.
pub(crate) static LOOKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub(crate) static LOOKS_WITH_AN_ADDITION: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Whether [`Message::audit`] looks: only with debug assertions, as for antt's other audits (`evacuate.rs`). It is a check of
/// antt's own conversion and not of a text, and it words each message that it looks at a second time: no release build pays for it, and none can panic by it.
/// Four more audits go by it: `ElabError::audit`, `ElabError::of_checked`, `Legend::of_checked` and `Legend::into_reason` (docs/elaborator/messages-as-data.md, section 7).
/// Each panics where two things that should be equal are not.
pub(crate) const AUDITED: bool = cfg!(debug_assertions);

/// One line for a look of one of the audits, at the end of the file that `ANTT_AUDIT_MATTER_LOG` names, if it names one: so that an audit's reach is a count. The line goes out by one
/// write, since many test processes write to one file.
pub(crate) fn note_an_audit(line: std::fmt::Arguments<'_>) {
    if let Some(log) = std::env::var_os("ANTT_AUDIT_MATTER_LOG")
        && let Ok(mut log) = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(log)
    {
        use std::io::Write;
        let _ = log.write_all(format!("{line}\n").as_bytes());
    }
}

/// [`Message::matter`], and whether the message was changed after it was made of that.
///
/// It counts for nothing in `==`: two messages are equal if they say the same, whichever code made them ([`Message`]'s own `==` leaves it out). And of its inside it shows
/// nothing in `{:?}`, which prints `typed: _`: `report::metavariables_shown_within` reads an error's `Debug` form for what its WORDS show.
#[derive(Clone, Default)]
struct Typed {
    matter: Option<crate::matter::Matter>,
    /// what was done to the message since, as data, in order
    added: Vec<crate::matter::Added>,
    /// what was done to it that `added` does not hold: by which calls, in order
    touched: Vec<Door>,
}

/// A call that changes a finished message in a way that is not (yet) data. (The list changes as such calls become data.) `ATrialBoreTheHintOut` and `DropTheHintsOnUnfolding` never reach
/// [`Message::changed_by`]: their callers always note the change as data ([`Message::adding`]). `AddComputed` reaches it only where the clause could not be noted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Door {
    Prepend,
    Append,
    Advise,
    AddAside,
    AddAsPrinted,
    AddComputed,
    HintBeforeTheOthers,
    ReadsPlainly,
    SpeaksOfRaising,
    /// a hint was borne out by a trial: what may help became what to do
    ATrialBoreTheHintOut,
    /// hints were taken out again
    DropTheHintsOnUnfolding,
    /// a term gave way to the same term computed
    ShowInstead,
    /// the plain reading: the words show no call, the matter's terms may
    Plain,
    /// the message without what it advises, which the matter still holds
    WithoutTheAdvice,
}

impl Door {
    /// Whether what it does only ADDS to what the message said. The others take something back or say it otherwise.
    fn only_adds(self) -> bool {
        !matches!(
            self,
            Door::ATrialBoreTheHintOut
                | Door::ShowInstead
                | Door::DropTheHintsOnUnfolding
                | Door::Plain
                | Door::WithoutTheAdvice
        )
    }
}

/// How a message's words stand to its matter ([`Message::since`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Since {
    /// The words are what the matter and [`Message::added`] say, and no more. An entry of `added` can take something of the matter back
    /// ([`crate::matter::Added::HintsOnUnfoldingDropped`]), so the two are read together.
    Whole,
    /// Words were added that are not data: the matter is true, and is not all.
    SaysMore,
    /// Something that the matter holds was taken back or is said otherwise, and no entry of [`Message::added`] says so: the words go before the matter.
    SaysOther,
}

impl std::fmt::Debug for Typed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("_")
    }
}

impl From<Parts> for Message {
    fn from(found: Parts) -> Message {
        Message {
            found,
            ..Message::default()
        }
    }
}

impl From<Part> for Message {
    fn from(found: Part) -> Message {
        Parts::from(found).into()
    }
}

impl From<String> for Message {
    fn from(unsorted: String) -> Message {
        Parts::from(unsorted).into()
    }
}

impl From<&str> for Message {
    fn from(unsorted: &str) -> Message {
        Parts::from(unsorted).into()
    }
}

/// The message in antt's syntax ([`antt_syntax::message`]), for a reader that wants one string of it; for
/// what was found alone, [`Message::finding`]. A front end with a syntax of its own spells the parts
/// instead.
impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // (`pad`, as for a `str`: a width or a precision in the format string counts)
        f.pad(&antt_syntax::message(self))
    }
}

impl From<Message> for String {
    fn from(message: Message) -> String {
        antt_syntax::message(&message)
    }
}

impl Message {
    /// The message as it reads where no eliminator is shown as a call: each of its terms [`Part::plain`], and each string that was made of
    /// shown prints replaced by its plain reading ([`Message::reads_plainly`]). (A string that was made of a part's print, [`Part::print`], is plain
    /// already.) For holding two messages against each other by what they are about, and for a note that quotes a refusal and may stay with what is
    /// saved.
    #[must_use]
    pub fn plain(&self) -> Message {
        let none = Vec::new();
        let plainly = self.more.as_ref().map_or(&none, |more| &more.plainly);
        // (Two strings of one message may read alike as shown, two empty ones above all: their plain readings are taken in the order in which they were given, which is
        // the order in which the strings stand.)
        let taken = std::cell::RefCell::new(vec![false; plainly.len()]);
        let reading_of = |text: &String| {
            let mut taken = taken.borrow_mut();
            let k = (0..plainly.len()).find(|k| !taken[*k] && plainly[*k].0 == *text)?;
            taken[k] = true;
            Some(&plainly[k])
        };
        let plain = |parts: &Parts| {
            Parts(
                (parts.0.iter())
                    .filter_map(|part| match part {
                        Part::AsPrinted(text) | Part::Unsorted(text) => {
                            match (reading_of(text), part) {
                                (None, _) => Some(part.clone()),
                                (Some((_, plain)), _) if plain.is_empty() => None,
                                (Some((_, plain)), Part::AsPrinted(_)) => {
                                    Some(Part::AsPrinted(plain.clone()))
                                }
                                (Some((_, plain)), _) => Some(Part::Unsorted(plain.clone())),
                            }
                        }
                        Part::ToDo(text) if reading_of(text).is_some_and(|it| it.1.is_empty()) => {
                            None
                        }
                        part => Some(part.plain()),
                    })
                    .collect(),
            )
        };
        let mut message = self.clone();
        message.found = plain(&self.found);
        if let Some(more) = &mut message.more {
            more.plainly.clear();
            if let Some(advice) = &mut more.advice {
                *advice = plain(advice);
            }
        }
        // (a message that shows no call reads plainly as it reads: nothing has changed, and nothing is marked)
        if message != *self {
            message.touch(Door::Plain);
        }
        message
    }

    /// A trial run with the definitions `unfolded` added to the `unfolding` line was refused no more. A hint of this message that advises to
    /// unfold all of those, and perhaps others, is borne out: to follow it is to do what the run did, or more. It becomes a [`Part::ToDo`]. Any other hint stays as it is:
    /// one that names too few, since to follow it is not what was tried, and one on something else, since the run showed nothing of it.
    /// Printed as one string the message reads as before: only the order of its lines changes.
    pub(crate) fn a_trial_bore_the_hint_out(&mut self, unfolded: &[&str]) {
        let mut changed = false;
        for part in &mut self.found.0 {
            if let Part::MayDo(may) = part
                && !unfolded.is_empty()
                && (unfolded.iter()).all(|tried| may.unfolds.iter().any(|named| named == tried))
            {
                *part = Part::ToDo(std::mem::take(&mut may.hint));
                changed = true;
            }
        }
        // (a call that changes nothing marks nothing: else every message that passes here would say that it holds more than its matter)
        if changed {
            self.touch(Door::ATrialBoreTheHintOut);
        }
    }

    /// Whether its own advice speaks of an `unfolding` line.
    pub(crate) fn advises_an_unfolding_line(&self) -> bool {
        let advice = self.advice().filter(|_| !self.advice_may_not_bear());
        (advice.into_iter().flatten()).any(|part| antt_syntax::part(part).contains("`unfolding"))
    }

    /// The definitions, by their whole names and each once, that this message's hints advise to unfold ([`MayDo::unfolds`]).
    pub(crate) fn advised_to_unfold(&self) -> Vec<&str> {
        let mut named: Vec<&str> = Vec::new();
        for part in &self.found.0 {
            if let Part::MayDo(may) = part {
                for name in &may.unfolds {
                    if !named.contains(&&**name) {
                        named.push(name);
                    }
                }
            }
        }
        named
    }

    /// Puts `hint` into what was found, before the first hint that stands there, or at the end.
    pub(crate) fn hint_before_the_others(&mut self, hint: Parts) {
        if !hint.0.is_empty() {
            self.touch(Door::HintBeforeTheOthers);
        }
        let is_a_hint = |part: &Part| matches!(part, Part::ToDo(_) | Part::MayDo(_));
        let at = (self.found.0.iter().position(is_a_hint)).unwrap_or(self.found.0.len());
        self.found.0.splice(at..at, hint.0);
    }

    /// Takes out each hint that says of definitions that they do not unfold here ([`MayDo::on_unfolding`]).
    pub(crate) fn drop_the_hints_on_unfolding(&mut self) {
        self.drop_the_hints(|may| may.on_unfolding);
    }

    /// Takes out only the hint that native operations do not unfold here ([`MayDo::on_natives`]).
    pub(crate) fn drop_the_hint_on_native_operations(&mut self) {
        self.drop_the_hints(|may| may.on_natives);
    }

    fn drop_the_hints(&mut self, which: fn(&MayDo) -> bool) {
        let goes = |part: &Part| matches!(part, Part::MayDo(may) if which(may));
        if !self.found.0.iter().any(goes) {
            return;
        }
        for part in std::mem::take(&mut self.found.0) {
            if !goes(&part) {
                self.found.0.push(part);
            } else if let Some(Part::Unsorted(before)) = self.found.0.last_mut()
                && matches!(&part, Part::MayDo(may) if !may.hint.starts_with(" — "))
                && before.ends_with("; ")
            {
                // (a hint with no dash of its own was led by a semicolon, which goes with it)
                before.truncate(before.len() - "; ".len());
                (self.found.0).pop_if(|it| matches!(it, Part::Unsorted(it) if it.is_empty()));
            }
        }
        self.touch(Door::DropTheHintsOnUnfolding);
    }

    /// The part `shown`, a string of this message, was made of prints in which eliminators are shown as calls. With none shown it reads
    /// `plain`; empty: it is not there.
    pub(crate) fn reads_plainly(&mut self, shown: String, plain: String) {
        self.touch(Door::ReadsPlainly);
        self.more
            .get_or_insert_default()
            .plainly
            .push((shown, plain));
    }

    /// [`Message::of`]'s message: what [`crate::matter::Wording::done`] gave, and the matter that it was made of.
    /// `plainly`, `raising`: what a message that the matter holds has brought ([`crate::matter::Wording::held`]); in `raising` also what the wording itself has noted
    /// ([`crate::matter::Wording::speaks_of_raising`]).
    pub(crate) fn worded(
        (found, advice, perhaps): (Vec<Part>, Option<Vec<Part>>, bool),
        (plainly, raising): (Vec<(String, String)>, [bool; 2]),
        matter: crate::matter::Matter,
    ) -> Message {
        Message {
            found: Parts(found),
            more: Some(Box::new(More {
                plainly,
                raising,
                advice: advice.map(Parts),
                perhaps,
                typed: Typed {
                    matter: Some(matter),
                    added: Vec::new(),
                    touched: Vec::new(),
                },
                ..More::default()
            })),
        }
    }

    /// [`crate::elab::error::ElabError::in_the_call_of`].
    pub(crate) fn in_the_call_of(&mut self, tactic: impl FnOnce() -> crate::matter::NamedItem) {
        if let Some(more) = &mut self.more
            && let Some(crate::matter::Matter::ByATactic(by)) = &mut more.typed.matter
        {
            by.in_the_call_of(tactic);
        }
    }

    /// What the message says, as data: what was found, where it was found. `None`: the code that made the message is not converted yet (`crate::matter`); or the message is
    /// the one that a [`Bottom`] holds; or it is held by a finding with its words alone ([`crate::matter::HeldMessage`]); or a place in `elab/shows/matches_sem` tells the error as antt's own fault. Later code may have added to the words, or taken
    /// something back: [`Message::added`] has what of that is data, and is read with the matter; [`Message::since`] tells whether that is all.
    pub fn matter(&self) -> Option<&crate::matter::Matter> {
        self.more.as_ref()?.typed.matter.as_ref()
    }

    /// [`Parts::with_strings_joined`] of what was found and of the advice. A message in which some string has a plain reading is given as it is: [`Message::plain`] knows such a
    /// string again as a WHOLE part, so there it does matter where a string ends.
    pub(crate) fn with_strings_joined(&self) -> Message {
        let mut message = self.clone();
        if (message.more.as_ref()).is_some_and(|more| !more.plainly.is_empty()) {
            return message;
        }
        message.found = message.found.with_strings_joined();
        if let Some(more) = &mut message.more
            && let Some(advice) = &mut more.advice
        {
            *advice = advice.with_strings_joined();
        }
        message
    }

    /// Takes the matter away, with what was noted of it since: for a message that is held and whose matter
    /// holds a message in its turn ([`crate::matter::HeldMessage`]). The words stay.
    pub(crate) fn forget_its_matter(&mut self) {
        if let Some(more) = &mut self.more {
            more.typed = Typed::default();
        }
    }

    /// How the words stand to the matter now. (Of a message with no matter: [`Since::Whole`], of nothing.)
    pub fn since(&self) -> Since {
        let doors = self.changed_by();
        match (doors.is_empty(), doors.iter().all(|door| door.only_adds())) {
            (true, _) => Since::Whole,
            (false, true) => Since::SaysMore,
            (false, false) => Since::SaysOther,
        }
    }

    /// The calls that have changed the message since it was made of its matter, in ways that are not data, in order.
    pub fn changed_by(&self) -> &[Door] {
        (self.more.as_ref())
            .filter(|more| more.typed.matter.is_some())
            .map_or(&[], |more| &more.typed.touched)
    }

    /// What was done to the message after it was made of its matter, as data, in order.
    pub fn added(&self) -> &[crate::matter::Added] {
        (self.more.as_ref()).map_or(&[], |more| &more.typed.added)
    }

    /// Each entry of [`Message::added`], for code that has come to know more of a datum in it THAT NO WORD IS MADE OF: the audit replays the entries, and holds the words to them.
    pub(crate) fn each_added(&mut self, anew: &mut dyn FnMut(&mut crate::matter::Added)) {
        if let Some(more) = &mut self.more {
            more.typed.added.iter_mut().for_each(anew);
        }
    }

    /// A line of antt's own print after what was found. It rests on reads that no record lists, so a note that quotes the refusal leaves it out.
    pub(crate) fn add_a_line(&mut self, line: String) {
        self.append(Part::AsPrinted(line.clone()));
        self.reads_plainly(line, String::new());
    }

    /// [`Self::add_a_line`] of a remark, which begins with a dash and stands before any further line.
    pub(crate) fn add_a_remark(&mut self, remark: String) {
        let begins_a_line = |part: &Part| matches!(part, Part::AsPrinted(text) | Part::Unsorted(text) if text.starts_with('\n'));
        let at = (self.found.0.iter().position(begins_a_line)).unwrap_or(self.found.0.len());
        self.found.0.insert(at, Part::AsPrinted(remark.clone()));
        self.reads_plainly(remark, String::new());
    }

    /// [`Self::add_a_line`] of a clause (no end punctuation) that goes before what was found.
    pub(crate) fn lead_with(&mut self, clause: String) {
        let follows = crate::report::begins_with_a_clause(&self.finding());
        let clause = format!("{clause}{} ", if follows { ';' } else { ':' });
        self.begin_as_printed(clause, String::new());
    }

    /// Does `change`, and notes it as `added`, so that its calls do not count as unseen changes. Where `change` changed nothing, nothing is noted; where `added` gives `None`,
    /// what was done cannot be said as data, and the message stays marked. On a message that an earlier change has marked the addition is noted all the same: it is true, and the mark
    /// stays. (Of a message with no matter nothing is noted.)
    pub(crate) fn adding<T>(
        &mut self,
        added: impl FnOnce() -> Option<crate::matter::Added>,
        change: impl FnOnce(&mut Message) -> T,
    ) -> T {
        let before = (self.more.as_ref())
            .filter(|more| more.typed.matter.is_some())
            .map(|more| more.typed.touched.len());
        let done = change(self);
        if let (Some(more), Some(before)) = (&mut self.more, before)
            && more.typed.touched.len() > before
            && let Some(added) = added()
        {
            // (an addition after an unseen change cannot be replayed in its place: the message is marked already, and stays so)
            more.typed.touched.truncate(before);
            more.typed.added.push(added);
        }
        done
    }

    /// Every call that changes a finished message says so by this. A call that can turn out to change nothing (nothing was given; there was no hint to take out; the plain reading
    /// is the reading) says so only where it has changed something. `advise`, `reads_plainly`, `add_as_printed` and `add_computed` always change something.
    fn touch(&mut self, by: Door) {
        if let Some(more) = &mut self.more
            && more.typed.matter.is_some()
        {
            more.typed.touched.push(by);
        }
    }

    /// For a test of the audit: changes the words as no call of this file does, without [`Self::touch`].
    #[cfg(test)]
    pub(crate) fn change_unseen(&mut self) {
        self.found.push("!");
    }

    /// Where [`AUDITED`], wherever a whole message is spelled (`antt_syntax::message_spelling`; not [`Message::finding`]): a message that was made of a matter, and changed since only in ways that are data ([`Message::added`]), is made again
    /// of the matter and of those, and the two must be EQUAL: parts, plain readings, advice, whether it may not bear, the limits spoken of.
    ///
    /// WHAT IT CATCHES: a call that changes a message and does not say so; words that are not repeatable; an addition whose replay differs from what was done.
    /// WHAT IT CANNOT: A WRONG FIELD. The words are held to the very value that they were made of. That a field is right is held where it shows in the words, by old words
    /// against new ([`crate::elab::error::ElabError::of_checked`]); and for a field that no word shows, by a test of that variant alone.
    pub(crate) fn audit(&self) {
        if !AUDITED {
            return;
        }
        let Some(more) = &self.more else { return };
        let Some(matter) = &more.typed.matter else {
            return;
        };
        if !more.typed.touched.is_empty() {
            // (passed over, and counted: so that the share of such messages is a figure)
            note_an_audit(format_args!(
                "{} PASSED-OVER {:?}",
                matter.code(),
                more.typed.touched
            ));
            return;
        }
        LOOKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        LOOKS_WITH_AN_ADDITION.fetch_add(
            usize::from(!more.typed.added.is_empty()),
            std::sync::atomic::Ordering::Relaxed,
        );
        // (which variants were looked at, and with how much added: one line for each look, for whoever measures how far a set of texts reaches)
        note_an_audit(format_args!(
            "{} +{}",
            matter.code(),
            more.typed.added.len()
        ));
        let mut again = Message::of(matter.clone());
        for added in &more.typed.added {
            added.apply(&mut again);
        }
        assert_eq!(
            *self,
            again,
            "a message says other than its matter, {}",
            matter.code()
        );
    }

    /// What was found.
    pub fn found(&self) -> &[Part] {
        self.found.as_slice()
    }

    /// The strings among the parts that read otherwise plainly, each with that reading ([`Message::reads_plainly`]).
    pub(crate) fn plain_readings(&self) -> &[(String, String)] {
        self.more.as_ref().map_or(&[], |more| &more.plainly)
    }

    /// What to write instead, if the error advises anything.
    pub fn advice(&self) -> Option<&[Part]> {
        let advice = self.more.as_ref()?.advice.as_ref()?;
        Some(advice.as_slice())
    }

    /// The advice may not bear on what was found ([`Message::advise_perhaps`]). In lines it then comes after what is known, as a [`Part::MayDo`] does.
    pub(crate) fn advice_may_not_bear(&self) -> bool {
        self.more.as_ref().is_some_and(|more| more.perhaps)
    }

    /// The limits of the run that the message speaks of raising. The `antt` command names its flag for each after the message
    /// ([`antt_syntax::the_commands_flags`]). Another program that runs antt says how its user sets them, or nothing.
    pub fn raising(&self) -> impl Iterator<Item = RunLimit> + '_ {
        let raising = self.more.as_ref().map_or([false; 2], |more| more.raising);
        (RunLimit::ALL.into_iter().zip(raising))
            .filter_map(|(limit, spoken_of)| spoken_of.then_some(limit))
    }

    /// Notes that the message speaks of raising `limit`.
    pub fn speaks_of_raising(&mut self, limit: RunLimit) {
        if !self.raising().any(|spoken_of| spoken_of == limit) {
            self.touch(Door::SpeaksOfRaising);
        }
        self.more.get_or_insert_default().raising[limit as usize] = true;
    }

    /// The host's own name for this refusal, if the host gave it one ([`Message::of_the_hosts`]): whatever the host knows of the refusal that its words do not say as data, an
    /// error code, the thing that it is about. antt stores the handle and hands it back with the message, wherever the message goes whole, and does nothing else with it: no
    /// word, verdict, key or record hangs on it, and two messages that differ in it alone are equal. An error that has one is not kept in the cache, nor handed from one
    /// process to another, so the handle need mean something in this run only.
    pub fn hosts(&self) -> Option<Handle> {
        self.more.as_ref()?.host
    }

    /// From here on the message is known to its host as `handle` ([`Message::hosts`]), whatever it was known as before. A plug-in gives the handle with its refusal
    /// ([`crate::plugin::Refusal::with`]).
    pub fn of_the_hosts(&mut self, handle: Handle) {
        self.more.get_or_insert_default().host = Some(handle);
    }

    /// Puts `parts` before what was found.
    pub fn prepend(&mut self, parts: impl Into<Parts>) {
        let parts = parts.into();
        if !parts.0.is_empty() {
            self.touch(Door::Prepend);
        }
        self.found.0.splice(0..0, parts.0);
    }

    /// Puts before what was found a clause about antt's own print of two terms (`report::where_they_differ`). `shown`: the clause made of the two prints as the sentence shows them;
    /// `plain`: made of the plain prints, which is what the message reads plainly ([`Message::plain`]). Where both are empty, nothing is done.
    pub(crate) fn begin_as_printed(&mut self, shown: String, plain: String) {
        if shown != plain {
            self.reads_plainly(shown.clone(), plain);
            self.prepend(Part::AsPrinted(shown));
        } else if !shown.is_empty() {
            self.prepend(Part::AsPrinted(shown));
        }
    }

    /// Puts `shown`, a clause as for [`Self::begin_as_printed`], in the place of the one that what was found begins with, or before what was found. The plain reading stays.
    pub(crate) fn begin_otherwise_as_printed(&mut self, shown: String) {
        if self.begins_as_printed().is_none() {
            return self.begin_as_printed(shown, String::new());
        }
        self.touch(Door::ShowInstead);
        let Some(Part::AsPrinted(had)) = self.found.0.first_mut() else {
            return;
        };
        let had = std::mem::replace(had, shown.clone());
        let plainly = &mut self.more.get_or_insert_default().plainly;
        match plainly.iter_mut().find(|(was, _)| *was == had) {
            Some(its_own) => its_own.0 = shown,
            None => plainly.insert(0, (shown, had)),
        }
    }

    /// Puts `instead` wherever `part` stands in what was found.
    pub(crate) fn show_instead(&mut self, part: &Part, instead: &Part) {
        self.touch(Door::ShowInstead);
        for stands in self.found.0.iter_mut().filter(|stands| *stands == part) {
            *stands = instead.clone();
        }
    }

    /// Puts `parts` after what was found.
    pub fn append(&mut self, parts: impl Into<Parts>) {
        let parts = parts.into();
        if !parts.0.is_empty() {
            self.touch(Door::Append);
        }
        self.found.push(parts);
    }

    /// Adds `advice`: an imperative clause with no capital and no full stop, such as "use a typed
    /// `let`". It comes after any advice there already is.
    pub fn advise(&mut self, advice: impl Into<Parts>) {
        self.touch(Door::Advise);
        match &mut self.more.get_or_insert_default().advice {
            Some(had) => {
                had.0.push(then());
                had.push(advice);
            }
            none => *none = Some(advice.into()),
        }
    }

    /// [`Message::advise`] with advice that may not bear on what was found; it may be put as a question. Where the message has advice already, that
    /// leads as before, and this follows it.
    pub fn advise_perhaps(&mut self, advice: impl Into<Parts>) {
        let first = self.advice().is_none();
        self.advise(advice);
        self.more.get_or_insert_default().perhaps |= first;
    }

    /// Puts `advice` before the advice that there is, and marks all of it as advice that may not bear on what was found.
    pub(crate) fn advise_first(&mut self, advice: Vec<Part>) {
        let had = self.more.get_or_insert_default().advice.take();
        self.advise_perhaps(Parts(advice));
        had.into_iter().for_each(|had| self.advise(had));
    }

    /// Puts `aside` on a line of its own after everything else: after the advice if there is any,
    /// otherwise after what was found. Does nothing if either already ends with `aside`.
    pub(crate) fn add_aside(&mut self, aside: &str) {
        let ends_so = |parts: &Parts| antt_syntax::parts(parts.as_slice()).ends_with(aside);
        let advised = self.more.as_ref().and_then(|more| more.advice.as_ref());
        if ends_so(&self.found) || advised.is_some_and(ends_so) {
            return;
        }
        self.touch(Door::AddAside);
        let last = match self.more.as_mut().and_then(|more| more.advice.as_mut()) {
            Some(advice) => advice,
            None => &mut self.found,
        };
        // (a part of its own, which begins with the newline: [`Message::without_the_advice`] knows an aside by that)
        last.push(format!("\n{aside}"));
    }

    /// This message without what it advises ([`Message::advice`]): what was found, the hints that stand in it among that, and all else that the message holds. For a front end
    /// that tells of several refusals which advise the same, and wants to say that once: it lays each out without the advice
    /// ([`crate::elab::error::ElabError::lines_of_what_was_found`]), and holds the pieces of advice against each other by `==`. An aside that was put after the advice
    /// ([`Message::add_aside`]) is no advice: it stays, after what was found, where it stands in a message that advises nothing. [`Message::advice`] holds it as well: so two pieces of
    /// advice may differ in an aside alone, and whoever prints both this and the advice prints the aside twice.
    #[must_use]
    pub fn without_the_advice(&self) -> Message {
        let mut message = self.clone();
        if let Some(more) = &mut message.more {
            more.perhaps = false;
            let advice = more.advice.take().unwrap_or_default();
            let is_an_aside =
                |part: &Part| matches!(part, Part::Unsorted(text) if text.starts_with('\n'));
            (message.found.0).extend(advice.0.into_iter().filter(is_an_aside));
        }
        if message != *self {
            message.touch(Door::WithoutTheAdvice);
        }
        message
    }

    /// Puts the clause `said` (no end punctuation) at the front of what was found. If what was found
    /// begins with the part `AsPrinted(first)` (`first` ends in ": "), `said` goes right after it
    /// instead, the two joined by "; ".
    pub(crate) fn add_as_printed(&mut self, first: &str, said: &str) {
        self.touch(Door::AddAsPrinted);
        let said = Part::AsPrinted(format!("{said}: "));
        let at = self.another_clause_follows(first);
        self.found.0.insert(at, said);
    }

    /// [`Self::add_as_printed`] of a clause of which nothing is shown.
    pub(crate) fn add_to_the_plain_reading(&mut self, first: &str, plain: &str) {
        let shown = match self.found.0.first() {
            Some(Part::AsPrinted(shown)) => shown.clone(),
            _ => String::new(),
        };
        let at = self.another_clause_follows(first);
        if at == 1 {
            self.begin_otherwise_as_printed(shown);
        }
        self.found.0.insert(at, Part::AsPrinted(String::new()));
        self.reads_plainly(String::new(), format!("{plain}: "));
    }

    /// If what was found begins with the part `AsPrinted(first)`, which ends in ": " to stand before the sentence: it now ends in "; ", since another clause is to follow
    /// it, and so does its plain reading, if it has one of its own ([`Self::reads_plainly`]). Where the other clause goes.
    fn another_clause_follows(&mut self, first: &str) -> usize {
        let followed = |clause: &mut String| {
            if !clause.is_empty() {
                clause.truncate(clause.len() - 2);
                clause.push_str("; ");
            }
        };
        let Some(Part::AsPrinted(had)) = self.found.0.first_mut() else {
            return 0;
        };
        let its_own = (self.more.iter_mut())
            .flat_map(|more| &mut more.plainly)
            .find(|(shown, _)| shown == had);
        // (`first` is the clause as it is shown; or as it reads plainly, where nothing is shown of it)
        match its_own {
            Some((shown, plain)) if had == first || (had.is_empty() && plain == first) => {
                [had, shown, plain].into_iter().for_each(followed);
            }
            None if had == first => followed(had),
            _ => return 0,
        }
        1
    }

    /// The clause about antt's own print of two terms that what was found begins with, if it begins with one (`report::where_they_differ`).
    pub(crate) fn begins_as_printed(&self) -> Option<String> {
        let Some(Part::AsPrinted(had)) = self.found.0.first() else {
            return None;
        };
        // (where nothing is shown of it, the clause as it reads plainly: [`Self::another_clause_follows`] knows it by that)
        let plainly = self.more.iter().flat_map(|more| &more.plainly);
        let clause = match had.is_empty() {
            true => &{ plainly }.find(|(shown, _)| shown.is_empty())?.1,
            false => had,
        };
        (clause.starts_with(crate::report::AS_PRINTED)).then(|| clause.clone())
    }

    /// [`Message::add_as_printed`] for a clause `said` that is made of words and terms, which every front end shows.
    pub(crate) fn add_computed(&mut self, first: &str, mut said: Parts) {
        self.touch(Door::AddComputed);
        said.push(words(": "));
        let at = self.another_clause_follows(first);
        self.found.0.splice(at..at, said.0);
    }

    /// What was found, in antt's syntax.
    pub fn finding(&self) -> String {
        antt_syntax::parts(self.found())
    }

    /// The reasons for which modules on the paths of a text cannot be had ([`Part::NotHad`]), in what was found and in the advice.
    pub(crate) fn not_had(&self) -> impl Iterator<Item = &WhyNot> {
        let parts = self.found().iter().chain(self.advice().unwrap_or(&[]));
        parts.filter_map(|part| match part {
            Part::NotHad(not_had) => Some(&not_had.why),
            _ => None,
        })
    }

    /// Each `use` line that the message advises, and each path that a refusal of an import says to write, is spelled for the text whose own scope is `scope` ([`OwnScope::spell`],
    /// [`OwnScope::spell_refusal`]), which is asked for only if there is one. A line's spelling is kept in the line ([`Import::behind_package`]) and is settled here, late, because what the
    /// text covers is known only when all of it has been read. So the advised lines that the matter and its entries hold are spelled here too, by the same functions as the
    /// parts that were made of them: the data say what the words say.
    pub(crate) fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s OwnScope) {
        use crate::matter::{Added, Datum};
        self.found.spell_the_imports(scope);
        let Some(more) = &mut self.more else { return };
        if let Some(advice) = &mut more.advice {
            advice.spell_the_imports(scope);
        }
        if let Some(matter) = &mut more.typed.matter {
            matter.spell_the_imports(scope);
        }
        // (not the lines that prints suppose: their words are fixed text already)
        let advised = |added: &&mut Added| !matches!(added, Added::NamesAsWithTheseLines { .. });
        (more.typed.added.iter_mut().filter(advised)).for_each(|it| it.spell_the_imports(scope));
    }

    /// This message, with each refusal of an import that was itself stopped ([`WhyNot::Stopped`]), and each such module that bars a path, as one string of antt's words: it reads the same, and
    /// holds no [`Bottom`].
    fn with_stopped_imports_in_words(&self) -> Message {
        let in_words = |parts: &Parts| {
            let one = |part: &Part| match part {
                Part::ImportRefused(refused) if matches!(refused.why, WhyNot::Stopped { .. }) => {
                    Part::Unsorted(refused.words())
                }
                Part::NotHad(not_had) if matches!(not_had.why, WhyNot::Stopped { .. }) => {
                    Part::Unsorted(not_had.words())
                }
                part => part.clone(),
            };
            Parts(parts.0.iter().map(one).collect())
        };
        // (each field by name: one that is added later, and may hold a part, does not pass through unseen)
        let more = |more: &More| {
            let More {
                plainly,
                advice,
                perhaps,
                raising,
                host,
                // (A matter can hold parts, in a clause that is not converted yet, and so a refused import with a [`Bottom`] of its own. The message that is held has NO matter:
                // `None` is honest, and the nesting stays two levels deep whatever a matter holds.)
                typed: _,
            } = more;
            More {
                plainly: plainly.clone(),
                advice: advice.as_ref().map(in_words),
                perhaps: *perhaps,
                raising: *raising,
                host: *host,
                typed: Typed::default(),
            }
        };
        Message {
            found: in_words(&self.found),
            more: self.more.as_deref().map(more).map(Box::new),
        }
    }
}

/// antt's own spelling of a message: what `antt check`, `antt report` and the language server print.
pub mod antt_syntax {
    use super::{Message, Part};
    use antt_text::show::{NameWriter, Syntax::Surface};

    /// What goes between what was found and the advice, and between two pieces of advice.
    pub(super) const THEN: &str = "; ";

    /// How a term's names are written, and its records' labels.
    pub(crate) const NAMES: Option<NameWriter> = Some(crate::names::written);
    pub(crate) const LABELS: Option<NameWriter> = Some(crate::names::label);

    /// A term, in the core text format with names, projections, tuples and implicit arguments written as the surface language
    /// writes them; an implicit argument or a level group that the rest of the text determines is left out,
    /// and so is what a path constructor or a λ over dimensions has from the type that is expected of it.
    pub fn term(term: &antt_text::show::Term) -> String {
        antt_text::show::layout_as(Surface, term, NAMES, LABELS)
    }

    /// Whether `term` is a function type or a product, so that [`lines_by_shape`] has something to lay out.
    pub fn has_a_shape(term: &antt_text::show::Term) -> bool {
        use antt_text::show::Node;
        matches!(
            term.node(term.root()),
            Node::Pi(..) | Node::ImplicitPi(..) | Node::Times(_)
        )
    }

    /// [`term`]'s text laid out by the shape of the type's proofs, if it is a function type or a product, or too wide for a line and can be broken whole
    /// (`antt_text::show::lines_by_shape`).
    pub fn lines_by_shape(
        term: &antt_text::show::Term,
        room: antt_text::show::Room,
    ) -> Option<antt_text::show::ByShape> {
        antt_text::show::lines_by_shape(Surface, term, NAMES, LABELS, room)
    }

    /// [`term`]'s text filled over lines, if nothing is left out of it and it fits the room so (`antt_text::show::lines_filled`).
    pub fn lines_filled(
        term: &antt_text::show::Term,
        room: antt_text::show::Room,
        around: (usize, usize),
    ) -> Option<Vec<String>> {
        antt_text::show::lines_filled(Surface, term, NAMES, LABELS, room, around)
    }

    /// Whether the text of `part` is the text of a part of `whole`: of one of its nodes, and not of a run of bytes that only reads like
    /// one (`g x` in `f g x`; `n` in `{n = 0}`). Both must have been printed by one assignment of names.
    pub fn shows(whole: &Part, part: &Part) -> bool {
        let (Part::Term(whole), Part::Term(part)) = (whole, part) else {
            return false;
        };
        let (text, parts) = antt_text::show::layout_noting_parts(Surface, whole, NAMES, LABELS);
        let wanted = term(part);
        parts.into_iter().any(|at| text[at] == *wanted)
    }

    /// [`term`] with each number written out in its constructors, as `antt nf` and `antt type` show a term.
    pub fn term_in_constructors(term: &antt_text::show::Term) -> String {
        self::term(&term.with_numerals_written_out())
    }

    /// What antt itself writes for the place of what a host built ([`super::Place`]).
    pub const A_HOSTS_PLACE: &str = "a place that the front end knows";

    /// [`term`], for a term of a message. One that was written out only so far (`elab::read_back_as_far_as_it_goes`) is printed up to the first part that was not reached,
    /// and the mark for that: what follows would be brackets and more such marks.
    pub(super) fn as_far_as_it_was_reached(t: &antt_text::show::Term) -> String {
        let (mut text, mark) = (term(t), antt_text::show::NOT_REACHED);
        // (by the term and not by its text alone: a string can hold the mark's words)
        if holds_what_was_not_reached(t)
            && let Some(at) = text.find(mark)
        {
            text.truncate(at + mark.len());
        }
        text
    }

    /// Whether a part of `t` was left out by a read-back whose steps were spent (`antt_terms::quote::LEFT_OUT`).
    pub(crate) fn holds_what_was_not_reached(t: &antt_text::show::Term) -> bool {
        let left_out = antt_terms::quote::LEFT_OUT.0;
        t.nodes()
            .any(|node| matches!(node, antt_text::show::Node::Meta(m) if *m == left_out))
    }

    /// `text` cut after at most `most` bytes, at a character boundary, with `…` for the rest.
    pub fn clipped(text: &str, most: usize) -> String {
        if text.len() <= most {
            return text.to_string();
        }
        let mut end = most;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}…", &text[..end])
    }

    pub fn part(part: &Part) -> std::borrow::Cow<'_, str> {
        match part {
            Part::Words(text) => (&**text).into(),
            Part::Term(t) => as_far_as_it_was_reached(t).into(),
            Part::Clipped(t, most) => clipped(&as_far_as_it_was_reached(t), *most as usize).into(),
            Part::Place(p) if p.line == 0 => A_HOSTS_PLACE.into(),
            Part::Place(p) => format!("{}:{}", p.line, p.column).into(),
            Part::Import(import) => crate::names::use_line(import).into(),
            Part::ImportRefused(refused) => refused.words().into(),
            Part::NotHad(not_had) => not_had.words().into(),
            Part::Notion(notion) => notion.words().into(),
            Part::AsPrinted(text) | Part::Unsorted(text) | Part::ToDo(text) => text.into(),
            Part::MayDo(may) => (&may.hint).into(),
        }
    }

    pub fn parts(parts: &[Part]) -> String {
        parts.iter().map(part).collect()
    }

    /// What was found and then the advice.
    pub fn message(message: &Message) -> String {
        message_placing(message, &|place| part(&Part::Place(*place)).into_owned())
    }

    /// The `antt` command's flag for each limit that `message` speaks of raising ([`Message::raising`]), to stand after the message's first line:
    /// "; `--step-limit N` sets the step limit", or nothing. A limit's own sentence names no flag. The command says this itself, after
    /// a message that it may have cut short.
    pub fn the_commands_flags(message: &Message) -> String {
        (message.raising())
            .map(|limit| {
                let resource = match limit {
                    super::RunLimit::Steps => antt_terms::store::Resource::Steps,
                    super::RunLimit::Memory => antt_terms::store::Resource::StoreBytes,
                };
                let flag = antt_text::words::the_commands_flag(resource).expect("each has a flag");
                format!("{THEN}{flag}")
            })
            .collect()
    }

    /// [`message`] with each place written as `written` writes it. For a front end that made the text from a file of its user's:
    /// antt's line and column are those of the text that it was handed, and the front end can carry the range
    /// ([`super::Place::at`]) back to that file.
    pub fn message_placing(message: &Message, written: &dyn Fn(&super::Place) -> String) -> String {
        message_spelling(message, &|part| match part {
            Part::Place(place) => Some(written(place)),
            _ => None,
        })
    }

    /// [`message`] with each part spelled as `spelled` spells it, and as antt does where that gives `None`. For a front end that writes a place ([`message_placing`]), an advised
    /// import ([`Part::Import`]), the refusal of an import ([`Part::ImportRefused`]), a thing of antt's syntax that a sentence names ([`Part::Notion`]) or a term otherwise than antt.
    pub fn message_spelling(
        message: &Message,
        spelled: &dyn Fn(&Part) -> Option<String>,
    ) -> String {
        message.audit();
        let parts = |parts: &[Part]| -> String {
            (parts.iter())
                .map(|p| spelled(p).map_or_else(|| part(p), Into::into))
                .collect()
        };
        // (the advice goes on the sentence, before the lines that were added under it)
        let found = message.found();
        let a_line = |part: &Part| matches!(part, Part::AsPrinted(text) if text.starts_with('\n'));
        let (sentence, lines) =
            found.split_at(found.iter().position(a_line).unwrap_or(found.len()));
        let mut text = parts(sentence);
        if let Some(advice) = message.advice() {
            text.push_str(THEN);
            text.push_str(&parts(advice));
        }
        text + &parts(lines)
    }
}

crate::wire!(struct Message { found, more });
/// A message that has a host's own name is not carried: the handle need mean something only where it was given ([`Message::hosts`]).
impl crate::wire::Wire for More {
    fn put(&self, to: &mut crate::wire::Out) -> Option<()> {
        let More {
            plainly,
            advice,
            perhaps,
            raising,
            host: None,
            typed,
        } = self
        else {
            return None;
        };
        plainly.put(to)?;
        advice.put(to)?;
        perhaps.put(to)?;
        raising.put(to)?;
        typed.put(to)
    }

    fn take(from: &mut crate::wire::In<'_>) -> Option<More> {
        use crate::wire::Wire;
        Some(More {
            plainly: Wire::take(from)?,
            advice: Wire::take(from)?,
            perhaps: Wire::take(from)?,
            raising: Wire::take(from)?,
            host: None,
            typed: Wire::take(from)?,
        })
    }
}
crate::wire!(struct Typed { matter, added, touched });
crate::wire!(struct Parts(parts));
crate::wire!(
    enum Part {
        Words(a),
        Term(a),
        Clipped(a, b),
        Place(a),
        Import(a),
        ImportRefused(a),
        NotHad(a),
        Notion(a),
        AsPrinted(a),
        Unsorted(a),
        ToDo(a),
        MayDo(a),
    }
);
crate::wire!(struct Place { at, line, column });
crate::wire!(enum Notion { ImportLine { plural } });
crate::wire!(struct Import { module, path, behind_package, path_is_text, names, renamed, module_as, name_as, public, unfoldable });
crate::wire!(struct OwnScope(names, mounts));
crate::wire!(struct ImportRefused { written, from, why, mounts });
crate::wire!(struct NotHad { module, why, said, mounts });
crate::wire!(
    enum SaidOfAModule {
        CannotBeHad,
        ByItsName,
    }
);
crate::wire!(enum WhyNot {
    Private { parent, child, named_from, children_given },
    NoSuchChild { parent, child, children_given },
    NoSuchBeginning { first, library, children_given, behind_package },
    AtTheTop { first, library, came, behind_package },
    NotUsable { why },
    NeitherChildNorName { parent, child, of_the_child, of_the_parent },
    NoChildToGiveSyntax { parent, child },
    NoPlugin { root },
    Cycle { module, words, on, may_lack_a_mod_line },
    Stopped { module, by, bottom },
    NoSuchName { module, name },
    NotPassedOn { module, parent, child },
    AtALimit { module, limit, words },
    InWords { module, words, goes_on },
});
crate::wire!(
    enum PathCame {
        Plain,
        BehindPackage,
        AsData,
    }
);
crate::wire!(
    enum StoppedBy {
        Errors,
        ALimit,
        ABug,
    }
);
crate::wire!(struct Bottom { module, error });
crate::wire!(struct MayDo { hint, unfolds, on_unfolding, on_natives });
crate::wire!(
    enum Door {
        Prepend,
        Append,
        Advise,
        AddAside,
        AddAsPrinted,
        AddComputed,
        HintBeforeTheOthers,
        ReadsPlainly,
        SpeaksOfRaising,
        ATrialBoreTheHintOut,
        DropTheHintsOnUnfolding,
        ShowInstead,
        Plain,
        WithoutTheAdvice,
    }
);
