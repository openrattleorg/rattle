// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Where modules' texts come from, and the reading of a text by its names alone.

use super::*;

/// The file id that the sites of extension `ix`'s text number `k` carry (no file on disk): its module is number 0, and the module's children follow.
pub(super) fn native_file(ix: antt_terms::native::ExtIx, k: usize) -> FileId {
    FileId(u32::MAX - 4 - (k * antt_terms::native::MAX_EXTENSIONS + ix.index()) as u32)
}

/// Whether `file` lies among the ids that [`native_file`] gives to children.
pub(crate) fn may_be_a_native_childs(file: FileId) -> bool {
    (u32::MAX / 2..=u32::MAX - 4 - antt_terms::native::MAX_EXTENSIONS as u32).contains(&file.0)
}

/// The child module whose core text `child` is, if it is listed as that: `M.core` for `M`.
pub(super) fn core_text_of(child: &antt_terms::native::NativeModule) -> Option<&'static str> {
    child.name.strip_suffix(".core")
}

/// The modules that the extensions of `natives` ship, the child modules too, each by the file id that its sites carry.
pub(super) fn native_modules(
    natives: antt_terms::native::NativeSet,
) -> Vec<(FileId, antt_terms::native::NativeModule)> {
    let of = |(ix, ext): (_, antt_terms::native::ExtensionRef)| {
        let shipped = (ext.module().into_iter()).chain(ext.children().iter().copied());
        shipped
            .enumerate()
            .filter(|(_, module)| core_text_of(module).is_none())
            .map(move |(k, module)| (native_file(ix, k), module))
    };
    natives.iter().flat_map(of).collect()
}

/// The built-in module whose sites carry `file`, for a hover's label: `Prim.Axiom`, `Prim.Derive`, an enabled
/// extension's module, or else the prelude.
pub(super) fn builtin_origin(file: FileId, natives: antt_terms::native::NativeSet) -> &'static str {
    match file {
        AXIOM_FILE => return AXIOM_MODULE_NAME,
        DERIVE_LIB_FILE => return DERIVE_MODULE_NAME,
        _ => {}
    }
    (native_modules(natives).iter())
        .find(|(its, _)| *its == file)
        .map_or("prelude", |(_, m)| m.name)
}

/// The file name under `prelude/` and the text of the built-in module in which `site` lies: the
/// prelude's, `Prim.Axiom`'s or `Prim.Derive`'s. `None` for a site of any other file, and for the kernel's own `Fiber`,
/// `IsContr` and `Equiv`, which are declared in no text: [`prelude`] puts their sites past the
/// prelude's end. (The text of a native extension's module comes from
/// [`native_texts`].)
pub(crate) fn builtin_text(site: Site) -> Option<(&'static str, &'static str)> {
    let (name, text) = match site.file {
        PRIM_FILE => ("Prim.antt", PRIM_SRC),
        AXIOM_FILE => ("Axiom.antt", AXIOM_SRC),
        DERIVE_LIB_FILE => ("Derive.antt", DERIVE_SRC),
        _ => return None,
    };
    (site.span.end as usize <= text.len()).then_some((name, text))
}

/// The name and the text of each of [`native_modules`].
pub(crate) fn native_texts(
    natives: antt_terms::native::NativeSet,
) -> Map<FileId, (&'static str, &'static str)> {
    (native_modules(natives).into_iter())
        .map(|(file, m)| (file, (m.name, m.source)))
        .collect()
}

/// The built-in modules that a file can name, each by the file id that its sites carry.
pub(crate) fn built_in_modules(
    natives: antt_terms::native::NativeSet,
) -> impl Iterator<Item = (FileId, &'static str)> {
    let native = native_modules(natives).into_iter();
    [
        (PRIM_FILE, PRIM_MODULE_NAME),
        (AXIOM_FILE, AXIOM_MODULE_NAME),
        (DERIVE_LIB_FILE, DERIVE_MODULE_NAME),
    ]
    .into_iter()
    .chain(native.map(|(file, m)| (file, m.name)))
}

/// Whether `name`, a module's name, is that of a built-in module (`Prim`, `Prim.Axiom`, `Prim.Derive`, `Prim.Cof`, `Prim.Native.X` or a child of that): never a
/// file, so the import graph has no node for it.
pub fn is_builtin_module(name: &str) -> bool {
    name == PRIM_MODULE_NAME
        || name == AXIOM_MODULE_NAME
        || name == DERIVE_MODULE_NAME
        || name == COF_MODULE_NAME
        || (name.strip_prefix(NATIVE_MODULE_PREFIX)).is_some_and(|rest| {
            rest.split('.').count() <= 2 && rest.split('.').all(|name| !name.is_empty())
        })
}

/// Whether `name` is a built-in module that every file is handed under its own name. A native extension's module has one segment after the prefix, so that of a path
/// `Prim.Native.X.a` the text alone says which part is that module. Its children are rows of its table.
pub(crate) fn is_handed_to_every_file(name: &str) -> bool {
    let one_name = |rest: &str| !rest.contains('.');
    is_builtin_module(name) && (name.strip_prefix(NATIVE_MODULE_PREFIX)).is_none_or(one_name)
}

/// The built-in module that declares the item of the whole name `whole` ([`antt_text::show::may_be_its_module`]). `children`: the whole names of the child
/// modules of the session's native extensions.
pub(crate) fn builtin_module_of<'w>(whole: &'w str, children: &[&str]) -> Option<&'w str> {
    antt_text::show::may_be_its_module(whole)
        .find(|module| is_handed_to_every_file(module) || children.contains(module))
}

/// What `handed` gives for the module `name`. A child of a native extension's module is had through that module.
#[expect(
    clippy::disallowed_methods,
    reason = "the build's own table: it goes with the build, which every cached file states"
)]
pub(crate) fn had_by_name<'l>(
    handed: impl Fn(&str) -> Option<&'l crate::scope::Loaded>,
    name: &str,
) -> Option<crate::scope::Loaded> {
    handed(name).cloned().or_else(|| {
        let (parent, child) = name.rsplit_once('.').filter(|_| is_builtin_module(name))?;
        match handed(parent)? {
            Ok(table) => (table.module_named(&Unmarked::of(child)))
                .filter(|row| row.table.module == name)
                .map(|row| Ok(std::sync::Arc::clone(&row.table))),
            Err(why) => Some(Err(why.clone())),
        }
    })
}

/// The built-in module `Prim.Derive` (prelude/Derive.antt): the lemmas that `hlevel` and what antt derives name (docs/elaborator/s6 §6.7). It is
/// elaborated right after the prelude in every session ([`prelude`]), and is not open: a file names it by its path.
pub const DERIVE_SRC: &str = include_str!("../../prelude/Derive.antt");
pub(crate) const DERIVE_PREFIX: &str = "Prim.Derive.";
pub const DERIVE_MODULE_NAME: &str = "Prim.Derive";
/// The built-in module of the connectives of cofibrations, which the prelude lends to every file. It has no text.
pub const COF_MODULE_NAME: &str = "Prim.Cof";
/// the file id the derivation library is scoped as (its entries are recognized by it)
pub(super) const DERIVE_LIB_FILE: FileId = FileId(u32::MAX - 2);

/// One module's source text, as a resolver found it (docs/packaging.md §1.2 item 4: modules are
/// loaded from source and elaborated first — the cache-free ground truth).
#[derive(Clone, Debug)]
pub struct ModuleText {
    /// its name ([`Modules::resolve`]'s): dotted, with its library's name as first segment when
    /// it belongs to a library
    pub name: String,
    /// where it was read from, when it is a file (the editor maps cross-file sites through it)
    pub path: Option<std::path::PathBuf>,
    /// the library it belongs to when that is NOT the session's own (docs/packaging.md §2.2): a
    /// dependency's module, elaborated here because something imports it. In a session for a whole
    /// project ([`check_project`]) no library is the session's own, and every module states its library
    pub library: Option<String>,
    /// (shared: in a check of a whole project the same text is handed out again, [`check_project`])
    pub src: std::sync::Arc<str>,
    /// what else was said of it, when it is a plug-in's ([`crate::plugin`]) or a part
    pub plugin: Option<crate::plugin::Supplied>,
}

impl ModuleText {
    /// Whether its plug-in fills it with groups ([`crate::plugin::PluginModule::built`]): then `src` is for places, and is not
    /// read as a file's text is.
    pub(crate) fn is_built(&self) -> bool {
        (self.plugin.as_ref()).is_some_and(|s| s.built.is_some())
    }

    pub(super) fn keeps_its_imports(&self) -> bool {
        (self.plugin.as_ref()).is_some_and(|s| s.keeps_its_imports)
    }

    /// What stands for the module's source in the cache: a hash of its text, and of what else its plug-in said of it.
    pub(crate) fn source_hash(&self) -> String {
        match &self.plugin {
            Some(supplied) => supplied.source_hash(&self.src),
            None => crate::artifact::sha256(self.src.as_bytes()),
        }
    }
}

