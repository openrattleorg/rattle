// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The options of a check, its cache directory, its listeners and its places for threads.

use super::*;

/// A row of [`CheckOptions::parts_of_the_goal`]: an argument of an item or a constructor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WantedArgument {
    /// the whole name of the item or constructor
    pub of: String,
    pub place: ArgumentPlace,
}

/// Where an argument stands among those that are given, counted from 0. Implicit ones count; of a constructor, its fields alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgumentPlace {
    FromTheStart(usize),
    FromTheEnd(usize),
}

/// [`CheckOptions::normal_form_of`]. The term is the largest in `chosen` that holds `tokens`, or else the smallest that holds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermAsked {
    pub chosen: Span,
    /// `chosen` without the blanks and parentheses at its ends
    pub tokens: Span,
    pub how: Computing,
}

impl TermAsked {
    /// How well the term at `at` fits: the less, the better. `None`: not at all.
    pub(crate) fn rank(&self, at: Span) -> Option<i64> {
        let long = i64::from(at.end) - i64::from(at.start);
        let rank = if self.chosen.covers(at) { -long } else { long };
        at.covers(self.tokens).then_some(rank)
    }
}

/// How far a normal form is computed. The default: as far as a check computes at the term's place, but for the proofs inside the term.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Computing {
    /// abstract definitions unfold too, as in `antt nf`
    pub abstract_definitions: bool,
    /// the proofs inside the term are computed too, as under `antt nf --proofs`
    pub proofs: bool,
}