/// How a session finds the modules that `use` lines name: by dotted name, the module's text or the
/// reason it cannot be had (no such file in the library; unreadable), and which children its header declares
/// ([`tree`]). [`ProjectModules`] serves a file, which is a module of a project's library;
/// [`MemoryModules`] sources held in memory, [`NoModules`] one such text that imports nothing;
/// [`crate::plugin::WithPlugins`] puts the modules that plug-ins make beside those of another resolver; [`HeldTexts`] has the texts
/// of those that a plug-in has and does not build. ([`BuiltAsTexts`] is for a test of the prints.)
pub trait Modules {
    /// The name of the module that `import` names if it names one: a beginning of a path from a library's name on, for the module named `from`.
    /// What a first name means in the scope of the module that writes it is settled before this is asked ([`tree::Tree::find_all`]).
    /// `from` is `None` for a root of the session: there a first name that is no library's is a module at the top of the
    /// session's own library, `Data.Vec` for `mathlib.Data.Vec`. The libraries come first: whoever knows a root's library names it whole, or a
    /// module at the top that is spelled like a declared library is taken for that library's root.
    /// `Err` says why the import names nothing it may name (not a module name; a first name that is no library's
    /// ([`WhyNot::NoSuchBeginning`]); a library that is not a declared dependency, docs/packaging.md §2.2). Where
    /// there is no library — every resolver but [`ProjectModules`] — the name is the written one.
    fn resolve(&mut self, _from: Option<&str>, import: &str) -> Result<String, String> {
        crate::project::check_module_name(import)?;
        Ok(import.to_string())
    }
    /// [`Modules::resolve`] with the reason as data: what the loader calls. As it stands here it has the words of `resolve` and no more
    /// ([`WhyNot::InWords`]). A resolver that tells its reasons apart defines this one, and `resolve` by its words. One that wraps another hands both on, or the inner one's
    /// reasons come out as words alone.
    fn resolve_or_why(&mut self, from: Option<&str>, import: &str) -> Result<String, WhyNot> {
        self.resolve(from, import)
            .map_err(|words| WhyNot::in_the_words_of_a_resolver(None, words))
    }
    /// The libraries with whose names a path that is written in the module `from` may begin, sorted: the module's own, and those that this declares as
    /// dependencies. `None`, as where there is no library: a path may begin with any module's name. It agrees with [`Modules::resolve`], and costs
    /// nothing that grows with the number of libraries once a library has been asked about. Two modules for which it gives the very same `Arc` must get the same answers
    /// from [`Modules::resolve_or_why`]: the loader may ask for the first alone.
    fn may_begin_with(&mut self, _from: &str) -> Option<std::sync::Arc<[String]>> {
        None
    }
    /// Where libraries are mounted for the text of the module `from` ([`crate::project::Mount`]). The children are the same whatever `from` is, and are asked for with an empty one.
    fn mounts(&mut self, _from: &str) -> antt_text::show::Mounts {
        Default::default()
    }
    /// The text of the module `name`, or why it cannot be had. The name is one that [`Modules::resolve`] or [`Modules::named_whole`] returned, or
    /// that of a module and, behind a dot, a child that one of its `mod` lines declares.
    fn read(&mut self, name: &str) -> Result<ModuleText, String>;
    /// A MARK of the module `name`, had without the module: a string that is another whenever anything that [`Modules::read`] would hand over is another
    /// (`crate::judged`). `None`, the rule: there is none to be had more cheaply than the module, which is then read and hashed.
    fn mark(&mut self, _name: &str) -> Option<String> {
        None
    }
    /// The children of the module `name`, where they are given and not read off the `mod` lines of its header
    /// ([`tree`]). `None`, the rule: read its header.
    fn children_given(&mut self, _name: &str) -> Option<Vec<Child>> {
        None
    }
    /// Why the module `name` cannot be had, if it cannot.
    fn no_module(&mut self, name: &str) -> Option<String> {
        self.read(name).err()
    }
    /// The module whose whole name in the session is `name`, which nobody wrote as a path: an import line of a part
    /// ([`crate::carried`]). It is held to no library's declared dependencies. A resolver that goes by libraries learns here which
    /// library the name belongs to, so that from here on the module is what an import would have found: a module of its own library.
    /// `Err`: the name begins with no library's name, or is no usable module's.
    fn named_whole(&mut self, name: &str) -> Result<String, String> {
        Ok(name.to_string())
    }
    /// Whether [`Modules::read`] has refused `name` though the module is there: its plug-in has it and does not build it, and no text
    /// was found for it ([`crate::plugin::PluginModule::built`]). Then the refusal is final: the module is not taken for
    /// a node without text.
    fn wants_its_text(&mut self, _name: &str) -> bool {
        false
    }
    /// Where what has been seen of modules' children through this resolver is kept, so that the thread that checks reads
    /// each header and asks each plug-in once ([`Kept`]). The default, `None`, keeps nothing: each walk reads the headers itself.
    fn kept(&mut self) -> Option<&mut Kept> {
        None
    }
    /// The project and the index of the session's own library in it, when every module is one of a library of
    /// that project ([`ProjectModules`]: a file read as it is on disk; over it, [`crate::plugin::WithPlugins`]); `None` elsewhere.
    /// With `Some`, a module's name, and its file if it has one, can be had from the project alone, before it is read. A session for the
    /// whole project ([`check_project`]) has no library of its own. It is also the project whose file says which
    /// native extensions the session enables ([`natives_of`]): under a resolver that answers `None` no file is asked.
    fn project(&self) -> Option<(&crate::project::Project, Option<usize>)> {
        None
    }
    /// Whether the module that a name means follows from the name and [`Modules::project`] alone, in the same way for all who share a cache. If not, a session with a cache is refused: no cached file says which name led to which module.
    fn names_are_fixed(&self) -> bool {
        false
    }
    /// The plug-ins that the host registered for this session ([`crate::plugin::WithPlugins`]): for what only a plug-in
    /// does, which is to read its syntax, run its tactics and fill its modules with groups. Its modules are found, named
    /// and read by the methods above, like any others.
    fn plugins(&self) -> crate::plugin::Plugins {
        crate::plugin::Plugins::default()
    }
}

/// The resolver type the session's entry points take.
pub type Resolve<'r> = dyn Modules + 'r;

/// The resolver for a text that is held in memory and imports nothing (tests; a front end's entry that names its own
/// module): an `import` in it is refused. No file is checked with it ([`resolver_for`]).
pub struct NoModules;

impl Modules for NoModules {
    fn names_are_fixed(&self) -> bool {
        true
    }
    fn read(&mut self, name: &str) -> Result<ModuleText, String> {
        Err(format!(
            "`use` needs a project file: module `{}` can only be found through an `{}` in the file's directory or above it (antt's docs/packaging.md §2.2), and none governs this text",
            crate::names::written(name),
            crate::project::PROJECT_FILE
        ))
    }
}

/// The resolver for a session of `project` whose own library is `root` — a file of it being
/// checked, or the whole of it (docs/packaging.md §2.2): an import names a module of the importing
/// module's library by its plain name, or a module of one of that library's declared dependencies
/// by the dependency's name and then the module's ([`crate::project::Project::resolve`]); the
/// session knows every module, those of `root` too, by its one name, the library's first
/// ([`crate::project::Project::name_of`]), and reads each from its `src/`-relative path.
///
/// It keeps what it has found out about which modules exist ([`Modules::kept`]): each module's children, and what each
/// path names. A host that holds one while the files may change empties that before it asks again:
/// `if let Some(kept) = resolve.kept() { kept.forget() }`.
#[derive(Clone)]
pub struct ProjectModules {
    pub(super) project: crate::project::Indexed,
    /// `None`: the session is for the whole project, and every module is named to it in full ([`check_project`])
    root: Option<usize>,
    /// the module behind each name [`Modules::resolve`] or [`Modules::named_whole`] has given out
    known: Map<String, crate::project::ModuleRef>,
    kept: tree::Kept,
    /// by library, made when first asked: [`Modules::may_begin_with`]
    may_begin_with: Map<usize, std::sync::Arc<[String]>>,
    /// likewise: [`Modules::mounts`]
    mounts: Map<usize, antt_text::show::Mounts>,
    /// why no module of a library can be imported: the libraries' dependencies form a cycle, or a mount is ill made, which a project that a
    /// host built by hand can have
    cycle: Option<String>,
    /// [`crate::interface::of`] the project
    interfaces: crate::plugin::Plugins,
}

impl ProjectModules {
    pub fn new(project: crate::project::Project, root: usize) -> Self {
        // (no project file has one, so it is the host that must fix it)
        let cycle = project.dependency_cycle().map(|cycle| {
            format!(
                "the libraries' dependencies form a cycle, so no module of a library can be imported until the program that embeds antt drops one of them: {}",
                cycle.join(" → ")
            )
        });
        let cycle = cycle.or_else(|| project.ill_mounted());
        ProjectModules {
            project: crate::project::Indexed::new(project),
            root: Some(root),
            known: Map::default(),
            kept: tree::Kept::default(),
            may_begin_with: Map::default(),
            mounts: Map::default(),
            cycle,
            interfaces: Default::default(),
        }
    }