/// What a caller of [`check_file_with`] wants beyond the verdicts.
#[derive(Clone, Debug)]
pub struct CheckOptions {
    /// gather what the editor reads and a batch check does not: the elaborated type at every name
    /// occurrence ([`Checked::info`], a read-back and a print per identifier), the written
    /// signatures of the file, the prelude and the imports that its names lead into ([`Checked::signatures`]), the
    /// resolution table, and the retained tokens and syntax tree — on for the language server
    /// and `antt info`; off (the default) for `antt check`, whose `Checked` then has them empty
    pub record_info: bool,
    /// gather what `antt report FILE` alone shows of the file's declarations: which parameters of its `module _` blocks each definition uses ([`DeclReport::block_use`]), and the types
    /// and bodies of the auxiliary definitions ([`AuxReport`]). Off by default. It costs time and no step, and nothing of it goes into the cache
    pub for_a_report: bool,
    /// For a host whose generated items take many parameters. Says of an item, by its whole name, whether what is passed on to it is shown as one mark, `f ‹g..› x`, in goals,
    /// refusals and notes ([`antt_text::copy::Copier::folding_what_is_passed_on`]). Asked of a variable's name, which has no dot, it says whether `g.a.b` counts as `g.a` does. Such a print does not read back: that is the host's choice, and it owes its
    /// users a way to the long form. A refusal's term holds the whole call as data. `None`, the default, and in antt's own front end: nothing is folded.
    pub folds: Option<fn(&str) -> bool>,
    /// The terms that are shown of the one file that a file check is of, or of a module that is printed, write their implicit and instance arguments, their levels and the types of their
    /// paths. Off by default.
    pub implicits_shown: bool,
    /// The refusals, probes and open blanks of the one file that a file check is of get no words that cost further work: no trial runs, no computed sides, nor what a host asks
    /// of a refusal's terms. Verdicts, kinds and places are the same. The file's records are neither read nor written. Off by default.
    pub no_advice: bool,
    /// For a host that chooses a hint by what heads a type. Says of a definition, by its whole name, whether the host knows it. The terms that a refusal shows are unfolded at their heads until such a
    /// definition, a data type, a record type or a universe stands there, within [`crate::elab::HEAD_STEPS`] ([`ElabError::head_of`]). So two terms that convert without unfolding such a definition do not
    /// have two heads. The keys of records do not hold the function, so it must not change while one build runs on one cache. `None`, the default, and in antt's own front end: nothing is told.
    pub heads: Option<fn(&str) -> bool>,
    /// For a host whose proofs go step by step through a type of its own: the arguments that it wants. Of the terms around a refusal that were checked against a type with a wanted argument, the
    /// innermost counts: the refusal holds those arguments of its type, or, where one is headed by an item or a constructor of which arguments are wanted too, those
    /// ([`crate::elab::error::Related::PartOfTheGoal`]). Under `record_info` a hole's goal holds them too. Empty, the default, and in antt's own front end: nothing is told.
    pub parts_of_the_goal: Vec<WantedArgument>,
    /// with `record_info`: print each of those types whole, and not up to the display's cap, within
    /// [`crate::report::DATA_CAP`] bytes a type and these bounds — for `antt tokens`, whose reader is a program
    pub whole_types: Option<crate::report::WholeTypes>,
    /// With `record_info`: types are recorded only for what lies inside this stretch of the text, each with its computed form. A group that does not touch it goes as in a
    /// check, installed from its record or elaborated and recorded. `None`, the default, and in a print: all types, and no records.
    pub types_within: Option<Span>,
    /// With `record_info`, in a print: the types at names also in their computed forms ([`crate::print::Typed::here_computed`]). Each costs a small task.
    pub computed_types: bool,
    /// With `record_info`: a term of the text whose normal form is put among [`Checked::info`] ([`crate::ide::Surface::normal_form`]).
    pub normal_form_of: Option<TermAsked>,
    /// the limits every kernel task of the check opens with (antt-terms `store::Limits`;
    /// the value store's budget) — elaborating a declaration is one task, the
    /// kernel's check of it another: the stack budget of the thread the check runs on
    /// (`antt_terms::with_large_stack` hands it over; under `StackBudget::UNLIMITED` no stack is
    /// probed), so a declaration that recurses deeper is refused with `ResourceLimit` instead of
    /// overflowing; the step limit, so one that would not come back is refused within seconds; the
    /// memory budget
    pub limits: antt_terms::store::Limits,
    /// `antt check --allow-holes` (`docs/elaborator/s5-metavariables.md`
    /// §5.7): a definition whose SIGNATURE elaborated hole-free and meta-free but whose
    /// body ended with holes (and no undetermined implicit) is admitted by that signature alone,
    /// as a kernel definition with no body (`Globals::add_assumed_definition`: a rigid head that
    /// never unfolds), so that everything after it is elaborated and checked against it instead
    /// of being skipped. Its own status stays `has-holes`; the file's verdict is at best
    /// "accepted with holes". Off: a declaration with a hole is not given to the kernel and its
    /// users are skipped (`DependsOnUnadmitted`).
    ///
    /// A text's definition that was refused for its body stands in the same way, and stays refused.
    ///
    /// In a run that meets no hole and no refusal, in its own groups or in a module it imports, the option
    /// changes at most the key of each group's record (`key_prefix`). Below a hole, a later group
    /// that looks at the holed definition or a user of it, or shares a name with one, can fare
    /// otherwise.
    pub allow_holes: bool,
    /// whether the project's interfaces are taken, and the outputs of steps in `cache_below` as interfaces
    pub interfaces: crate::interface::Taken,
    /// `--allow-native-ext …`:
    /// the native extensions enabled for this check, selected by the host from its registry. The
    /// session carries the set from the start (`Globals::with_natives`) as part of its identity, and
    /// elaborates and binds each enabled extension's module ([`NATIVE_MODULE_PREFIX`]).
    /// A session over a project enables beside these what the project's file names, out of this set's registry
    /// ([`natives_of`]). The default is the empty set of the empty registry: no flag, and no
    /// extension to be had, so that a project whose file names one is refused.
    pub natives: antt_terms::native::NativeSet,
    /// The axioms that the check accepts. What it was asked for is refused where it declares or rests on another
    /// ([`ModuleReport::not_accepted`]). Nothing is elaborated, checked or saved otherwise for it.
    pub axioms: AcceptedAxioms,
    /// Where checked-module artifacts live (`crate::artifact`; docs/packaging.md §4 "first
    /// form"): when `Some`, a module of the graph — a file check's import, a library check's own
    /// module or dependency — is loaded from its artifact there (its elaboration skipped, its
    /// kernel items admitted on trust: `crate::artifact`, TRUST) whenever one is valid for its current source and imports, and every
    /// module elaborated from source with all declarations admitted has its artifact (re)written;
    /// the one file a file check is OF is always elaborated. `None`: no
    /// reading or writing (the default).
    pub cache: Option<Cache>,
    /// Directories of checked files that this check READS WHERE THEY LIE AND NEVER WRITES, beneath `cache`.
    /// A module's checked file is looked for at its place in the cache's own directory, and then
    /// in each of these that may hold the module ([`Below::may_hold`]), in order. The first file that is met is the
    /// module's; but in a check that holds a part, a module for which a lower step states a hash is read from these alone, if one of
    /// them has a file. It is judged, and then trusted, as a file of the cache's own directory is, by the same code, but for
    /// what parts bring ([`crate::carried`]): in a check that holds a part it is held to a hash of all that its
    /// items rest on, if its step stated one, in place of its reads of a part's rows and items; and one that was written over a part is
    /// forgiven what goes by the whole of that module, if it lies in a step's output: an archive, or a directory with the folder `carried`. All that the check writes goes to the cache's own directory: a module's
    /// checked file, the refreshed copy of one whose `--@ reaches` line is out of date (of a lower step's file: none in a check that holds
    /// a part, and none of one that was written over parts), the marker that takes a bad one's place (and from then on hides the
    /// file below), and every record pack. A pack is looked for here only under `allow_holes`, where the cache's own directory has no
    /// usable one of the module. Except under `record_info`, the built-in modules are loaded from the first of
    /// these that may hold `Prim`, is no archive, and has `records/built-in`, which a check with nothing below writes. For a step of a build, which is
    /// handed the outputs of earlier steps to read and has one place to write. Without `cache` nothing is read
    /// from these. Empty: as before there were any.
    pub cache_below: Vec<Below>,
    /// What the libraries that plug-ins make pass on ([`crate::passes`]). They are searched only for an item that no module which the text reaches passes on.
    pub passes: Vec<crate::passes::Table>,
    /// For a step of a build: which modules are the step's OWN. With a `cache`, the check writes, into the
    /// folder `carried` of the cache's own directory, a PART of each other module under a plug-in's root that they mention ([`crate::carried`]),
    /// or hands it back ([`Own::hands_back`]), and [`LibraryChecked::carried`] says of which modules. Such a check opens its own modules, and of
    /// the others what it needs. A step that hands on statements alone calls no module its own, and shows what it checks. `None`: nothing is written.
    pub carry: Option<Own>,
    /// how kernel items are encoded for the cache (`crate::artifact::ItemEncoder`): antt-text's
    /// encoder, unless a test substitutes a wrong one
    pub item_encoder: crate::artifact::ItemEncoder,
    /// Whether the caller of [`check_modules`], [`check_library`], [`check_path`] or their kin will read [`LibraryChecked::globals`] or
    /// its `table` afterward. If not, a module whose cached file holds when it is judged apart from the session is left UNOPENED unless
    /// the run elaborates or asks something after it. Under `record_info` all is opened (over parts, what a module that is checked reaches), except in an editor's analysis of one text over a cache and in a print; under `allow_holes`, every module whose file states a hole or that reaches one. Of a module that such a run opens after all, the
    /// definitions are loaded that are asked for (`crate::by_need`): so the session holds a part of it.
    /// If the caller will read them, every module that can be loaded is. Over parts that is what was carried, and [`Self::by_statement`] still leaves bodies in their files.
    pub session_wanted: bool,
    /// Whether, of an abstract definition that is loaded so, the body is left in its file until a group can unfold it. On by default.
    pub by_statement: bool,
    /// Of a module, by its whole name and by whether the check met a file for it, here or below, valid or not (a source-only mark too): whether the check keeps records for incremental reuse, and reads those that it finds (`crate::records`). By them a later check over `cache` installs
    /// the unchanged groups of an edited module. Yes for all by default. A host can say no where it throws the directory away, or where an edit leaves few groups as they were. Verdicts, steps, checked files and parts stay the same;
    /// [`DeclReport::record`] says that no record was asked for. A host that says no of every module, even of one with a file, is taken to throw the directory away: the check begins no record of what was judged there, so a later check visits every module.
    /// Of the one file that a file check is of, no checked file is looked for: there the second argument is `true`.
    pub keeps_records: fn(&str, bool) -> bool,
    /// Whether the module of that name gets a checked file and records. Say no only of one at which no file below looks: such a file could not be held to it, and would be refused.
    /// An own module ([`CheckOptions::carry`]) gets a file all the same, and so does one that may lie in a directory below; what is written of those that look at it may serve no later check.
    pub keeps_files: fn(&str) -> bool,
    /// Given a module's whole name and whether the check was asked for it: whether the caller shows the goals of its holes. Yes for all by default, and always for the one file that a file check is of. Where not, goals
    /// may be only counted ([`crate::report::Goal::counted`]), which spares most of what a hole costs. A check that shows them elaborates such declarations again, but takes a file from below as it is.
    pub shows_goals: fn(&str, bool) -> bool,
    /// Of a module, by its whole name: whether its report is to list the calls of tactics ([`ModuleReport::tactic_calls`]). No for all by default. A checked file without the list is made
    /// again. One that lies below is taken without it, but is visited in every run.
    pub lists_tactics: fn(&str) -> bool,
    /// Whom the check tells, while it runs, what has become of each module that it has come to ([`Progress`], [`Event`]).
    /// It is told, and gives nothing back: the check says, counts and writes the same with it and without.
    /// `None` (the default): nobody.
    pub progress: Option<Progress>,
    /// With two or more, modules and bodies are checked side by side on threads (docs/parallelism.md). What is said and written is what one thread says and writes, but for the
    /// exceptions listed there. `None` (the default): on the thread that calls.
    pub places: Option<std::sync::Arc<dyn Places>>,
    /// The kernel that decides. `None` (the default): the judge, whose word alone [`kernel::is_clean`] takes. The cache serves a check with what was made under the same name, but
    /// for parts and interfaces, which are taken whoever checked them.
    pub kernel: Option<kernel::Given>,
}

/// Which axioms a check accepts, by their whole names ([`RestedOn::whole_name`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcceptedAxioms {
    /// Those that the project file names ([`crate::project::Project::axioms`]), and these. The default, with none of these.
    TheProjectsAnd(Vec<String>),
    /// these alone, whatever the project file names
    Only(Vec<String>),
}

impl Default for AcceptedAxioms {
    fn default() -> AcceptedAxioms {
        AcceptedAxioms::TheProjectsAnd(Vec::new())
    }
}

impl AcceptedAxioms {
    /// What a session over `project` accepts.
    fn over(&self, project: Option<&crate::project::Project>) -> AcceptedAxioms {
        match (self, project) {
            (AcceptedAxioms::TheProjectsAnd(names), Some(project)) => {
                AcceptedAxioms::Only([&names[..], &project.axioms[..]].concat())
            }
            _ => self.clone(),
        }
    }

    /// The accepted axioms, but for those of a built-in module that don't lie under `entry`, each with the libraries that its statement can reach. Of adjacent axioms of one library, only the first stays, unless just one of them lies under `entry`.
    /// `entry`: as for [`prelude::prelude_over`].
    pub(super) fn with_their_reach(
        &self,
        (project, entry): (
            Option<(&crate::project::Project, Option<usize>)>,
            Option<&str>,
        ),
        plugins: &crate::plugin::Plugins,
    ) -> Vec<(String, crate::interface::Reached)> {
        use antt_text::show::first_name;
        let (AcceptedAxioms::TheProjectsAnd(mut names) | AcceptedAxioms::Only(mut names)) =
            self.over(project.map(|it| it.0));
        let below = crate::scope::ModuleExports::seen_whole_from;
        let in_hand = |name: &str| entry.is_some_and(|it| below(it, name));
        let is_built_in = |it: (&str, &str)| is_builtin_module(it.0);
        names.retain(|it| in_hand(it) || !it.rsplit_once('.').is_some_and(is_built_in));
        names.dedup_by(|a, b| (first_name(a), in_hand(a)) == (first_name(b), in_hand(b)));
        let reached = |name: &str| {
            // (a host can give an entry any name, so the name doesn't show what it can reach)
            let (project, own) = project.filter(|_| entry != Some(""))?;
            let its = project.library(first_name(name));
            let own = own.filter(|_| in_hand(name) || its.is_none());
            let mut todo = Vec::from_iter(its.into_iter().chain(own));
            let mut met = std::collections::BTreeSet::new();
            while let Some(it) = todo.pop().map(|it| &project.libraries[it]) {
                // (a plug-in states its imports by module name, so `deps` may not bound what its library reaches)
                (it.src().is_some() || plugins.lack(&it.name)).then_some(())?;
                if met.insert(it.name.clone()) {
                    todo.extend(&it.deps);
                }
            }
            Some(met)
        };
        Vec::from_iter(names.iter().map(|it| (it.clone(), reached(it))))
    }

    /// Those of `axioms` that are not named. (Asked of what [`AcceptedAxioms::over`] gave.)
    pub(super) fn lacks(&self, mut axioms: Vec<RestedOn>) -> Vec<RestedOn> {
        let (AcceptedAxioms::TheProjectsAnd(names) | AcceptedAxioms::Only(names)) = self;
        axioms.retain(|axiom| !names.contains(&axiom.whole_name()));
        axioms
    }
}

/// The native extensions of a check of `project`: those that the host enabled (`host`: for `antt`, the flag
/// `--allow-native-ext`) and those that the project file names ([`crate::project::Project::native_extensions`]).
/// The file's list is held to the flag's rules by itself: every name is an extension of the
/// host's registry and is named once, and what a named extension requires is named too. `Err` says in words what
/// is wrong with it. So a host that has no extensions built in refuses a project that names one, and does not ignore the key.
///
/// Every function of this crate that opens a session asks this itself of the project that its resolver gives
/// ([`Modules::project`]), so that no host can forget to. A host asks it too where it wants the refusal before
/// anything is checked, or the set to print.
pub fn natives_of(
    host: antt_terms::native::NativeSet,
    project: Option<&crate::project::Project>,
) -> Result<antt_terms::native::NativeSet, String> {
    use antt_terms::native::NativeSelectError as E;
    let Some(project) = project.filter(|p| !p.native_extensions.is_empty()) else {
        return Ok(host);
    };
    let (registry, key) = (host.registry(), crate::project::NATIVE_EXTENSIONS);
    let bad = |what: String| format!("{}: \"{key}\" {what}", project.file.display());
    let unknown = |name: &str| match registry.names() {
        known if known.is_empty() => bad(format!(
            "names {name:?}, and this program has no native extension built in, so it cannot check this project"
        )),
        known => bad(format!(
            "names {name:?}, and there is no native extension of that name; the available ones are {}",
            known.join(", ")
        )),
    };
    // (each name by itself first: the registry's own reader takes a comma inside one for two names)
    if let Some(name) = (project.native_extensions.iter()).find(|n| registry.get(n).is_none()) {
        return Err(unknown(name));
    }
    let in_words = |e: E| match e {
        // (not met: each name was found just above)
        E::EmptyName { spec: name } | E::Unknown { name, .. } => unknown(&name),
        E::NamedTwice { name } => bad(format!("names {name:?} twice")),
        E::MissingRequirement { name, requires } => bad(format!(
            "names {name:?}, which requires {requires:?}; name it too"
        )),
    };
    let named = (registry.select(&project.native_extensions.join(","))).map_err(in_words)?;
    // (each of the two sets has what its extensions require, so their union has)
    let mut all = host.names();
    all.extend(named.names().into_iter().filter(|n| !host.contains(n)));
    registry.select(&all.join(",")).map_err(in_words)
}

/// In what words a reader is told who enabled a native extension ([`enabled_by`]). The command `antt` has a flag for it and reads the
/// project from a file. A program that embeds antt may have neither: it gives words of its own, or takes those that name neither.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enablers {
    /// what is said after the names of the extensions that the project names
    pub project: String,
    /// what is said after the names of the extensions of the host's own set
    pub host: String,
}

impl Enablers {
    /// The words of the command `antt`: `"native-extensions" in the project file`, `--allow-native-ext`.
    pub fn of_antt() -> Enablers {
        Enablers {
            project: format!(
                "\"{}\" in the project file",
                crate::project::NATIVE_EXTENSIONS
            ),
            host: "--allow-native-ext".to_string(),
        }
    }