    /// The resolver for a session of the whole of `project`, in which no library is the session's own.
    pub(super) fn of_all(project: crate::project::Project) -> Self {
        ProjectModules {
            root: None,
            kept: tree::Kept::for_a_run(),
            ..ProjectModules::new(project, 0)
        }
    }

    /// [`check_modules_on`], over the interfaces of the project.
    pub(super) fn check(
        &mut self,
        roots: &[String],
        opts: CheckOptions,
        road: Road<'_>,
    ) -> Result<LibraryChecked, SessionRefused> {
        let writes = opts.carry.iter().filter(|it| it.interface);
        let writes = Vec::from_iter(writes.flat_map(|it| &it.shows));
        let found = self.its_interfaces((&opts.interfaces, &writes), opts.limits.stack);
        match found.map_err(SessionRefused::NotApart)? {
            None => check_modules_on(roots, self, opts, road),
            Some(interfaces) => {
                let mut over = ProjectModules {
                    interfaces,
                    ..self.clone()
                };
                check_modules_on(roots, &mut over, opts, road)
            }
        }
    }

    /// [`crate::interface::of`]
    fn its_interfaces(
        &self,
        how: (&crate::interface::Taken, &[&String]),
        stack: antt_terms::StackBudget,
    ) -> Result<Option<crate::plugin::Plugins>, String> {
        // (through a copy: an interface may cover a file that is read here)
        let (mut copy, mut tree) = (None, tree::Tree::new(stack));
        let mut is_named = |it: &str| tree.is_named(it, copy.get_or_insert_with(|| self.clone()));
        crate::interface::of((&self.project, &self.kept.looked), how, &mut is_named)
    }

    /// Why the module `name` is not read, if an interface stands for it.
    fn left_to_an_interface(&self, name: &str) -> Option<String> {
        (self.interfaces.lack(name)).then(|| "no interface includes it".to_string())
    }

    /// The library whose dependencies the imports of the module `name` are held to: the one this resolver gave the name out for, else the
    /// plug-in's library that the name's first segment names. `None`: neither, and the module counts as one of the session's own library.
    ///
    /// Libraries of files are not found by name, because a host may open an entry beside one (`std.Prelude` beside antt's `std`). A host
    /// may open one under a plug-in's root too: nothing refuses it, and the name is taken as a claim to be that library's module.
    fn library_of(&self, name: &str) -> Option<usize> {
        let first = name.split('.').next().unwrap_or(name);
        let libraries = &self.project.libraries;
        let made_by_a_plugin = |&l: &usize| libraries[l].src().is_none();
        // (a host's project can have two libraries of one name: the session's own then comes first)
        let by_its_name = || {
            let own = self.root.filter(|&root| libraries[root].name == first);
            own.or_else(|| self.project.library(first))
                .filter(made_by_a_plugin)
        };
        self.known.get(name).map(|m| m.library).or_else(by_its_name)
    }

    pub(super) fn module(&self, name: &str) -> crate::project::ModuleRef {
        (self.known.get(name).cloned())
            .or_else(|| self.project.module_named(name))
            .unwrap_or_else(|| crate::project::ModuleRef {
                library: (self.root)
                    .expect("a session for the whole project names every module in full"),
                name: name.to_string(),
            })
    }

    /// [`Modules::resolve`] for a path written in a module of the library `from`; or, if `a_root`, for a root of the session, whose own library is `from`.
    fn resolve_anew(&mut self, from: usize, import: &str, a_root: bool) -> tree::Named {
        let named = (self.project.resolve(from, import)).map_err(WhyNot::whole)?;
        let m = match named {
            Some(m) => m,
            None => {
                let own = crate::project::ModuleRef {
                    library: from,
                    name: import.to_string(),
                };
                // strict deps: a first segment that names a library of the project which the importer does not
                // declare wanted that library, and is told how to declare it (docs/packaging.md §2.2). Not a root for
                // which the session's own library has a usable file. (Of a module's path the loader first asks whether
                // the name is a module at the top, by the `mod` lines: [`tree::Tree::no_such_beginning`].)
                // (whether a plug-in has the module is not known here: the walk down the tree says so)
                if let Some(why) = self.project.undeclared_hint(&own)
                    && let Some(path) = self.project.path_of(&own)
                    && !(a_root && path.is_file() && self.project.usable_module(&own).is_ok())
                {
                    return Err(WhyNot::whole(why));
                }
                if !a_root {
                    // (whether the host gives the root's children, and whether the name is one of them, the loader knows: [`tree::Tree::no_such_beginning`])
                    let first = import.split('.').next().unwrap_or(import);
                    let library = &self.project.libraries[from].name;
                    return Err(WhyNot::no_such_beginning(first, library, false));
                }
                own
            }
        };
        Ok((self.named(m.clone())?, m))
    }

    /// The name of `m`, which an import resolved to or a part's import line names, if it is a usable module.
    pub(super) fn named(&mut self, m: crate::project::ModuleRef) -> Result<String, WhyNot> {
        // a module named like a library its own library reaches is no module, wherever reached
        // (crate::project::Project::usable_module) — the same refusal its own check gives it
        self.project
            .usable_module(&m)
            .map_err(|why| WhyNot::NotUsable { why })?;
        let name = self.project.name_of(&m);
        // two modules never share a name: a library's name is one segment, and no two libraries
        // of a project file are named alike; asserted, not assumed
        match self.known.get(&name) {
            Some(k) if *k != m => Err(WhyNot::whole(format!(
                "would be the second module named `{name}` in this session (libraries `{}` and `{}`) — a library/module name clash the project file's checks should have excluded",
                self.project.libraries[k.library].name, self.project.libraries[m.library].name
            ))),
            Some(_) => Ok(name),
            None => {
                self.known.insert(name.clone(), m);
                Ok(name)
            }
        }
    }
}

impl Modules for ProjectModules {
    fn resolve(&mut self, from: Option<&str>, import: &str) -> Result<String, String> {
        self.resolve_or_why(from, import).map_err(|why| why.words())
    }
    fn resolve_or_why(&mut self, from: Option<&str>, import: &str) -> Result<String, WhyNot> {
        if let Some(cycle) = &self.cycle {
            return Err(WhyNot::whole(cycle.clone()));
        }
        let from_library = (from.and_then(|s| self.library_of(s)))
            .or(self.root)
            .expect("in a session for the whole project every importer has been named");
        // (what is kept is what a module's path names; the roots are few)
        if from.is_none() {
            let named = self.resolve_anew(from_library, import, true);
            return named.map(|(name, _)| name);
        }
        if let Some(named) = self.kept.named(from_library, import) {
            let (name, m) = named.as_ref().map_err(WhyNot::clone)?;
            if !self.known.contains_key(name) {
                self.known.insert(name.clone(), m.clone());
            }
            return Ok(name.clone());
        }
        let named = self.resolve_anew(from_library, import, false);
        self.kept.keep_named(from_library, import, &named);
        named.map(|(name, _)| name)
    }
    fn may_begin_with(&mut self, from: &str) -> Option<std::sync::Arc<[String]>> {
        let library = self.library_of(from).or(self.root)?;
        let libraries = &self.project.libraries;
        let names = self.may_begin_with.entry(library).or_insert_with(|| {
            let mut names: Vec<String> = (std::iter::once(&library)
                .chain(&libraries[library].deps))
            .map(|&l| libraries[l].name.clone())
            .collect();
            names.sort();
            names.dedup();
            names.into()
        });
        Some(std::sync::Arc::clone(names))
    }
    fn mounts(&mut self, from: &str) -> antt_text::show::Mounts {
        // (of what is no module of a library only the children are asked, which are the same for all)
        let library = self.library_of(from).or(self.root).or(Some(0));
        let library = library.filter(|_| self.cycle.is_none());
        let Some(library) = library.filter(|_| !self.project.mounts.is_empty()) else {
            return Default::default();
        };
        let mounts = self.mounts.entry(library);
        (mounts.or_insert_with(|| self.project.mounts_of(library))).clone()
    }
    fn read(&mut self, name: &str) -> Result<ModuleText, String> {
        if let Some(why) = self.left_to_an_interface(name) {
            return Err(why);
        }
        let m = self.module(name);
        self.project.usable_module(&m)?;
        let lib = &self.project.libraries[m.library].name;
        let text = |path: &std::path::Path, src: &std::sync::Arc<str>| ModuleText {
            name: name.to_string(),
            path: Some(path.to_path_buf()),
            library: (Some(m.library) != self.root).then(|| lib.clone()),
            src: std::sync::Arc::clone(src),
            plugin: None,
        };
        if let Some((path, src)) = self.kept.text(name) {
            return Ok(text(path, src));
        }
        if let Some(why) = self.kept.missing(name, true) {
            return Err(why);
        }
        let look = &mut |at: &std::path::Path| self.kept.what_is_at(name, at);
        let path = self.project.path_by(&m, look);
        let why = match (self.project.no_module_file(&m, look), path) {
            (Some(why), _) => why,
            (None, None) => no_plugin_for(lib),
            (None, Some(path)) => match self.kept.read(&path) {
                Ok(src) => {
                    let text = text(&path, &src);
                    self.kept.keep_text(name, &path, &src);
                    return Ok(text);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => format!(
                    "not found in library `{lib}` (no file {}){}",
                    path.display(),
                    self.project
                        .undeclared_hint(&m)
                        .map_or(String::new(), |h| format!("; {h}"))
                ),
                Err(e) => format!("{}: {e}", path.display()),
            },
        };
        self.kept.keep_missing(name, true, &why);
        Err(why)
    }
    fn named_whole(&mut self, name: &str) -> Result<String, String> {
        match self.project.module_named(name) {
            Some(m) => self.named(m).map_err(|why| why.words()),
            None => Err(format!(
                "`{}` is no library of this project. List it. If this check was not handed it, list it with no dependencies, and register a plug-in for its root whose `Plugin::at_hand` answers false",
                name.split('.').next().unwrap_or(name)
            )),
        }
    }
    fn no_module(&mut self, name: &str) -> Option<String> {
        if let why @ Some(_) = self.left_to_an_interface(name) {
            return why;
        }
        let m = self.module(name);
        if let Err(why) = self.project.usable_module(&m) {
            return Some(why);
        }
        // (a run sees each file in one state: what was missed stays missing, and a file whose text is kept has been read, so it is there)
        if let missed @ Some(_) = self.kept.missing(name, false) {
            return missed;
        }
        if self.kept.text(name).is_some() {
            return None;
        }
        let look = &mut |at: &std::path::Path| self.kept.what_is_at(name, at);
        let Some(path) = self.project.path_by(&m, look) else {
            return Some(no_plugin_for(&self.project.libraries[m.library].name));
        };
        let why = (self.project.no_module_file(&m, look)).or_else(|| {
            (look(&path).is_none()).then(|| format!("it has no file ({})", path.display()))
        })?;
        self.kept.keep_missing(name, false, &why);
        Some(why)
    }
    fn kept(&mut self) -> Option<&mut Kept> {
        Some(&mut self.kept)
    }
    fn project(&self) -> Option<(&crate::project::Project, Option<usize>)> {
        Some((&*self.project, self.root))
    }
    fn names_are_fixed(&self) -> bool {
        self.project.names_differ()
    }
    fn plugins(&self) -> crate::plugin::Plugins {
        self.interfaces.clone()
    }
}

/// What a module of the library `library` is told where the project says that a plug-in makes the library's modules
/// ([`crate::project::Source::Plugin`]) and the files' resolver is asked for one: no plug-in stands in front of it
/// ([`crate::plugin::WithPlugins`]).
pub(crate) fn no_plugin_for(library: &str) -> String {
    format!(
        "the modules of library `{library}` are made by a plug-in, and none is registered for `{library}` here: check this with the program that embeds antt together with that plug-in"
    )
}

/// In-memory libraries (tests; a tool holding sources itself): modules by dotted name. A name of one segment is a
/// library's root module. A module that has no text here is taken to declare what lies under it, each child
/// `pub`, so that a test need not write out the parents that say nothing else. (The text that a test checks is not
/// here unless the test puts it here. So the module that it is checked as counts as one with no text: the modules
/// under its name are its children, whether or not its own `mod` lines declare them.)
pub struct MemoryModules(pub Map<String, String>);

impl Modules for MemoryModules {
    fn names_are_fixed(&self) -> bool {
        true
    }
    fn read(&mut self, name: &str) -> Result<ModuleText, String> {
        match self.0.get(name) {
            Some(src) => Ok(ModuleText {
                name: name.to_string(),
                path: None,
                library: None,
                src: src.as_str().into(),
                plugin: None,
            }),
            // (the module as a text must write it)
            None => Err(format!(
                "not found (no module `{}` in this library)",
                crate::names::written(name)
            )),
        }
    }
    fn children_given(&mut self, name: &str) -> Option<Vec<Child>> {
        let modules = || self.0.sorted().map(|(module, _)| module.as_str());
        (!self.0.contains_key(name)).then(|| Child::among(modules(), name))
    }
}

/// Texts that a host holds, over another resolver: a module whose name is among them is read from there, and everything else is
/// `inner`'s to say. For a host whose plug-in has modules that it does not build ([`crate::plugin::PluginModule::built`]), such as an
/// author's files that the host has read itself: it stands inside [`crate::plugin::WithPlugins`], in `inner`'s place.
///
/// It is for modules UNDER A PLUG-IN'S ROOT, of which [`crate::plugin::WithPlugins`] takes the text and the path alone. Of any other
/// module it says too little: not which library the module is of, nor that its `mod` lines are to be read. It does not check
/// the name: a text held outside every plug-in's root replaces that module's file. So hold texts only under plug-ins' roots.
pub struct HeldTexts<'r> {
    inner: Box<Resolve<'r>>,
    /// by module: its text, and where that lies if it is a file's
    texts: Map<String, (std::sync::Arc<str>, Option<std::path::PathBuf>)>,
}

impl<'r> HeldTexts<'r> {
    pub fn new(inner: Box<Resolve<'r>>) -> HeldTexts<'r> {
        let texts = Map::default();
        HeldTexts { inner, texts }
    }

    /// The module `name` is `text`, which lies at `path` if it is a file's. A second text for a name takes the first one's place.
    pub fn hold(
        &mut self,
        name: impl Into<String>,
        text: impl Into<std::sync::Arc<str>>,
        path: Option<std::path::PathBuf>,
    ) {
        self.texts.insert(name.into(), (text.into(), path));
    }
}

impl Modules for HeldTexts<'_> {
    fn resolve(&mut self, from: Option<&str>, import: &str) -> Result<String, String> {
        self.inner.resolve(from, import)
    }
    fn resolve_or_why(&mut self, from: Option<&str>, import: &str) -> Result<String, WhyNot> {
        self.inner.resolve_or_why(from, import)
    }
    fn may_begin_with(&mut self, from: &str) -> Option<std::sync::Arc<[String]>> {
        self.inner.may_begin_with(from)
    }
    fn mounts(&mut self, from: &str) -> antt_text::show::Mounts {
        self.inner.mounts(from)
    }
    fn read(&mut self, name: &str) -> Result<ModuleText, String> {
        match self.texts.get(name) {
            Some((src, path)) => Ok(ModuleText {
                name: name.to_string(),
                path: path.clone(),
                library: None,
                src: std::sync::Arc::clone(src),
                plugin: None,
            }),
            None => self.inner.read(name),
        }
    }
    fn children_given(&mut self, name: &str) -> Option<Vec<Child>> {
        self.inner.children_given(name)
    }
    fn named_whole(&mut self, name: &str) -> Result<String, String> {
        self.inner.named_whole(name)
    }
    fn no_module(&mut self, name: &str) -> Option<String> {
        match self.texts.contains_key(name) {
            true => None,
            false => self.inner.no_module(name),
        }
    }
    fn wants_its_text(&mut self, name: &str) -> bool {
        self.inner.wants_its_text(name)
    }
    fn kept(&mut self) -> Option<&mut Kept> {
        self.inner.kept()
    }
    fn project(&self) -> Option<(&crate::project::Project, Option<usize>)> {
        self.inner.project()
    }
    fn names_are_fixed(&self) -> bool {
        self.inner.names_are_fixed()
    }
    fn plugins(&self) -> crate::plugin::Plugins {
        self.inner.plugins()
    }
}

/// A resolver in which one module, a text, is the text that the caller has in hand. All else that is said of that module is `inner`'s.
pub(super) struct InHand<'a, 'r> {
    inner: &'a mut Resolve<'r>,
    module: &'a str,
    src: &'a std::cell::RefCell<std::sync::Arc<str>>,
}

impl<'a, 'r> InHand<'a, 'r> {
    pub(super) fn new(
        inner: &'a mut Resolve<'r>,
        module: &'a str,
        src: &'a std::cell::RefCell<std::sync::Arc<str>>,
    ) -> InHand<'a, 'r> {
        InHand { inner, module, src }
    }
}

/// The text may be an editor's, and the resolver may serve other checks.
impl Drop for InHand<'_, '_> {
    fn drop(&mut self) {
        (self.inner.kept().into_iter()).for_each(|it| it.forget_the_text(self.module));
    }
}

impl Modules for InHand<'_, '_> {
    fn resolve(&mut self, from: Option<&str>, import: &str) -> Result<String, String> {
        self.inner.resolve(from, import)
    }
    fn resolve_or_why(&mut self, from: Option<&str>, import: &str) -> Result<String, WhyNot> {
        self.inner.resolve_or_why(from, import)
    }
    fn may_begin_with(&mut self, from: &str) -> Option<std::sync::Arc<[String]>> {
        self.inner.may_begin_with(from)
    }
    fn mounts(&mut self, from: &str) -> antt_text::show::Mounts {
        self.inner.mounts(from)
    }
    fn read(&mut self, name: &str) -> Result<ModuleText, String> {
        let mut text = self.inner.read(name)?;
        if name == self.module && text.src != *self.src.borrow() {
            text.src = self.src.borrow().clone();
        }
        Ok(text)
    }
    fn mark(&mut self, name: &str) -> Option<String> {
        (name != self.module).then(|| self.inner.mark(name))?
    }
    fn children_given(&mut self, name: &str) -> Option<Vec<Child>> {
        self.inner.children_given(name)
    }
    fn no_module(&mut self, name: &str) -> Option<String> {
        self.inner.no_module(name)
    }
    fn named_whole(&mut self, name: &str) -> Result<String, String> {
        self.inner.named_whole(name)
    }
    fn wants_its_text(&mut self, name: &str) -> bool {
        self.inner.wants_its_text(name)
    }
    fn kept(&mut self) -> Option<&mut Kept> {
        self.inner.kept()
    }
    fn project(&self) -> Option<(&crate::project::Project, Option<usize>)> {
        self.inner.project()
    }
    fn names_are_fixed(&self) -> bool {
        self.inner.names_are_fixed()
    }
    fn plugins(&self) -> crate::plugin::Plugins {
        self.inner.plugins()
    }
}