    /// Words that name no flag and no file: `by the project's "native-extensions"`, `by the program that runs antt`.
    pub fn of_a_host() -> Enablers {
        Enablers {
            project: format!("by the project's \"{}\"", crate::project::NATIVE_EXTENSIONS),
            host: "by the program that runs antt".to_string(),
        }
    }
}

/// Which of the enabled extensions `names` the project enabled, and which the host did (`host`: its own set), in `by`'s words. In
/// those of [`Enablers::of_antt`]: `list: "native-extensions" in the project file; nat: --allow-native-ext`.
pub fn enabled_by(
    names: &[&'static str],
    host: antt_terms::native::NativeSet,
    by: &Enablers,
) -> String {
    let (by_host, by_project): (Vec<&str>, Vec<&str>) =
        names.iter().partition(|n| host.contains(n));
    [(by_project, &by.project), (by_host, &by.host)]
        .into_iter()
        .filter(|(names, _)| !names.is_empty())
        .map(|(names, by)| format!("{}: {by}", names.join(", ")))
        .collect::<Vec<_>>()
        .join("; ")
}

impl CheckOptions {
    /// Whether groups may be installed from records, and leave records.
    pub(super) fn has_records(&self) -> bool {
        !self.record_info || self.types_within.is_some()
    }

    pub(super) fn writes_an_interface(&self) -> bool {
        self.carry.as_ref().is_some_and(|own| own.interface)
    }

    /// These options for a session over `project`: its native extensions enabled beside these ([`natives_of`]), and its axioms accepted.
    pub(super) fn over(
        &self,
        project: Option<&crate::project::Project>,
    ) -> Result<CheckOptions, ElabError> {
        match natives_of(self.natives, project) {
            Ok(natives) => Ok(CheckOptions {
                natives,
                axioms: self.axioms.over(project),
                ..self.clone()
            }),
            Err(why) => Err(ElabError::of(
                Span { start: 0, end: 0 },
                crate::matter::scope::Finding::NativeExtensionsOfTheProjectRefused {
                    why: found::said_of_the_native_extensions(&why),
                },
            )),
        }
    }

    /// A batch check under `limits`: nothing recorded for an editor, no holes allowed, no native
    /// extension and no axiom but the project file's, no cache.
    pub fn under(limits: antt_terms::store::Limits) -> CheckOptions {
        CheckOptions {
            record_info: false,
            implicits_shown: false,
            no_advice: false,
            for_a_report: false,
            folds: None,
            heads: None,
            parts_of_the_goal: Vec::new(),
            whole_types: None,
            types_within: None,
            computed_types: false,
            normal_form_of: None,
            limits,
            allow_holes: false,
            interfaces: Default::default(),
            natives: Default::default(),
            axioms: Default::default(),
            cache: None,
            cache_below: Vec::new(),
            passes: Vec::new(),
            carry: None,
            item_encoder: Default::default(),
            session_wanted: true,
            by_statement: true,
            keeps_records: |_, _| true,
            keeps_files: |_| true,
            shows_goals: |_, _| true,
            lists_tactics: |_| false,
            progress: None,
            places: None,
            kernel: None,
        }
    }

    /// [`CheckOptions::under`] the default limits on the thread whose budget `stack` is.
    pub fn on(stack: antt_terms::StackBudget) -> CheckOptions {
        let limits = antt_terms::store::Limits::on(stack);
        CheckOptions::under(limits)
    }

    /// Tells whoever listens ([`CheckOptions::progress`]).
    pub(super) fn tell(&self, event: Event<'_>) {
        if let Some(Progress(hears)) = &self.progress {
            hears(event);
        }
    }

    /// Tells whoever listens that the turns of these modules are over, in their order ([`Event::Done`]). `more`: how many are expected after them.
    pub(super) fn tell_of(&self, reports: &[ModuleReport], more: usize) {
        let to_come = (more..more + reports.len()).rev();
        // (with nobody to tell, no verdict is worked out)
        for (m, to_come) in (reports.iter().zip(to_come)).filter(|_| self.progress.is_some()) {
            self.tell(Event::Done {
                module: &m.name,
                library: m.library.as_deref(),
                origin: &m.origin,
                verdict: m.verdict(),
                to_come,
            });
        }
    }

    /// These options, with a listener from which `module`'s events are hidden, and `module` left out of `to_come`.
    pub(super) fn telling_nothing_of(&self, module: &str) -> CheckOptions {
        let module = module.to_string();
        let progress = self.progress.clone().map(|Progress(hears)| {
            Progress::to(move |mut event| {
                match &mut event {
                    Event::Begun { module: it } | Event::Done { module: it, .. }
                        if *it == module =>
                    {
                        return;
                    }
                    Event::Done { to_come, .. } => *to_come = to_come.saturating_sub(1),
                    Event::Begun { .. } | Event::StartsOver => {}
                }
                hears(event);
            })
        });
        CheckOptions {
            progress,
            ..self.clone()
        }
    }
}

/// Whom a check tells of its progress ([`CheckOptions::progress`]): a function of the caller's, which is handed each [`Event`] as it
/// happens. Every function of this crate that takes [`CheckOptions`] and comes to modules tells: [`check_modules`], [`check_library`],
/// [`check_project`] and their kin, [`print_modules`], and, of the modules that are imported, a check of one file and
/// [`entry::Entry::open`]. Of the file that a check of one file is of, nothing is told: the
/// call's answer is its report.
///
/// WHERE IT IS CALLED. On the thread that called the check, and so never twice at once, with however many jobs the check runs.
/// That thread waits until it returns. Modules that are being walked on other threads ([`CheckOptions::places`]) go on meanwhile.
///
/// WHAT IT CANNOT DO. It is handed shared references and gives nothing back. It is called while its thread checks no declaration, so
/// no step and no declaration's time is counted while it runs. It is in no key of the cache. So verdicts, reports, steps and
/// the cache's files are the same with it and without.
///
/// WHAT IS THE CALLER'S OWN AFFAIR. A panic in it is not caught: it unwinds out of the check, to the caller. The files that the
/// check had written to the cache by then are whole. What other threads have begun is waited for.
/// Nothing is promised of a call from inside it that opens a session of this crate's. It must be `Send` and `Sync` so that the
/// options stay so, and not because another thread calls it.
///
/// A CHECK THAT GIVES NO ANSWER. A check can end with no reports after it has told of modules: it unwinds (a limit that is met while no
/// declaration is being checked, a bug, the listener's own panic), or its second attempt is refused its session ([`SessionRefused`]). What was told
/// then stands for nothing.
#[derive(Clone)]
pub struct Progress(std::sync::Arc<dyn Fn(Event<'_>) + Send + Sync>);

impl Progress {
    /// `hears` is told.
    pub fn to(hears: impl Fn(Event<'_>) + Send + Sync + 'static) -> Progress {
        Progress(std::sync::Arc::new(hears))
    }
}

impl std::fmt::Debug for Progress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Progress")
    }
}

/// What a check tells while it runs ([`Progress`]). After the last [`Event::StartsOver`], all but `to_come` is final: it is what the check's answer says too.
///
/// A check takes the modules one after another, each after those that it imports: that is a module's TURN. In it the module is loaded
/// from its checked file, left unopened over that file, checked from source, or stopped, and at its end the module's report is made.
#[derive(Clone, Copy, Debug)]
pub enum Event<'r> {
    /// The declarations of `module` begin to be checked from source: each group is elaborated, or installed from the cache's records.
    /// [`Event::Done`] follows when the module's turn is over, which can be minutes later.
    ///
    /// It comes at most once for a module in an attempt, also where the module's turn begins again because its text names, by a path, a
    /// module that has not had its turn: it is told when that is settled. For a module that a plug-in fills it comes before the plug-in is
    /// asked to. It is told only of a module that is checked from source: not of one that is
    /// loaded from its checked file or left unopened, nor of one that is stopped before its names are read (its text does not parse,
    /// say). One that is visited and stops at a `use` line has begun.
    ///
    /// Where modules are walked side by side ([`CheckOptions::places`]), several can have begun at one time, ahead of their turns.
    Begun { module: &'r str },
    /// The turn of `module` is over. It comes once for each module in an attempt, a module after those that it imports: for the modules that the attempt visits as their turns
    /// end, which is the order of the reports in a check on one thread that does not go by the record of what was judged; and then, in the order of their reports, for the roots that stand as judged
    /// ([`crate::artifact::Validity::StandsAsJudged`]) or stopped, and that nothing visited reaches, which have no turn. The modules that are told (after [`Event::StartsOver`], if that comes) are those of [`LibraryChecked::modules`] and
    /// [`LibraryChecked::opened_for_nothing`] together; of [`Checked::modules`] and [`Checked::opened_for_nothing`]; or of
    /// [`entry::Finished::imported`] and [`entry::Finished::opened_for_nothing`]. So that a module was told is no sign that it bears on any verdict. A root that could not be loaded is told after all the others that were visited; and where no
    /// session can be had for the roots (the project's file names a native extension that the host has not), each root is told, as stopped.
    ///
    /// `module`, `library` and `origin` are the fields [`ModuleReport::name`], [`ModuleReport::library`] and [`ModuleReport::origin`] of its
    /// report, and `verdict` is [`ModuleReport::verdict`]: the module's on its own, whatever became of what it imports. (One exception: of a
    /// root that was not loaded, [`check_project`] fills the library in afterward, and here it is `None`.) If `origin` says that the
    /// module's checked file was written, the file is in the cache by now.
    Done {
        module: &'r str,
        library: Option<&'r str>,
        origin: &'r ModuleOrigin,
        verdict: Verdict,
        /// How many more modules the attempt expects to tell of. It is an estimate, which can rise or fall: a path in a text can lead to more, and a root that needs no look is counted only at the end.
        to_come: usize,
    },
    /// The check starts over ([`LibraryChecked::first_attempt`]): every module is told again. What was told before is
    /// of [`FirstAttempt::modules`]; a check of one file does not hand that back. It can come more than once in a call.
    StartsOver,
}

/// For this crate's tests of what the session does when antt's own invariant breaks: the named
/// declaration's elaboration panics at the named place. `check_with_fault` and
/// `check_file_with_fault` take one, and [`with_planted_fault`] gives one to the roads that take none; they and this
/// struct exist only in the crate's own test build: no flag, no environment variable.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    pub(crate) declaration: String,
    pub(crate) at: FaultAt,
}

/// What carries a test's `Fault` to the session: nothing at all outside the crate's test build.
#[derive(Clone)]
pub(crate) struct TestFault(#[cfg(test)] pub(super) Option<Fault>);

impl Default for TestFault {
    #[cfg(not(test))]
    fn default() -> TestFault {
        TestFault()
    }

    /// The fault that the test has planted on this thread, if it has ([`with_planted_fault`]).
    #[cfg(test)]
    fn default() -> TestFault {
        TestFault(PLANTED.with_borrow(Clone::clone))
    }
}

/// `run`, with `fault` given to every session that is begun on this thread meanwhile and is handed no fault of its own: so
/// also to those of the roads that take none, which are the editor's, the fillings', a host's entry and the built-ins.
#[cfg(test)]
pub(crate) fn with_planted_fault<R>(fault: Fault, run: impl FnOnce() -> R) -> R {
    struct Restore(Option<Fault>);
    impl Drop for Restore {
        fn drop(&mut self) {
            PLANTED.set(self.0.take());
        }
    }
    let _restore = Restore(PLANTED.replace(Some(fault)));
    FIRED.set(false);
    run()
}

/// The places in a declaration's elaboration where a test's `Fault` can be put.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaultAt {
    /// at the group's first look at a row
    Signature,
    /// where the group first puts an item
    Body,
    /// before the group's tree is made for the core
    Lowering,
    /// where a part of that name is read from its bytes
    Decoding,
    /// where what the run found is put into words
    Wording,
    /// after that, outside its task
    Worded,
    /// inside the core
    At(antt_tree::looks::Door),
    /// not a panic: a limit is met there
    ALimitAt(antt_tree::looks::Door, antt_values::Limit),
    /// where what the run found is told, and only if types are recorded for the editor
    Recording,
    /// where the row of a name `breaks` is looked at
    ALook,
    /// not a panic: the core says that its check of the terms that it filled in has broken
    Holding,
    /// as [`FaultAt::Body`], of a data declaration
    Data,
    /// as [`FaultAt::Body`], of a record declaration
    Record,
    /// in the small task that computes the normal form shown for one of the declaration's holes
    NormalForm,
    /// in the small task before it, which computes the hole's computed form
    ComputedForm,
    /// not a panic, and of the whole file, whatever declaration is named: no eliminator is shown as a call
    NoCallShown,
    /// not a panic by itself, and of every module, whatever declaration is named: the scope check that elaborates nothing forgets the last
    /// module that its names asked for, and the names that spell that module's whole path, so that it disagrees with the real one
    NamesAloneForget,
    /// not a panic, and of every module, whatever declaration is named: wherever a module has been fetched for a path of the text, the scope check that elaborates nothing forgets
    /// the last name that it read as a path, so that an edge comes and goes and the module's readings do not settle
    NamesAloneWavers,
    /// not a panic by itself, and of every module, whatever declaration is named: the scope check that elaborates nothing calls unused the
    /// very leaves of the header's `use` lines that it has used, so that it disagrees with the real one
    NamesAloneMiscall,
    /// not a panic by itself: the audit of the calls that are shown is handed each call of the declaration's normal forms with its first two
    /// arguments exchanged
    AWrongCallShown,
    /// not a panic by itself: the core stopped before it had told anything of its run
    Telling,
    /// the same, at a limit, and the core says so
    TellingAtALimit,
    /// as [`FaultAt::Signature`], of an `open` (named as the group is: its first opened name)
    Open,
    /// as [`FaultAt::Body`], and only in a trial run of the unfolding help
    Trial,
    /// as [`FaultAt::ALook`], and only the first time that it is come to under one [`with_planted_fault`]: so a run that follows goes through
    Once,
    /// not a panic: the kernel's verdict on this function's own definition, its auxiliaries
    /// admitted, is replaced by a refusal (of a `mutual` block: on the member named)
    Door,
    /// while the items of the group's record are loaded in place of elaborating it
    Install,
    /// not a panic: the install of the group's record, its items loaded, ends as if one of them
    /// had met a limit when it was checked again
    InstallLimit,
    /// not a panic: this group of the checked file, named by its first declared name, reaches the
    /// session's entry with a mention of a global moved past the session's rows, as a bug in the
    /// scope checker might leave it; the entry's own checks then refuse it
    SpoiledGroup,
    /// not a panic: the incremental key's walk over this group, named by its first declared name,
    /// answers that it ran out of stack
    KeyOutOfStack,
    /// not a panic: while this group is elaborated, the table row of the name `unread` is looked at
    /// and no read of it is recorded, as a bug in the elaborator might
    UnrecordedRead,
    /// not a panic: the lines that the report shows of this auxiliary definition are
    /// printed on a budget that leaves them 1 MiB of stack (the definition by its kernel name)
    AuxiliaryLines,
    /// not a panic: the record that is made of this group counts as not read back, as if the cache's writer and reader disagreed
    RecordNotReadBack,
    /// likewise the checked file that is made of a module, which is named in the declaration's place
    FileNotReadBack,
    /// likewise the file of records that is saved for a module, or for the file that is checked, which is named in the declaration's place
    PackNotReadBack,
    /// while a host's group is printed, after its admission ([`crate::print`])
    Printing,
}

/// The artifact cache a check reads and writes ([`CheckOptions::cache`]).
///
/// WHAT IT HOLDS IS TRUSTED (`crate::artifact`, TRUST; docs/packaging.md
/// §4.3a). The kernel items of a module loaded from a VALID artifact are admitted on the verdicts
/// that the artifact records, with no kernel check. Valid is docs/packaging.md §4.3a "Loading"'s
/// rule: digest intact, this build's kernel id, the current source's hash, and lines naming the content
/// hashes that this session holds for the modules looked at, or else export sets as recorded and every recorded
/// read of other modules unchanged. So are the items of a declaration group installed from the
/// record pack of a module ELABORATED this run: the checked file, or an import or project module
/// whose artifact was not valid. What a module elaborated from source ELABORATES is checked. The
/// session says what it took so: `Globals::trust_report`, [`ModuleOrigin::Artifact`],
/// [`DeclReport::reused`]. One session over a directory that is new and empty finds nothing there
/// to take.
#[derive(Clone, Debug)]
pub struct Cache {
    /// the directory (created on first write)
    pub dir: std::path::PathBuf,
    /// extra threads (0: none): when not 0, a module's record pack is saved on a thread of its own
    /// while the next module is checked ([`PackSaver`]), and texts are read ahead on this thread and up to seven more
    pub threads: usize,
}

impl Cache {
    /// The longest module name, in bytes, that is written out in a cached file's name. The file
    /// systems that we run on allow file names of at most 255 bytes, and the longest name made here
    /// is a record pack's temporary (`crate::atomic_write`): this many bytes, the 12 of
    /// `.decls.oantt`, and at most 48 more (`.tmp.`, a process id of at most 10 digits, a dot, a
    /// number of at most 32 hex digits).
    pub const LONGEST_NAME_SPELLED: usize = 128;

    /// Where the checked file of the module `name` lies: `<dir>/<library>.<module>.oantt`, or
    /// `<dir>/long/<digest>.oantt` ([`Cache::file_in`]). It goes by the module's name alone
    /// (crate::artifact, NAMES), so a check finds what another wrote wherever
    /// the two found the module's source.
    pub fn path_of(&self, name: &str) -> std::path::PathBuf {
        Self::file_in(self.dir.clone(), name, ".oantt")
    }

    /// Where a run without `--allow-holes` keeps its file of the module `name` while the file at [`Cache::path_of`] is one that only runs under the flag can take.
    pub(crate) fn second_place_of(&self, name: &str) -> std::path::PathBuf {
        Self::file_in(self.dir.join(WITHOUT_HOLES), name, ".oantt")
    }

    /// Where the record of what was judged lies (docs/packaging.md §4.3a): `<dir>/judged`. A host that gives each run a directory of its own carries this file in and
    /// out with the checked files. With the file gone, a check visits every module that it is asked for.
    pub fn judged_path(&self) -> std::path::PathBuf {
        self.dir.join(crate::judged::FILE)
    }

    /// Where the record of what runs under `--allow-holes` have judged lies: `<dir>/judged-with-holes`. It is to such runs what [`Cache::judged_path`] is to the
    /// others, and a host carries it in and out likewise. (Such a run also READS the other record, here and in each directory of [`CheckOptions::cache_below`]; and a run without the flag reads this one.)
    pub fn judged_with_holes_path(&self) -> std::path::PathBuf {
        self.dir.join(crate::judged::Of::WithHoles.file())
    }

    /// Where the record pack of the module `name` lies (`crate::records`):
    /// `<dir>/records/<library>.<module>.decls.oantt`, or `<dir>/records/long/<digest>.decls.oantt`.
    /// (In a folder of their own: beside the checked files, the pack of a module `X` would be the
    /// checked file of a module `X.decls`.)
    pub fn records_path_of(&self, name: &str) -> std::path::PathBuf {
        Self::file_in(self.dir.join("records"), name, ".decls.oantt")
    }

    /// `<folder>/<name><ending>`; for a name of over [`Cache::LONGEST_NAME_SPELLED`] bytes, or one that is no single file name,
    /// `<folder>/long/<the name's sha256, 64 hex digits><ending>`, so that no length of name makes a
    /// file name that the file system refuses. The two forms lie in two
    /// folders, and a module's name holds no `/`, so neither can be taken for the other. Whose file
    /// a found file is goes by the module and the library that it names inside, never by where it
    /// lies: a checked file and a pack that name another module are declined.
    pub(super) fn file_in(
        folder: std::path::PathBuf,
        name: &str,
        ending: &str,
    ) -> std::path::PathBuf {
        // (a name that a caller made up could lead out of the folder, as `/a` and `../a` do)
        let mut parts = std::path::Path::new(name).components();
        let one = matches!(parts.next(), Some(std::path::Component::Normal(it)) if it == name);
        if one && name.len() <= Self::LONGEST_NAME_SPELLED {
            return folder.join(format!("{name}{ending}"));
        }
        let digest = crate::artifact::sha256(name.as_bytes());
        let digest = digest.strip_prefix("sha256:").unwrap_or(&digest);
        folder.join("long").join(format!("{digest}{ending}"))
    }

    /// Every folder in which a cached file can lie, and so a temporary that an interrupted write left.
    pub fn folders(&self) -> [std::path::PathBuf; 8] {
        let (records, carried) = (self.dir.join("records"), self.dir.join(below::CARRIED));
        let second = self.dir.join(WITHOUT_HOLES);
        [
            self.dir.clone(),
            self.dir.join("long"),
            records.join("long"),
            records,
            carried.join("long"),
            carried,
            second.join("long"),
            second,
        ]
    }
}

/// The folder of [`Cache::second_place_of`].
const WITHOUT_HOLES: &str = "without-holes";

/// The module name that [`check_file`] and [`check_file_with`] give the text that they check.
pub const TEXT_MODULE: &str = "scratch.T";

/// A module's two hashes ([`SoFar::table_hash`]): of its `pub` rows, and of its whole table.
pub(super) type ViewHashes = [std::cell::OnceCell<String>; 2];

/// The name of the session's own library, if it has one.
pub(super) fn own_library<'r>(resolve: &'r Resolve<'_>) -> Option<&'r str> {
    let (project, root) = resolve.project()?;
    Some(&project.libraries[root?].name)
}

/// How many threads may work at once, and whether one is free ([`CheckOptions::places`]). [`Threads`] are those of the `antt` binary.
pub trait Places: Send + Sync {
    /// How many there are.
    fn jobs(&self) -> usize;

    /// For tests: the modules' jobs are done on the thread that checks, one by one, in an order that this number draws. And a walk's functions share no nodes.
    fn draws(&self) -> Option<u64> {
        None
    }

    /// Whether one has been free for a while, and memory is not short.
    fn one_is_idle(&self) -> bool;

    /// Whether [`Places::take`] has lately found none free, or memory is short.
    fn one_is_wanted(&self) -> bool;

    /// Whether there is memory for one more walk through a module beside `_walks` others.
    fn have_room_beside(&self, _walks: usize) -> bool {
        true
    }

    /// For how many of `most` more threads there is memory.
    fn room_for(&self, most: usize) -> usize {
        let room = |n: &usize| self.have_room_beside(*n);
        (1..=most).rev().find(room).unwrap_or(0)
    }

    /// Whether the bodies of a module for which all wait may go before other modules' jobs, though no place is idle.
    fn lend_to_bodies(&self) -> bool {
        false
    }

    /// Whether there is memory to read files before they are needed.
    fn have_room_to_fetch(&self) -> bool {
        true
    }

    /// The number of a place that was free and is now taken.
    fn take(&self) -> Option<usize>;

    fn give_back(&self, place: usize);

    /// How long a module's walk runs before it asks for help.
    fn alone_for(&self) -> std::time::Duration {
        std::time::Duration::from_millis(30)
    }
}

impl std::fmt::Debug for dyn Places {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} place(s)", self.jobs())
    }
}