/// For a test or a measurement of whether prints read back ([`print_modules`]). No check uses it. It is a resolver in which modules
/// that plug-ins build are texts instead. Check the modules through `inner`, and again through this with each module's print for
/// its text: the print reads back if each declaration has the status and the kernel's hashes that it had
/// ([`crate::report::library_kernel_views`]).
///
/// It stands OVER the resolver that has the plug-ins ([`crate::plugin::WithPlugins`]), whichever plug-ins those are. Of a module that
/// it has a text for, and that its plug-in builds, it says what `inner` says, but that the text is this one, which lies in no file,
/// and that the plug-in does not build the module. That is what the session is told where a plug-in answers `None` for
/// [`crate::plugin::PluginModule::built`] and the host holds the text ([`HeldTexts`]). The module's syntax, identity, tactics and
/// children stay as its plug-in states them. A text for any other name is never looked at, and everything else is `inner`'s to say:
/// so with no texts it is `inner`.
///
/// Not for an editor's session: [`crate::plugin::Plugin::place`] is still asked of the plug-in, which knows nothing of this text.
pub struct BuiltAsTexts<'r> {
    inner: Box<Resolve<'r>>,
    /// by module
    texts: Map<String, std::sync::Arc<str>>,
    served: std::collections::BTreeSet<String>,
}

impl<'r> BuiltAsTexts<'r> {
    /// `texts`: each module's name ([`Prints::prints`] has it) and its text. What `inner` has kept of what it has seen is forgotten
    /// ([`Kept::forget`]): it may have been asked about these modules when they were built.
    pub fn new<T: Into<std::sync::Arc<str>>>(
        mut inner: Box<Resolve<'r>>,
        texts: impl IntoIterator<Item = (String, T)>,
    ) -> BuiltAsTexts<'r> {
        if let Some(kept) = inner.kept() {
            kept.forget();
        }
        BuiltAsTexts {
            inner,
            texts: (texts.into_iter())
                .map(|(name, text)| (name, text.into()))
                .collect(),
            served: Default::default(),
        }
    }

    /// The modules that have been read as texts from here, in the order of their names. So that a run in which none was cannot be
    /// taken for one in which every print read back.
    pub fn served(&self) -> impl Iterator<Item = &str> {
        self.served.iter().map(String::as_str)
    }

    /// The resolver inside, for a host that goes on to check the modules as they are built. What it has kept is forgotten once
    /// more: it was asked about the modules when they were texts.
    pub fn into_inner(mut self) -> Box<Resolve<'r>> {
        if let Some(kept) = self.inner.kept() {
            kept.forget();
        }
        self.inner
    }
}

impl Modules for BuiltAsTexts<'_> {
    fn resolve(&mut self, from: Option<&str>, import: &str) -> Result<String, String> {
        self.inner.resolve(from, import)
    }
    fn resolve_or_why(&mut self, from: Option<&str>, import: &str) -> Result<String, WhyNot> {
        self.inner.resolve_or_why(from, import)
    }
    fn may_begin_with(&mut self, from: &str) -> Option<std::sync::Arc<[String]>> {
        self.inner.may_begin_with(from)
    }
    fn mounts(&mut self, from: &str) -> antt_text::show::Mounts {
        self.inner.mounts(from)
    }
    fn read(&mut self, name: &str) -> Result<ModuleText, String> {
        let mut text = self.inner.read(name)?;
        if let Some(src) = self.texts.get(name)
            && let Some(supplied) = &mut text.plugin
            && supplied.built.take().is_some()
        {
            (text.src, text.path) = (std::sync::Arc::clone(src), None);
            self.served.insert(name.to_string());
        }
        Ok(text)
    }
    fn children_given(&mut self, name: &str) -> Option<Vec<Child>> {
        self.inner.children_given(name)
    }
    fn no_module(&mut self, name: &str) -> Option<String> {
        self.inner.no_module(name)
    }
    fn named_whole(&mut self, name: &str) -> Result<String, String> {
        self.inner.named_whole(name)
    }
    fn wants_its_text(&mut self, name: &str) -> bool {
        self.inner.wants_its_text(name)
    }
    fn kept(&mut self) -> Option<&mut Kept> {
        self.inner.kept()
    }
    fn project(&self) -> Option<(&crate::project::Project, Option<usize>)> {
        self.inner.project()
    }
    fn names_are_fixed(&self) -> bool {
        self.inner.names_are_fixed()
    }
    fn plugins(&self) -> crate::plugin::Plugins {
        self.inner.plugins()
    }
}

/// Which module the file at `path` is, and how it finds its imports: the ONE way (docs/packaging.md §2.2). The
/// project file that governs it ([`crate::project::Project::locate`]) says which library it belongs to; its imports are that library's modules
/// and its declared dependencies'. An `Err` says why the file is no module of a library, and then it is not
/// checked: no project file is found for it; the project file cannot be read; the file lies in none of the
/// project's libraries; its place gives it a name that no `use` could write (`src/Prim.antt`, which every
/// `use Prim.…` elsewhere would pass over for the prelude, in silence); or no chain of `mod` lines leads to it from its
/// library's root module ([`tree`]). `stack`: the calling thread's budget.
pub fn resolver_for(
    path: &std::path::Path,
    stack: antt_terms::StackBudget,
) -> Result<(String, Box<Resolve<'static>>), String> {
    let located = crate::project::Project::locate(path);
    let how = (stack, &crate::interface::Taken::Mounted);
    resolver_under(path, located, how, Default::default())
        .map_err(|no| no.refusal().message.to_string())
}

/// Why a file is no module of a library ([`resolver_for`]).
pub(crate) struct NoModule {
    why: Box<crate::matter::no_module::Finding>,
    /// where a `mod` line is wanting: the headers read on the walk from the library's root toward the file
    /// ([`Checked::headers`])
    pub(super) headers: Vec<tree::HeaderRead>,
}

impl NoModule {
    fn of(why: crate::matter::no_module::Finding) -> NoModule {
        NoModule {
            why: Box::new(why),
            headers: Vec::new(),
        }
    }

    /// What a host's own resolver says of the text at `path`.
    pub(crate) fn by_a_host(path: &std::path::Path, why: String) -> NoModule {
        let finding = crate::matter::no_module::Finding::HostSaysThatTheFileIsNoModule {
            file: found::file(path),
            why: found::said_by_the_resolver_of_a_host(&why),
        };
        NoModule::of(finding)
    }

    /// The file's one error, at its top.
    pub(crate) fn refusal(&self) -> ElabError {
        let top = Span { start: 0, end: 0 };
        ElabError::of(top, (*self.why).clone())
    }
}

/// What [`crate::project::Project::locate`] answers for a path.
pub(crate) type Located = Result<Option<crate::project::Project>, String>;