/// [`Places`] that go by the clock and by the memory that is left.
pub struct Threads {
    /// of each place: since when it is free, or [`Threads::TAKEN`]
    free_since: Vec<AtomicU64>,
    /// when one was last wanted in vain
    wanted: AtomicU64,
    began: std::time::Instant,
    left: Box<dyn Fn() -> Option<u64> + Send + Sync>,
    /// when that was last asked, and what it said
    last_left: [AtomicU64; 2],
    /// when a job last stood idle for want of memory, and about how long jobs have done so in all
    held_back: [AtomicU64; 2],
    lend: bool,
}

impl Threads {
    const TAKEN: u64 = u64::MAX / 2;
    /// After this many milliseconds a free place counts as idle, a failed `take` is forgotten, and memory is looked at again.
    const A_WHILE: u64 = 20;
    /// How much memory one more walk, and one more helper, may come to hold in a long proof.
    const A_WALK: u64 = 256 << 20;
    const A_BODY: u64 = 1 << 30;

    /// Under a limit on address space or data there are no more `jobs` than have room for their stacks ([`antt_text::Pool::new`]). `left`: how many bytes the process may still take, if that is known (`antt_meter::left`).
    pub fn new(jobs: usize, left: impl Fn() -> Option<u64> + Send + Sync + 'static) -> Threads {
        let jobs = antt_text::Pool::new(jobs).helpers().max(1);
        Threads {
            free_since: (0..jobs).map(|_| AtomicU64::new(0)).collect(),
            wanted: AtomicU64::new(0),
            began: std::time::Instant::now(),
            left: Box::new(left),
            last_left: Default::default(),
            held_back: Default::default(),
            lend: false,
        }
    }

    /// [`Places::lend_to_bodies`], while memory is left for it. A check then ends sooner, and may hold more at its peak.
    pub fn lending(self) -> Threads {
        Threads { lend: true, ..self }
    }

    /// Milliseconds since they were made, and a while more.
    fn now(&self) -> u64 {
        self.began.elapsed().as_millis() as u64 + Threads::A_WHILE
    }

    fn left(&self) -> u64 {
        let ([when, left], now) = (&self.last_left, self.now());
        let then = when.load(SeqCst);
        // (one thread asks, and the others go by the last answer; until there is a first answer, every thread asks)
        if then + Threads::A_WHILE <= now
            && (then == 0 || when.compare_exchange(then, now, SeqCst, SeqCst).is_ok())
        {
            left.store((self.left)().unwrap_or(u64::MAX), SeqCst);
            when.fetch_max(now, SeqCst);
        }
        left.load(SeqCst)
    }

    /// A job stands idle for want of memory. After some five seconds of that it is said, once.
    fn a_job_is_held_back(&self) {
        let ([last, in_all], now) = (&self.held_back, self.now());
        let more = now.saturating_sub(last.swap(now, SeqCst)).min(1000);
        let before = in_all.fetch_add(more, SeqCst);
        if before < 5000 && before + more >= 5000 {
            crate::report::say(format_args!(
                "antt: memory is short, so some of the {} jobs wait at times: {} MiB are left to take. Under `ulimit -v` or `ulimit -d` each job's stack counts as 1 GiB",
                self.jobs(),
                self.left() >> 20
            ));
        }
    }
}