/// Which module a text is and how it finds its imports, or why it is no module of a library.
pub(crate) type Found = Result<(String, Box<Resolve<'static>>), NoModule>;

/// [`resolver_for`], given what the project file says of `path`: for a caller that keeps the answer, to see later
/// whether it still stands. `looked` is told of what it and the resolver look at.
pub(crate) fn resolver_under(
    path: &std::path::Path,
    located: Located,
    (stack, interfaces): (antt_terms::StackBudget, &crate::interface::Taken),
    looked: crate::project::Looked,
) -> Found {
    use crate::matter::no_module::Finding as No;
    let file = || found::file(path);
    let located = located.map_err(|why| {
        NoModule::of(No::ProjectFileCannotBeUsed {
            file: file(),
            why: found::said_of_the_project_file(&why),
        })
    })?;
    let Some(project) = located else {
        return Err(NoModule::of(No::NoProjectFile { file: file() }));
    };
    let Some(from) = project.module_of(path) else {
        return Err(NoModule::of(match project.library_holding(path) {
            Some(library) => No::PathIsNoModuleName {
                file: file(),
                library: found::library(&project.libraries[library].name),
            },
            None => No::FileInNoLibraryOfItsProject {
                file: file(),
                project_file: found::file(&project.file),
                libraries: (project.libraries.iter())
                    .map(|library| *found::library(&library.name))
                    .collect(),
            },
        }));
    };
    let (root, name) = (from.library, project.name_of(&from));
    if let Some(why) = project.has_two_files(&from, &mut |at| looked.at(&name, at)) {
        let (file, why) = (file(), found::said_by_the_loader(&why));
        return Err(NoModule::of(No::ModuleHasTwoFiles { file, why }));
    }
    if let Some(why) = project.asked_otherwise(&from, path, &mut |at| looked.at(&name, at)) {
        let (file, why) = (file(), found::said_by_the_loader(&why));
        return Err(NoModule::of(No::FileIsSpelledOtherwise { file, why }));
    }
    if let Err(why) = project.usable_module(&from) {
        return Err(NoModule::of(No::UnusableModuleName {
            file: file(),
            library: found::library(&project.libraries[from.library].name),
            module: found::module_spelled(&name, &from.name),
            why: found::said_of_the_name_of_a_module(&why),
        }));
    }
    let mut modules = ProjectModules::new(project, root);
    modules.kept.looked = looked;
    let mut tree = tree::Tree::new(stack);
    if let Some(why) = tree.unlisted(&name, false, &mut modules) {
        let finding = No::NoModLinesLeadToTheFile {
            file: file(),
            library: found::library(&modules.project.libraries[root].name),
            module: found::module(&name),
            why: found::said_by_the_loader(&why),
        };
        return Err(NoModule {
            headers: tree.read().to_vec(),
            ..NoModule::of(finding)
        });
    }
    match modules.its_interfaces((interfaces, &[]), stack) {
        Ok(found) => {
            modules.interfaces = found.unwrap_or_default();
            Ok((name, Box::new(modules)))
        }
        Err(why) => {
            let (file, why) = (file(), found::said_by_the_loader(&why));
            Err(NoModule::of(No::ProjectFileCannotBeUsed { file, why }))
        }
    }
}

/// A module that a `use` line of a header names ([`named_by_the_use_lines`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedByALine {
    /// the beginning of the `use` path that names the module, as written
    pub written: String,
    /// where it ends, in the first path that begins so: in the token that holds its last segment, from that token's
    /// start. It is the place at which a check of the file reports the module if it cannot be had
    pub at: Span,
    /// the module's name, or why the file cannot name it, in antt's words ([`crate::message::WhyNot::words`] of `why`)
    pub module: Result<String, String>,
    /// why the file cannot name it, as data: `Some` exactly where `module` is `Err`
    pub why: Option<crate::message::WhyNot>,
}

/// The modules that the paths of the `use` lines begin with, in the parsed text of the module `module`, whose modules `resolve` finds: each as
/// written and once, in source order, the built-in modules among them ([`tree`]). It is what the loader itself reads off a header.
///
/// **It does not say what the text depends on.** A line may be unused, and a term may name a module by a path with no line. That is known
/// from a check's own record alone ([`ModuleReport::walked`]).
///
/// **A host may call it**, to learn where a header's paths begin by antt's own rule and not by a copy of it. It asks through the very resolver that it then hands to the check. What
/// a walk sees through a resolver, of headers and of what plug-ins answer, is kept with the resolver ([`Modules::kept`]), and the check is answered from that. A resolver that keeps
/// nothing is asked again, and is to answer the same.
/// - `Ok` says that the file may name the module, and not that the module can be had. The loader may yet refuse it: its text cannot be read, it closes a cycle of imports, its own
///   check stops.
/// - Before a path that goes through a row which denotes a module stands what else the loader fetches for it, by whole paths: the module that has the row, say.
/// - Of the text that it checks the loader takes the `mod` lines from that very text, unless the resolver gives that module's children. This call asks `resolve` for the children of
///   `module`, as for any module's: so `src` is to be the text that `resolve` has for it.
/// - Over a cache with directories below it ([`CheckOptions::cache_below`]), the loader takes a part of a module that lies there for a child under a plug-in's root whose library is
///   not at hand ([`crate::plugin::Plugin::at_hand`]). This call knows of no part.
///
/// antt's own tests call it too: the second readings of a text (`crates/antt/tests/coverage_second_reading`) and a unit test's host, which have to hand a scope checker the tables
/// that a header names, and the incremental oracle.
///
/// (Its paths are read as the modules of its own library write them: the library that `resolve` met it in, else the
/// plug-in's library that its name begins with, else the session's own.)
pub fn named_by_the_use_lines(
    src: &str,
    toks: &Tokens,
    cst: &Cst,
    module: &str,
    resolve: &mut Resolve<'_>,
    stack: antt_terms::StackBudget,
) -> Vec<NamedByALine> {
    let (header, mut tree) = (tree::Header::of_cst(src, toks, cst), tree::Tree::new(stack));
    let mut out: Vec<NamedByALine> = Vec::new();
    let all = tree.find_all(&header, module, resolve);
    // (made if a refusal says how a path is written in this text)
    let scope = std::cell::OnceCell::new();
    for (path, found) in header.paths.iter().zip(all) {
        // (As the text writes it. The loader's own key is the module's whole name where the first name is read in the module's own scope.)
        let written = (path.whole.split('.').take(found.names).collect::<Vec<_>>()).join(".");
        let mut all: Vec<_> = found.links().map(|(.., make)| make().0).collect();
        all.retain(|link| link.written != found.written);
        for link in all {
            if !out.iter().any(|named| named.written == link.written) {
                out.push(NamedByALine {
                    module: Ok(link.module().clone()),
                    written: link.written.clone(),
                    at: found.at,
                    why: None,
                });
            }
        }
        if !out.iter().any(|named| named.written == written) {
            let mounts = tree.mod_lines().mounts_for(module, resolve);
            let module = found.module.map_err(|mut why| {
                if matches!(why, WhyNot::AtTheTop { .. }) {
                    let given = resolve.children_given(module).unwrap_or_default();
                    let given: Vec<String> = given.into_iter().map(|child| child.name).collect();
                    let made = || {
                        crate::message::OwnScope::of_a_text(src, toks, cst, &given).among(&mounts)
                    };
                    scope.get_or_init(made).spell_refusal(&mut why);
                }
                why
            });
            out.push(NamedByALine {
                written,
                at: found.at,
                why: module.as_ref().err().cloned(),
                module: module.map_err(|why| why.by(&mounts).words()),
            });
        }
    }
    out
}