impl Places for Threads {
    fn jobs(&self) -> usize {
        self.free_since.len()
    }

    fn one_is_idle(&self) -> bool {
        let now = self.now();
        let idle = |it: &AtomicU64| it.load(SeqCst) + Threads::A_WHILE <= now;
        self.free_since.iter().any(idle) && !self.one_is_wanted()
    }

    fn one_is_wanted(&self) -> bool {
        let short = self.left() < Threads::A_BODY;
        if short {
            self.a_job_is_held_back();
        }
        short || self.now() < self.wanted.load(SeqCst) + Threads::A_WHILE
    }

    /// (Those that run are counted as if they had not grown yet.)
    fn have_room_beside(&self, walks: usize) -> bool {
        let room = self.left() / (walks as u64 + 1) >= Threads::A_WALK;
        if !room && walks < self.jobs() {
            self.a_job_is_held_back();
        }
        room
    }

    fn room_for(&self, most: usize) -> usize {
        let walks = (self.left() / Threads::A_WALK).saturating_sub(1);
        walks.min(most as u64) as usize
    }

    fn lend_to_bodies(&self) -> bool {
        // (each thread may have a body in hand)
        self.lend && self.jobs() >= 4 && self.left() / (self.jobs() as u64 + 1) >= Threads::A_BODY
    }

    fn have_room_to_fetch(&self) -> bool {
        self.left() >= Threads::A_WALK
    }

    fn take(&self) -> Option<usize> {
        let if_free = |now: u64| (now < Threads::TAKEN).then_some(Threads::TAKEN);
        let free = |it: &AtomicU64| it.try_update(SeqCst, SeqCst, if_free).is_ok();
        let place = self.free_since.iter().position(free);
        if place.is_none() {
            self.wanted.store(self.now(), SeqCst);
        }
        place
    }

    fn give_back(&self, place: usize) {
        self.free_since[place].store(self.now(), SeqCst);
    }
}

/// What elaborating the module `k` weighs in [`to_come::ToCome`], if it is `stale`: a constant, its text's length, and what its plug-in says
/// ([`crate::plugin::BuiltModule::work`]), cut down so that no chain's sum overflows.
pub(super) fn work_of(graph: &DepGraph, stale: &[bool], k: usize) -> Option<usize> {
    let text = &graph.mods[k].text;
    let built = (text.plugin.as_ref()).and_then(|it| it.built.as_deref());
    let said = built.map_or(0, |it| it.work.min(u32::MAX as usize));
    stale[k].then(|| 2000 + text.src.len() + said)
}

impl<'c> Road<'c> {
    pub(super) fn named(self) -> Option<&'c str> {
        match self {
            Road::Named(module, _) => Some(module),
            _ => None,
        }
    }

    /// Whether the check loads all that it can.
    pub(super) fn opens_all(self, opts: &CheckOptions) -> bool {
        let by_need = matches!(self, Road::Named(..) | Road::Printing { .. });
        opts.session_wanted || opts.record_info && !by_need
    }

    /// (An editor's session, and one that gathers or prints, goes on one thread.)
    pub(super) fn places(self, opts: &CheckOptions) -> Option<std::sync::Arc<dyn Places>> {
        let side_by_side = matches!(self, Road::Alone | Road::Named(..)) && !opts.record_info;
        #[cfg(test)]
        if let Some(drawn) = walks::drawn_for_all_tests().filter(|_| side_by_side) {
            return Some(drawn);
        }
        (opts.places.clone()).filter(|it| side_by_side && it.jobs() > 1)
    }

    /// The same for work that only reads files ahead. An editor's session over a cache has that one's threads for it, and so has one that prints for a name.
    pub(super) fn places_to_read(self, opts: &CheckOptions) -> Option<std::sync::Arc<dyn Places>> {
        let alone = matches!(self, Road::Named(_, it) if opts.record_info || it.wanted.is_some());
        let editors = (opts.cache.as_ref()).filter(|_| alone);
        let jobs = editors.map(|it| it.threads + 1).filter(|&jobs| jobs > 1);
        (self.places(opts)).or_else(|| Some(std::sync::Arc::new(Threads::new(jobs?, || None)) as _))
    }

    /// How many threads the check may use beside its own.
    pub(super) fn helpers(self, opts: &CheckOptions) -> usize {
        self.places_to_read(opts).map_or(0, |it| it.jobs() - 1)
    }
}

/// Threads that are joined when this is dropped, which raises a helper's panic unless this thread unwinds. A handle that is dropped detaches its thread, which is avoided here.
#[derive(Default)]
pub(crate) struct Helpers<'s>(pub Vec<std::thread::ScopedJoinHandle<'s, ()>>);

impl Drop for Helpers<'_> {
    fn drop(&mut self) {
        let ended = Vec::from_iter(self.0.drain(..).map(|it| it.join()));
        if let Some(Err(panic)) = ended.into_iter().find(Result::is_err)
            && !std::thread::panicking()
        {
            std::panic::resume_unwind(panic);
        }
    }
}

/// `work` of each of `all`, in their order, on this thread and on some of `helpers` more, which have ended when it returns. (At most 8 threads, with 8 things each at least: the work is short.)
pub(super) fn side_by_side<A: Send, B: Send>(
    helpers: usize,
    all: Vec<A>,
    work: impl Fn(A) -> B + Sync,
) -> Vec<B> {
    let each = all.len().div_ceil(helpers.min(7) + 1).max(8);
    let mut all = all.into_iter().peekable();
    let mut shares = Vec::new();
    while all.peek().is_some() {
        shares.push(std::sync::Mutex::new(Vec::from_iter(
            all.by_ref().take(each),
        )));
    }
    let work = |share: &std::sync::Mutex<Vec<A>>| -> Vec<B> {
        let share = std::mem::take(&mut *share.lock().expect("held only here"));
        share.into_iter().map(&work).collect()
    };
    std::thread::scope(|s| {
        let thread = || std::thread::Builder::new().stack_size(antt_terms::STACK_BYTES);
        let begun: Vec<_> = (shares.iter().enumerate())
            .map(|(n, share)| (n > 0).then(|| thread().spawn_scoped(s, || work(share)).ok()))
            .collect();
        // (the first share is this thread's, and so is one for which no thread can be had)
        (shares.iter().zip(begun))
            .flat_map(|(share, begun)| match begun.flatten() {
                Some(thread) => (thread.join()).unwrap_or_else(|it| std::panic::resume_unwind(it)),
                None => work(share),
            })
            .collect()
    })
}

#[cfg(test)]
mod cache_file_tests {
    use super::Cache;
    use std::path::{Path, PathBuf};

    /// The module's name may be a caller's own word: the cached file lies under the cache's folder whatever it says.
    #[test]
    fn no_module_name_leads_out_of_the_cache() {
        let folder = PathBuf::from("cache");
        for name in ["/etc/passwd", "../up", "a/../../up", "..", ".", "a/", ""] {
            let at = Cache::file_in(folder.clone(), name, ".oantt");
            assert_eq!(at.parent(), Some(folder.join("long").as_path()), "{name}");
        }
        for name in ["l.M", "Prim", "a b.c", "..x"] {
            let at = Cache::file_in(folder.clone(), name, ".oantt");
            assert_eq!(at.parent(), Some(Path::new("cache")), "{name}");
        }
    }
}