/// Whether the module `from` may name the module `name`, by the tree of modules: `Err` says why it may not. Both are whole names, as a session names a module, the library's name
/// first. From the root of `name`'s library down, each module on the way must declare the next as its child: by a `mod` line of its header, or among the children that are given for
/// it ([`Modules::children_given`]). And the child must be `pub`, unless `from` is the module that declares it or stands below that. So for a `from` of another library `Ok` says
/// that each step down to `name` is a `pub` child: a `pub mod` line, or a child given as `pub`. The loader makes the same walk for a module that a host names as data
/// ([`entry::ImportLine`], [`crate::plugin::BuiltImport`]). No session is needed, and nothing is checked. `stack`: the calling thread's budget.
/// - The reason is [`WhyNot::Private`] or [`WhyNot::NoSuchChild`]; or [`WhyNot::InWords`], where the children of a module on the way cannot be seen, since its text cannot be had or
///   its header cannot be read, and where `name` is one that [`crate::project::check_module_name`] refuses, in that call's words.
/// - `Ok` says that `from` may name the module, and not that the module can be had: a `mod` line may declare a child that has no text. Above a library's root there is no line, so a
///   name of one segment that `check_module_name` lets by is `Ok`, whether or not there is such a library. A built-in module is `Ok` for everybody ([`is_builtin_module`]).
/// - Whether `from`'s library declares `name`'s as a dependency is not asked: [`Modules::resolve`] says that.
/// - The children that the walk sees through `resolve` are kept with the resolver, if it keeps anything, and a later call is answered from them ([`Modules::kept`]). A host that has
///   changed a header since empties what is kept first ([`Kept::forget`]).
/// - The loader also knows of parts. Over a cache with directories below it ([`CheckOptions::cache_below`]), a part of a module that lies there is a child under a plug-in's root
///   whose library is not at hand ([`crate::plugin::Plugin::at_hand`]). This call knows of no part.
pub fn may_name(
    name: &str,
    from: &str,
    resolve: &mut Resolve<'_>,
    stack: antt_terms::StackBudget,
) -> Result<(), WhyNot> {
    if is_builtin_module(name) {
        return Ok(());
    }
    // (`Modules::read` takes a module's name: a project's resolver panics on a string that can be no module's)
    crate::project::check_module_name(name).map_err(WhyNot::whole)?;
    match tree::Tree::new(stack).out_of_reach(name, from, resolve) {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// Takes the built-in modules out of `mentioned` ([`DepGraph::mentioned_in`]): they are no files, so no edge leads to one. Gives them as
/// [`DepGraph::begun_with`] gives a module's mark, to stand with what the header begins with. So a native extension's module that a text
/// names by a path alone is on the checked file's `natives` line, like one that a `use` line names.
pub(super) fn built_in_taken_out(
    mentioned: &mut Vec<(Link, Span, Result<(), WhyNot>)>,
) -> Vec<(Link, bool)> {
    let (built_in, files): (Vec<_>, Vec<_>) = (std::mem::take(mentioned).into_iter())
        .partition(|(link, ..)| is_builtin_module(&link.written));
    *mentioned = files;
    (built_in.into_iter().map(|(written, ..)| (written, true))).collect()
}

/// The native extensions' modules among `begins`. The reader of names goes down a path to such a module only if it is one of these
/// (`Scoper::held`), and the checked file's `natives` line is made of `begins`. So no
/// text is read by such a path and leaves a file that does not say so.
pub(super) fn natives_among(begins: &[(Link, bool)]) -> impl Iterator<Item = String> + '_ {
    (begins.iter().map(|(link, _)| &link.written))
        .filter(|written| written.starts_with(NATIVE_MODULE_PREFIX))
        .cloned()
}

/// The numbers of the modules among `reports` that have a declaration which stands in by its signature.
pub(super) fn with_holes_among(
    reports: &[ModuleReport],
    allow_holes: bool,
) -> impl Iterator<Item = usize> {
    (reports.iter())
        .filter(move |m| allow_holes && m.decls.iter().any(DeclReport::stands_in))
        .filter_map(|m| (m.file.0 as usize).checked_sub(1))
}

/// Of the modules `begins` ([`DepGraph::begun_with`]), those whose `mod` line is not marked `pub`, as written.
pub(super) fn private_links(begins: &[(Link, bool)]) -> Vec<String> {
    (begins
        .iter()
        .filter(|(_, public)| !public)
        .map(|(link, _)| link.written.clone()))
    .collect()
}

/// The names of module `m`'s children where they are given and not declared by its `mod` lines
/// ([`Modules::children_given`]).
pub(super) fn given_children(m: &str, resolve: &mut Resolve<'_>) -> Vec<String> {
    (resolve
        .children_given(m)
        .into_iter()
        .flatten()
        .map(|child| child.name))
    .collect()
}

/// What has changed, if the children `given` now answer a question of the file with the head `h` otherwise.
/// (A text that is no plug-in's notes nothing while it has none.)
pub(super) fn asked_otherwise(
    h: crate::artifact::Head<'_>,
    given: &[String],
    of_a_plugin: bool,
) -> Option<String> {
    let is = |name: &str| (given.iter()).any(|child| Unmarked::of(child).characters() == name);
    let had_some = h.asked().contains(&AskedOutside::SomeGiven);
    let first_or_last = match given.is_empty() {
        true => had_some,
        false => !had_some && !of_a_plugin,
    };
    let moved = h.asked().iter().find_map(|it| match it {
        AskedOutside::Given(name, was) if is(name) != *was => Some(name),
        _ => None,
    });
    (moved.map(|name| format!("its child module `{name}` has come or gone"))).or_else(|| {
        first_or_last.then(|| "its first child module has come, or its last has gone,".into())
    })
}

/// What the display asked of the header for the reports of the text `m`, as questions about its given children: a child hides a library of its spelling, and no binder is named like it.
pub(super) fn asked_by_the_display(
    admit: &walks::Left,
    m: &DepModule,
    resolve: &mut Resolve<'_>,
) -> std::collections::BTreeSet<AskedOutside> {
    let given = given_children(&m.text.name, resolve);
    let is = |name: &str| (given.iter()).any(|child| Unmarked::of(child).characters() == name);
    let noted = !m.is_built() && (m.text.plugin.is_some() || !given.is_empty());
    (admit.group_reads.iter().flat_map(|group| &*group.reads))
        .filter(|r| noted && r.kind == crate::records::ReadKind::HeaderBrings)
        .map(|r| OfTheHeader::asked_by(&r.name).1)
        .filter(|name| !(name.is_empty() || name.contains(' ')))
        .map(|name| AskedOutside::Given(name.to_string(), is(name)))
        .collect()
}

/// Of the children that module `m`'s `mod` lines declare, those that cannot be had, each with why: such a line is
/// refused.
pub(super) fn absent_children(
    m: &str,
    header: &tree::Header,
    resolve: &mut Resolve<'_>,
) -> Vec<(String, String)> {
    let (mounts, plugins) = (resolve.mounts(m), resolve.plugins());
    (header.mods.iter().map(|child| &child.name))
        .filter(|child| mounts.child(&format!("{m}.{child}")).is_none())
        // (a child that is not at hand comes as parts)
        .filter(|child| !plugins.absent().contains(&format!("{m}.{child}")))
        .filter_map(|child| Some((child.clone(), resolve.no_module(&format!("{m}.{child}"))?)))
        .collect()
}

/// The prelude's names, unqualified and as `Prim.…` (spec §1.4; docs/packaging.md §1.1: as if the
/// file began `use Prim.{everything that Prim exports}`, except that they yield to another
/// module's import: `Scoper::import`).
pub(super) fn import_prelude(
    scoper: &mut Scoper<'_, '_>,
    prim: &std::sync::Arc<crate::scope::ModuleExports>,
) {
    import_prelude_but(scoper, prim, &[]);
}

/// [`import_prelude`], less the names `but`, to which `Prim` still leads.
pub(super) fn import_prelude_but(
    scoper: &mut Scoper<'_, '_>,
    prim: &std::sync::Arc<crate::scope::ModuleExports>,
    but: &[crate::names::Name],
) {
    #[expect(
        clippy::disallowed_fields,
        reason = "the build's own table: it goes with the build, which every cached file states"
    )]
    for i in &prim.names {
        if !but.iter().any(|name| name.canonical() == i.spelling) {
            scoper.import(i.clone());
        }
    }
    scoper.qualify("Prim", std::sync::Arc::clone(prim));
}

/// Scope errors outside any group (a clause with no signature, a fixity naming nothing):
/// reported as rejections of a nameless declaration.
pub(super) fn report_loose_scope_errors(scoper: &mut Scoper<'_, '_>, admit: &mut Elaborating) {
    for e in scoper.errors.drain(..) {
        if admit.reported.contains(&e.span) {
            continue;
        }
        let mut d = DeclReport::new(
            String::new(),
            crate::report::DeclKind::None,
            e.span,
            Status::Rejected,
        );
        d.errors = vec![e.into()];
        admit.decls.push(d.settled());
    }
}

/// In every build: each dotted name that the real scope check of the module `module` has read as a path (`really`) was read as one by the reading
/// that elaborates nothing (`ahead`), by which the module's edges stand. Else a lawful path of the text may just have been refused for want of a
/// module that nobody fetched. `excused`: [`Scoper::refused_a_line`]; then the answer may be no, and such names are dropped from `really`.
pub(super) fn every_path_was_read_ahead(
    (module, excused): (&str, bool),
    really: &mut Vec<crate::scope::PathRead>,
    ahead: &[crate::scope::PathRead],
) -> bool {
    let ahead: crate::hash::TextSet<(bool, &str)> =
        (ahead.iter().map(|path| (path.rooted, path.names.as_str()))).collect();
    let missed = |path: &mut crate::scope::PathRead| !ahead.contains(&(path.rooted, &*path.names));
    let missed = Vec::from_iter(really.extract_if(.., missed));
    assert!(
        missed.is_empty() || excused,
        "internal error: module `{module}`: its check read `{}` as a path, which an earlier pass over the text had not; this is a bug in antt, not in the file being checked: please report this",
        missed.first().map_or("", |path| &path.names)
    );
    missed.is_empty()
}

/// The leaves of the header's `use` lines that nothing uses, as `file`, the checked file of the module `text`, states them: if it is of this build and for this
/// very text, whose hash is `source`. None for a module that a host now gives a child, and none for one that a plug-in fills.
pub(super) fn unused_by_its_file(
    file: Option<&CachedFile>,
    refusals_kept: bool,
    source: &str,
    text: &ModuleText,
    resolve: &mut Resolve<'_>,
) -> Vec<Span> {
    (file.map(CachedFile::head))
        .filter(|h| {
            h.kernel() == crate::artifact::kernel_id()
                && h.source() == source
                && !h.source_only()
                && (h.refused().is_empty() || refusals_kept)
        })
        .filter(|_| !text.is_built() && given_children(&text.name, resolve).is_empty())
        .map_or_else(Vec::new, |h| h.unused().to_vec())
}

/// In every build: of the leaves of the `use` lines of the module `module`, whose text is `src`, that the reading ahead called unused (`unused`), the
/// real scope check has used none (`used`). Else antt warns of a leaf that the text needs.
pub(super) fn no_unused_leaf_was_used(module: &str, src: &str, unused: &[Span], used: &[Span]) {
    let used: crate::hash::Set<(u32, u32)> =
        used.iter().map(|leaf| (leaf.start, leaf.end)).collect();
    let wrong = (unused.iter()).find(|leaf| used.contains(&(leaf.start, leaf.end)));
    assert!(
        wrong.is_none(),
        "internal error: module `{module}`: its check used `{}`, which a `use` line brings and an earlier pass over the text had found unused; this is a bug in antt, not in the file being checked: please report this",
        wrong.map_or("", |leaf| leaf.text(src))
    );
}

/// Of `paths`, each spelling once, where it was first read.
pub(super) fn each_once(paths: Vec<crate::scope::PathRead>) -> Vec<crate::scope::PathRead> {
    let mut seen: crate::hash::TextMap<(bool, String), usize> = Default::default();
    let mut once: Vec<crate::scope::PathRead> = Vec::new();
    for path in paths {
        match seen.entry((path.rooted, path.names.clone())) {
            // (marked only if each reading of the spelling is: [`crate::scope::PathRead::after_a_refusal`])
            std::collections::hash_map::Entry::Occupied(first) => {
                once[*first.get()].after_a_refusal &= path.after_a_refusal;
            }
            std::collections::hash_map::Entry::Vacant(new) => {
                new.insert(once.len());
                once.push(path);
            }
        }
    }
    once
}

pub(super) fn with_what_it_is_given<'a, 't>(
    scoper: Scoper<'a, 't>,
    it: &Given<'_>,
    resolve: &mut Resolve<'_>,
) -> Scoper<'a, 't> {
    let asked = asked_of_the_resolver(it.module, (it.header, &it.mod_lines), resolve);
    with_what_was_asked(scoper, it, asked, resolve.plugins())
}

pub(super) fn asked_of_the_resolver(
    module: &str,
    (header, lines): (&tree::Header, &tree::ModLines),
    resolve: &mut Resolve<'_>,
) -> walks::OfTheResolver {
    let plugins = resolve.plugins();
    let named = |root: &&String| (resolve.resolve(Some(module), root)).is_ok_and(|it| it == **root);
    walks::OfTheResolver {
        not_at_hand: plugins.absent().iter().filter(named).cloned().collect(),
        libraries: resolve.may_begin_with(module),
        absent: absent_children(module, header, resolve),
        given_children: given_children(module, resolve),
        mounts: lines.mounts_for(module, resolve),
    }
}

pub(super) fn with_what_was_asked<'a, 't>(
    scoper: Scoper<'a, 't>,
    it: &Given<'_>,
    asked: walks::OfTheResolver,
    plugins: crate::plugin::Plugins,
) -> Scoper<'a, 't> {
    let mut scoper = scoper
        .with_loaded(std::sync::Arc::clone(&it.available))
        .with_mentioned(it.mentioned.clone())
        .with_mod_lines(std::sync::Arc::clone(&it.mod_lines))
        .with_absent(asked.absent)
        .with_private_links(private_links(it.begins))
        .with_given_children(asked.given_children)
        .with_libraries_not_at_hand(asked.not_at_hand)
        .with_libraries(asked.libraries)
        .with_heads(std::sync::Arc::clone(&it.heads))
        .with_mounts(asked.mounts)
        .with_homes(std::sync::Arc::clone(&it.homes))
        .with_plugins(plugins)
        .named(it.module)
        .keeping_its_imports(it.keeps_its_imports)
        .telling_what_it_brings();
    import_prelude(&mut scoper, it.prim_exports);
    scoper
}

/// What a module, or the entry file, is told whose text has been read `times` times with nothing elaborated, each time with an edge that came or went. What such readings list only
/// grows, so each new reading has a listed path more, and no text is known that comes here. If one does, that is a fault of
/// antt's. It costs the module its check, and the modules that import it theirs: the rest keep their verdicts.
pub(super) fn readings_do_not_settle(times: usize) -> ElabError {
    ElabError::internal(
        Span::at(0),
        format!(
            "this file was not checked, because antt could not settle which modules it needs: it read the file's names {times} times, and each time they led to other modules than the time before"
        ),
    )
}

/// The text `src`, the file `file`, scope-checked with nothing elaborated ([`crate::scope::NamesOnly`]), by the scope checker's own rules and with what
/// the real check is given. It runs over a copy of the parse, since a scope check adds to the tokens and to the tree, and the rows that it
/// enters in the table of globals are taken out again. Nothing that it refuses is reported. `None`: the text does not parse. Also returns the untouched parse.
pub(super) fn read_by_names_alone(
    (src, file): (&str, FileId),
    it: &Given<'_>,
    scope_globals: &mut GlobalTable,
    resolve: &mut Resolve<'_>,
    stack: antt_terms::StackBudget,
    fault: &TestFault,
) -> (Option<ByNamesAlone>, Result<(Tokens, Cst), ElabError>) {
    let asked = asked_of_the_resolver(it.module, (it.header, &it.mod_lines), resolve);
    let plugins = resolve.plugins();
    let parsed = parse_module(src, token::Guests::new(&plugins, stack));
    let read = (parsed.as_ref().ok()).map(|parsed| {
        let text = (src, file, parsed);
        read_as_asked(text, it, scope_globals, (asked, plugins), stack, fault)
    });
    (read, parsed)
}

/// `parsed` stays as it is. The text is read a second time if the first reading passed over some of it and calls a leaf unused.
pub(super) fn read_as_asked(
    (src, file, parsed): (&str, FileId, &(Tokens, Cst)),
    it: &Given<'_>,
    scope_globals: &mut GlobalTable,
    told: (walks::OfTheResolver, crate::plugin::Plugins),
    stack: antt_terms::StackBudget,
    fault: &TestFault,
) -> ByNamesAlone {
    let mut read = |all| {
        let text = (src, file, (parsed.0.clone(), parsed.1.copy_as_parsed()));
        read_once(text, it, scope_globals, (told.clone(), all), stack, fault)
    };
    read(false).or_else(|| read(true)).expect("all was read")
}

fn read_once(
    (src, file, (toks, cst)): (&str, FileId, (Tokens, Cst)),
    it: &Given<'_>,
    scope_globals: &mut GlobalTable,
    ((asked, plugins), all): ((walks::OfTheResolver, crate::plugin::Plugins), bool),
    stack: antt_terms::StackBudget,
    #[cfg_attr(not(test), expect(unused_variables))] fault: &TestFault,
) -> Option<ByNamesAlone> {
    let rows = scope_globals.len();
    let scoper = Scoper::new(src, &toks, &cst, file, scope_globals, stack);
    let mut scoper = with_what_was_asked(scoper, it, asked, plugins).reading_on();
    if !all {
        scoper = scoper.passing_over_what_is_known();
    }
    let mut names = crate::scope::NamesOnly::new(file);
    let stopped = scoper.file(&cst.file, &mut names).err();
    let at_a_limit =
        |e: &&crate::scope::ScopeError| e.kind == crate::scope::ScopeErrorKind::ResourceLimit;
    // (a refusal that names no declaration is told to no admitter: that of a `module _` header over nothing that has a name, say)
    let whole =
        stopped.is_none() && !names.unread && scoper.errors.is_empty() && !scoper.has_gone_on();
    #[cfg_attr(not(test), expect(unused_mut))]
    let mut read = ByNamesAlone {
        led_into: by_name(scoper.walked()),
        asked_for: scoper.sought(),
        paths: each_once(scoper.paths()),
        whole,
        passed_over: scoper.has_passed_over(),
        unused: match whole {
            true => scoper.unused_leaves(),
            false => Vec::new(),
        },
        cut_short: match (stopped.iter().chain(&scoper.errors)).find(at_a_limit) {
            Some(limit) => Some(Some(limit.clone().into())),
            None if scoper.met_a_limit() => Some(Some(
                ElabError::of(
                    Span::at(0),
                    crate::matter::resource_limit::Finding::StackRanOutOnAFirstReadingOfAFile,
                )
                .limited_by(Some(crate::elab::error::Limit::Stack)),
            )),
            None => stopped.as_ref().map(|_| None),
        },
        missed: {
            // (the check asks tables for its warnings too)
            scoper.header_warnings();
            scoper.missed()
        },
    };
    #[cfg(test)]
    if (fault.0.as_ref()).is_some_and(|f| f.at == FaultAt::NamesAloneForget)
        && let Some(forgotten) = read.asked_for.pop()
    {
        (read.paths).retain(|path| !path.names.starts_with(&format!("{forgotten}.")));
    }
    #[cfg(test)]
    if (fault.0.as_ref()).is_some_and(|f| f.at == FaultAt::NamesAloneWavers)
        && !it.mentioned.is_empty()
    {
        read.paths.pop();
    }
    #[cfg(test)]
    if (fault.0.as_ref()).is_some_and(|f| f.at == FaultAt::NamesAloneMiscall) {
        read.unused = scoper.used_leaves();
    }
    let stands = read.unused.is_empty() || !read.passed_over || !read.missed.is_empty();
    drop(scoper);
    scope_globals.rewind(rows);
    stands.then_some(read)
}

/// Of `walked`, the modules that a name led into ([`crate::scope::Led::ByName`]).
pub(super) fn by_name(walked: Vec<crate::scope::Walked>) -> Vec<String> {
    (walked.into_iter())
        .filter(|w| w.by == crate::scope::Led::ByName)
        .map(|w| w.module.to_string())
        .collect()
}

/// A module's text lexed, laid out and parsed (the parser's descent probed against the stack of `guests`).
pub(super) fn parse_module(
    src: &str,
    guests: token::Guests<'_>,
) -> Result<(Tokens, Cst), ElabError> {
    token::lex_with(src, guests)
        .and_then(|raw| layout::layout(src, raw))
        .map_err(ElabError::from)
        .and_then(|t| match parse::parse(src, &t, guests.stack) {
            Ok(c) => Ok((t, c)),
            Err(e) => Err(ElabError::from(e)),
        })
}
