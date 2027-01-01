// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The import graph.

use super::*;

/// That no `use` line of a module can bring a definition in from the module that declares it ([`DepGraph::no_use_line_brings`]).
struct NoUseLine {
    /// that, and why: a sentence but for its full stop
    why: String,
    /// the module that declares the definition
    module: String,
    /// the name that it was declared by
    declared: String,
    /// the definition, if its row there is `pub`, so that it is the module alone that is out of reach: then another module
    /// can pass it on
    public: Option<crate::ast::GlobalId>,
}

impl Way {
    fn place(&self, name: &str) -> Option<usize> {
        self.places.get(name).copied()
    }

    fn push(&mut self, name: &str) {
        self.places.insert(name.to_string(), self.names.len());
        self.names.push(name.to_string());
    }

    fn pop(&mut self) {
        if let Some(name) = self.names.pop() {
            self.places.remove(&name);
        }
    }
}

/// The first words of a [`WhyNot::Cycle`] ([`DepGraph::take_in_order`], [`DepGraph::visit_named`]).
pub(crate) const A_CYCLE: &str = "import cycle: ";

/// What a report gives as the reason where a checked file's paths were set aside ([`DepGraph::settle_the_mentions`]) and the module was then made from its text.
const ON_A_CYCLE: &str = "a module path that the checked file lists would have closed an import cycle, so the module was checked from its text";

/// A module that a text's dotted name begins with ([`DepGraph::mentioned_in`]), on its way to being an edge.
pub(super) struct Mention<T> {
    /// the module that the name stands in; `None`: the entry
    from: Option<usize>,
    /// the module that it names
    written: Link,
    /// where the first such name stands
    at: Span,
    /// `Err`: why the module may not be named from there, or could not be loaded. `Ok`: nothing yet, or the module once it is loaded
    to: Result<T, WhyNot>,
}

impl DepGraph {
    /// [`LibraryChecked::cached_with_natives`] among `modules`. `standing`: those that the record of what was judged says so of.
    pub(super) fn cached_with_natives(
        &self,
        modules: &[ModuleReport],
        standing: &crate::hash::TextSet<String>,
    ) -> Vec<String> {
        // (of a module that was taken from the cache, the file that the graph read is the file that was taken)
        let names_an_extension = |m: &&ModuleReport| {
            let of_it = self.index.get(&m.name).map(|&k| &self.mods[k]);
            let file = of_it.and_then(|it| it.artifact.as_ref());
            m.origin.taken_from_its_file().is_some()
                && (file.is_some_and(|file| file.head().natives().is_some_and(|n| !n.is_empty()))
                    || of_it.is_some_and(|it| !it.natives_beneath.is_empty())
                    || standing.contains(&m.name))
        };
        (modules.iter().filter(names_an_extension))
            .map(|m| m.name.clone())
            .collect()
    }

    pub(super) fn asks_anew_what_is_passed_on(
        &mut self,
        resolve: &mut Resolve<'_>,
        opts: &CheckOptions,
    ) {
        let texts = resolve.kept().map(|kept| kept.lent());
        let project = (resolve.project()).map(|(project, _)| (project, resolve.plugins()));
        self.passes = crate::passes::Tables::new(&opts.passes, project)
            .over(texts.unwrap_or_default())
            .into();
    }

    /// The module `k`, which nothing imports, is visited again, for the text `src` that `resolve` gives now. `false`: that has other `mod` lines, or cannot be visited.
    pub(super) fn takes_another_text(
        &mut self,
        k: usize,
        src: std::sync::Arc<str>,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) -> bool {
        let text = ModuleText {
            src,
            ..self.mods[k].text.clone()
        };
        let name = &*text.name;
        if let (Some(kept), Some(path)) = (resolve.kept(), &text.path) {
            kept.forget_the_text(name);
            kept.keep_text(name, path, &text.src);
        }
        let look = tree::Look::of(&text, self.budget, resolve);
        let was = self.mods[k].facts.header.clone();
        match look.ok().and_then(|it| it.header.ok()) {
            Some(now) if now == was => {}
            Some(now) if now.mods == was.mods => self.tree.keep_no_rows(),
            _ => return false,
        }
        self.nodes.forget(name);
        self.stopped_by_its_text.remove(&k);
        self.over_a_part.get_mut().remove(&k);
        self.dropped.extend(Vec::from_iter(self.imports(k)));
        let mut index = std::mem::take(&mut self.index);
        index.remove(name);
        self.again = Some(k);
        let visited = self.visit_named(name, &mut index, &mut Way::default(), resolve, cache);
        (self.index, self.again) = (index, None);
        self.settle_the_mentions_late(self.admitted_upto, resolve, cache);
        self.put_in_order();
        visited.is_ok()
    }

    /// By module: its place in the order of a graph that has the root `k` alone.
    pub(super) fn places_below(&self, k: usize) -> Vec<usize> {
        let mut places = vec![usize::MAX; self.mods.len()];
        let order = self.dependencies_first([k], 0).0.into_iter().enumerate();
        order.for_each(|(at, j)| places[j] = at);
        places
    }

    /// Frees what nothing reads after the checking loop and [`standing::Front::close`]. [`DepGraph::imports`] still answers: each module's imports move to `looked_at`.
    pub(super) fn the_loop_is_over(&mut self) {
        self.outside.take();
        self.sets_to_come.take();
        self.reach_pieces.take();
        self.shown.take();
        self.heads_written.take();
        self.sums.take();
        self.export_hash = Default::default();
        (self.views, self.links, self.passes, self.by_number) = Default::default();
        self.stated = Default::default();
        self.tree.keep_the_lines_alone();
        let no_facts = SourceFacts::default();
        for k in 0..self.mods.len() {
            let mut imports = self.imports(k).collect();
            crate::hash::fit(&mut imports);
            let m = &mut self.mods[k];
            (m.edges, m.written, m.looked_at) = (Vec::new(), 0, imports);
            (m.idle, m.heads, m.source_hash, m.cached_at) = Default::default();
            m.facts = no_facts.clone();
        }
    }
}

/// What the visits found for the imports that plug-ins state. The keys are addresses, so what they point to is held: names and lists here, links in [`DepGraph::links`].
/// To be emptied whenever those links or the tree's `reached` are.
#[derive(Default)]
pub(super) struct OfStatedImports {
    links: Map<usize, (std::sync::Arc<str>, Link)>,
    /// each list that [`Modules::may_begin_with`] gave: its address stands for a library
    libraries: Map<usize, std::sync::Arc<[String]>>,
    /// by library and link: the module it led to, and the length of the name of the module to which that is private (0: none)
    led: Map<(usize, usize), (usize, usize)>,
}

impl ByName {
    pub(super) fn new() -> ByName {
        ByName::default()
    }

    fn remove(&mut self, name: &str) {
        self.sorted.remove(name);
        self.hashed.remove(name);
    }

    fn insert(&mut self, name: String, k: usize) {
        self.sorted.insert(name.clone(), k);
        self.hashed.insert(name, k);
    }
}

impl std::ops::Deref for ByName {
    type Target = crate::hash::TextMap<String, usize>;
    fn deref(&self) -> &Self::Target {
        &self.hashed
    }
}

/// For each module whose list was removed from [`DepGraph::shown`]: the answers of [`crate::artifact::Shown::a_row_for_a_module`] for the view from outside and for the whole table.
#[derive(Default)]
pub(super) struct ListsGone(Map<usize, [bool; 2]>);

impl ListsGone {
    pub(super) fn a_row_for_a_module(&self, k: usize, seen: crate::artifact::Seen) -> Option<bool> {
        Some(self.0.get(&k)?[usize::from(seen == crate::artifact::Seen::Whole)])
    }
}

/// A list of fewer bytes is not worth a second read. (In this crate's tests every list counts as long, so that they all take that road.)
const A_LONG_LIST: usize = if cfg!(test) { 1 } else { 8 << 10 };

impl Told {
    pub(super) fn a_whole_load(&self, items: usize, nodes: usize) {
        let (m, i, n) = self.whole.get();
        self.whole.set((m + 1, i + items, n + nodes));
    }
}

impl TimeSpent {
    pub(super) fn new() -> TimeSpent {
        TimeSpent {
            since: std::time::Instant::now(),
            on: SpentOn::Choosing,
            all: Default::default(),
        }
    }

    pub(super) fn now_on(&mut self, next: SpentOn) {
        let now = std::time::Instant::now();
        self.all[self.on as usize].0 += now - self.since;
        self.all[next as usize].1 += 1;
        (self.since, self.on) = (now, next);
    }

    pub(super) fn said(mut self) -> String {
        self.now_on(SpentOn::Choosing);
        let of = |on: SpentOn| {
            let (time, times) = self.all[on as usize];
            format!("{:.1} s ({times})", time.as_secs_f64())
        };
        format!(
            "choosing what is next {}, waiting for threads {}, judging and loading files {}, beginning modules {}, closing them {}, their files' lines {}, filing and reporting {}",
            of(SpentOn::Choosing),
            of(SpentOn::Waiting),
            of(SpentOn::Judging),
            of(SpentOn::Beginning),
            of(SpentOn::Closing),
            of(SpentOn::Lines),
            of(SpentOn::Filing),
        )
    }
}

impl ByNeedTold {
    pub(super) fn of(loader: &crate::by_need::Loader) -> ByNeedTold {
        ByNeedTold {
            opened: loader.opened(),
            held: loader.held,
            entered: (loader.brought, loader.nodes),
            at_openings: loader.at_openings,
            bodies: (loader.bodies_withheld(), loader.given),
        }
    }
}

pub(super) type Waits = (usize, std::sync::Arc<crate::scope::SetToCome>);

/// A module's cached file as the graph holds it.
pub(crate) enum CachedFile {
    /// Its head alone, bytes and parsed. A graph that may leave modules unopened reads no more of a file until more is
    /// wanted ([`DepGraph::read_whole`]), which is at its module's own turn. And a file whose module has been left unopened or
    /// loaded from it is cut down to this, or to the last line of the bytes ([`DepGraph::let_go_of_the_rest`]); so is a file below until then ([`DepGraph::let_go_till_its_turn`]).
    Head(Vec<u8>, Box<crate::artifact::HeadAlone>),
    /// the whole file, and its header parsed
    Whole(Vec<u8>, Box<crate::artifact::Header>),
    /// a part, which the graph shares with its tree
    Part(tree::Part),
}

impl CachedFile {
    /// The file's bytes, as far as they are held.
    pub(super) fn bytes(&self) -> &[u8] {
        match self {
            CachedFile::Head(bytes, _) | CachedFile::Whole(bytes, _) => bytes,
            CachedFile::Part(part) => &part.0,
        }
    }

    /// The file at `place`, or its head alone; or why there is no usable artifact there. `Err(Err(_))`: it could
    /// not be read.
    pub(crate) fn read(
        place: &ReadFrom,
        head_alone: bool,
        allow_holes: bool,
    ) -> Result<CachedFile, Result<String, std::io::Error>> {
        let bytes = match head_alone {
            true => place.head(),
            false => place.bytes(),
        };
        let bytes = bytes.map_err(Err)?;
        if !allow_holes && crate::artifact::Header::states_holes(&bytes) {
            return Err(Ok(crate::artifact::HOLED_FILE.to_string()));
        }
        match head_alone {
            true => crate::artifact::HeadAlone::parse(&bytes)
                .map(|h| CachedFile::Head(bytes, Box::new(h))),
            false => crate::artifact::Header::parse(&bytes)
                .map(|h| CachedFile::Whole(bytes, Box::new(h))),
        }
        .map_err(Ok)
    }

    pub(crate) fn head(&self) -> crate::artifact::Head<'_> {
        match self {
            CachedFile::Head(_, alone) => alone.head(),
            CachedFile::Whole(_, header) => header.head(),
            CachedFile::Part(part) => part.1.head(),
        }
    }

    /// Whether it is of this build, and of the text with this hash.
    pub(super) fn is_of(&self, source: &str) -> bool {
        let head = self.head();
        head.kernel() == crate::artifact::kernel_id() && head.source() == source
    }

    /// The whole file and its header, if the graph holds them. A part may lack its clusters ([`Self::to_load`]).
    pub(crate) fn whole(&self) -> Option<(&[u8], &crate::artifact::Header)> {
        match self {
            CachedFile::Head(..) => None,
            CachedFile::Whole(bytes, header) => Some((bytes, header)),
            CachedFile::Part(part) => Some((&part.0, &part.1)),
        }
    }

    /// [`Self::whole`], with the clusters of a part that were left in its archive.
    pub(super) fn to_load(&self) -> Result<(&[u8], &crate::artifact::Header), String> {
        if let CachedFile::Part(part) = self
            && let Some(afar) = &part.0.2
        {
            return afar.whole(&part.1.content).map(|it| (&it.0[..], &it.1));
        }
        Ok(self.whole().expect("not left unopened, so read whole"))
    }

    /// The checksum's verdict on what is held: the head's on a head, the file's on a file. `None` for a source-only
    /// marker, which has neither. To be asked when the file has just been read.
    pub(super) fn intact(&self) -> Option<Result<(), String>> {
        match self {
            _ if self.head().source_only() => None,
            CachedFile::Head(bytes, alone) => Some(alone.head().head_intact(bytes)),
            CachedFile::Whole(bytes, header) => Some(header.intact(bytes)),
            CachedFile::Part(part) => Some(part.1.intact(&part.0)),
        }
    }

    /// The file at `place` whole, which must begin with the head that is held: `Err` if it cannot be read, begins with
    /// another head, or does not parse.
    pub(crate) fn rest_read(
        &self,
        place: &ReadFrom,
    ) -> Result<(Vec<u8>, crate::artifact::Header), String> {
        let CachedFile::Head(head, alone) = self else {
            unreachable!("asked of a head alone")
        };
        let bytes = (place.bytes()).map_err(|e| format!("it can no longer be read: {e}"))?;
        if !alone.begins(head, &bytes) {
            return Err("it was written anew since this run read its head".into());
        }
        crate::artifact::Header::parse(&bytes).map(|header| (bytes, header))
    }

    /// [`CachedFile::rest_read`] for whoever gives the head up for the whole: what was parsed of the head is kept, and its lines are not parsed again.
    fn with_the_rest(self, place: &ReadFrom) -> Result<CachedFile, String> {
        let CachedFile::Head(head, alone) = self else {
            unreachable!("asked of a head alone")
        };
        let bytes = (place.bytes()).map_err(|e| format!("it can no longer be read: {e}"))?;
        if !alone.begins(&head, &bytes) {
            return Err("it was written anew since this run read its head".into());
        }
        let header = alone.with_the_rest(&bytes)?;
        Ok(CachedFile::Whole(bytes, Box::new(header)))
    }
}

/// A line or a path of a module's, where it stands, and the module to which it leads. (A large check holds millions, so the reason is boxed.)
pub(super) type Edge = (Link, Span, Result<usize, Box<WhyNot>>);

/// One module's artifact as [`fetched::ForVisits`] found it: exactly what [`DepGraph::visit`]
/// would have read, parsed and digested itself.
pub(super) struct ReadAhead {
    /// where it was met, or looked for in vain ([`below::read_first`])
    pub at: ReadFrom,
    /// the file, or why the cache holds no usable artifact
    pub artifact: Result<CachedFile, String>,
    /// the digest's verdict on the bytes (`None` for a source-only marker or no artifact)
    pub intact: Option<Result<(), String>>,
    /// [`DepModule::hashes_stated`], if it will be asked
    pub hashes_stated: Option<bool>,
}

/// [`DepModule::artifact_unusable`] where no file could be read.
pub(super) const NO_ARTIFACT: &str = "no artifact";
/// The same, where the file that was read is a part ([`crate::carried`]).
const A_PART_LIES_THERE: &str =
    "a part of the module lies where the module's own checked file belongs";

impl DepModule {
    /// Notes that `stopped` stopped this module, and gives what stands for the module from now on: what its importers are
    /// told ([`not_importable`]).
    pub(super) fn stopped_by<T>(&self, stopped: &ElabError) -> Result<T, WhyNot> {
        self.stopped_for.set(NotTheTexts::of(stopped));
        Err(not_importable(&self.text.name, stopped, None))
    }

    /// [`DepModule::stopped_by`] where `stopped` says in words that an import cannot be had. `below`: of that import, if its own check had stopped.
    pub(super) fn stopped_for_want_of<T>(
        &self,
        stopped: &ElabError,
        below: Option<StoppedBelow>,
    ) -> Result<T, WhyNot> {
        self.stopped_for.set(NotTheTexts::of(stopped));
        Err(not_importable(&self.text.name, stopped, below))
    }

    /// Its cached file; of a module that is not read, the head, which is read now.
    pub(super) fn file(&self) -> Option<&CachedFile> {
        match &self.unread {
            Some(unread) => unread.file(&self.text.name),
            None => self.artifact.as_ref(),
        }
    }

    /// What the file that this run wrote, or else its cached file, shows its readers, if its content hash is `content`. (Where the graph does not hold the file whole, the list is read from what lies at its place.)
    pub(super) fn shown_by_file(&self, content: &str) -> Option<crate::artifact::Shown> {
        if let Some(at) = self.written_at.get() {
            return at.shown(content);
        }
        let held = self.artifact.as_ref().and_then(CachedFile::whole);
        if let (None, Some(at)) = (held, &self.cached_at) {
            return at.shown(content);
        }
        let (bytes, header) = self.file()?.whole()?;
        (header.shown(bytes).ok()).filter(|_| header.content == content)
    }

    pub(super) fn fetched<T>(
        &self,
        what: impl FnOnce(&mut fetched::WithTheFile) -> Option<T>,
    ) -> Option<T> {
        what(self.for_its_turn.borrow_mut().as_mut()?)
    }

    /// The `n`th of the steps from this module to those that the order puts before it. The inner `None`: the edge failed, or is taken later; the outer: there are no more.
    pub(super) fn comes_after(&self, n: usize) -> Option<Option<usize>> {
        let not_late = |d: &usize| n < self.written || !self.came_late.contains(d);
        match self.edges.get(n) {
            Some((_, _, to)) => Some(to.as_ref().ok().copied().filter(not_late)),
            None => (self.looked_at.iter().chain(&self.came_late))
                .nth(n - self.edges.len())
                .map(|&d| Some(d)),
        }
    }

    /// It stays after what the paths that were read ahead lead to, whichever of those edges go.
    pub(super) fn keeps_its_place(&mut self) {
        let paths = self.edges[self.written..].iter();
        let paths = paths.filter_map(|(_, _, to)| to.as_ref().ok().copied());
        let early = Vec::from_iter(paths.filter(|d| !self.came_late.contains(d)));
        self.came_late.splice(..0, early);
    }

    pub(super) fn lacks_its_text(&self) -> bool {
        self.unread.as_ref().is_some_and(|it| it.filled)
    }

    fn view_opened(&self, tree: &tree::Tree) -> crate::artifact::Seen {
        match tree.has_no_child(&self.text.name) {
            true => crate::artifact::Seen::FromOutside,
            false => crate::artifact::Seen::Whole,
        }
    }

    /// Which view of its table is opened, if the module can be opened late ([`DepGraph::to_open_late`]). `a_row_for_a_module`: whether that view has a row for a module whose table the loader cannot have; `None` if
    /// the list of what its file shows cannot be read.
    pub(super) fn may_wait(
        &self,
        tree: &tree::Tree,
        a_row_for_a_module: impl FnOnce(crate::artifact::Seen) -> Option<bool>,
    ) -> Option<crate::artifact::Seen> {
        let seen = self.view_opened(tree);
        let may = (self.text.plugin.as_ref())
            .is_none_or(|said| said.built.is_some() || said.syntax.is_empty());
        (may && !a_row_for_a_module(seen)?).then_some(seen)
    }

    /// For the checked file: the links of [`SourceFacts::imports_written`] to modules that could be `had`, or that a path led to and that could not.
    pub(super) fn links_written(&self, had: bool) -> Vec<String> {
        let failed = self.edges[self.written..].iter().filter(|it| it.2.is_err());
        let failed = Vec::from_iter(failed.map(|it| &it.0));
        let links = self.facts.imports_written.iter().map(|(link, _)| link);
        (links
            .filter(|it| failed.contains(it) != had)
            .map(Link::to_string))
        .collect()
    }

    pub(super) fn has_tactics(&self) -> bool {
        (self.text.plugin.as_ref()).is_some_and(|said| !said.tactics.is_empty())
    }

    /// Whether a file for it was read from the cache directory, even one that does not parse.
    pub(super) fn artifact_found(&self) -> bool {
        self.artifact.is_some()
            || (self.artifact_unusable.as_deref()).is_some_and(|why| why != NO_ARTIFACT)
    }

    pub(super) fn has_no_file_to_judge(&self) -> bool {
        self.unread.is_none() && (self.artifact.as_ref()).is_none_or(|it| it.head().source_only())
    }

    /// Whether its cached file states a declaration that was refused, whose words are not kept: such a file serves the module's readers alone, and the module is made from source at its turn
    /// ([`crate::artifact::Stated::refused`]).
    pub(super) fn file_states_a_refusal(&self) -> bool {
        self.kept.is_none()
            && (self.artifact.as_ref()).is_some_and(|file| !file.head().refused().is_empty())
    }

    fn has_a_path_that_failed_as_a_cycle(&self) -> bool {
        (self.edges[self.written..].iter())
            .filter_map(|(_, _, to)| to.as_ref().err())
            .any(|why| matches!(**why, WhyNot::Cycle { .. }))
    }

    /// What the file states that this run writes for it. A check that writes an interface hands on parts and no cached files, so there a file says `alone` only if the module's own check met the budget: an inherited mark would outlast its cause.
    pub(super) fn filed_under(&self, opts: &CheckOptions) -> crate::artifact::MadeUnder {
        let mut it = self.made_under(opts);
        it.bytes_alone &= self.met_the_budget.get() || !opts.writes_an_interface();
        it
    }

    /// What its part states.
    pub(super) fn made_under(&self, opts: &CheckOptions) -> crate::artifact::MadeUnder {
        crate::artifact::MadeUnder {
            bytes_alone: self.bytes_alone.get(),
            ..crate::artifact::made_under(&opts.limits)
        }
    }

    /// Whether its cached file is passed over at this turn with no look at its reads.
    pub(super) fn file_is_not_judged(&self) -> bool {
        self.file_states_a_refusal()
            || self.paths_set_aside().is_some()
            || self.file_is_of_another_text()
    }

    /// Whether its cached file was written for another text of the module, or by another build. [`crate::artifact::Header::valid_for`] refuses such a file without looking at any other module's file.
    pub(super) fn file_is_of_another_text(&self) -> bool {
        !self.is_part() && (self.artifact.iter()).any(|file| !file.is_of(&self.source_hash))
    }

    /// Why the paths of its checked file were set aside, if they were.
    pub(super) fn paths_set_aside(&self) -> Option<&str> {
        match &self.facts.paths_from {
            PathsFrom::Nobody(why) => Some(why),
            _ => None,
        }
    }

    /// Whether its cached file was read in a directory below the cache.
    pub(super) fn lies_below(&self) -> bool {
        self.artifact_found() && self.cached_at.as_ref().is_some_and(ReadFrom::lies_below)
    }

    /// Where in the cache's own directory this run writes its file or a marker.
    pub(super) fn place(&self, cache: &Cache) -> std::path::PathBuf {
        match self.at_its_second_place.get() {
            true => cache.second_place_of(&self.text.name),
            false => cache.path_of(&self.text.name),
        }
    }

    /// [`ModuleReport::checked_file_at`].
    pub(super) fn found_at(&self) -> Option<std::path::PathBuf> {
        (self.cached_at.as_ref().filter(|_| self.artifact_found())).map(ReadFrom::told)
    }

    /// Whether all that the session has of it is a part ([`crate::carried`]): some of its items and rows, and no text.
    pub(super) fn is_part(&self) -> bool {
        (self.unread.as_ref()).is_some_and(|it| it.at.is_none())
            || (self.artifact.as_ref()).is_some_and(|file| file.head().part().is_some())
    }

    /// Whether its plug-in fills it with groups ([`crate::plugin::PluginModule::built`]).
    pub(super) fn is_built(&self) -> bool {
        self.text.is_built()
    }
}

/// What the import graph needs of a module's source: what its header says ([`tree::Header`]), and, worked out from
/// that and the tree when the graph is built, the modules that its `use` paths begin with. Both are read off the
/// text and the tree in every run, so no run believes the cache about the project's structure: not which modules
/// there are, nor who may name them.
#[derive(Clone, Debug, Default)]
pub(super) struct SourceFacts {
    pub(super) header: std::sync::Arc<tree::Header>,
    /// the modules that the header's paths begin with, as written and in source order, each once, the built-in
    /// modules left out ([`DepGraph::begun_with`]); then the modules that `paths` leads to, in the order of those names. (Also recorded in the
    /// module's checked artifact, `--@ imports-written` and `--@ not-had`. There
    /// [`DepGraph::lost_mention`] reads them to know where the names led.)
    pub(super) imports_written: Vec<(Link, Span)>,
    /// the same with the built-in modules among them, each with whether its `mod` line is marked `pub`
    /// ([`tree::Found::public`])
    pub(super) begins: Vec<(Link, bool)>,
    /// of a module that is filled: those of them to which the header's paths lead, be they stated as imports too or not
    led_to_by_lines: crate::hash::TextSet<Link>,
    /// how many of `imports_written`, and of `begins`, from the first, the header's lines gave. The rest are what `paths` leads to
    /// ([`DepGraph::mentioned_in`])
    by_lines: (usize, usize),
    /// the leaves of the header's `use` lines that nothing uses, by their places: as the module's checked file states
    /// them, if it is of this build and for this very text, and then as the reading ahead finds them ([`ByNamesAlone::unused`])
    pub(super) unused: Vec<Span>,
    /// the dotted names of the text that were read as paths ([`crate::scope::Asked::paths`]), each spelling once, in the order in which they
    /// were first read: as the module's checked file states them, if it has one of this build for this very text; then, once the module is read with
    /// nothing elaborated, as that reading gave them ([`DepGraph::go_by_the_paths_read`])
    pub(super) paths: Vec<crate::scope::PathRead>,
    paths_from: PathsFrom,
    /// a `pub use` line passes on a module whose `mod` line is not `pub`
    pub(super) passes_on_a_private_module: bool,
}

/// Who says which names of a module's text are paths ([`SourceFacts::paths`]).
#[derive(Clone, Debug, Default, PartialEq)]
enum PathsFrom {
    /// A reading of the text in this run; or a part, a lower step's file, or a file whose refusals are kept; or nothing has been said yet.
    #[default]
    TheText,
    /// The module's checked file, which is of this very text. Whether the names are still read so is known at the module's turn: a table that the text takes names from may cover one by now,
    /// or the header may stop. Until then the edges for them fetch modules and give the order. No cycle is refused over them alone.
    ItsFile,
    /// The file's word has been set aside, with its edges ([`DepGraph::without_the_paths_of_its_file`]). The file is not judged until the text has been read.
    /// The string is the reason that the report gives if the module is then made from its text.
    Nobody(String),
}

impl SourceFacts {
    /// From the text's header alone, as it was scanned ([`tree::Look`]): what [`tree::Header::of_cst`] gives for a text
    /// that parses. ([`DepGraph::ensure_parsed`] holds the two to each other.) A text whose header can be read has its
    /// `use` lines followed even if the rest does not parse; one whose header cannot be read has none.
    fn of(look: &tree::Look) -> SourceFacts {
        SourceFacts {
            header: look.header.clone().unwrap_or_default(),
            ..SourceFacts::default()
        }
    }
}

/// For tests: the header of `src` as [`SourceFacts::scanned`] reads it, and as the parsed text has it if it parses.
#[cfg(test)]
pub(crate) fn header_scanned_and_parsed(
    src: &str,
    stack: antt_terms::StackBudget,
) -> (tree::Header, Option<tree::Header>) {
    (
        match tree::Header::scanned(src, stack) {
            Err(tree::Unread::NoStack) => panic!("stack enough"),
            scanned => scanned.unwrap_or_default(),
        },
        // (no plug-in is at hand here: the uses end by the counted pair)
        parse_module(src, token::Guests::NONE)
            .ok()
            .map(|(t, c)| tree::Header::of_cst(src, &t, &c)),
    )
}

impl DepGraph {
    /// Whether module `k` reaches other libraries than its file says, and the reads that go by that hold under `named`, so that the file can be judged apart all the same. Only of a file in the cache's own
    /// directory, in a check that holds no part.
    pub(super) fn only_its_reach_has_moved(
        &mut self,
        k: usize,
        reaches: &[String],
        named: impl Fn(&str) -> bool,
    ) -> bool {
        let m = &self.mods[k];
        let moved = |it: &CachedFile| !it.head().source_only() && it.head().reaches() != reaches;
        if self.over_parts
            || m.lies_below()
            || m.file_is_not_judged()
            || !m.artifact.iter().any(moved)
        {
            return false;
        }
        _ = self.read_whole(k);
        let whole = self.mods[k].artifact.as_ref().and_then(CachedFile::whole);
        whole.is_some_and(|(bytes, header)| header.names_modules_as(bytes, named))
    }

    /// [`refresh_reaches`] for the file of module `k`, which is left unopened: the graph goes on with the file that lies at `path`. Says whether it was written.
    pub(super) fn renews_its_reach(
        &mut self,
        k: usize,
        path: &std::path::Path,
        reaches: &[String],
        tells: bool,
    ) -> bool {
        let m = &mut self.mods[k];
        let file = m.artifact.as_ref().expect("it has just been judged");
        let (written, outcome) = refresh_reaches(file.bytes(), path, reaches);
        if tells {
            crate::report::say(format_args!("antt: cache: {}: {outcome}", m.text.name));
        }
        let Some(bytes) = written else { return false };
        let header = crate::artifact::Header::parse(&bytes).expect("it differs in one line");
        m.artifact = Some(CachedFile::Whole(bytes, header.into()));
        true
    }

    /// Whether an edge has failed as a cycle, or leads to the named module, from which all were reached.
    pub(super) fn has_met_a_cycle(&self) -> bool {
        let named = self.named.as_ref().and_then(|it| self.index.get(it));
        (self.mods.iter().flat_map(|m| &m.edges)).any(|(_, _, to)| match to {
            Ok(j) => named == Some(j),
            Err(why) => matches!(**why, WhyNot::Cycle { .. }),
        })
    }

    /// Has the whole of module `k`'s cached file read, if the graph holds its head alone. `Err` ([`CachedFile::rest_read`]'s):
    /// from then on the graph holds no file for the module, and keeps the reason, as for a file that it could not parse.
    pub(super) fn read_whole(&mut self, k: usize) -> Result<(), String> {
        let m = &mut self.mods[k];
        let (Some(CachedFile::Head(kept, head)), Some(path)) = (&m.artifact, &m.cached_at) else {
            return Ok(());
        };
        let fetched = (self.for_turns.as_ref()).and_then(|it| it.all.take(&k)?);
        if let Some((whole, with)) = fetched.filter(|it| head.begins(kept, it.0.bytes())) {
            (m.artifact, *m.for_its_turn.get_mut()) = (Some(whole), Some(with.into()));
            return Ok(());
        }
        let head = m.artifact.take().expect("just seen");
        match head.with_the_rest(path) {
            Ok(whole) => {
                m.artifact = Some(whole);
                Ok(())
            }
            Err(why) => {
                if self.over_parts && path.is_a_steps(&self.plain_below, &m.text.name) {
                    self.lost_files.push(k);
                }
                (m.artifact, m.artifact_intact) = (None, None);
                m.artifact_unusable = Some(why.clone());
                Err(why)
            }
        }
    }

    /// Lets go of most of the head of module `k`'s file, if that lies below, where no run writes. The heads are most of what a large graph holds before the loop, and at its turn the file is read whole.
    fn let_go_till_its_turn(&mut self, k: usize) {
        let below = self.mods[k].lies_below();
        if let Some(CachedFile::Head(head, alone)) = &mut self.mods[k].artifact
            && below
            && !alone.head().source_only()
            && let Some(seal) = crate::artifact::seal_of(head)
        {
            *head = seal.to_vec();
            alone.its_turn_is_over();
        }
    }

    /// Puts the bytes of module `k`'s file aside for whoever opens the module. To be followed by [`DepGraph::let_go_of_the_rest`].
    pub(super) fn keep_whole(&mut self, k: usize) {
        if let Some(file) = &self.mods[k].artifact {
            self.note_the_sum(k, file.bytes());
        }
        if let Some(CachedFile::Whole(bytes, header)) = &mut self.mods[k].artifact {
            let head = bytes[..header.head().ends_at(bytes)].to_vec();
            let whole = std::mem::replace(bytes, head);
            self.kept_whole.borrow_mut().insert(k, whole);
        }
    }

    /// Lets go of all of module `k`'s cached file but its head, once the module has been loaded from it or left unopened. What is asked of
    /// such a module's file from then on goes by its head, but for the list of what it shows: that of an unopened module is kept
    /// (`shown`) until [`DepGraph::let_go_of_the_list`] lets it go, and for a loaded one [`DepModule::shown_by_file`] reads
    /// the list again. A graph holds thousands of files, and the rest is nearly all of a file.
    pub(super) fn let_go_of_the_rest(&mut self, k: usize) {
        // (the head of a file below is read again for the record: no run writes there)
        let for_the_record = self.goes_by_the_record && !self.mods[k].lies_below();
        // (a part lies nowhere by itself, so its rest could not be read again)
        if self.mods[k].is_part() {
            return;
        }
        if let Some(file) = &self.mods[k].artifact
            && !self.heads_written.borrow().contains_key(&k)
        {
            self.note_the_sum(k, file.bytes());
        }
        let held = &mut self.mods[k].artifact;
        *held = match held.take() {
            Some(CachedFile::Whole(bytes, header)) if !header.head().source_only() => {
                let (mut head, alone) = header.cut_to_head(bytes);
                // (only the record of what was judged still reads the other lines)
                if let Some(seal) = crate::artifact::seal_of(&head).filter(|_| !for_the_record) {
                    head = seal.to_vec();
                }
                Some(CachedFile::Head(head, Box::new(alone)))
            }
            other => other,
        };
    }

    /// Lets go of the lines by which the file of module `k` was judged. If every module on its `saw` lines is in the graph, those are kept as places in the graph.
    pub(super) fn is_left_unopened(&mut self, k: usize) {
        let m = &mut self.mods[k];
        if let Some(CachedFile::Head(_, head)) = &mut m.artifact {
            head.its_turn_is_over();
            let place = |module| self.index.get(module).map(|&j| j as u32);
            if let Some(all) = head.head().saw_modules().map(place).collect() {
                m.saw = all;
                head.forgets_what_it_saw();
            }
        }
    }

    /// Lets go of the list of what the module `k` shows, if it is long and the file lies below or is this run's. For whoever asks later it is read again ([`SoFar::shows`]), and then it stays.
    pub(super) fn let_go_of_the_list(&self, k: usize) {
        use crate::artifact::Seen;
        let (mut shown, gone) = (self.shown.borrow_mut(), &mut self.lists_gone.borrow_mut().0);
        let m = &self.mods[k];
        let below = matches!(&m.artifact, Some(CachedFile::Head(..))) && m.lies_below();
        if let Some((_, Some(list))) = shown.get(&k)
            && (below || m.written_at.get().is_some())
            && (list.bytes() >= A_LONG_LIST && !gone.contains_key(&k))
        {
            let rows = [Seen::FromOutside, Seen::Whole].map(|seen| list.a_row_for_a_module(seen));
            gone.insert(k, rows);
            shown.remove(&k);
            self.tells_the_jobs(k, None);
        }
    }

    /// [`DepModule::heads`], by name.
    pub(super) fn libraries_reached_by(&self, k: usize) -> Option<Vec<String>> {
        let (heads, its) = (
            std::sync::Arc::clone(&self.heads),
            self.mods[k].heads.clone()?,
        );
        Some(crate::elab::reached::Reached::new(heads, its).sorted())
    }

    /// Modules enter when the loop has come to the end of the order ([`standing::Front::settle`]), as [`DepGraph::load_roots`] takes them in.
    pub(super) fn take_in_late(
        &mut self,
        [roots, also, fetched]: &[Vec<String>; 3],
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        self.laid_out_from = None;
        let (end, mut index) = (self.order.len(), std::mem::take(&mut self.index));
        let mut stack = Way::default();
        if let Some(ahead) = &self.for_visits {
            ahead.wanted(roots.iter().map(|it| (it.clone(), true)).collect());
        }
        for name in roots {
            let loaded = (self.listed(name, false, resolve).map_err(WhyNot::whole))
                .and_then(|()| self.visit_named(name, &mut index, &mut stack, resolve, cache));
            (self.refused_late).extend(loaded.err().map(|why| (name.clone(), why)));
        }
        self.take_in_lower([also, fetched], &mut index, &mut stack, resolve, cache);
        self.index = index;
        self.settle_the_mentions_late(end, resolve, cache);
    }

    /// Modules that are no roots, by their whole names: those that roots outside the graph reach, and those that are fetched for roots that wait, which count only if a root turns out to reach them.
    fn take_in_lower(
        &mut self,
        [also, fetched]: [&Vec<String>; 2],
        index: &mut ByName,
        stack: &mut Way,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        for (at, name) in also.iter().chain(fetched).enumerate() {
            let whole = resolve.named_whole(name).ok();
            let k = whole.and_then(|it| self.visit_named(&it, index, stack, resolve, cache).ok());
            match at < also.len() {
                true => self.lost_beneath.extend(k.is_none().then(|| name.clone())),
                false => self.dropped.extend(k),
            }
        }
    }

    /// A module with a line that has failed as a cycle, in a check whose roots were not all taken in at first. Which line of a cycle fails goes by the order of the roots.
    pub(super) fn a_cycle_beside_roots_that_waited(&self) -> Option<usize> {
        (self.front.as_ref()).filter(|(front, _)| front.may_enter() > 0)?;
        let a_cycle =
            |(_, _, to): &Edge| matches!(to, Err(why) if matches!(**why, WhyNot::Cycle { .. }));
        (self.mods.iter()).position(|m| m.edges[..m.written].iter().any(a_cycle))
    }

    /// Module `k`'s direct imports that resolved, and [`DepModule::looked_at`].
    pub(super) fn imports(&self, k: usize) -> impl Iterator<Item = usize> + '_ {
        let m = &self.mods[k];
        (m.edges.iter().filter_map(|(_, _, r)| r.as_ref().ok()))
            .chain(&m.looked_at)
            .copied()
    }

    /// The modules that module `k`'s edges for paths name, as written: their whole names ([`crate::scope::Scoper::with_mentioned`]). And the
    /// native extensions' modules that it begins with ([`natives_among`]). All its edges, if lines in named blocks made some: such a line's path is read as a term's is.
    pub(super) fn mentioned_by(&self, k: usize) -> Vec<String> {
        let m = &self.mods[k];
        let in_blocks = m.facts.header.paths.iter().any(|it| it.block.is_some());
        (m.edges[if in_blocks { 0 } else { m.written }..].iter())
            .map(|(link, ..)| link.written.clone())
            .chain(natives_among(&m.facts.begins))
            .collect()
    }

    /// The same for the entry file.
    pub(super) fn mentioned_by_the_entry(&self, header: &tree::Header) -> Vec<String> {
        let in_blocks = header.paths.iter().any(|it| it.block.is_some());
        (self.entry_edges[if in_blocks { 0 } else { self.entry_written }..].iter())
            .map(|(link, ..)| link.written.clone())
            .chain(natives_among(&self.entry_begins))
            .collect()
    }

    /// For a checked file of this build for the very text of module `k`, of the head `head`: in words, a module on which the paths of the text, asked of the
    /// tree of `mod` lines as it stands now ([`SourceFacts::paths`]), and the file disagree. Its `imports-written` line has the modules
    /// that could be had when the file was written, and its `not-had` line those that could not. No read sees the edits that make the two differ: for a `use` line they show as another set
    /// of imports.
    /// - `imports-written` has the module, and the edge for the path fails now. `pub` was taken off a `mod` line on the way, say; or the edge would close
    ///   a cycle.
    /// - `imports-written` has it, and no name leads to it any more. Its library was taken off the dependencies that the file's library declares, say, and
    ///   is still reached through another.
    /// - A name leads to it now, and `imports-written` lacks it. A library was added, say, and a path that a plug-in saw refused is now read.
    /// - A name leads to it and fails there, now or then, and at the other time did not lead to it. A private child `d` came beside a definition, or went: `M.d.x` was, or is now, a field.
    /// - A `use` line leads to it now and fails there, while other leaves keep the set of imports as it was. A private child came on its way, say.
    ///
    /// Of a file that is `hashed` ([`DepGraph::stated`]) this is not asked for a module that is not at hand and of which the file has no `import` or `saw` line. The file's step took nothing from
    /// that module (it was stopped there, say), so it need not have carried a part of it.
    ///
    /// The file also has what its check asked of the mounts. A question that `mounts` answers otherwise is told first.
    pub(super) fn lost_mention(
        &self,
        k: usize,
        head: crate::artifact::Head<'_>,
        hashed: bool,
        mounts: Option<&antt_text::show::Mounts>,
    ) -> Option<String> {
        let m = &self.mods[k];
        if head.kernel() != crate::artifact::kernel_id() || head.source() != m.source_hash {
            return None;
        }
        let asked = |(_, module): &(&str, &str)| {
            let mut lines = head.imports().iter().chain(head.saw());
            !hashed || !self.is_not_at_hand(module) || lines.any(|line| line.module == *module)
        };
        let means_another = head.asked().iter().find_map(|it| match it {
            AskedOutside::Means(path, meant) => (mounts?.meant(path) != *meant).then_some(path),
            AskedOutside::Mounted(child, library) => {
                (mounts?.child(child).is_none_or(|it| it.1 != *library)).then_some(child)
            }
            AskedOutside::Written(whole, path) => {
                (mounts?.written(whole) != *path).then_some(whole)
            }
            AskedOutside::Below(whole, below) => {
                (mounts?.below_as_written(whole).map(|it| it.0) != *below).then_some(whole)
            }
            AskedOutside::Covered(whole, is) => (mounts?.cover(whole) != *is).then_some(whole),
            _ => None,
        });
        if let Some(path) = means_another {
            return Some(format!("the mounts on the way to {path} have changed"));
        }
        let stated = || (head.imports_written().into_iter().flatten()).map(|it| Link::read(it));
        let written = || m.facts.imports_written.iter().map(|(link, _)| link.lent());
        let not_had = || head.not_had().iter().map(|it| Link::read(it));
        // (mostly the line is as it would be written now, and nothing failed: that needs no sets)
        let by_paths = m.edges[m.written..].iter().map(|(link, ..)| link.lent());
        let last_written = written().rev().take(by_paths.len());
        if m.edges.iter().all(|(_, _, to)| to.is_ok())
            && not_had().next().is_none()
            && stated().eq(written())
            && by_paths.rev().eq(last_written)
        {
            return None;
        }
        let then: crate::hash::TextSet<(&str, &str)> = stated().collect();
        let now: crate::hash::TextSet<(&str, &str)> = written().collect();
        let failed_then: crate::hash::TextSet<(&str, &str)> = not_had().collect();
        let moved = (m.edges[m.written..].iter())
            .map(|(link, _, to)| (link.lent(), to.as_ref().map_or(&failed_then, |_| &then)))
            .find(|(link, then)| !then.contains(link) && asked(link));
        let gone = || (stated().chain(not_had())).find(|link| !now.contains(link) && asked(link));
        let barred = || {
            let failed = m.edges[..m.written].iter().filter(|(_, _, to)| to.is_err());
            (failed.map(|(link, ..)| link.lent())).find(|link| !then.contains(link) && asked(link))
        };
        let lost = (moved.map(|(link, _)| link)).or_else(gone).or_else(barred);
        lost.map(|(_, it)| format!("module {it}, which the text names by a path, has come or gone"))
    }

    /// The modules that `k` imports that count for its place in the unfolding order ([`UnfoldRanks`]): all but those that only `use` lines which
    /// nothing uses name ([`DepModule::idle`]).
    pub(super) fn imports_used(&self, k: usize) -> impl Iterator<Item = usize> + '_ {
        let m = &self.mods[k];
        (m.edges.iter().enumerate())
            .filter(|(at, (link, ..))| *at >= m.written || !m.idle.contains(&link.written))
            .filter_map(|(_, (_, _, r))| r.as_ref().ok().copied())
            .chain(m.looked_at.iter().copied())
    }

    /// The modules, as written, that paths of `header`, the header of the module `from`, begin with and that nothing uses: each leaf whose path
    /// begins with the module is among `unused`, the places of the leaves that nothing uses, in the order of the text.
    fn named_by_idle_lines_alone(
        &mut self,
        header: &tree::Header,
        from: &str,
        unused: &[Span],
        resolve: &mut Resolve<'_>,
    ) -> crate::hash::TextSet<String> {
        if unused.is_empty() {
            return Default::default();
        }
        let found = self.tree.find_all(header, from, resolve);
        Self::idle_among(header, &found, unused)
    }

    /// [`DepGraph::named_by_idle_lines_alone`], given what [`tree::Tree::find_all`] found for `header`, path by path.
    fn idle_among(
        header: &tree::Header,
        found: &[tree::Found],
        unused: &[Span],
    ) -> crate::hash::TextSet<String> {
        let mut idle: crate::hash::TextSet<String> = Default::default();
        if unused.is_empty() {
            return idle;
        }
        // (a leaf's place runs from the last piece of its path through its `as` name: so the path's end lies in it)
        let is_unused = |path: &tree::UsePath| {
            path.places.last().is_some_and(|ends| {
                let leaf = unused.get(unused.partition_point(|leaf| leaf.end < ends.end));
                leaf.is_some_and(|leaf| leaf.start < ends.end)
            })
        };
        let (unused, used): (Vec<_>, Vec<_>) =
            (header.paths.iter().zip(found)).partition(|(path, _)| is_unused(path));
        idle.extend((unused.iter().flat_map(|(_, found)| found.links())).map(|l| l.0.clone()));
        for (written, ..) in used.into_iter().flat_map(|(_, found)| found.links()) {
            idle.remove(written);
        }
        idle
    }

    /// Makes [`DepModule::idle`] of the module `k` anew, by its [`SourceFacts::unused`]. It answers whether that moved.
    pub(super) fn settle_the_idle_lines(&mut self, k: usize, resolve: &mut Resolve<'_>) -> bool {
        let m = &self.mods[k];
        let (header, from, unused) = (
            m.facts.header.clone(),
            m.text.name.clone(),
            m.facts.unused.clone(),
        );
        let idle = self.named_by_idle_lines_alone(&header, &from, &unused, resolve);
        let moved = self.mods[k].idle != idle;
        self.mods[k].idle = idle;
        moved
    }

    /// Those of them that its `use` lines wrote.
    pub(super) fn written_imports(&self, k: usize) -> impl Iterator<Item = usize> + '_ {
        let m = &self.mods[k];
        (m.edges[..m.written].iter()).filter_map(|(_, _, r)| r.as_ref().ok().copied())
    }

    /// The checking loop stands at place `oi` of the order, at the module `k`, whose text has just been read with nothing elaborated
    /// ([`read_by_names_alone`]). `read`: the dotted names that were read as paths. From here on the module's edges past its `use` lines are those that
    /// these names lead to, by the tree of `mod` lines ([`DepGraph::mentioned_in`]):
    /// - An edge that no name leads to is dropped. It came from a checked file that has not held, or from an earlier reading in the same turn.
    /// - A module that a name leads to and no edge is loaded now, with all that its own lines reach, and what has not had its turn is put in
    ///   order again, dependencies first ([`DepGraph::settle_the_mentions`]). So `k` may no longer stand at `oi`: it waits.
    /// - A native extension's module is no file: it goes with what the header begins with ([`built_in_taken_out`]).
    ///
    /// What the checked file will state is laid out as a load from that file lays it out: in the order of the names, and the edges by
    /// name. It answers whether an edge or a native extension's module came or went: then the module's turn is to begin again.
    pub(super) fn go_by_the_paths_read(
        &mut self,
        k: usize,
        oi: usize,
        read: Vec<crate::scope::PathRead>,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) -> bool {
        let m = &self.mods[k];
        let (header, from, src) = (
            m.facts.header.clone(),
            m.text.name.clone(),
            m.text.src.clone(),
        );
        let (lines, begins_by_lines) = m.facts.by_lines;
        let mut lead_to = |g: &mut DepGraph, read: &[crate::scope::PathRead]| {
            let named = tree::UsePath::all_read_as_paths(&src, read);
            match named.is_empty() {
                true => Vec::new(),
                false => g.mentioned_in(&header, &named, &from, resolve),
            }
        };
        // A name that a plug-in had read only after it was told of a refusal is taken last: if that refusal was for want of a module that another name
        // of this list brings, the next reading may not come to it, and its edge could meanwhile close a cycle that is not there. So
        // while some other name leads to a module that is not known yet, the round goes by those others alone.
        let mut read = read;
        if read.iter().any(|path| path.after_a_refusal) {
            let others: Vec<_> =
                (read.iter().filter(|path| !path.after_a_refusal).cloned()).collect();
            let led_to = lead_to(self, &others);
            let m = &self.mods[k];
            let known: crate::hash::TextSet<&Link> =
                (m.edges[m.written..].iter().map(|(name, ..)| name))
                    .chain(m.facts.begins.iter().map(|(name, _)| name))
                    .collect();
            if led_to.iter().any(|(module, ..)| !known.contains(module)) {
                read = others;
            }
        }
        let mut led_to = lead_to(self, &read);
        let natives = built_in_taken_out(&mut led_to);
        let m = &mut self.mods[k];
        let there: crate::hash::TextSet<Link> =
            led_to.iter().map(|(module, ..)| module.clone()).collect();
        let had: crate::hash::TextSet<Link> =
            (m.edges[m.written..].iter().map(|(name, ..)| name.clone())).collect();
        let changed = m.facts.begins[begins_by_lines..] != natives[..] || there != had;
        m.facts.begins.truncate(begins_by_lines);
        m.facts.begins.extend(natives);
        m.facts.imports_written.truncate(lines);
        (m.facts.imports_written)
            .extend(led_to.iter().map(|(written, at, _)| (written.clone(), *at)));
        (m.facts.paths, m.facts.paths_from) = (read, PathsFrom::TheText);
        let (written, mut at) = (m.written, 0);
        m.edges.retain(|(name, _, to)| {
            at += 1;
            let stays = at <= written || there.contains(name);
            if !stays {
                self.dropped.extend(to.as_ref().ok());
            }
            stays
        });
        led_to.retain(|(module, ..)| !had.contains(module));
        if led_to.is_empty() {
            return changed;
        }
        (self.mentions).extend(led_to.into_iter().map(|(written, at, to)| Mention {
            from: Some(k),
            written,
            at,
            to,
        }));
        self.asker = Some(k);
        self.settle_the_mentions_late(oi, resolve, cache);
        self.asker = None;
        true
    }

    /// The order stands as no schedule can have moved it. From here on it is this order, with each module after what it turns out to need.
    pub(super) fn is_laid_out(&mut self) {
        self.laid_out_from = Some(self.admitted_upto);
        for (at, &k) in self.order.iter().enumerate().skip(self.admitted_upto) {
            self.mods[k].laid_out_at = at as u32;
        }
        self.in_order = (self.mods.len(), self.dropped.len());
    }

    /// All have had their turns. If some module got an edge late, or entered late, their order is made once more from where it was laid out, since what had passed by then went by the schedule.
    pub(super) fn is_put_in_its_last_order(&mut self) -> bool {
        let from = self.laid_out_from.expect("the loop has begun");
        let late = |m: &DepModule| !m.came_late.is_empty() || m.laid_out_at == u32::MAX;
        let moves = self.order[from..].iter().any(|&k| late(&self.mods[k]));
        if moves {
            self.admitted_upto = from;
            self.put_in_order();
        }
        self.admitted_upto = self.order.len();
        moves
    }

    /// Whether an edge of `k` is parked, or has failed as a cycle and may be settled anew.
    pub(super) fn stands_on_a_cycle(&self, k: usize) -> bool {
        self.mods[k].has_a_path_that_failed_as_a_cycle()
            || self.parked.iter().any(|it| it.from == Some(k))
    }

    /// Nothing else can be done: the parked mentions are settled. An edge that fails may have moved the order, so that is made anew. It gives the place of the first module that is not `taken`.
    pub(super) fn cut_the_cycles(
        &mut self,
        taken: &[bool],
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) -> usize {
        let from = self.laid_out_from.expect("the loop has begun");
        self.settle_the_mentions_late(from, resolve, cache);
        self.put_in_order();
        let is_taken = |k: &&usize| taken.get(**k) == Some(&true);
        self.admitted_upto += self.order[from..].iter().take_while(is_taken).count();
        for &k in &self.order[self.admitted_upto..] {
            self.mods[k].turn_over = false;
        }
        self.admitted_upto
    }

    /// Sets aside what the checked file of module `k` says of the text's paths, if nothing else has said it ([`PathsFrom::ItsFile`]): the module has the edges of its `use` lines, as in a check
    /// from nothing before the text is read. `why`: what is told of the file if the module is then made from its text. The answer is that of
    /// [`DepGraph::go_by_the_paths_read`].
    pub(super) fn without_the_paths_of_its_file(&mut self, k: usize, why: &str) -> bool {
        let m = &mut self.mods[k];
        if m.facts.paths_from != PathsFrom::ItsFile {
            return false;
        }
        let (lines, begins_by_lines) = m.facts.by_lines;
        let changed = m.edges.len() > m.written || m.facts.begins.len() > begins_by_lines;
        m.facts.begins.truncate(begins_by_lines);
        m.facts.imports_written.truncate(lines);
        (m.facts.paths, m.facts.paths_from) = (Vec::new(), PathsFrom::Nobody(why.to_string()));
        m.came_late.clear();
        (self.dropped).extend(m.edges.drain(m.written..).filter_map(|(_, _, to)| to.ok()));
        changed
    }

    /// [`DepGraph::go_by_the_paths_read`] for the entry file, the module `entry`, whose text is `src` and whose header is `header`. The loop has come
    /// to the end of the order.
    pub(super) fn go_by_the_entrys_paths(
        &mut self,
        (src, entry, header): (&str, &str, &tree::Header),
        read: &[crate::scope::PathRead],
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) -> bool {
        let named = tree::UsePath::all_read_as_paths(src, read);
        let mut led_to = match named.is_empty() {
            true => Vec::new(),
            false => self.mentioned_in(header, &named, entry, resolve),
        };
        let natives = built_in_taken_out(&mut led_to);
        let mut changed = self.entry_begins[self.entry_begins_by_lines..] != natives[..];
        self.entry_begins.truncate(self.entry_begins_by_lines);
        self.entry_begins.extend(natives);
        let (written, mut at) = (self.entry_written, 0);
        self.entry_edges.retain(|(name, _, to)| {
            at += 1;
            let stays = at <= written || led_to.iter().any(|(module, ..)| module == name);
            if !stays {
                self.dropped.extend(to.as_ref().ok());
                changed = true;
            }
            stays
        });
        let known = &self.entry_edges[written..];
        led_to.retain(|(module, ..)| !known.iter().any(|(name, ..)| name == module));
        if led_to.is_empty() {
            return changed;
        }
        (self.mentions).extend(led_to.into_iter().map(|(written, at, to)| Mention {
            from: None,
            written,
            at,
            to,
        }));
        self.laid_out_from = None;
        self.settle_the_mentions_late(self.order.len(), resolve, cache);
        true
    }

    /// [`DepGraph::settle_the_mentions`] while the checking loop runs: it stands at place `oi` of the order, and what stands before that has had its turn.
    fn settle_the_mentions_late(
        &mut self,
        oi: usize,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        self.admitted_upto = oi;
        let mut index = std::mem::take(&mut self.index);
        // (the entry file is on the way throughout, as at load: an edge back to it is a cycle)
        let (mut stack, entry) = (Way::default(), self.entry.clone());
        if let Some(entry) = &entry {
            stack.push(entry);
        }
        let had = self.mods.len();
        self.settle_the_mentions(entry.as_deref(), &mut index, &mut stack, resolve, cache);
        if self.asker.is_none() || self.mods.len() > had || !self.with_markers.is_empty() {
            self.bring_the_lists_together(&mut index, &mut stack, resolve, cache);
        }
        self.index = index;
        self.tree.forget_texts();
    }

    /// Lower steps list the hashes of what their modules rest on, and the lists are compared at the modules' turns. A module that stands has no turn. So those
    /// that have a list are visited all the same, unless one earlier run has compared their lists with each other and with those of all that the graph holds.
    fn bring_the_lists_together(
        &mut self,
        index: &mut ByName,
        stack: &mut Way,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        let Some((mut front, unread)) = self.front.take_if(|_| self.over_parts) else {
            return;
        };
        // (a marker may yet give way to the file below: [`Self::take_lower_files_from_below`])
        let retires = |file: &CachedFile| retires_a_file_that_failed_to_load(file.head());
        let here = (self.mods.iter().enumerate()).filter(|(k, m)| {
            m.is_part() || self.of_a_step(*k) || m.artifact.as_ref().is_some_and(retires)
        });
        let held = front.were_held_together(here.map(|(_, m)| &*m.text.name), resolve);
        let outside = (front.of_the_steps()).filter(|it| !held && !index.contains_key(*it));
        let outside: Vec<String> = outside.map(str::to_string).collect();
        (self.front, self.lists_were_held) = (Some((front, unread)), held);
        if outside.is_empty() {
            return;
        }
        for name in outside {
            let visited = self.visit_named(&name, index, stack, resolve, cache);
            self.lost_beneath.extend(visited.err().map(|_| name));
        }
        self.settle_the_mentions(None, index, stack, resolve, cache);
    }

    /// The entry file's direct imports that resolved.
    pub(super) fn entry_imports(&self) -> Vec<usize> {
        (self.entry_edges.iter())
            .filter_map(|(_, _, r)| r.as_ref().ok().copied())
            .collect()
    }

    /// For each module, whether it is in the session for nothing: a dropped edge ([`DepGraph::dropped`]) leads to it, and
    /// none of `roots` is it or reaches it over the edges that are left. It was loaded for a path that a checked file stated or an earlier reading took, or that closes a cycle. Nothing
    /// rests on it, so its report counts for no verdict, and is listed apart ([`LibraryChecked::opened_for_nothing`]).
    pub(super) fn here_for_nothing(&self, roots: Vec<usize>) -> Vec<bool> {
        let reached_from = |mut todo: Vec<usize>| {
            let mut met = vec![false; self.mods.len()];
            while let Some(k) = todo.pop() {
                if !std::mem::replace(&mut met[k], true) {
                    todo.extend(self.imports(k));
                }
            }
            met
        };
        let (idle, wanted) = (reached_from(self.dropped.clone()), reached_from(roots));
        (idle.into_iter().zip(wanted))
            .map(|(idle, wanted)| idle && !wanted)
            .collect()
    }

    /// `Err` if two modules have one number ([`UnfoldRanks`]): then the schedule has ordered their definitions. And if one has the greatest height: it may stand below its import.
    pub(super) fn no_two_tie(&self) -> Result<(), SessionRefused> {
        let mut all = Vec::from_iter(self.ranks.iter().flatten().zip(&self.mods));
        all.sort_unstable_by_key(|(rank, m)| (**rank, &m.text.name));
        if let Some((_, m)) = all
            .iter()
            .find(|it| *it.0 >> HEIGHT_AT & HIGHEST == HIGHEST)
        {
            let module = crate::names::written(&m.text.name);
            return Err(SessionRefused::NotApart(format!(
                "shorten the chain of imports below module `{module}`, because antt can't order the definitions of a chain of {HIGHEST} modules or more"
            )));
        }
        let tie = all.windows(2).find(|it| *it[0].0 > 0 && it[0].0 == it[1].0);
        tie.map_or(Ok(()), |it| {
            let [a, b] = [it[0].1, it[1].1].map(|m| crate::names::written(&m.text.name));
            Err(SessionRefused::NotApart(format!("rename module `{a}` or `{b}` because their names give the same number when hashed, and antt uses that number to choose whose definitions to unfold first")))
        })
    }

    /// The texts of the modules that are not `idle`. And of their libraries, and of those in which these are mounted: the root, and each text whose header was read.
    pub(super) fn texts_read(
        &self,
        idle: &[bool],
        resolve: &mut Resolve<'_>,
    ) -> crate::interface::Texts {
        use antt_text::show::first_name;
        let count = || (self.mods.iter().zip(idle)).filter_map(|(m, idle)| (!idle).then_some(m));
        let met = count().map(|m| first_name(&m.text.name));
        let mut met = std::collections::BTreeSet::from_iter(met);
        let (mounts, plugins) = (resolve.mounts("").children, resolve.plugins());
        while (mounts.iter()).any(|it| met.contains(&*it.1) && met.insert(first_name(&it.0))) {}
        let headers = (self.tree.read().iter())
            .filter(|it| met.contains(first_name(&it.name)) && !plugins.lack(&it.name))
            .map(|it| (&*it.name, Some(it.hash.clone())));
        let texts = count().filter(|m| !m.is_part());
        let texts = texts.map(|m| (&*m.text.name, Some(m.text.source_hash())));
        let mut all = std::collections::BTreeMap::from_iter(met.iter().map(|it| (*it, None)));
        all.extend(headers.chain(texts));
        let listed = |(it, hash): (&str, Option<_>)| {
            let hash = hash.or_else(|| Some(resolve.read(it).ok()?.source_hash()));
            Some((it.into(), tree::as_listed(it, hash, resolve)?))
        };
        all.into_iter().filter_map(listed).collect()
    }

    /// The modules whose names begin with `prefix`, which ends in a dot: those under a module's name.
    fn under<'g>(&'g self, prefix: &'g str) -> impl Iterator<Item = usize> + 'g {
        use std::ops::Bound::{Included, Unbounded};
        let sorted = &self.index.sorted;
        (sorted.range::<str, _>((Included(prefix), Unbounded)))
            .take_while(move |(name, _)| name.starts_with(prefix))
            .map(|(_, &k)| k)
    }

    /// The home of the module `name`. `from`: the modules of the graph that it imports, or, if it is itself one of
    /// the graph's, itself alone. Beneath it are the modules under its name that are reached from those through imports. That follows from the texts alone. Which
    /// modules a session holds does not: it goes by the order, and the process, in which a library is checked.
    pub(super) fn home_of(&self, name: &str, from: impl IntoIterator<Item = usize>) -> Home {
        let prefix = format!("{name}.");
        // A module that the loop has not come to is reached from none of `from`: the loop comes to a module after all that
        // it reaches, and nothing but a held-back module reaches a held-back one. The walk, nearest first, stops once
        // every module under the name that the loop has come to is found: mostly there is none, and nothing is walked.
        let mut sought: Set<usize> = (self.under(&prefix))
            .filter(|&i| self.mods[i].heads.is_some())
            .collect();
        let mut beneath: Vec<std::sync::Arc<str>> = Vec::new();
        let (mut seen, mut todo) = (Set::new(), std::collections::VecDeque::new());
        let mut met: Vec<usize> = from.into_iter().collect();
        while !sought.is_empty() {
            for i in met.drain(..).filter(|&i| seen.insert(i)) {
                if sought.remove(&i) {
                    beneath.push(format!("{}.", self.mods[i].text.name).into());
                }
                todo.push_back(i);
            }
            let Some(i) = todo.pop_front() else { break };
            met.extend(self.imports(i));
        }
        beneath.sort();
        Home {
            prefix: prefix.into(),
            beneath,
            ..Default::default()
        }
    }

    /// Records that the checking loop has come to the module `k`, and returns what the display takes for a module's name
    /// while `k` is checked ([`crate::elab::Shared::reach`]). That is built from the sets stored on `k`'s imports when the loop came to
    /// them: so it is called for a module at its turn, in the loop's order, when `brought_items` is set on all that `k` reaches. (Once more
    /// where the module's turn begins again, [`DepGraph::go_by_the_paths_read`]: the later answer stands.)
    pub(super) fn come_to(&mut self, k: usize) -> crate::elab::reached::Reached {
        use crate::elab::reached::{Gathering, Reached};
        fn head(name: &str) -> &str {
            name.split('.').next().unwrap_or(name)
        }
        // (The first segments are numbered when the loop comes to its first module, in the order of the names. Those of the modules that
        // enter the graph after that, [`DepGraph::go_by_the_paths_read`], are numbered here, after the old.)
        if self.heads_of != self.mods.len() {
            let entered = &self.mods[self.heads_of..];
            let mut names: Vec<&str> = entered.iter().map(|m| head(&m.text.name)).collect();
            names.push("Prim");
            names.sort_unstable();
            names.dedup();
            let heads = std::sync::Arc::make_mut(&mut self.heads);
            names.into_iter().for_each(|name| heads.add(name));
            self.heads_of = self.mods.len();
        }
        let number = |name: &str| self.heads.number(name).expect("numbered above");
        let mut reached = Gathering::over(&self.heads);
        reached.one(number("Prim"));
        for i in self.imports(k) {
            let import = &self.mods[i];
            if let Some(theirs) = &import.heads {
                reached.all(theirs);
            }
            if import.brought_items {
                reached.one(number(head(&import.text.name)));
            }
        }
        let numbers = reached.done();
        self.mods[k].heads = Some(numbers.clone());
        Reached::new(std::sync::Arc::clone(&self.heads), numbers)
    }

    /// Gives `reports`, which the checking loop has just made, what goes by the call and not by the module: whether each was asked for, and
    /// which of its axioms are not accepted. And [`name_the_refused`].
    pub(super) fn complete(
        &self,
        reports: &mut [ModuleReport],
        from: usize,
        refused: &mut crate::hash::TextSet<String>,
        opts: &CheckOptions,
    ) {
        for m in &mut reports[from..] {
            name_the_refused(refused, &format!("{}.", m.name), &mut m.decls);
            m.asked_for = self.asked_for.contains(&m.name);
        }
        self.settle_lists(reports, from, opts);
    }

    /// The list of axioms of each report from `from` on, and its verdict. The one place that makes a list beyond a module's own items (C104): what a module passes on whole is
    /// read from the rows that its file's head states or would state ([`DepGraph::nodes`]), the same for a module made now and one loaded, with the public modules below each (a child
    /// is reached through its parent), and [`rests::close_over_whole_passes`] adds what those rest on. A run settles all its reports again when it ends, since a report that comes after
    /// another may be a child of what that one passes on.
    pub(super) fn settle_lists(
        &self,
        reports: &mut [ModuleReport],
        from: usize,
        opts: &CheckOptions,
    ) {
        for at in from..reports.len() {
            // (a module taken from its file says what its head says; a module made now, what its node has: the rows that its head will state. A module that nothing imports has no node)
            let name = &reports[at].name;
            let mut passes = match self.nodes.of(name) {
                Some(node) => rests::whole_modules_of(node.rows()),
                None => reports[at].passes_whole.clone(),
            };
            let public_below = |whole: &str, report: &ModuleReport| {
                let own = report
                    .name
                    .strip_prefix(whole)
                    .and_then(|it| it.strip_prefix('.'));
                // (nameable from outside `whole`: no `mod` line on the way down from it is private)
                own.is_some()
                    && (self.tree.private_to(&report.name))
                        .is_none_or(|p| !(p == whole || p.starts_with(&format!("{whole}."))))
            };
            let below: Vec<String> = (passes.iter())
                .flat_map(|whole| reports.iter().filter(|r| public_below(whole, r)))
                .map(|r| r.name.clone())
                .collect();
            passes.extend(below);
            passes.sort();
            passes.dedup();
            reports[at].passes_whole = passes;
        }
        rests::close_over_whole_passes(reports, from);
        for m in &mut reports[from..] {
            m.hold_to(&opts.axioms);
        }
    }

    /// Whose `item` is.
    pub(super) fn owner_of(
        (table, globals): (&Table, &Globals),
        item: antt_terms::globals::ItemRef,
    ) -> Whose {
        match table.whose(item) {
            None => Whose::TheBuilds,
            Some(Some(module)) => Whose::Module(module),
            Some(None) => Self::by_its_directory(table, crate::artifact::item_name(globals, item)),
        }
    }

    /// A definition of a cached module that has not entered the kernel, or is entering, is that module's all the same.
    fn by_its_directory(table: &Table, name: &str) -> Whose {
        let found = table.by_need().named(name);
        found.map_or(Whose::Nobodys, |it| Whose::Module(it.0))
    }

    /// The kernel items that the module `k` has brought since that mark.
    pub(super) fn own_items(
        (table, since): (&Table, usize),
        k: usize,
        g: &Globals,
    ) -> crate::artifact::Own {
        let came = table.came_since(g, since).into_iter();
        crate::artifact::Own::of(came.filter(|it| table.whose(*it) == Some(Some(k))))
    }

    /// Whether the module `k` has brought an item since that mark. (What enters
    /// at a module's turn may be another's: `crate::by_need`.)
    pub(super) fn has_brought(since: (&Table, usize), k: usize, globals: &Globals) -> bool {
        let own = Self::own_items(since, k, globals);
        own.defs(globals).next().is_some()
            || own.datas(globals).next().is_some()
            || own.records(globals).next().is_some()
    }

    /// For each of `reads` the module that owns what it names, if one does; and whether some read was found to be
    /// nobody's: it names a row or an
    /// item that the session does not hold, or one that no module brought and the build does not have. (A bare
    /// name found free, which no module's item can take, and what counts as a module's name, which goes by what
    /// the reader reaches, have no owner and need none.)
    pub(super) fn owners(
        reads: &[crate::records::Read],
        rows: &crate::incr::NameIndex,
        table: &Table,
        globals: &Globals,
        natives: antt_terms::native::NativeSet,
    ) -> (Vec<Option<usize>>, bool) {
        use crate::records::ReadKind;
        let looked_up = |name| match item_named(globals, name) {
            Some(it) => Self::owner_of((table, globals), it),
            None => Self::by_its_directory(table, name),
        };
        // (the reads of one name stand together)
        let mut last: Option<(&str, Whose)> = None;
        let mut item = |name| match last {
            Some((it, whose)) if it == name => whose,
            _ => last.insert((name, looked_up(name))).1,
        };
        let natives = native_modules(natives);
        let row = |g: GlobalId| {
            let file = table.file_of(g);
            let the_builds = [PRIM_FILE, AXIOM_FILE, DERIVE_LIB_FILE].contains(&file)
                || natives.iter().any(|(its, _)| *its == file);
            match (file.0 as usize).checked_sub(1) {
                _ if the_builds => Whose::TheBuilds,
                Some(module) if module < 1 << 31 => Whose::Module(module),
                _ => Whose::Nobodys,
            }
        };
        let (mut owners, mut unowned) = (Vec::with_capacity(reads.len()), false);
        for r in reads {
            owners.push(
                match match r.kind {
                    ReadKind::Scope => rows.get(&r.name).map_or(Whose::Nobodys, row),
                    ReadKind::Iface | ReadKind::Body | ReadKind::RestsOn => item(&r.name),
                    // ("<first sort> <constructor>")
                    ReadKind::ConShared => item(r.name.split(' ').next().unwrap_or(&r.name)),
                    // (the kept clauses of a function come and go with an edit of its module)
                    ReadKind::NameTaken
                        if let Some(of) = antt_text::names::Made::Clauses.above(&r.name) =>
                    {
                        item(of)
                    }
                    // (a whole name of another module: nothing would ask it again)
                    ReadKind::NameTaken if r.name.contains('.') => Whose::Nobodys,
                    // (no owner, and none needed)
                    ReadKind::NameTaken | ReadKind::ModuleNamed => Whose::TheBuilds,
                    ReadKind::Brought
                    | ReadKind::HeaderBrings
                    | ReadKind::Instances
                    | ReadKind::BeginsAPath
                    | ReadKind::Entails => unreachable!(
                        "only a group's record holds one: left out where a module's reads are gathered"
                    ),
                    ReadKind::Named => unreachable!(
                        "it is made with its owner, after the owners of the groups' reads are found"
                    ),
                    // (in a module's file: definitions of one module)
                    ReadKind::Standing => item(r.name.split(' ').next().unwrap_or(&r.name)),
                } {
                    Whose::Module(module) => Some(module),
                    Whose::TheBuilds => None,
                    Whose::Nobodys => {
                        unowned = true;
                        None
                    }
                },
            );
        }
        (owners, unowned)
    }

    /// What lies around the module `from`, for how an item is written to whose module no path leads from there
    /// ([`crate::elab::around::Around`]). `edges`: its edges. The loop is done with each module that they lead to. It takes time by the number of the
    /// edges.
    pub(super) fn around(
        &self,
        from: &str,
        edges: &[Edge],
        resolve: &mut Resolve<'_>,
    ) -> crate::elab::around::Around {
        let parts = (&self.nodes, &self.mods[..], &self.tree);
        Self::reached_around(parts, from, edges, resolve).with_afar(self.passes.clone())
    }

    /// [`Self::around`] without the tables: it knows the modules that `from` reaches.
    pub(super) fn reached_around(
        (nodes, mods, tree): (
            &std::sync::Arc<crate::elab::around::Nodes>,
            &[DepModule],
            &tree::Tree,
        ),
        from: &str,
        edges: &[Edge],
        resolve: &mut Resolve<'_>,
    ) -> crate::elab::around::Around {
        use crate::elab::around::Around;
        let first = (edges.iter())
            .filter_map(|(_, _, to)| nodes.of(&mods[*to.as_ref().ok()?].text.name))
            .collect();
        let nodes = std::sync::Arc::clone(nodes);
        let mounts = resolve.mounts(from);
        if mounts.children.is_empty() {
            let around = Around::new(from, resolve.may_begin_with(from), first, nodes);
            return around.with_mounts(mounts);
        }
        let own = mounts.own_libraries();
        // (the quick answer)
        let plain = |it: &str| !own.contains(it) && antt_text::atoms::canonical(it) == it;
        // (to a library that is only a child in this one's tree no path leads from the top)
        let at_the_top =
            |it: &&String| plain(it) || !mounts.hide(it) || mounts.top.of(it).next().is_some();
        let libraries = resolve.may_begin_with(from);
        let libraries = libraries.map(|all| match all.iter().all(|it| at_the_top(&it)) {
            true => all,
            false => all.iter().filter(at_the_top).cloned().collect(),
        });
        let declared = (mounts.children.iter()).filter(|(child, _)| tree.is_declared(child));
        let children = declared.map(|(child, library)| {
            let private_to = tree.private_to(child).map(str::to_string);
            (child.clone(), library.clone(), private_to)
        });
        let around = Around::new(from, libraries, first, nodes).with_mounted(children.collect());
        around.with_mounts(mounts)
    }

    /// The loop is done with the module `k`, whose table is `exports`: keeps what the display may ask of it when a module that reaches it is checked
    /// ([`crate::elab::around::Node`]). It is called for a module after all that it imports.
    fn keep_a_node(
        &self,
        k: usize,
        exports: &crate::scope::ModuleExports,
        covered: Covered,
        session: (&Table, &Globals),
    ) {
        self.keep_a_node_with(k, Self::passed_on(exports, covered, session));
    }

    /// Of the table `exports`: [`Self::rows_passed_on`], the texts that are `covered`, and the rows of its named blocks.
    #[expect(clippy::disallowed_fields, reason = "as below")]
    pub(super) fn passed_on(
        exports: &crate::scope::ModuleExports,
        covered: Covered,
        session: (&Table, &Globals),
    ) -> Vec<crate::elab::around::Row> {
        use crate::elab::around::of_a_block;
        let blocks = exports.blocks().map(|it| (&*it.0.module, &**it.0));
        let blocks: Map<_, _> = blocks.collect();
        let own = Self::rows_passed_on(exports, (!blocks.is_empty(), false), session);
        let mut all = covered.beside(own);
        for (whole, block) in blocks.sorted() {
            let (above, name) = whole.rsplit_once('.').expect("a block has a file");
            let above = blocks.get(above).copied().unwrap_or(exports);
            let shows = |it: &crate::scope::ModuleRow| {
                it.public && it.table.module == *whole && it.spelling.characters() == name
            };
            let (public, shared) = (above.modules.iter().any(shows), above.names.named(name));
            let (path, shared) = (block.block_path().expect("a block"), !shared.is_empty());
            let rows = Self::rows_passed_on(block, (true, shared), session);
            all.extend(of_a_block((whole, path), (public, shared), rows));
        }
        all
    }

    /// The rows under each spelling that has a row for an item of another module or, where the file has `blocks`, of another place in it, or `all`; and the rows that denote modules.
    fn rows_passed_on(
        exports: &crate::scope::ModuleExports,
        (blocks, all): (bool, bool),
        (table, globals): (&Table, &Globals),
    ) -> Vec<crate::elab::around::Row> {
        use antt_text::show::Gives;
        let elsewhere = |row: &crate::scope::Import| {
            let declared = || Some(format!("{}.{}", exports.module, row.spelling));
            all || table.file_of(row.global) != exports.file
                || blocks && whole_name(table, globals, row.global) != declared()
        };
        #[expect(
            clippy::disallowed_fields,
            reason = "what is made of the rows is asked through Around, which says what each answer rests on: the loop makes reads of that"
        )]
        let passes_on = (exports.names.not_on_a_shelf())
            .chunk_by(|a, b| a.spelling == b.spelling)
            .filter(|rows| rows.iter().any(elsewhere))
            .flatten()
            .filter(|row| !crate::scope::is_made(row))
            .filter_map(|row| {
                let denotes = whole_name(table, globals, row.global)?;
                let passes = [exports.passes(row), row.passes.clone()];
                Some((row.spelling.clone(), denotes, row.public, false, passes))
            })
            .chain((&exports.modules).into_iter().map(|row| {
                let (spelling, module) = (row.spelling.to_string(), row.table.module.clone());
                let passes = [exports.takes_the_module_at(row), row.table.taken_at.clone()];
                (spelling, module, row.public, true, passes)
            }))
            .flat_map(
                |(spelling, denotes, public, module, [as_it_is, at_its_own])| {
                    let gives = Gives::of(exports.takes_in_all().0, &at_its_own).to_string();
                    let plain = as_it_is.is_empty().then_some(None);
                    let none = at_its_own.is_empty();
                    let gives = (!none).then_some(Some(gives));
                    let denotes = std::sync::Arc::<str>::from(denotes);
                    let row = crate::elab::around::Row::new(spelling, denotes, public, module);
                    (plain.into_iter().chain(gives)).map(move |it| row.clone().giving(it))
                },
            )
            .collect();
        passes_on
    }

    /// [`Self::keep_a_node`] of the module `k`, with the rows given: those of its table, or, of a module that is left unopened, those that its
    /// checked file keeps ([`crate::artifact::Stated::passes`]).
    ///
    /// A row that is not `pub` is seen at and below the module alone. So where the module's text has no `mod` line, only the spellings that have a `pub` row
    /// are kept, each with all its rows: most modules have no such line, and nearly all of their rows are those of their own `use` lines, which would fill
    /// the heads of their files. It goes by the text alone, as a checked file's bytes must. A plug-in can give a module a child with no such line, and with
    /// the text as it was. For that child nothing is written through a spelling of the module's that has no `pub` row.
    pub(super) fn keep_a_node_with(&self, k: usize, mut passes_on: Vec<crate::elab::around::Row>) {
        if self.mods[k].facts.header.mods.is_empty() {
            passes_on = crate::elab::around::of_the_spellings_with_a_pub_row(passes_on);
        }
        let (m, module) = (&self.mods[k], &self.mods[k].text.name);
        let content = (m.unread.as_ref().map(|it| &*it.content))
            .or_else(|| Some(m.artifact.as_ref()?.head().content()));
        let shut = m.is_part() && content.is_some_and(crate::carried::shows_nothing);
        let private_to = (self.tree.private_to(module)).or(shut.then_some(&**module));
        let named = |j: usize| self.mods[j].node.get().ok_or(&*self.mods[j].text.name);
        m.node.set(Some(self.nodes.keep_by_numbers(
            module,
            (private_to.map(str::to_string), shut),
            passes_on,
            self.imports(k).map(named),
        )));
    }

    /// [`Self::home_of`] the entry file, the module `name`.
    pub(super) fn entry_home(&self, name: &str) -> Home {
        let imported = (self.entry_edges.iter()).filter_map(|(_, _, r)| r.as_ref().ok().copied());
        self.home_of(name, imported)
    }

    /// The modules of the graph on the `saw` lines of `k`'s cached file.
    pub(super) fn saw(&self, k: usize) -> impl Iterator<Item = usize> + '_ {
        (self.mods[k].artifact.iter())
            .flat_map(|file| file.head().saw_modules())
            .filter_map(|module| self.index.get(module).copied())
            .chain(self.mods[k].saw.iter().map(|&j| j as usize))
    }

    /// Whether `k`'s cached file has a `saw` line for a module that `k` does not reach.
    pub(super) fn looked_beyond_its_reach(&self, k: usize) -> bool {
        // (most of them lie near, so the walk usually ends early)
        let mut left: Set<usize> = self.saw(k).filter(|&i| i != k).collect();
        let (mut near, mut met, mut at) = (vec![k], Set::new(), 0);
        while let Some(&j) = near.get(at).filter(|_| !left.is_empty()) {
            for i in self.imports(j).filter(|&i| met.insert(i)) {
                left.remove(&i);
                near.push(i);
            }
            at += 1;
        }
        !left.is_empty()
    }

    /// The first module of `k`'s own library on the `saw` lines of its cached file that `k` no longer reaches through imports. A step above finds modules of this library through
    /// imports alone ([`DepModule::looked_at`]), so it could not use such a file. A file in a directory below the cache is not asked about.
    pub(super) fn lost_from_its_reach(&self, k: usize) -> Option<&str> {
        let m = &self.mods[k];
        let library = antt_text::show::first_name(&m.text.name);
        let own = |module: &str| antt_text::show::first_name(module) == library;
        let file = m.artifact.as_ref().filter(|_| !m.lies_below())?;
        let seen = || {
            (file.head().saw().iter().filter(|line| own(&line.module)))
                .filter_map(|line| self.index.get(&line.module).copied())
        };
        // (Most of them lie near, so a walk within the library usually ends early. The rest are looked for in all that `k` reaches.)
        let mut left: Set<usize> = seen().collect();
        let (mut near, mut met, mut at) = (vec![k], Set::new(), 0);
        while let Some(&j) = near.get(at).filter(|_| !left.is_empty()) {
            for i in self.imports(j) {
                if own(&self.mods[i].text.name) && met.insert(i) {
                    left.remove(&i);
                    near.push(i);
                }
            }
            at += 1;
        }
        let reached = (!left.is_empty()).then(|| self.reaches(k))?;
        let lost = seen().find(|&i| !reached[i])?;
        Some(&self.mods[lost].text.name)
    }

    /// What is opened before the module `k` is elaborated, in the order in which the loop came to it. Of the unopened modules that `k` reaches and that no earlier call met, those that can be
    /// opened late are handed to `loader`, and the others are opened now. So are the late ones whose tables are wanted at once: what `k` imports, and what that
    /// imports if it lends syntax ([`crate::scope::Reach`]).
    /// `its_imports`: whether `k` itself wants tables.
    pub(super) fn to_open_for(
        &self,
        (k, its_imports): (usize, bool),
        (cache, ranks): (&Cache, &[u64]),
        (done, builtins): (&[Option<crate::scope::Loaded>], &Builtins),
        loader: &mut crate::by_need::Loader,
        table: &mut Table,
    ) -> Vec<usize> {
        let mut met = self.met_for_opening.borrow_mut();
        met.resize(self.mods.len(), false);
        let mut wanted = Vec::new();
        let mut todo: Vec<usize> = self.imports(k).collect();
        while let Some(j) = todo.pop() {
            if std::mem::replace(&mut met[j], true) {
                continue;
            }
            todo.extend(self.imports(j));
            if done[j].is_none()
                && loader.place(j).is_some()
                && !self.leave_for_late(j, (cache, ranks[j]), (done, builtins), loader, table)
            {
                wanted.push(j);
            }
        }
        let at_once = its_imports.then(|| self.wanted_at_once(k));
        wanted.extend(at_once.into_iter().flatten().filter(|i| loader.is_late(*i)));
        wanted.sort_unstable_by_key(|j| loader.place(*j));
        wanted.dedup();
        wanted
    }

    /// The modules whose tables are wanted before the module `k` is elaborated.
    pub(super) fn wanted_at_once(&self, k: usize) -> Vec<usize> {
        let edges = |j: usize| (self.mods[j].edges.iter()).filter_map(|it| it.2.as_ref().ok());
        let lends_syntax =
            |j: usize| (self.mods[j].text.plugin.as_ref()).is_some_and(|it| !it.syntax.is_empty());
        let later = self.opened_when_asked_for(k);
        (edges(k).filter(|i| !later.contains(*i)))
            .flat_map(|i| std::iter::once(i).chain(edges(*i).filter(|_| lends_syntax(*i))))
            .copied()
            .collect()
    }

    /// Of a module that its plug-in fills: the texts among its imports to which no `use` line and no leaf for its terms leads. Their tables are wanted when the plug-in asks for them
    /// ([`entry::Entry::open_what_is_shut`]).
    fn opened_when_asked_for(&self, k: usize) -> Set<usize> {
        let m = &self.mods[k];
        let to = |by_a_line: bool| {
            (m.edges.iter())
                .filter(move |it| m.facts.led_to_by_lines.contains(&it.0) == by_a_line)
                .filter_map(|it| it.2.as_ref().ok().copied())
        };
        let is_a_text = |i: &usize| m.is_built() && self.mods[*i].text.plugin.is_none();
        let mut all: Set<usize> = to(false).filter(is_a_text).collect();
        to(true).for_each(|i| _ = all.remove(&i));
        all
    }

    /// Nobody sees the rows that are not `pub` of a module with no child.
    pub(super) fn view_wanted(&self, j: usize) -> crate::artifact::Seen {
        self.mods[j].view_opened(&self.tree)
    }

    /// The modules that a table's rows denote, and what those of a plug-in import.
    pub(super) fn led_to<'n>(&self, denoted: impl Iterator<Item = &'n str>) -> Vec<usize> {
        (denoted.filter_map(|of| self.index.get(of)))
            .flat_map(|&j| {
                let a_plugins = self.mods[j].text.plugin.is_some();
                std::iter::once(j).chain(self.imports(j).filter(move |_| a_plugins))
            })
            .collect()
    }

    /// Hands the unopened module `j` to `loader`, to be opened when it is needed, if it can be opened so.
    pub(super) fn leave_for_late(
        &self,
        j: usize,
        (cache, rank): (&Cache, u64),
        (done, builtins): (&[Option<crate::scope::Loaded>], &Builtins),
        loader: &mut crate::by_need::Loader,
        table: &mut Table,
    ) -> bool {
        let m = &self.mods[j];
        if m.is_part() {
            let waits = match (&m.unread, m.artifact.as_ref().and_then(CachedFile::whole)) {
                (Some(unread), _) => unread.waits,
                (None, part) => !part.is_none_or(|it| crate::carried::shows_a_module(it.1)),
            };
            if waits {
                loader.open_a_part_late(table, j, self.part_to_open(j, cache, rank, false));
            }
            return waits;
        }
        let denoted = self.texts_denoted_by(j);
        let Some(late) = self.to_open_late(j, cache, rank, denoted.is_some()) else {
            return false;
        };
        for of in denoted.into_iter().flatten() {
            let view = self.outside_view(&of, done, builtins);
            self.views.held().outside.entry(of).or_insert(view);
        }
        loader.open_late(table, j, late);
        true
    }

    /// Of a text under no plug-in's root: the modules that its rows denote, if all are such texts, or built in. Their tables are what their files give, so the loader can have them.
    fn texts_denoted_by(&self, j: usize) -> Option<Vec<String>> {
        let is_a_text = |j: usize| self.mods[j].text.plugin.is_none();
        let node = self
            .nodes
            .of(&self.mods[j].text.name)
            .filter(|_| is_a_text(j))?;
        // (of a named block, its file)
        let home = |of: &'_ std::sync::Arc<str>| {
            let above = of.rmatch_indices('.').map(|(dot, _)| &of[..dot]);
            let mut names = std::iter::once(&**of).chain(above);
            let known = |it: &&str| is_builtin_module(it) || self.index.contains_key(*it);
            names.find(known).map(str::to_string)
        };
        let may = |of: &String| self.index.get(of).is_none_or(|&i| is_a_text(i));
        let denoted = node.rows().filter_map(|row| row.module()).map(home);
        let others = denoted.filter(|of| of.as_ref() != Some(&self.mods[j].text.name));
        others.map(|of| of.filter(may)).collect()
    }

    /// `None`: the unopened module `j` is not opened late. It is a text that lends syntax; or its table leads to other modules' tables, unless those are
    /// `texts` ([`DepGraph::texts_denoted_by`]).
    fn to_open_late(
        &self,
        j: usize,
        cache: &Cache,
        rank: u64,
        texts: bool,
    ) -> Option<crate::by_need::Late> {
        let m = &self.mods[j];
        let (seen, head, src) = match (&m.unread, &m.artifact) {
            (Some(unread), _) if unread.waits || texts => {
                let src = (!unread.filled).then(|| std::sync::Arc::clone(&m.text.src));
                (m.view_opened(&self.tree), unread.head.clone(), src)
            }
            (None, Some(CachedFile::Head(head, parsed))) => {
                let seen = m.may_wait(&self.tree, |seen| {
                    let shown = self.shown.borrow();
                    (self.lists_gone.borrow().a_row_for_a_module(j, seen))
                        .or_else(|| Some(shown.get(&j)?.1.as_ref()?.a_row_for_a_module(seen)))
                        .map(|so| so && !texts)
                })?;
                let src = std::sync::Arc::clone(&m.text.src);
                (seen, parsed.by_its_seal(head), Some(src))
            }
            _ => return None,
        };
        Some(crate::by_need::Late {
            name: m.text.name.clone(),
            rank,
            seen,
            head,
            at: m.cached_at.clone()?,
            with_tactics: m.has_tactics().then(|| Box::new(m.text.clone())),
            src,
            loading: Loading::of(self, j, cache),
        })
    }

    pub(super) fn part_to_open(
        &self,
        j: usize,
        cache: &Cache,
        rank: u64,
        rows_wait: bool,
    ) -> crate::by_need::LatePart {
        let name = self.mods[j].text.name.clone();
        crate::by_need::LatePart {
            from: self.tree.parts_found().expect("it came as a part"),
            name,
            rank,
            rows_wait,
            loading: Loading::of(self, j, cache),
            content: (self.mods[j].unread.as_ref()).map(|it| it.content.clone()),
        }
    }

    pub(super) fn part(&self, k: usize) -> Option<&tree::Part> {
        match Some(&self.mods[k]).filter(|m| m.is_part())?.file()? {
            CachedFile::Part(part) => Some(part),
            _ => None,
        }
    }

    /// Whether the axiom's module is in the graph; and, if it came as another part than `k`, was taken; and states the axiom.
    pub(super) fn may_have(&self, axiom: &RestedOn, k: usize, taken: &[Option<String>]) -> bool {
        self.index.get(&axiom.module).is_some_and(|&j| {
            // (a part that is not read states no axiom)
            let part = (self.mods[j].artifact.as_ref()).filter(|_| self.mods[j].is_part());
            !(self.mods[j].is_part() && part.is_none())
                && part.is_none_or(|part| {
                    let stated = part.head().without_bodies("").unwrap_or_default();
                    (j == k || taken[j].is_some()) && stated.iter().any(|it| it.name == axiom.name)
                })
        })
    }

    /// Whether the cached file of module `k` was read in a lower step's output ([`Below::is_a_steps`]).
    pub(super) fn of_a_step(&self, k: usize) -> bool {
        let m = &self.mods[k];
        let at = (m.cached_at.as_ref()).filter(|_| m.artifact_found() || m.unread.is_some());
        at.is_some_and(|at| at.is_a_steps(&self.plain_below, &m.text.name))
    }

    /// Whether some step states hashes for the file of module `k`. Of a module that is not read, its line says so: what the steps state is in the record's key.
    pub(super) fn is_hashed(&self, k: usize) -> bool {
        let m = &self.mods[k];
        self.of_a_step(k)
            && match &m.unread {
                Some(unread) => !unread.by_its_head,
                None => {
                    *(m.hashes_stated).get_or_init(|| Stated::is_there(&self.below, &m.text.name))
                }
            }
    }

    /// By module: whether it is no part and no hashed file ([`Self::stated`]), and none of those imports it or looked at it, through whatever modules.
    pub(super) fn reached_by_nothing_stated(&self) -> Vec<bool> {
        let mut free = vec![true; self.mods.len()];
        let steps = (0..free.len()).filter(|&k| self.mods[k].is_part() || self.is_hashed(k));
        let mut todo: Vec<usize> = steps.collect();
        // (what stands outside the graph may yet enter it)
        let beneath = (self.front.as_ref()).map(|it| it.0.beneath_the_steps());
        let beneath = |k: usize| beneath.as_ref().map_or([false; 2], |it| it(&self.mods[k]));
        todo.extend((0..free.len()).filter(|&k| beneath(k)[0]));
        while let Some(k) = todo.pop() {
            if std::mem::replace(&mut free[k], false) && !beneath(k)[1] {
                todo.extend(self.imports(k).chain(self.saw(k)));
                let saw = self.mods[k].unread.iter().flat_map(|it| &it.saw);
                todo.extend(saw.filter_map(|module| self.index.get(module)));
            }
        }
        free
    }

    /// Whether the module `name` is of a library that is not at hand ([`crate::plugin::Plugin::at_hand`]).
    fn is_not_at_hand(&self, name: &str) -> bool {
        (self.not_at_hand.iter())
            .any(|root| crate::scope::ModuleExports::seen_whole_from(root, name))
    }

    /// `stopped`, which ended the check of the module `k` from its source. If the module is a lower step's, and a line of it was refused for what it names in a library that is not at hand, the
    /// line may be sound, and the error says what the check lacks.
    pub(super) fn told_of_a_lower_module(
        &self,
        k: usize,
        own: Option<&Own>,
        stopped: ElabError,
    ) -> ElabError {
        use crate::message::{Part, StoppedBy};
        let name = &self.mods[k].text.name;
        if self.asked_for.contains(name) || own.is_some_and(|own| own.holds(name)) {
            return stopped;
        }
        let lower = |b: &Below| b.may_hold(name) && !self.plain_below.contains(&b.dir);
        let wanted = (stopped.message.found().iter()).find_map(|part| match part {
            Part::ImportRefused(it) if StoppedBelow::of(&it.why).is_none() => it.why.module(),
            _ => None,
        });
        match wanted.filter(|module| self.is_not_at_hand(module)) {
            Some(wanted)
                if StoppedBy::of(&stopped) == StoppedBy::Errors && self.below.iter().any(lower) =>
            {
                let library = wanted.split('.').next().unwrap_or_default();
                stopped.told_anew(|refusal| {
                    crate::matter::scope::Finding::ModuleOfALowerStepCheckedAgain {
                        module: found::module(name),
                        library: found::library(library),
                        refusal,
                    }
                })
            }
            _ => stopped,
        }
    }

    /// Why an earlier attempt of this check gave up on the file of the module `k`. After a few such, it is said of every lower step's file: each costs an attempt.
    pub(super) fn why_passed_over(&self, k: usize) -> Option<&crate::artifact::Refused> {
        let m = &self.mods[k];
        let lower = m.is_part() || self.of_a_step(k);
        let all = self.passed_over.len() > 4 && lower && self.reaches_a_part(k);
        let mut of_this_one = (self.passed_over.iter()).filter(|(of, _)| all || *of == m.text.name);
        of_this_one.next().map(|(_, why)| why)
    }

    /// The module `k`, which was left unopened, has been opened, and its file gave the table `exports`.
    pub(super) fn was_opened(
        &self,
        k: usize,
        exports: crate::scope::ModuleExports,
        done: &mut [Option<crate::scope::Loaded>],
        session: (&Table, &Globals),
    ) {
        self.kept_whole.borrow_mut().remove(&k);
        self.views.set_down(k, &exports);
        let file = self.mods[k].file();
        let covered = Covered::among(file.map_or(&[][..], |file| file.head().passes()));
        let mut exports = std::sync::Arc::new(self.supplied(k, exports, covered, done, session));
        // (one table for the view from outside, whoever made it: the scope checker compares tables by address)
        match self.views.held().outside.get_mut(&self.mods[k].text.name) {
            Some(Some(view)) if exports.whole => {
                _ = self
                    .outside
                    .borrow_mut()
                    .insert(k, std::sync::Arc::clone(view))
            }
            Some(Some(view)) => exports = std::sync::Arc::clone(view),
            Some(wanted) => *wanted = Some(self.view(k, &exports, "")),
            None => {}
        }
        let waited = self.sets_to_come.borrow_mut().remove(&k);
        for (importer, late) in waited.into_iter().flatten() {
            let set = self.view(k, &exports, &self.mods[importer].text.name);
            assert!(late.set.set(set).is_ok(), "a module is opened once");
        }
        done[k] = Some(Ok(exports));
    }

    pub(super) fn with_its_imports(&self, mut all: Imports) -> Imports {
        let numbers: Vec<u32> = (self.mods.iter().map(|m| all.number(&m.text.name))).collect();
        // (by module: the last that was seen to import it)
        let mut met = vec![usize::MAX; self.mods.len()];
        for (k, m) in self.mods.iter().enumerate() {
            let new = (self.imports(k)).filter(|&i| std::mem::replace(&mut met[i], k) != k);
            all.set(&m.text.name, new.map(|i| numbers[i]).collect());
        }
        all
    }

    /// Per module, whether `k` reaches it through imports; `k` itself is reached.
    pub(super) fn reaches(&self, k: usize) -> Vec<bool> {
        let mut reached = vec![false; self.mods.len()];
        let mut todo = vec![k];
        while let Some(i) = todo.pop() {
            if !std::mem::replace(&mut reached[i], true) {
                todo.extend(self.imports(i));
            }
        }
        reached
    }

    pub(super) fn load(
        src: &str,
        cst: &Cst,
        toks: &Tokens,
        entry: &str,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
        below: &Lower,
        opts: &CheckOptions,
    ) -> DepGraph {
        let mut g = DepGraph::empty(opts);
        g.lies_over((below, false), cache, resolve);
        g.add_entry(src, cst, toks, entry, resolve, cache);
        g
    }

    /// In a check that holds a part: what the lower steps state that the items of module `k` rest on, if its checked file lies in a lower
    /// step's directory and some step states it. A file for which this is `Some` is HASHED, and that is THE ONE SWITCH of
    /// [`crate::carried`]'s rule. It is asked ONCE in the turn of a module that is read, by the loop. With the value in hand the judge skips what the file read of
    /// a module that came as a part ([`SoFar::not_asked`]); the same value goes to the loader, which makes the hash again and refuses the
    /// file unless it is among those stated ([`load_on_trust`], or item by item: [`below::Stated::holds`]).
    pub(super) fn stated(&self, k: usize) -> Option<below::Stated> {
        match self.over_parts && self.is_hashed(k) {
            true => {
                let m = &self.mods[k];
                let of = |tie: &str| Stated::of(&self.below, &m.text.name, tie);
                let tie = |it: crate::artifact::Head<'_>| Stated::tie(it.content(), it.rests_on());
                match &m.unread {
                    Some(unread) => Some(of(&unread.tie)?.held_to(unread.list)),
                    None => (m.fetched(|it| it.stated.take()))
                        .unwrap_or_else(|| of(&tie(m.artifact.as_ref()?.head()))),
                }
            }
            false => None,
        }
    }

    /// The head of the file below that [`DepGraph::take_lower_files_from_below`] may later take for the module `name`, whose file at its visit is
    /// `read`. `None` unless the check could hold a part, `read` is a marker that retires a file which failed to load, and a lower step states a
    /// hash for the module. The visit reads from it the paths of the text and the `use` leaves that nothing uses. Whether the file replaces the
    /// marker waits for the whole graph.
    fn file_that_may_come_late(&self, name: &str, read: Option<&CachedFile>) -> Option<CachedFile> {
        if !self.over_parts
            || !read.is_some_and(|file| retires_a_file_that_failed_to_load(file.head()))
            || !a_lower_step_answers_for(&self.below, name)
        {
            return None;
        }
        let (_, lower) = below::read_below(&self.below, name, true, self.allow_holes)?;
        lower.ok().filter(|file| file.head().part().is_none())
    }

    /// Takes the file below for the one case that a module's visit leaves ([`read_for_the_visit`]): a marker in the own directory that retires a
    /// file which failed to load, where the module reaches a part. Only the whole graph can tell that. To be called
    /// once the graph is whole, before the loop comes to the modules that are still to be admitted. (What the file states of the text, its paths
    /// and the leaves that nothing uses, the visit has taken already: [`DepGraph::file_that_may_come_late`].)
    pub(super) fn take_lower_files_from_below(&mut self) {
        if !self.over_parts {
            return;
        }
        for k in self.with_markers.clone() {
            let m = &self.mods[k];
            if self.place[k] < self.admitted_upto || m.is_part() || m.lies_below() {
                continue;
            }
            // (A marker that took the place of a file which failed to LOAD is there to keep that file out of this run, so that the module is
            // made from its text: [`retire_artifact`]. It stays in force where that can be done. Where the module reaches a part it cannot,
            // since nothing can be named through a part: there the file below is tried again, as in a check from nothing.)
            if !(m.artifact.as_ref()).is_some_and(|f| retires_a_file_that_failed_to_load(f.head()))
                || !self.reaches_a_part(k)
            {
                continue;
            }
            let name = &m.text.name;
            if !a_lower_step_answers_for(&self.below, name) {
                continue;
            }
            // (the whole file, not its head alone)
            let Some((at, read)) = below::read_below(&self.below, name, false, self.allow_holes)
            else {
                continue;
            };
            // (as [`DepGraph::visit_named`] settles what it read)
            let (artifact, unusable) = match read {
                Err(Err(_)) => (None, Some(NO_ARTIFACT.to_string())),
                Err(Ok(why)) => (None, Some(why)),
                Ok(file) if file.head().part().is_some() => {
                    (None, Some(A_PART_LIES_THERE.to_string()))
                }
                Ok(file) => (Some(file), None),
            };
            let m = &mut self.mods[k];
            m.artifact_intact = artifact.as_ref().and_then(CachedFile::intact);
            (m.artifact, m.artifact_unusable, m.cached_at) = (artifact, unusable, Some(at));
        }
    }

    fn note_its_marker(&mut self, k: usize) {
        let file = self.mods[k].artifact.as_ref();
        let retires = file.is_some_and(|it| retires_a_file_that_failed_to_load(it.head()));
        self.with_markers.extend(retires.then_some(k));
    }

    /// Whether module `k`, whose turn it is, reaches through imports a module that came as a part.
    pub(super) fn note_whether_it_reaches_a_part(&self, k: usize) -> bool {
        let mut noted = self.over_a_part.borrow_mut();
        let so = self.over_parts
            && (self.mods[k].is_part() || self.imports(k).any(|i| noted.contains(&i)));
        noted.extend(so.then_some(k));
        so
    }

    /// [`standing::Front::held_over`] of module `k`'s cached file, which is read whole, and the modules `parts`.
    pub(super) fn held_over(
        &mut self,
        k: usize,
        parts: &[usize],
        resolve: &mut Resolve<'_>,
    ) -> bool {
        let m = &self.mods[k];
        let file = (m.artifact.as_ref()).filter(|_| !parts.is_empty());
        let sum = file.and_then(|file| below::mark_of(file.bytes()));
        let a_steps = self.of_a_step(k);
        let (Some(sum), Some((front, _))) = (sum, &mut self.front) else {
            return false;
        };
        let parts: Vec<&str> = parts.iter().map(|&j| &*self.mods[j].text.name).collect();
        front.held_over((&m.text.name, &sum, a_steps), &parts, resolve)
    }

    /// Whether module `k`, whose turn it is, reaches through imports a module whose file in this run is in part; and one whose file lies at its second place.
    pub(super) fn note_what_files_it_reaches(
        &self,
        k: usize,
        content: &[Option<String>],
    ) -> [bool; 2] {
        let (mut over, m) = ([false; 2], &self.mods[k]);
        for i in self.imports(k).filter(|_| self.has_second_places) {
            let (import, [in_part, second]) = (&self.mods[i], self.mods[i].over_files.get());
            over[0] |= in_part || import.filed_in_part.get() && content[i].is_some();
            over[1] |= second || import.at_its_second_place.get() && content[i].is_some();
        }
        m.over_files.set(over);
        over
    }

    /// Whether the check carries, and `k` imports a module whose file serves this byte budget alone. A step above may get `k` without that module, so what it gets is to say so too.
    pub(super) fn carries_over_bytes_alone(&self, k: usize, opts: &CheckOptions) -> bool {
        opts.carry.is_some() && self.imports(k).any(|i| self.mods[i].bytes_alone.get())
    }

    /// The file at the second place of the module `name`, if the run goes by such places, and the file is of this build and of the text with the hash `source`.
    pub(super) fn file_at_its_second_place(
        &self,
        (name, source): (&str, &str),
        cache: &Cache,
    ) -> Option<(ReadFrom, CachedFile)> {
        let place = (self.has_second_places).then(|| ReadFrom::second_place(cache, name))?;
        let file = CachedFile::read(&place, self.leave_unopened, self.allow_holes).ok()?;
        (file.is_of(source) && file.head().part().is_none()).then_some((place, file))
    }

    /// From now on this is the cached file of module `k`, whose turn is to begin again.
    pub(super) fn goes_by_another_file(
        &mut self,
        k: usize,
        (at, file): (ReadFrom, CachedFile),
        resolve: &mut Resolve<'_>,
    ) {
        let m = &mut self.mods[k];
        m.facts.unused = unused_by_its_file(Some(&file), false, &m.source_hash, &m.text, resolve);
        (m.artifact_intact, m.kept) = (file.intact(), None);
        m.for_its_turn.take();
        (m.artifact, m.artifact_unusable, m.cached_at) = (Some(file), None, Some(at));
        self.note_its_marker(k);
        self.settle_the_idle_lines(k, resolve);
    }

    /// Puts `file`, which this run has made of module `k`, at [`DepModule::place`]; if that is the first place, a run with second places removes what lies at the second. It says whether it wrote. `holes`: the module has a hole or reaches one, under the flag.
    pub(super) fn put(
        &self,
        k: usize,
        cache: &Cache,
        file: &[u8],
        (in_part, holes): (bool, bool),
    ) -> std::io::Result<bool> {
        let m = &self.mods[k];
        let (first, second) = (
            cache.path_of(&m.text.name),
            cache.second_place_of(&m.text.name),
        );
        let lies_at = |at: &std::path::Path| std::fs::read(at).is_ok_and(|old| old == file);
        let folder_of = |at: &std::path::Path| at.parent().map_or(Ok(()), std::fs::create_dir_all);
        // (A file in part is written only where it has moved. A module with a refusal is often made again; two runs may be at one directory, and a host may go by the files' dates.)
        let is_first = (in_part || m.at_its_second_place.get()) && lies_at(&first);
        if is_first {
            m.at_its_second_place.set(false);
        }
        if self.has_second_places && !m.at_its_second_place.get() {
            let _ = std::fs::remove_file(&second);
        }
        if is_first || m.at_its_second_place.get() && lies_at(&second) {
            return Ok(false);
        }
        // (A file in part of this text, which a file over holes replaces, is kept at the second place if that is free: a run without the flag may have made it.)
        let of_use = |old: &CachedFile| {
            let h = old.head();
            h.in_part() && !h.states_holes() && !m.lies_below() && old.is_of(&m.source_hash)
        };
        if self.allow_holes && holes && m.artifact.as_ref().is_some_and(of_use) {
            let _ = folder_of(&second).and_then(|()| std::fs::hard_link(&first, &second));
        }
        let place = m.place(cache);
        folder_of(&place)?;
        crate::atomic_write::write_atomic(&place, file).map(|()| true)
    }

    /// The same at any time, by a walk.
    pub(super) fn reaches_a_part(&self, k: usize) -> bool {
        (self.reaches(k).iter().zip(&self.mods))
            .any(|(reached, module)| *reached && module.is_part())
    }

    /// Says in which directories checked files, and parts of modules, are looked for beneath the cache
    /// ([`CheckOptions::cache_below`]). Without a cache nothing is read from them.
    /// Whether the check could hold a part is settled here too, before the first module is visited ([`DepGraph::over_parts`]).
    pub(super) fn lies_over(
        &mut self,
        (below, carries): (&Lower, bool),
        cache: Option<&Cache>,
        resolve: &mut Resolve<'_>,
    ) {
        self.below = below.clone();
        self.has_second_places = !self.allow_holes && !carries;
        self.plain_below = below.plain();
        self.tree.below = cache.map_or_else(Lower::default, |_| below.clone());
        // (whoever prints asks who may name a child at which a library is mounted)
        self.tree.lines_above_the_mounted(resolve);
        self.not_at_hand = resolve.plugins().absent().iter().cloned().collect();
        // (a step that carries holds the lower steps' files as one does that lacks a library)
        self.over_parts = !self.tree.below.is_empty() && (carries || !self.not_at_hand.is_empty());
        // (there a step's file goes before a plain directory's, as before the own directory's)
        if self.over_parts {
            self.below = below.with_last(|b| self.plain_below.contains(&b.dir));
        }
    }

    /// Notes that `file` is what this run has put at module `k`'s place in the cache.
    pub(super) fn wrote(&self, k: usize, file: &[u8]) {
        let line = crate::artifact::seal_of(file).map(<[u8]>::to_vec);
        (self.heads_written.borrow_mut()).extend(line.map(|line| (k, line)));
        self.note_the_sum(k, file);
    }

    fn note_the_sum(&self, k: usize, file: &[u8]) {
        let sum = below::mark_of(file).filter(|_| self.goes_by_the_record);
        self.sums.borrow_mut().extend(sum.map(|it| (k, it)));
    }

    pub(super) fn empty(opts: &CheckOptions) -> DepGraph {
        let stack = opts.limits.stack;
        stack.check_thread();
        DepGraph {
            allow_holes: opts.allow_holes,
            kernel: opts.kernel.map(|it| it.name),
            added_natives: files::added_natives(opts.natives),
            budget: stack,
            mods: Vec::new(),
            heads: Default::default(),
            heads_of: 0,
            index: ByName::new(),
            stated: Default::default(),
            tree: tree::Tree::new(stack),
            outside: Default::default(),
            nodes: Default::default(),
            passes: Default::default(),
            entry_begins: Vec::new(),
            entry_begins_by_lines: 0,
            entry_edges: Vec::new(),
            entry_written: 0,
            looks_up_late: false,
            sets_wait: false,
            lost_beneath: Vec::new(),
            dropped: Vec::new(),
            settled_anew: false,
            mentions: Vec::new(),
            entry: None,
            back_to_entry: false,
            order: Vec::new(),
            place: Vec::new(),
            in_order: (0, 0),
            with_markers: Vec::new(),
            lost_files: Vec::new(),
            done: Vec::new(),
            artifact_hash: Vec::new(),
            ranks: None,
            over_parts: false,
            leave_unopened: false,
            named: None,
            session_wanted: false,
            lists_were_held: false,
            over_a_part: Default::default(),
            has_second_places: false,
            passed_over: Vec::new(),
            goes_by_the_record: false,
            plain_below: Vec::new(),
            not_at_hand: Vec::new(),
            front: None,
            rests_as_said: Default::default(),
            refused_late: Vec::new(),
            shown_above: Ok(Default::default()),
            shown_through: Default::default(),
            asked_for: Default::default(),
            unopened: Vec::new(),
            met_for_opening: Default::default(),
            views: Default::default(),
            sets_to_come: Default::default(),
            reach_pieces: Default::default(),
            shown: Default::default(),
            lists_gone: Default::default(),
            links: Default::default(),
            by_number: Vec::new(),
            heads_written: Default::default(),
            heads_for_an_interface: Default::default(),
            sums: Default::default(),
            stopped_by_its_text: Default::default(),
            export_hash: Vec::new(),
            left_for_other_limits: Default::default(),
            rests_on_holes: RestsOn::default(),
            reach_a_hole: Default::default(),
            may_rest_on_a_hole: Default::default(),
            told: Told::default(),
            loader: None,
            admitted_upto: 0,
            again: None,
            parked: Vec::new(),
            asker: None,
            laid_out_from: None,
            order_made_anew: false,
            some_waited: false,
            kept_whole: Default::default(),
            for_visits: None,
            workers: None,
            for_turns: None,
            below: Lower::default(),
        }
    }

    /// Make `src` (module `entry`) the graph's ENTRY file: load the modules that its imports
    /// reach, and record the imports as the entry's edges.
    fn add_entry(
        &mut self,
        src: &str,
        cst: &Cst,
        toks: &Tokens,
        entry: &str,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        // (that a chain of `mod` lines leads to a file was seen before this: [`resolver_for`]. It is walked again here
        // so that the headers on it are among those that this check is known to rest on)
        if resolve.project().is_some() {
            let _ = self.tree.unlisted(entry, false, resolve);
        }
        let header = tree::Header::of_cst(src, toks, cst);
        // (where a module's children are given, as a plug-in's may be, `mod` lines decide nothing)
        let children = resolve.children_given(entry);
        self.tree
            .seed(entry, children.as_ref().unwrap_or(&header.mods));
        self.stated = Default::default();
        let (begins, marks) = self.begun_with(&header, entry, resolve);
        self.entry_begins_by_lines = marks.len();
        self.entry_begins = marks;
        // (what the text names by a path is known once it is read: [`DepGraph::go_by_the_entrys_paths`])
        self.add_edges(begins, entry, resolve, cache);
    }

    /// The modules that the paths of `header`, the header of the module `from`, begin with ([`tree::Tree::find`]): each
    /// as written, once, in source order, with the place of the first path that begins with it, and why it cannot
    /// be named if it cannot. The built-in modules are among them. Beside it, for each: as written, and whether its
    /// `mod` line is marked `pub` ([`tree::Found::public`]).
    #[allow(clippy::type_complexity)]
    fn begun_with(
        &mut self,
        header: &tree::Header,
        from: &str,
        resolve: &mut Resolve<'_>,
    ) -> (Vec<(Link, Span, Result<(), WhyNot>)>, Vec<(Link, bool)>) {
        Self::begun_among(&self.tree.find_all(header, from, resolve))
    }

    /// [`DepGraph::begun_with`], given what [`tree::Tree::find_all`] found for the header, path by path.
    #[allow(clippy::type_complexity)]
    fn begun_among(
        found: &[tree::Found],
    ) -> (Vec<(Link, Span, Result<(), WhyNot>)>, Vec<(Link, bool)>) {
        let mut out: Vec<(Link, Span, Result<(), WhyNot>)> = Vec::new();
        let mut marks: Vec<(Link, bool)> = Vec::new();
        let mut place: crate::hash::TextMap<&str, usize> = Default::default();
        for found in found {
            for (written, public, make) in found.links() {
                // (the leaves of a line stand together)
                let last = marks.len().checked_sub(1);
                let last = last.filter(|at| marks[*at].0.written == *written);
                match last.as_ref().or_else(|| place.get(&**written)) {
                    Some(&known) => marks[known].1 &= public,
                    None => {
                        place.insert(written, marks.len());
                        let (link, may) = make();
                        marks.push((link.clone(), public));
                        out.push((link, found.at, may));
                    }
                }
            }
        }
        (out, marks)
    }

    /// The modules that `mentioned`, dotted names in the text of the module `from`, lead to ([`tree::Tree::find_mentioned`]), whose header is `header`: a
    /// term may name an item by its module's whole path, with no `use` line, or by a path that goes down from a
    /// qualifier. Each once, as [`DepGraph::begun_with`]
    /// gives them, less `from` itself and those from which a line of the header takes.
    fn mentioned_in(
        &mut self,
        header: &tree::Header,
        mentioned: &[tree::UsePath],
        from: &str,
        resolve: &mut Resolve<'_>,
    ) -> Vec<(Link, Span, Result<(), WhyNot>)> {
        let found = self.tree.find_all(header, from, resolve);
        self.mentioned_among(header, mentioned, &found, from, resolve)
    }

    /// [`DepGraph::mentioned_in`], given what [`tree::Tree::find_all`] found for `header`, path by path. Call it before another header is walked: the
    /// tree goes by what its last walk noted ([`tree::Tree::find_mentioned`]).
    fn mentioned_among(
        &mut self,
        header: &tree::Header,
        mentioned: &[tree::UsePath],
        found: &[tree::Found],
        from: &str,
        resolve: &mut Resolve<'_>,
    ) -> Vec<(Link, Span, Result<(), WhyNot>)> {
        let mut out: Vec<(Link, Span, Result<(), WhyNot>)> = Vec::new();
        if mentioned.is_empty() {
            return out;
        }
        let lines = found.chunk_by(|a, b| a.written == b.written);
        let mut known = crate::hash::TextSet::from_iter(lines.map(|it| it[0].written.clone()));
        for led in (self.tree).find_mentioned(header, mentioned, found, from, resolve) {
            for (written, _, make) in led.links() {
                if !known.contains(written)
                    && let (link, may) = make()
                    && link.module() != from
                {
                    known.insert(link.written.clone());
                    out.push((link, led.at, may));
                }
            }
        }
        out
    }

    /// Loads the modules that were only mentioned ([`DepGraph::mentioned_in`]), and makes edges of the mentions. It is called when the
    /// walk of the `use` lines has ended, for the mentions that checked files state; and while the checking loop runs, when a text has been read
    /// ([`DepGraph::settle_the_mentions_late`]). No `use` line is refused as a cycle for a mention's sake: each mentioned module is loaded as a
    /// root is, with nobody on the way to it but the entry, `entry`. Then the mentions of the graph's modules are gone through in the order of the names, and one
    /// becomes an edge unless the module that it names reaches the one that it stands in, over the `use` lines and the mentions taken
    /// before it. (The entry's are all taken: nothing of the graph has an edge to it. So of two files that mention each other, which one
    /// is refused goes by where the run begins, as for two that `use` each other.) One that is not taken is an edge that failed, which is
    /// told only if the text really asks for the module. Last, the order of what has not been admitted yet is put right, dependencies first.
    fn settle_the_mentions(
        &mut self,
        entry: Option<&str>,
        index: &mut ByName,
        stack: &mut Way,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        // (that flag is for the entry's own import lines: a mention which leads back to the entry fails in silence, like any other)
        let (back_to_entry, first_new) = (self.back_to_entry, self.mods.len());
        let was_in_order = self.in_order == (first_new, self.dropped.len());
        let mut loaded: Vec<Mention<usize>> = match self.asker {
            Some(_) => Vec::new(),
            None => std::mem::take(&mut self.parked),
        };
        let mut asked = 0;
        loop {
            if let Some(ahead) = &self.for_visits {
                let new = self.mentions[asked..].iter().rev().filter(|m| m.to.is_ok());
                let new = (new.map(|m| m.written.module())).filter(|it| !index.contains_key(*it));
                ahead.wanted(new.map(|it| (it.clone(), false)).collect());
            }
            let Some(m) = self.mentions.pop() else { break };
            asked = self.mentions.len();
            let writer = m.from.map(|k| self.mods[k].text.name.clone());
            let writer = writer.as_deref().or(entry);
            let to =
                (m.to).and_then(|()| self.follow(&m.written, writer, index, stack, resolve, cache));
            loaded.push(Mention {
                from: m.from,
                written: m.written,
                at: m.at,
                to,
            });
        }
        self.back_to_entry = back_to_entry;
        if self.laid_out_from.is_some() {
            self.cut_by_names(first_new, index);
        }
        if loaded.is_empty() {
            return;
        }
        // Whether some mention leads to a module that has not had its turn. If none does, no mention can close a cycle, and the order stands.
        let some_wait = (loaded.iter()).any(|m| matches!(m.to, Ok(d) if !self.mods[d].turn_over));
        let by_names = |g: &DepGraph, loaded: &mut Vec<Mention<usize>>| {
            let name_of = |k: Option<usize>| k.map(|k| g.mods[k].text.name.clone());
            loaded.sort_by_cached_key(|m| (name_of(m.from), m.written.clone()));
        };
        by_names(self, &mut loaded);
        let before: Vec<(usize, usize)> = (loaded.iter().filter_map(|m| m.from))
            .map(|k| (k, self.mods[k].edges.len()))
            .collect();
        let (entrys_before, mut dropped_before) = (self.entry_edges.len(), self.dropped.len());
        // Which of the mentions on a cycle fails must not hang on which of them was found first: a check from nothing finds them turn by turn, and
        // one over the cache has at load those that the checked files state. So if one of these fails as a cycle, they are taken back, and
        // settled anew together with the mentions that became edges earlier, of the modules that have not had their turn: a module on a
        // cycle with these has not, since it waits for one of them. (An edge that failed for another reason than a cycle stays as it
        // is. Where none of these fails, a settling of all would end as this one has: with these the graph has no cycle, so all that is
        // taken would be taken, and what failed earlier failed over edges that stand before it by name, which would be taken again.)
        // (Mostly they close no cycle, and one walk shows that for all. What stands before the asker in the order does not reach it.)
        self.take_in_order(&loaded, false);
        let from = self.asker.map_or(self.admitted_upto, |k| self.place[k]);
        let writers = before.iter().map(|it| it.0);
        let mut a_cycle = some_wait && self.dependencies_first(writers, from).1;
        if a_cycle {
            self.take_back(&before, (entrys_before, dropped_before));
            a_cycle = self.take_in_order(&loaded, true).is_some();
        }
        if a_cycle {
            self.take_back(&before, (entrys_before, dropped_before));
            if self.asker.is_some() {
                return self.parked.append(&mut loaded);
            }
            self.settled_anew = true;
            let mut earlier: Vec<Mention<usize>> = Vec::new();
            let mut still_to_come: Vec<usize> = self.order[self.admitted_upto..].to_vec();
            still_to_come.retain(|&j| !self.mods[j].is_begun);
            for j in still_to_come {
                let written = self.mods[j].written;
                for (written, at, to) in self.mods[j].edges.drain(written..).collect::<Vec<_>>() {
                    let to = match to {
                        Err(why) if !matches!(*why, WhyNot::Cycle { .. }) => {
                            self.mods[j].edges.push((written, at, Err(why)));
                            continue;
                        }
                        Ok(d) => Ok(d),
                        Err(_) => {
                            let writer = self.mods[j].text.name.clone();
                            self.follow(&written, Some(&writer), index, stack, resolve, cache)
                        }
                    };
                    earlier.push(Mention {
                        from: Some(j),
                        written,
                        at,
                        to,
                    });
                }
            }
            loaded.extend(earlier);
            by_names(self, &mut loaded);
            // No mention fails for the sake of an edge that only a checked file states: the text may not be read so any more. Such a module's paths are set
            // aside until its text is read, as in a check from nothing, and the others are settled without them.
            loop {
                let before: Vec<(usize, usize)> = (loaded.iter().filter_map(|m| m.from))
                    .map(|k| (k, self.mods[k].edges.len()))
                    .collect();
                let in_doubt = self.take_in_order(&loaded, true).unwrap_or_default();
                if in_doubt.is_empty() {
                    break;
                }
                self.take_back(&before, (entrys_before, dropped_before));
                let of_those =
                    |m: &mut Mention<usize>| m.from.is_some_and(|k| in_doubt.contains(&k));
                (self.dropped).extend(loaded.extract_if(.., of_those).filter_map(|m| m.to.ok()));
                for k in in_doubt {
                    self.without_the_paths_of_its_file(k, ON_A_CYCLE);
                }
                dropped_before = self.dropped.len();
            }
        }
        for m in loaded.iter().filter(|_| self.laid_out_from.is_some()) {
            if let (Some(k), Ok(d)) = (m.from, &m.to) {
                let came = self.imports(k).any(|i| i == *d);
                let all = &mut self.mods[k].came_late;
                match came {
                    true => all.extend((!all.contains(d)).then_some(*d)),
                    false => all.retain(|it| it != d),
                }
            }
        }
        // (by name, however many times a module's mentions were added to)
        let mut writers: Vec<usize> = loaded.iter().filter_map(|m| m.from).collect();
        writers.dedup();
        for k in writers {
            let written = self.mods[k].written;
            self.mods[k].edges[written..].sort_by(|a, b| a.0.cmp(&b.0));
        }
        self.some_waited |= some_wait;
        let asker = self.asker.filter(|_| was_in_order);
        if some_wait && !asker.is_some_and(|k| self.comes_after_what_it_reaches(k, first_new)) {
            self.put_in_order();
        }
    }

    /// Which `use` line of a cycle fails goes by where the visit entered the cycle. For the modules from `first` on, which paths have fetched, the schedule would decide that. So there
    /// the lines are taken in the order of the modules' names, and one fails if it closes a cycle.
    fn cut_by_names(&mut self, first: usize, index: &ByName) {
        let closed = |(_, _, to): &Edge| match to.as_ref().map_err(|why| &**why) {
            Err(WhyNot::Cycle { module, on, .. }) if on.len() > 1 => index.get(module).copied(),
            _ => None,
        };
        // (of a line that leads back to the entry file, the way by which the visit came is left out)
        for m in &mut self.mods[first..] {
            for (_, _, to) in &mut m.edges[..m.written] {
                if let Err(WhyNot::Cycle { words, on, .. }) = to.as_mut().map_err(|why| &mut **why)
                    && self.entry.as_ref() == on.first()
                {
                    on.drain(1..on.len() - 1);
                    let round = on
                        .iter()
                        .chain(&on[..1])
                        .map(|it| crate::names::written(it));
                    *words = format!("{A_CYCLE}{}", Vec::from_iter(round).join(" → "));
                }
            }
        }
        let mut new = Vec::from_iter(first..self.mods.len());
        let lines = |m: &DepModule| m.edges[..m.written].iter().any(|it| closed(it).is_some());
        if !new.iter().any(|&k| lines(&self.mods[k])) {
            return;
        }
        new.sort_by_key(|&k| &self.mods[k].text.name);
        let mut all = Vec::new();
        for k in new {
            let m = &mut self.mods[k];
            for (at, edge) in m.edges[..m.written].iter_mut().enumerate() {
                if let Some(d) = edge.2.as_ref().ok().copied().or_else(|| closed(edge)) {
                    edge.2 = Err(WhyNot::whole(String::new()).into());
                    all.push((k, at, d));
                }
            }
        }
        for (k, at, d) in all {
            let cycle = self.way_to(d, k, false).map(|way| {
                let on = Vec::from_iter(way.iter().map(|&j| self.mods[j].text.name.clone()));
                let round = on
                    .iter()
                    .chain(&on[..1])
                    .map(|it| crate::names::written(it));
                WhyNot::Cycle {
                    words: format!("{A_CYCLE}{}", Vec::from_iter(round).join(" → ")),
                    module: on[0].clone(),
                    on,
                    may_lack_a_mod_line: false,
                }
            });
            self.mods[k].edges[at].2 = cycle.map_or(Ok(d), |why| Err(why.into()));
        }
        self.put_in_order();
    }

    /// What has not been admitted yet is put in order again, dependencies first. (What has entered since the order was laid out, and is needed by nothing, comes last, by name.)
    fn put_in_order(&mut self) {
        self.order_made_anew = true;
        let mut tail = self.order.split_off(self.admitted_upto);
        if self.laid_out_from.is_some() {
            tail.sort_by_key(|&k| (self.mods[k].laid_out_at, &self.mods[k].text.name));
        }
        let (tail, _) = self.dependencies_first(tail, self.admitted_upto);
        tail.into_iter().for_each(|k| self.comes_next(k));
        self.in_order = (self.mods.len(), self.dropped.len());
    }

    fn comes_next(&mut self, k: usize) {
        self.place.resize(self.mods.len(), usize::MAX);
        self.place[k] = self.order.len();
        self.order.push(k);
    }

    /// [`DepGraph::put_in_order`], where the order was right until the module `k` got edges and the modules from `first_new` on entered: what `k` reaches and stands behind it
    /// is moved before it. `false`: that would not place all that entered, and nothing was moved.
    fn comes_after_what_it_reaches(&mut self, k: usize, first_new: usize) -> bool {
        let (from, new) = (self.place[k], self.mods.len() - first_new);
        let (mut moved, _) = self.dependencies_first([k], from);
        // (if only late modules stand from `k` on, nothing that was laid out needs it, and there the names decide)
        let late = |&j: &usize| self.mods[j].laid_out_at == u32::MAX;
        if moved.iter().filter(|&&j| j >= first_new).count() < new
            || new > 0 && self.order[from..].iter().rev().all(late)
        {
            return false;
        }
        let last = moved.iter().fold(from, |last, &j| last.max(self.place[j]));
        moved.iter().for_each(|&j| self.place[j] = usize::MAX);
        let others = self.order[from..=last].iter();
        moved.extend(others.filter(|&&j| self.place[j] != usize::MAX));
        for (at, j) in (from..).zip(moved) {
            (self.order[at], self.place[j]) = (j, at);
        }
        self.in_order.0 = self.mods.len();
        #[cfg(debug_assertions)]
        {
            let (order, anew) = (self.order.clone(), self.order_made_anew);
            self.put_in_order();
            assert_eq!(order, self.order, "the order differs from one made anew");
            self.order_made_anew = anew;
        }
        true
    }

    /// `roots` and what they reach, dependencies first, but for what stands before the place `from` in the order; and whether some edge among them closes a cycle.
    fn dependencies_first(
        &self,
        roots: impl IntoIterator<Item = usize>,
        from: usize,
    ) -> (Vec<usize>, bool) {
        let (mut met, mut placed) = (vec![false; self.mods.len()], vec![false; self.mods.len()]);
        let (mut order, mut a_cycle) = (Vec::new(), false);
        for root in roots {
            // (a module, and how many of its edges have been followed)
            let mut way: Vec<(usize, usize)> = vec![(root, 0)];
            while let Some((k, next)) = way.pop() {
                if next == 0 && (self.place[k] < from || std::mem::replace(&mut met[k], true)) {
                    a_cycle |= met[k] && !placed[k];
                    continue;
                }
                match self.mods[k].comes_after(next) {
                    Some(to) => {
                        way.push((k, next + 1));
                        way.extend(to.map(|d| (d, 0)));
                    }
                    None => {
                        placed[k] = true;
                        order.push(k);
                    }
                }
            }
        }
        (order, a_cycle)
    }

    /// Makes edges of the mentions `loaded`, one by one as they stand. One becomes an edge that failed if the module that it names reaches the one that
    /// it stands in, over the `use` lines and the mentions taken before it. `None` if none failed so. Otherwise the modules that have an edge which only a checked file states
    /// ([`PathsFrom::ItsFile`]) on the way of a failed mention that has no other way; empty if each failure has a way without such edges. Without `asks` none fails.
    fn take_in_order(&mut self, loaded: &[Mention<usize>], asks: bool) -> Option<Vec<usize>> {
        let mut a_cycle: Option<Vec<usize>> = None;
        for m in loaded {
            let (dep, at, r) = (m.written.clone(), m.at, m.to.clone());
            // (nothing of the graph has an edge to the entry)
            let Some(k) = m.from else {
                self.entry_edges.push((dep, at, r.map_err(Box::new)));
                continue;
            };
            let r = r.and_then(|d| match asks && self.leads_to(d, k) {
                // (The module was loaded for this mention alone, perhaps. The edge fails, so it counts as one that was dropped: if nothing
                // else reaches the module, its report is listed apart.)
                true => {
                    let in_doubt = a_cycle.get_or_insert_default();
                    self.dropped.push(d);
                    let module = self.mods[d].text.name.clone();
                    let way = self.way_to(d, k, true).unwrap_or_else(|| {
                        let way = self.way_to(d, k, false).expect("it leads there");
                        let unsure =
                            |step: &&[usize]| !self.known_imports(step[0]).any(|j| j == step[1]);
                        in_doubt.extend(way.windows(2).filter(unsure).map(|step| step[0]));
                        way
                    });
                    let on: Vec<String> = (way.into_iter())
                        .map(|j| self.mods[j].text.name.clone())
                        .collect();
                    #[cfg(test)]
                    CYCLES_THAT_MENTIONS_CLOSE.with_borrow_mut(|all| all.push(on.clone()));
                    Err(WhyNot::Cycle {
                        words: format!(
                            "{A_CYCLE}`{}` already needs this module, `{}`",
                            crate::names::written(&module),
                            crate::names::written(&self.mods[k].text.name)
                        ),
                        module,
                        on,
                        may_lack_a_mod_line: false,
                    })
                }
                false => Ok(d),
            });
            self.mods[k].edges.push((dep, at, r.map_err(Box::new)));
        }
        a_cycle
    }

    /// Undoes [`DepGraph::take_in_order`], given how many edges there were before it: of the writers, of the entry, and in `dropped`.
    fn take_back(&mut self, writers: &[(usize, usize)], (entrys, dropped): (usize, usize)) {
        for &(k, edges) in writers {
            self.mods[k].edges.truncate(edges);
        }
        self.entry_edges.truncate(entrys);
        self.dropped.truncate(dropped);
    }

    /// Whether the module `from` is `to`, or reaches it over the edges.
    fn leads_to(&self, from: usize, to: usize) -> bool {
        let (mut todo, mut met) = (vec![from], vec![false; self.mods.len()]);
        while let Some(k) = todo.pop() {
            if k == to {
                return true;
            }
            if !std::mem::replace(&mut met[k], true) {
                todo.extend(self.imports(k));
            }
        }
        false
    }

    /// [`DepGraph::imports`], less those that only the module's checked file states ([`PathsFrom::ItsFile`]).
    fn known_imports(&self, k: usize) -> impl Iterator<Item = usize> + '_ {
        let m = &self.mods[k];
        let known = match m.facts.paths_from {
            PathsFrom::ItsFile => &m.edges[..m.written],
            _ => &m.edges[..],
        };
        (known.iter().filter_map(|(_, _, r)| r.as_ref().ok()))
            .chain(&m.looked_at)
            .copied()
    }

    /// A way from the module `from` to `to` over the edges, or, if `known`, over those of [`DepGraph::known_imports`]: both ends in it, each module before one that it imports. Of several
    /// ways it gives one, and which one goes by the order of the edges alone. `None`: there is no way.
    fn way_to(&self, from: usize, to: usize, known: bool) -> Option<Vec<usize>> {
        // (for each module that was met, the one from which it was met; for `from`, itself)
        let mut met_from: Vec<Option<usize>> = vec![None; self.mods.len()];
        met_from[from] = Some(from);
        let mut todo = vec![from];
        while let Some(k) = todo.pop().filter(|&k| k != to) {
            let mut meet = |d: usize| {
                if met_from[d].is_none() {
                    met_from[d] = Some(k);
                    todo.push(d);
                }
            };
            match known {
                true => self.known_imports(k).for_each(&mut meet),
                false => self.imports(k).for_each(&mut meet),
            }
        }
        met_from[to]?;
        let mut way = vec![to];
        while let Some(before) = met_from[way[way.len() - 1]].filter(|_| way[way.len() - 1] != from)
        {
            way.push(before);
        }
        way.reverse();
        Some(way)
    }

    /// [`DepGraph::add_entry`] for an entry whose import lines are given as data (each module's
    /// name as written and where): what a front end with no concrete tree of antt's hands over
    /// (session/entry.rs).
    pub(super) fn add_imports(
        &mut self,
        imports: &[(String, Span)],
        entry: &str,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        let named = (imports.iter())
            .map(|(name, at)| {
                (
                    Link::written(name),
                    *at,
                    self.may_name(name, entry, resolve),
                )
            })
            .collect();
        self.add_edges(named, entry, resolve, cache);
    }

    /// Load the modules `begins` ([`DepGraph::begun_with`]) and record them as the edges of the entry file, the module
    /// `entry`.
    fn add_edges(
        &mut self,
        begins: Vec<(Link, Span, Result<(), WhyNot>)>,
        entry: &str,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        let mut index = std::mem::take(&mut self.index);
        // the file itself is on the import stack throughout: an edge back to it is a cycle
        let mut stack = Way::default();
        stack.push(entry);
        self.entry = Some(entry.to_string());
        self.entry_edges.clear();
        self.back_to_entry = false;
        for (name, at, may) in begins {
            if is_builtin_module(&name.written) {
                continue; // built in: never a file
            }
            let r = may.and_then(|()| {
                self.follow(&name, Some(entry), &mut index, &mut stack, resolve, cache)
            });
            self.entry_edges.push((name, at, r.map_err(Box::new)));
        }
        self.entry_written = self.entry_edges.len();
        self.settle_the_mentions(Some(entry), &mut index, &mut stack, resolve, cache);
        self.index = index;
        self.tree.forget_texts();
    }

    /// The graph over every module named in `roots` and what they import (a whole library:
    /// [`check_library`]): there is no entry file, every root is a module like any other, loaded
    /// once however many roots or imports name it; `roots` (each root's index or why it could
    /// not be loaded) lines up with the argument. `as_written`: each root is an import as a module
    /// of the session's own library writes it; else it is a name `resolve` already knows. `leave_unopened`:
    /// [`DepGraph::leave_unopened`]; then of each cached file the head alone is held to its digest here.
    pub(super) fn load_roots(
        roots: &[String],
        ([also, fetched], front): (&[Vec<String>; 2], Option<(standing::Front, bool)>),
        as_written: bool,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
        (below, carries): (&Lower, bool),
        (leave_unopened, named): (bool, Option<&str>),
        (opts, places): (&CheckOptions, Option<std::sync::Arc<dyn Places>>),
    ) -> (DepGraph, Vec<Result<usize, WhyNot>>) {
        let mut g = DepGraph::empty(opts);
        g.rests_as_said =
            (front.as_ref()).map_or_else(Default::default, |(it, _)| it.rests_as_said());
        g.tree.by_parts[0] =
            (front.as_ref()).map_or_else(Default::default, |(it, _)| it.lines_by_parts());
        (g.leave_unopened, g.front) = (leave_unopened, front);
        g.named = named.map(str::to_string);
        g.lies_over((below, carries), cache, resolve);
        // (the lower steps have carried what statements need, which is not enough to load their files whole)
        g.leave_unopened |= g.over_parts;
        if let Some(cache) = cache.filter(|_| places.is_some()) {
            let workers = walks::Employed::at(places, opts.limits.stack);
            let ahead = fetched::ForVisits::begin(&mut g, (cache, &workers), resolve);
            let named = |root: &String| match as_written {
                true => Some((resolve.resolve(None, root).ok()?, false)),
                false => Some((root.clone(), false)),
            };
            ahead.wanted(roots.iter().filter_map(named).collect());
            (g.workers, g.for_visits) = (Some(workers), Some(ahead));
        }
        let mut index = ByName::new();
        let mut stack = Way::default();
        let loaded = roots
            .iter()
            .map(|name| {
                (g.listed(name, as_written, resolve)).map_err(WhyNot::whole)?;
                match as_written {
                    true => g.visit(name, None, &mut index, &mut stack, resolve, cache),
                    false => g.visit_named(name, &mut index, &mut stack, resolve, cache),
                }
            })
            .collect();
        g.take_in_lower([also, fetched], &mut index, &mut stack, resolve, cache);
        g.settle_the_mentions(None, &mut index, &mut stack, resolve, cache);
        g.bring_the_lists_together(&mut index, &mut stack, resolve, cache);
        (g.index, g.stated) = (index, Default::default());
        g.mods.shrink_to_fit();
        g.tree.forget_texts();
        // (a path may bring modules while the loop runs)
        g.for_visits.iter().for_each(fetched::ForVisits::forgets);
        _ = resolve.kept().map(Kept::let_go_of_what_was_read_ahead);
        (g, loaded)
    }

    /// The lower modules that a check which carries shows to the steps above ([`crate::carried`]) enter the graph, and are noted with what is shown of each. Or why one that is to be
    /// shown cannot be had.
    pub(super) fn take_what_is_shown(
        &mut self,
        (own, mut roots): (&Own, Vec<usize>),
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) {
        // (the modules that the roots reach by written imports: only a checked file tells ahead where a path in a term leads, and an empty cache has none)
        let mut known = vec![false; self.mods.len()];
        while let Some(k) = roots.pop() {
            if !std::mem::replace(&mut known[k], true) {
                roots.extend(self.known_imports(k));
            }
        }
        let (mut index, mut stack) = (std::mem::take(&mut self.index), Way::default());
        use crate::carried::Shows;
        let mut todo: Vec<String> = own.shows.iter().cloned().collect();
        for (name, _) in (index.sorted.iter()).filter(|(name, k)| known[**k] && own.holds(name)) {
            todo.extend(self.tree.passed_on_by(name, resolve));
        }
        self.shown_through.insert(String::new(), todo.clone());
        todo.extend(own.shows_if_filed.iter().cloned());
        let mut shown = std::collections::BTreeMap::new();
        let mut met: crate::hash::TextSet<String> = Default::default();
        let mut not_carried: crate::hash::TextSet<String> = Default::default();
        let plugins = resolve.plugins();
        let wanted = |g: &DepGraph, all: &[String]| {
            let new = all.iter().rev().filter(|it| plugins.lack(it));
            (g.for_visits.iter()).for_each(|ahead| {
                ahead.wanted(new.clone().map(|it| (it.clone(), false)).collect());
            });
        };
        wanted(self, &todo);
        while let Some(name) = todo.pop() {
            let lower = !own.holds(&name)
                && own.may_carry(&name, !resolve.plugins().leave_to_a_file(&name));
            if !lower || !met.insert(name.clone()) {
                continue;
            }
            let children = self.tree.children_of(&name, resolve).unwrap_or_default();
            let children: Vec<String> = (children.iter().filter(|c| c.public))
                .map(|c| c.name.clone())
                .collect();
            let k = (resolve.named_whole(&name))
                .map_err(|why| WhyNot::in_the_words_of_a_resolver(Some(&name), why))
                .and_then(|it| self.visit_named(&it, &mut index, &mut stack, resolve, cache));
            match k {
                Ok(k) if self.tree.is_a_part_that_shows_nothing(&name) => {
                    shown.insert(k, Shows::Nothing);
                }
                Ok(k) => {
                    let it = (&*name, !self.mods[k].facts.header.mods.is_empty());
                    let beside = self.tree.children_beside_an_item(it, resolve);
                    shown.insert(k, Shows::All(children.clone(), beside));
                }
                // (A module that has children, and no text or part, has no names but those. One that the step below could not show stays on its parent's list of children.)
                Err(_)
                    if (!children.is_empty() || not_carried.contains(&name))
                        && resolve.no_module(&name).is_some()
                        && !(plugins.lack(&name) && self.tree.part(&name).is_some()) => {}
                Err(why) => {
                    let why = why.words();
                    self.shown_above = Err(format!("module {name} cannot be shown: {why}"));
                }
            }
            let mounts = resolve.mounts(&name);
            let below = children.iter().map(|child| format!("{name}.{child}"));
            let from = todo.len();
            todo.extend(below.map(|it| mounts.child(&it).map_or(it, |it| it.1.clone())));
            wanted(self, &todo[from..]);
            if self.tree.stands_as_a_part(&name).is_some() {
                let below = todo[from..]
                    .iter()
                    .filter(|it| self.tree.part(it).is_none());
                not_carried.extend(below.cloned());
            }
            let passed_on = self.tree.passed_on_by(&name, resolve);
            wanted(self, &passed_on);
            todo.extend(passed_on);
            self.shown_through.insert(name, todo[from..].to_vec());
        }
        self.settle_the_mentions(None, &mut index, &mut stack, resolve, cache);
        self.index = index;
        self.tree.forget_texts();
        self.for_visits.iter().for_each(fetched::ForVisits::forgets);
        if let Ok(none_yet) = &mut self.shown_above {
            *none_yet = shown;
        }
    }

    /// `Err` if the root `name` ([`DepGraph::load_roots`]) is no module because no chain of `mod` lines leads to it: a module
    /// that is asked for by name is held to that as a file is ([`resolver_for`]). (A root that names nothing, or a module
    /// that has no text, is told so when it is loaded.)
    fn listed(
        &mut self,
        name: &str,
        as_written: bool,
        resolve: &mut Resolve<'_>,
    ) -> Result<(), String> {
        let named = match as_written {
            true => resolve.resolve(None, name).ok(),
            false => Some(name.to_string()),
        };
        let Some(named) = named else {
            return Ok(());
        };
        // (the report of such a root has no path, so the words give it)
        match self.tree.unlisted(&named, true, resolve) {
            Some(why) if resolve.no_module(&named).is_none() => Err(why),
            _ => Ok(()),
        }
    }

    /// Load the module `import <import>` names where it is written — in the module
    /// named `from` (`None`: a root) — once, under its name
    /// ([`Modules::resolve`]: two spellings of one module meet here), and everything it imports;
    /// `Err` when it names nothing importable, cannot be had, or importing it here would close a
    /// cycle. Modules are indexed, stacked and reported by name.
    fn visit(
        &mut self,
        import: &str,
        from: Option<&str>,
        index: &mut ByName,
        stack: &mut Way,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) -> Result<usize, WhyNot> {
        let name = resolve.resolve_or_why(from, import)?;
        self.visit_named(&name, index, stack, resolve, cache)
    }

    /// [`DepGraph::visit`] of the module to which `link` leads from the module `from`. Behind a row nobody wrote its name.
    fn follow(
        &mut self,
        link: &Link,
        from: Option<&str>,
        index: &mut ByName,
        stack: &mut Way,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) -> Result<usize, WhyNot> {
        let Some(module) = &link.behind else {
            return self.visit(&link.written, from, index, stack, resolve, cache);
        };
        // (a name in the index is whole, so `named_whole` would give it back)
        if index.contains_key(module) {
            return self.visit_named(module, index, stack, resolve, cache);
        }
        let whole = (resolve.named_whole(module))
            .map_err(|why| WhyNot::in_the_words_of_a_resolver(None, why))?;
        self.visit_named(&whole, index, stack, resolve, cache)
    }

    /// [`Link::written`], made once for all the importers of `module`.
    fn link_to(&mut self, module: &str) -> Link {
        if let Some(link) = self.links.get(module) {
            return link.clone();
        }
        let link = Link::written(module);
        self.links.insert(module.to_string(), link.clone());
        link
    }

    /// [`DepGraph::link_to`] a name that many modules share.
    fn link_to_the_shared(&mut self, module: &std::sync::Arc<str>) -> Link {
        let at = module.as_ptr() as usize;
        if let Some((_, link)) = self.stated.links.get(&at) {
            return link.clone();
        }
        let link = self.link_to(module);
        (self.stated.links).insert(at, (module.clone(), link.clone()));
        link
    }

    /// The module to which `link` has led from another module of the library that `of` stands for, if `from` may name it too.
    fn has_led(&self, (of, link): (Option<usize>, &Link), from: &str) -> Option<usize> {
        let &(k, private_to) = self.stated.led.get(&(of?, link.address()))?;
        let above = || &self.mods[k].text.name[..private_to];
        (private_to == 0 || crate::scope::ModuleExports::seen_whole_from(above(), from))
            .then_some(k)
    }

    /// What a module is told at which the stack gives out, deep in a chain of modules that need one another.
    fn chain_too_long(&self) -> String {
        format!(
            "the chain of imports that leads here is too long for the {} MiB of stack the checker runs with (a limit of this build of the checker, not a judgment about the input)",
            self.budget.bytes() >> 20
        )
    }

    /// [`DepGraph::visit`] of the module `name`, a name that `resolve` has given out ([`Modules::resolve`], [`Modules::named_whole`]).
    fn visit_named(
        &mut self,
        name: &str,
        index: &mut ByName,
        stack: &mut Way,
        resolve: &mut Resolve<'_>,
        cache: Option<&Cache>,
    ) -> Result<usize, WhyNot> {
        let at_the_stacks_end = |words: String| WhyNot::AtALimit {
            module: name.to_string(),
            limit: Limit::Stack,
            words,
        };
        if self.budget.exhausted() {
            return Err(at_the_stacks_end(self.chain_too_long()));
        }
        // (the bottom of `stack`, the path of module names, may be the file itself, which has no index entry)
        if let Some(p) = stack.place(name) {
            self.back_to_entry |= p == 0;
            // (each module as a text must write it)
            let cycle: Vec<_> = stack.names[p..]
                .iter()
                .map(String::as_str)
                .chain(std::iter::once(name))
                .map(crate::names::written)
                .collect();
            return Err(WhyNot::Cycle {
                module: name.to_string(),
                words: format!("{A_CYCLE}{}", cycle.join(" → ")),
                on: stack.names[p..].to_vec(),
                may_lack_a_mod_line: p + 1 == stack.names.len()
                    && resolve.children_given(name).is_none(),
            });
        }
        if let Some(&k) = index.get(name) {
            return Ok(k);
        }
        let no_stack = |budget: antt_terms::StackBudget| {
            format!(
                "there was no stack left to read this module's `use` lines: the chain of imports that leads here is too long for the {} MiB of stack the checker runs with. Shorten the chain",
                budget.bytes() >> 20
            )
        };
        let no_place = self.tree.has_no_place(name, resolve);
        if let (Some((front, true)), Some(c), None) = (&mut self.front, cache, &no_place)
            && let Some((unread, led_to, text)) = front.unread(name, resolve)
        {
            // (of a text's header only the `mod` lines are wanted)
            let mut facts = SourceFacts::default();
            if !unread.filled && unread.no_mod_line {
                self.tree.knows_of_no_line(name);
            } else if !unread.filled {
                let look = tree::Look::of(&text, self.budget, resolve)
                    .map_err(|_| at_the_stacks_end(no_stack(self.budget)))?;
                facts = SourceFacts::of(&look);
            }
            let (unread, read) = ((unread, led_to), (text, facts));
            return Ok(self.enters_unread(name, unread, read, index, stack, resolve, c));
        }
        // (a text is read, hashed and scanned once: by the tree, if somebody's `use` path led it here first, or now, and then the
        // tree learns the module's children from this text)
        let (text, look) = match self.tree.taken(name) {
            Some(taken) => taken,
            None => {
                // (what the resolver cannot read may have come as a part)
                let text = match resolve.read(name) {
                    Ok(text) => text,
                    Err(why) => (self.tree.text_of_a_part((name, why), resolve))
                        .map_err(|why| WhyNot::in_the_words_of_a_resolver(Some(name), why))?,
                };
                let ahead = self.for_visits.as_ref().and_then(|it| it.look(&text));
                let look = (ahead.map_or_else(|| tree::Look::of(&text, self.budget, resolve), Ok))
                    .map_err(|_| at_the_stacks_end(no_stack(self.budget)))?;
                self.tree.seen(name, &text, &look);
                (text, look)
            }
        };
        no_place.map(WhyNot::whole).map_or(Ok(()), Err)?;
        // (whoever comes to hold this module's table is to know its children too: [`tree::ModLines`])
        self.tree.read_the_lines_down_to(name, resolve);
        // (of a module that its plug-in fills with groups, the imports are stated with it, each module by name)
        let stated = (text.plugin.as_ref()).and_then(|s| s.built.clone());
        let mut facts = SourceFacts::of(&look);
        let header = facts.header.clone();
        let source_hash =
            self.with_what_its_reads_lead_to(look.hash.clone(), &header, &text, resolve);
        // the module's artifact, if the cache holds one: fetched ahead, or else read here; kept for
        // its source facts now and the checking loop later
        let ahead = self.for_visits.as_ref().and_then(|it| it.file(name));
        let hashes_stated = ahead.as_ref().and_then(|it| it.hashes_stated);
        // (a module with no text that came as a part, [`tree::Tree::part`]: the part is its file, and lies nowhere by itself)
        let part = self.tree.stands_as_a_part(name);
        let came_as_a_part = part.is_some();
        let its_cache = cache.filter(|_| self.named.as_deref() != Some(name));
        let (cached_at, (artifact, artifact_unusable, digest_ahead)) = match (its_cache, ahead) {
            (None, _) => (None, (None, None, None)),
            (Some(_), _) if part.is_some() => {
                let whole = CachedFile::Part(part.expect("just asked"));
                // ([`crate::carried::as_one`] has held it to its checksum, or has just made it)
                (None, (Some(whole), None, Some(Ok(()))))
            }
            (Some(_), Some(a)) => (
                Some(a.at),
                match a.artifact {
                    Ok(read) => (Some(read), None, a.intact),
                    Err(e) => (None, Some(e), None),
                },
            ),
            (Some(c), None) => {
                let (head_alone, allow_holes) = (self.leave_unopened, self.allow_holes);
                let (at, read) = read_for_the_visit(
                    c,
                    &self.below,
                    name,
                    head_alone,
                    allow_holes,
                    self.over_parts,
                );
                let read = match read {
                    Err(Err(_)) => (None, Some(NO_ARTIFACT.to_string()), None),
                    Err(Ok(why)) => (None, Some(why), None),
                    Ok(read) => (Some(read), None, None),
                };
                (Some(at), read)
            }
        };
        // (A part stands for a module only where the module came as one. At the place of a module's own checked file it is
        // no file of the module: it would be taken with no test of the source.)
        let (artifact, artifact_unusable) = match artifact {
            Some(file) if !came_as_a_part && file.head().part().is_some() => {
                (None, Some(A_PART_LIES_THERE.to_string()))
            }
            artifact => (artifact, artifact_unusable),
        };
        // (the digest is computed once, by the read-ahead or here, and its verdict kept for the checking loop)
        let artifact_intact: Option<Result<(), String>> =
            digest_ahead.or_else(|| artifact.as_ref().and_then(CachedFile::intact));
        // (Go to the file at the second place where the module stands as judged over it, or where the first cannot be taken: it is of another text, a marker, or states a refusal whose
        // words are not kept. A marker that retires a file which failed to load stays: in a check over parts the file below may replace it, [`DepGraph::take_lower_files_from_below`].)
        let saying = (self.front.as_ref()).and_then(|it| it.0.refusals_of(name));
        let stays = |file: &CachedFile| {
            let h = file.head();
            file.is_of(&source_hash)
                && (!h.source_only() || retires_a_file_that_failed_to_load(h))
                && (h.refused().is_empty() || saying.is_some())
        };
        let looks_further = !artifact.as_ref().is_some_and(stays)
            || (self.front.as_ref()).is_some_and(|it| it.0.stands_at_its_second_place(name));
        let own = cached_at.as_ref().is_some_and(|at| !at.lies_below());
        let second = (cache.filter(|_| looks_further && own))
            .and_then(|cache| self.file_at_its_second_place((name, &source_hash), cache));
        let (cached_at, artifact, artifact_unusable, artifact_intact) = match second {
            Some((at, file)) => {
                let intact = file.intact();
                (Some(at), Some(file), None, intact)
            }
            None => (cached_at, artifact, artifact_unusable, artifact_intact),
        };
        let kept = (saying.and_then(KeptRefusals::read))
            .filter(|kept| {
                artifact
                    .as_ref()
                    .is_some_and(|file| kept.go_with(file.bytes()))
            })
            .or_else(|| {
                let below =
                    (cached_at.as_ref()).is_some_and(|at| at.is_a_steps(&self.plain_below, name));
                let hashed =
                    || self.over_parts && below::Stated::of(&self.below, name, "").is_some();
                (artifact.as_ref().map(CachedFile::head))
                    .filter(|h| !h.refused().is_empty() && (came_as_a_part || below && hashed()))
                    .and_then(|h| KeptRefusals::of_a_lower_step(h, &text.src))
            })
            .map(Box::new);
        let libraries = resolve.may_begin_with(name);
        let of = libraries.as_ref().map(|it| it.as_ptr() as usize);
        self.stated.libraries.extend(of.zip(libraries));
        // what the module needs: read off its header and the tree, in every run
        // (first the imports that are stated for a module that its plug-in fills, each a module's whole name; then what the paths
        // of the header begin with: a text's, or such a module's `use` lines)
        let (mut begins, mut marks): (Vec<_>, Vec<_>) = (stated.iter())
            .flat_map(|stated| stated.imports.iter().map(|(module, _)| module))
            .map(|m| {
                // (Nobody wrote a part's import lines. They are the carried modules that its module reaches, and the modules met on the way that
                // every step has for itself, by their whole names: so they go past what the module's library declares, and past the
                // marks on the way. They give the graph its order, and no text a name.)
                let (m, may) = match came_as_a_part {
                    true => (Link::new(m.to_string(), Some(m.to_string())), Ok(())),
                    false => {
                        let link = self.link_to_the_shared(m);
                        let may = self.has_led((of, &link), name).map(|_| Ok(()));
                        (link, may.unwrap_or_else(|| self.may_name(m, name, resolve)))
                    }
                };
                ((m.clone(), Span::default(), may), (m, true))
            })
            .unzip();
        // (What the text names by a path is known only once it is read. A checked file of this build for this very text states which names were
        // read so. Where they lead is asked of the tree as it stands now.)
        let of_this_text = |h: &crate::artifact::Head<'_>| {
            h.kernel() == crate::artifact::kernel_id()
                && h.source() == source_hash
                && !h.source_only()
                // (A file that states a refusal serves the module's readers alone. The module is made from its text, as over a marker, and behind a refused declaration the
                // reading ahead and the check may differ on what is a path: so nothing of the text is taken from such a file. But where all stands as it was judged, its lines are right.)
                && (h.refused().is_empty() || kept.is_some())
        };
        // (A marker that retires a file which failed to load states nothing of the text, and the file below may replace it once the graph is whole.
        // So the visit goes by that file's head, as over an empty directory. If the marker stays in force the module is made from its text, and
        // the reading before the check puts its edges and unused leaves right.)
        let may_come_late = self.file_that_may_come_late(name, artifact.as_ref());
        let stating = may_come_late.as_ref().or(artifact.as_ref());
        // (a part shows no rows: where a lower step's module went behind them, its file says)
        let a_steps = |at: &ReadFrom| at.is_a_steps(&self.plain_below, name);
        let below = (stating.map(CachedFile::head).filter(of_this_text)).filter(|_| {
            self.over_parts && (may_come_late.is_some() || cached_at.as_ref().is_some_and(a_steps))
        });
        (self.tree).is_told(below.and_then(|h| h.imports_written()).unwrap_or_default());
        let library = |module: &str| module.split('.').next().map(str::to_string);
        let saw = (below.iter().flat_map(|h| h.saw()).map(|line| &line.module))
            .filter(|module| library(module) != library(name));
        let axioms = (below.iter().flat_map(|h| h.rests_on())).map(|axiom| &axiom.module);
        let looked_at: Vec<String> = (saw.chain(axioms))
            .filter(|module| *module != name && !is_builtin_module(module))
            .cloned()
            .collect();
        // (the header's paths are walked once for the visit: what the walk found answers the three questions below)
        let found = self.tree.find_all(&facts.header, name, resolve);
        let (by_lines, their_marks) = Self::begun_among(&found);
        if text.is_built() {
            facts.led_to_by_lines = their_marks.iter().map(|it| it.0.clone()).collect();
        }
        let mut stated: Vec<usize> = (0..marks.len()).collect();
        stated.sort_by_key(|&at| &marks[at].0);
        for (line, mark) in by_lines.into_iter().zip(their_marks) {
            let first = stated.partition_point(|&at| marks[at].0 < mark.0);
            match stated.get(first).filter(|&&at| marks[at].0 == mark.0) {
                Some(&stated_too) => marks[stated_too].1 = mark.1,
                None => {
                    begins.push(line);
                    marks.push(mark);
                }
            }
        }
        facts.begins = marks;
        facts.passes_on_a_private_module = (header.paths.iter().zip(&found))
            .any(|(path, found)| path.public && found.all && !found.public);
        facts.paths = (stating.map(CachedFile::head).filter(of_this_text))
            .map_or_else(Vec::new, |h| h.paths().to_vec());
        // (A lower step's module cannot be read again over parts, and one whose refusals are kept stands as it was judged.)
        if !facts.paths.is_empty() && below.is_none() && kept.is_none() && !came_as_a_part {
            facts.paths_from = PathsFrom::ItsFile;
        }
        // (So with the leaves that nothing uses. In a module that has a child every leaf counts, and a host can give a module a child with
        // the text as it was. A module that a plug-in fills has none, and no reading to put a forged line right.)
        facts.unused = unused_by_its_file(stating, kept.is_some(), &source_hash, &text, resolve);
        let idle = Self::idle_among(&header, &found, &facts.unused);
        let named = tree::UsePath::all_read_as_paths(&text.src, &facts.paths);
        let mut mentioned = self.mentioned_among(&header, &named, &found, name, resolve);
        self.tree.is_told(&[]);
        let begins_by_lines = facts.begins.len();
        facts.begins.extend(built_in_taken_out(&mut mentioned));
        crate::hash::fit(&mut facts.begins);
        let begins: Vec<_> = (begins.into_iter())
            .filter(|(link, ..)| !is_builtin_module(&link.written))
            .collect();
        facts.by_lines = (begins.len(), begins_by_lines);
        facts.imports_written = (begins.iter().chain(&mentioned))
            .map(|(w, at, _)| (w.clone(), *at))
            .collect();
        let again = self.again.take();
        let k = again.unwrap_or(self.mods.len());
        self.mods.push(DepModule {
            text,
            node: Default::default(),
            source_hash,
            parsed: None,
            facts,
            artifact,
            cached_at,
            written_at: Default::default(),
            saw: Default::default(),
            at_its_second_place: Default::default(),
            filed_in_part: Default::default(),
            bytes_alone: Default::default(),
            met_the_budget: Default::default(),
            writes_names: Default::default(),
            over_files: Default::default(),
            artifact_intact,
            artifact_unusable,
            kept,
            was_parsed: false,
            brought_items: false,
            heads: None,
            facts_forged: false,
            edges: Vec::new(),
            looked_at: Vec::new(),
            natives_beneath: Vec::new(),
            written: 0,
            idle,
            turn_over: false,
            is_begun: false,
            came_late: Vec::new(),
            laid_out_at: u32::MAX,
            stopped_for: Default::default(),
            hashes_stated: hashes_stated.map_or_else(Default::default, Into::into),
            for_its_turn: Default::default(),
            list: Default::default(),
            unread: None,
        });
        if again.is_some() {
            let was = self.mods.swap_remove(k);
            self.mods[k].laid_out_at = was.laid_out_at;
        }
        self.note_its_marker(k);
        self.let_go_till_its_turn(k);
        index.insert(name.to_string(), k);
        (self.mentions).extend(mentioned.into_iter().map(|(written, at, to)| Mention {
            from: Some(k),
            written,
            at,
            to,
        }));
        stack.push(name);
        if let Some(ahead) = &self.for_visits {
            let all = (begins.iter()).filter(|it| self.has_led((of, &it.0), name).is_none());
            let all = all.map(|it| it.0.module()).chain(&looked_at);
            let new = all.filter(|it| !index.contains_key(*it));
            ahead.wanted(new.map(|it| (it.clone(), false)).collect());
        }
        self.mods[k].edges.reserve_exact(begins.len());
        for (dep, span, may) in begins {
            // (A part's import lines are whole names, and nobody's: see above. The resolver is still told of each, so that the module which is
            // found is a module of its own library.)
            let r = may.and_then(|()| {
                let off_the_way = |j: &usize| stack.place(&self.mods[*j].text.name).is_none();
                if let Some(j) = self.has_led((of, &dep), name).filter(off_the_way) {
                    return Ok(j);
                }
                let j = self.follow(&dep, Some(name), index, stack, resolve, cache)?;
                let kept = |it: &Link| it.address() == dep.address();
                let reached = self.tree.reached(&self.mods[j].text.name);
                let reached = reached.filter(|_| self.links.get(&dep.written).is_some_and(kept));
                let led = |(of, to)| ((of, dep.address()), (j, to));
                self.stated.led.extend(of.zip(reached).map(led));
                Ok(j)
            });
            self.mods[k].edges.push((dep, span, r.map_err(Box::new)));
        }
        self.mods[k].written = self.mods[k].edges.len();
        for written in looked_at {
            let link = Link::new(written.clone(), Some(written));
            let found = self.follow(&link, Some(name), index, stack, resolve, cache);
            self.mods[k].looked_at.extend(found);
        }
        stack.pop();
        if again.is_none() {
            self.comes_next(k);
        }
        Ok(k)
    }

    /// [`DepGraph::visit_named`] of a module that is not read.
    fn enters_unread(
        &mut self,
        name: &str,
        (mut unread, [imports, brought]): (standing::Unread, [Vec<u32>; 2]),
        (text, facts): (ModuleText, SourceFacts),
        index: &mut ByName,
        stack: &mut Way,
        resolve: &mut Resolve<'_>,
        cache: &Cache,
    ) -> usize {
        self.tree.read_the_lines_down_to(name, resolve);
        let (k, s) = (self.mods.len(), unread.source());
        unread.parts = unread.at.is_none().then(|| self.tree.is_a_part(name));
        self.mods.push(DepModule {
            text,
            node: Default::default(),
            source_hash: String::new(),
            parsed: None,
            facts,
            artifact: None,
            cached_at: unread.at.clone(),
            written_at: Default::default(),
            saw: Default::default(),
            at_its_second_place: Default::default(),
            filed_in_part: Default::default(),
            bytes_alone: Default::default(),
            met_the_budget: Default::default(),
            writes_names: Default::default(),
            over_files: Default::default(),
            artifact_intact: None,
            artifact_unusable: None,
            kept: None,
            was_parsed: false,
            brought_items: false,
            heads: None,
            facts_forged: false,
            edges: Vec::with_capacity(imports.len()),
            looked_at: Vec::new(),
            natives_beneath: Vec::new(),
            written: imports.len(),
            idle: std::mem::take(&mut unread.idle),
            turn_over: false,
            is_begun: false,
            came_late: Vec::new(),
            laid_out_at: u32::MAX,
            stopped_for: Default::default(),
            hashes_stated: Default::default(),
            for_its_turn: Default::default(),
            list: Default::default(),
            unread: Some(Box::new(unread)),
        });
        index.insert(name.to_string(), k);
        stack.push(name);
        let written = imports.len();
        for (at, to) in imports.into_iter().chain(brought).enumerate() {
            let known = (self.by_number.get(s)).and_then(|all| all.get(to as usize)?.clone());
            let (r, link) = if let Some((j, link)) = known {
                (Ok(j), link)
            } else {
                let front = &self.front.as_ref().expect("it gave the line").0;
                let (import, names) = front.named_by(s, to);
                let import = import.to_string();
                // (nothing that it reaches is in hand: that would be visited, and the module would not stand)
                let r = match index.get(&import) {
                    Some(&j) => Ok(j),
                    None => (resolve.named_whole(&import))
                        .map_err(|why| WhyNot::in_the_words_of_a_resolver(Some(&import), why))
                        .and_then(|it| self.visit_named(&it, index, stack, resolve, Some(cache))),
                };
                let link = self.link_to(&import);
                (self.by_number).resize(self.by_number.len().max(s + 1), Vec::new());
                self.by_number[s].resize(names, None);
                self.by_number[s][to as usize] = index.get(&import).map(|&j| (j, link.clone()));
                (r, link)
            };
            // (a failure stands among the edges, where the module's turn finds it)
            match r {
                Ok(j) if at >= written => self.mods[k].looked_at.push(j),
                r => (self.mods[k].edges).push((link, Span::default(), r.map_err(Box::new))),
            }
        }
        stack.pop();
        self.comes_next(k);
        k
    }

    /// `source`, the hash that stands for the source of the module `from`, whose header is `header`, with what each leaf that is stated for its terms leads to
    /// ([`crate::plugin::BuiltModule::reads`]): the beginning of its path that the loader found, and whether that is refused. The loader works it out anew in every run, before any
    /// checked file is judged. So the module's checked file goes when a leaf comes to lead elsewhere, or to be refused. A module that states no leaf adds nothing for them.
    fn with_what_its_reads_lead_to(
        &mut self,
        source: String,
        header: &tree::Header,
        text: &ModuleText,
        resolve: &mut Resolve<'_>,
    ) -> String {
        // (What a bare name of its text means can turn on the names with which mounts begin. Where its paths led, its file says: [`Self::lost_mention`].)
        let from = &*text.name;
        let mounts = self.tree.mod_lines().mounts_for(from, resolve);
        // (behind a byte with which no text begins, or a file could hold these very words and have this hash)
        let hashed = |words: String| crate::artifact::sha256(&[b"\xff", words.as_bytes()].concat());
        let mut source = match mounts.first_names() {
            _ if mounts.is_empty() || text.src.is_empty() => source,
            first => hashed(format!("{source} {first:?}")),
        };
        if let Some(kernel) = self.kernel {
            source = hashed(format!("{source} by {kernel:?}"));
        }
        if !self.added_natives.is_empty() {
            source = hashed(format!("{source}{}", self.added_natives));
        }
        // (and what its file keeps of warnings, on the child by which a library is written)
        if mounts.a_library_is_several_children() {
            source = hashed(format!("{source} {:?}", mounts.children));
        }
        if !header.paths.iter().any(|path| path.for_a_term) {
            return source;
        }
        let found = self.tree.find_all(header, from, resolve);
        let mut h = antt_text::hash::Sha256::new();
        h.bytes(source.as_bytes());
        for (_, led) in (header.paths.iter().zip(&found)).filter(|(path, _)| path.for_a_term) {
            // (of a path that goes through rows, the module that has the first: a step that holds that module in part sees no further)
            let first = led
                .holders
                .first()
                .map_or(&led.written, |(link, _)| &link.written);
            let led = (first, led.module.is_ok());
            h.bytes(format!("\0leads to {led:?}").as_bytes());
        }
        format!("sha256:{}", h.finish().to_hex())
    }

    /// `Err` if the module `from` may not name the module `import`, which a host hands over whole, as data: an import that a
    /// plug-in states for a module that it fills, or an import line of a front end's entry. It is held to
    /// the `mod` lines that lead to it, and to their marks, as a `use` path written in `from` is. (An import that names
    /// nothing is told so when it is loaded. A module that has no text may come as a part, so its marks count all the same.)
    fn may_name(
        &mut self,
        import: &str,
        from: &str,
        resolve: &mut Resolve<'_>,
    ) -> Result<(), WhyNot> {
        if is_builtin_module(import) {
            return Ok(());
        }
        // (as [`DepGraph::visit`] will read it)
        let named = match resolve.resolve_or_why(Some(from), import) {
            Ok(named) => named,
            // (what is handed over as data begins at the libraries)
            Err(why @ WhyNot::NoSuchBeginning { .. }) => {
                let (first, as_data) = (
                    import.split('.').next().unwrap_or(import),
                    crate::message::PathCame::AsData,
                );
                return Err((self.tree).no_such_beginning(why, first, as_data, from, resolve));
            }
            Err(_) => return Ok(()),
        };
        match self.tree.out_of_reach(&named, from, resolve) {
            Some(why @ WhyNot::Private { .. }) => Err(why),
            Some(why) if resolve.no_module(&named).is_none() => Err(why),
            _ => Ok(()),
        }
    }

    /// Where the unfolding help has no name for a definition in `decls`, the reports of the module `from`: first, the definition's whole path is taken for
    /// its name where an `unfolding` line of `from` can write that ([`Self::whole_path_for_a_line`]). If every name is found so, the help gets its line.
    /// Then the `use` lines that the help still spells out are held to what a `use` line of
    /// `from` is held to. The help makes them from definitions' whole names, where nothing knows the tree of modules or a module's
    /// table (`session/words/unfolding_help.rs`). A line that cannot be written stops the check of the whole file. So where a module
    /// that `from` reaches passes the definitions on, and a name is to be had for it, the line names that one instead
    /// ([`Self::passes_on`]). Else the lines are taken
    /// out of the help, which then says why ([`crate::report::UnfoldingHelp::no_use_line`]). The declaration's note is worded anew. To
    /// be called when the checking loop has ended.
    pub(super) fn hold_the_advised_use_lines(
        &mut self,
        from: &str,
        decls: &mut [DeclReport],
        resolve: &mut Resolve<'_>,
    ) {
        let mut reached: Option<Vec<usize>> = None;
        // A module has one name in all the notes of a file, and two modules have two, so that what two notes spell out can be
        // written together. Each module that declares something has its name already. A module that stands for another keeps its
        // own, if it has one. Else it takes that of the module which it stands for, which no line of this file will name.
        let mut name_of: std::collections::BTreeMap<String, String> = (decls.iter())
            .filter_map(|d| d.unfolding_help.as_deref()?.with_use_lines.as_ref())
            .flat_map(|with| with.made_from.iter())
            .map(|u| (u.declares.clone(), u.under.clone()))
            .collect();
        let mut taken: std::collections::BTreeSet<String> = Default::default();
        for d in decls {
            // (where a line is wanting for a name alone: the `use` lines may be spelled out or only spoken of)
            let Some(help) = (d.unfolding_help.as_deref_mut())
                .filter(|h| h.runs > 0 && h.line.is_none() && !h.as_declared)
                .filter(|h| h.no_use_line.is_empty())
            else {
                continue;
            };
            // First, what the line can write with no `use` line at all: by the whole path of the module that declares it, or of one that passes it on.
            for a in help.added.iter_mut().filter(|a| a.written_as.is_none()) {
                let Some(path) = self.whole_path_for_a_line(a, from, &mut reached, resolve) else {
                    continue;
                };
                if let (Some(with), Some(module), Some(declared)) =
                    (&mut help.with_use_lines, a.module(), &a.declared_as)
                {
                    with.written_here(module, declared, &path);
                }
                a.written_as = Some(path);
            }
            // (What the runs added stands in the refusals' data too, each with how the line can write it: told anew, now that more names are known. No word is made of the spellings.)
            let unfolded: Vec<_> = help.added.iter().map(found::asked_for).collect();
            for refusal in &mut d.errors {
                refusal.message.each_added(&mut |added| {
                    if let crate::matter::Added::ATrialBoreTheHintOut { unfolded: told } = added {
                        told.clone_from(&unfolded);
                    }
                });
            }
            let names: Option<Vec<String>> = (help.on_the_line.iter().flatten().cloned().map(Some))
                .chain(help.added.iter().map(|a| a.written_as.clone()))
                .collect();
            if let Some(names) = names.filter(|_| help.on_the_line.is_some()) {
                help.line = Some(format!("unfolding {}", names.join(" ")));
                help.with_use_lines = None;
                lead_with_the_line(help, &mut d.errors);
            }
            let none: Vec<NoUseLine> = (help.added.iter().filter(|a| a.written_as.is_none()))
                .filter_map(|a| self.no_use_line_brings(a, from, resolve))
                .collect();
            if none.is_empty() {
                let after = crate::report::unfolding_help_text(help);
                d.says_instead(NoteKind::UnfoldingHelp, &after);
                continue;
            }
            // of each module that cannot serve: one that passes on all that the line takes from it, if every such definition is `pub`
            let reached = reached.get_or_insert_with(|| self.reached_from(from));
            let mut passers: Vec<(&str, Option<String>)> = Vec::new();
            for n in &none {
                if passers.iter().any(|(module, _)| *module == n.module) {
                    continue;
                }
                let all: Option<Vec<(crate::ast::GlobalId, Option<&str>)>> = (none.iter())
                    .filter(|o| o.module == n.module)
                    .map(|o| Some((o.public?, Some(o.declared.as_str()))))
                    .collect();
                let passer = all.and_then(|all| self.passes_on(&all, reached, from, resolve));
                passers.push((&n.module, passer.map(|(passer, _)| passer)));
            }
            let mut through = |with: &mut crate::report::WithUseLines| {
                (passers.iter()).all(|(module, passer)| {
                    let (Some(passer), Some(own)) = (passer, name_of.get(*module)) else {
                        return false;
                    };
                    let under = match name_of.get(passer) {
                        Some(under) => under.clone(),
                        // (that name was given to another module as the notes of this file were gone through)
                        None if taken.contains(own) => return false,
                        None => own.clone(),
                    };
                    if !with.through(module, passer, &under) {
                        return false;
                    }
                    taken.insert(under.clone());
                    name_of.insert(passer.clone(), under);
                    true
                })
            };
            if !help.with_use_lines.as_mut().is_some_and(&mut through) {
                help.with_use_lines = None;
                // (each for itself, and under whatever name: a module may pass on one of two definitions that the line takes from one module)
                for n in &none {
                    let passer = (n.public)
                        .and_then(|g| self.passes_on(&[(g, None)], reached, from, resolve));
                    help.no_use_line.push(match (n.public, passer) {
                        // (no module can pass on what is not `pub`)
                        (None, _) => n.why.clone(),
                        (Some(_), Some((passer, spelling))) => {
                            let renamed = match spelling == n.declared {
                                true => String::new(),
                                false => format!(" as `{}`", crate::names::shown(&spelling)),
                            };
                            format!(
                                "{}. But `{}` passes the definition on{renamed}, and a `use` line can bring it in from there",
                                n.why,
                                crate::names::shown(&passer)
                            )
                        }
                        (Some(_), None) => format!(
                            "{}. Or another module that this file can name could pass the definition on by a line marked `unfoldable pub`, and a `use` line bring it in from there. Among the modules that this file's imports reach, antt knows of none that does",
                            n.why
                        ),
                    });
                }
            }
            let after = crate::report::unfolding_help_text(help);
            d.says_instead(NoteKind::UnfoldingHelp, &after);
        }
    }

    /// The whole path by which an `unfolding` line of the module `from` can name the definition `a`, with no `use` line for its module: `lib.B.f`.
    /// Where `from` cannot name the module that declares it, and the definition is `pub` there: the path of a module of the same
    /// library that passes it on with the right to unfold ([`Self::passes_on`]; `reached`: [`Self::reached_from`], made when first asked for).
    /// `None`: no such path is to be had. So for a built-in module. Or the session cannot tell: the module's table is not at hand.
    /// Where something nearer than the libraries is spelled like the path's first name, it stands behind `package.`.
    fn whole_path_for_a_line(
        &mut self,
        a: &crate::report::Asked,
        from: &str,
        reached: &mut Option<Vec<usize>>,
        resolve: &mut Resolve<'_>,
    ) -> Option<String> {
        #[cfg(test)]
        if THE_HELP_TAKES_NO_WHOLE_PATH.get() {
            return None;
        }
        let (module, declared) = (a.module()?, a.declared_as.as_deref()?);
        let k = *(self.index.get(module)).filter(|_| !is_builtin_module(module))?;
        let whole = self.done.get(k)?.as_ref()?.as_ref().ok()?.clone();
        let path = match self.no_use_line_brings(a, from, resolve) {
            None => {
                #[expect(
                    clippy::disallowed_fields,
                    reason = "the unfolding help's words: it speaks of a declaration that was refused, and neither a checked file nor a record keeps those words"
                )]
                let may =
                    (self.view(k, &whole, from).names.named(declared).iter()).any(|row| row.unfold);
                may.then(|| format!("{module}.{declared}"))?
            }
            Some(none) => {
                if reached.is_none() {
                    *reached = Some(self.reached_from(from));
                }
                // (Of the definition's own library: `Asked::behind_package` was worked out for the first name of the definition's whole name alone.)
                let library = |path: &str| path.split('.').next().map(str::to_string);
                let serves = |j: &usize| library(&self.mods[*j].text.name) == library(module);
                let reached: Vec<usize> =
                    (reached.iter().flatten().copied()).filter(serves).collect();
                let (passer, spelling) =
                    self.passes_on(&[(none.public?, None)], &reached, from, resolve)?;
                format!("{passer}.{spelling}")
            }
        };
        let mounts = self.tree.mod_lines().mounts_for(from, resolve);
        let path = mounts.written(&path).into_owned();
        Some(match a.behind_package {
            true => crate::names::written_behind_package(&path),
            false => crate::names::shown(&path).into_owned(),
        })
    }

    /// That no `use` line of the module `from` can bring the definition `a` in from the module that declares it, if none can. Where
    /// both the module and the definition are out of reach, it says both, so that the second is not news at the next check. A
    /// built-in module is no node of the graph, and nothing is said of its definitions.
    fn no_use_line_brings(
        &mut self,
        a: &crate::report::Asked,
        from: &str,
        resolve: &mut Resolve<'_>,
    ) -> Option<NoUseLine> {
        let (module, declared) = (a.module()?, a.declared_as.as_deref()?);
        if is_builtin_module(module) {
            return None;
        }
        // (The module's name as a text must write it: a library called `package` is `«package»` there.)
        let mounts = self.tree.mod_lines().mounts_for(from, resolve);
        let mounted = mounts.written(module);
        let written = crate::names::shown(&mounted);
        // ("from `M`": another module may pass the definition on)
        let none = format!(
            "No `use` line of this file can bring `{written}.{}` in from `{written}`",
            crate::names::shown(declared)
        );
        // (the graph holds a module under its name, whoever can name it)
        let whole = (self.index.get(module))
            .and_then(|k| Some((*k, self.done.get(*k)?.as_ref()?.as_ref().ok()?.clone())));
        #[expect(
            clippy::disallowed_methods,
            reason = "the unfolding help's words: it speaks of a declaration that was refused, and neither a checked file nor a record keeps those words"
        )]
        let hidden = (whole.as_ref())
            .is_some_and(|(k, whole)| !self.view(*k, whole, from).if_hidden(declared).is_empty());
        #[expect(
            clippy::disallowed_fields,
            reason = "the unfolding help's words, as above"
        )]
        let not_shown = (whole.as_ref())
            .is_some_and(|(k, it)| self.mods[*k].is_part() && it.names.named(declared).is_empty());
        let private = format!(
            "is private to `{written}` and the modules below it, and to be named from here it wants `pub` where `{written}` declares it"
        );
        let too = match hidden {
            true => format!("; and the definition itself {private}"),
            false => String::new(),
        };
        // (as [`DepGraph::may_name`] reads a module's name)
        let why = match resolve.resolve(Some(from), module) {
            Err(why) => {
                format!("{none}: this file cannot name module `{written}`: {why}{too}")
            }
            Ok(named) => {
                let out_of_reach = (self.tree.out_of_a_texts_reach(&named, from, resolve))
                    .filter(|_| resolve.no_module(&named).is_none());
                match out_of_reach {
                    Some(why) => format!("{none}: {}{too}", why.by(&mounts).said_of(&mounted)),
                    None if hidden => format!("{none}: it {private}"),
                    None if not_shown => format!(
                        "{none}: this check has only an excerpt of that module, from a lower step of the build, and the excerpt does not show the definition. A lower step's `pub use` of the module would show it, or another module can pass the definition on"
                    ),
                    None => return None,
                }
            }
        };
        #[expect(
            clippy::disallowed_fields,
            reason = "the unfolding help's words: it speaks of a declaration that was refused, and neither a checked file nor a record keeps those words"
        )]
        let public = (whole.filter(|_| !hidden))
            .and_then(|(_, whole)| Some(whole.names.named(declared).first()?.global));
        Some(NoUseLine {
            why,
            module: module.to_string(),
            declared: declared.to_string(),
            public,
        })
    }

    /// The modules that the imports of the module `from` reach, in the order of their names. `from` is a module of the graph, or
    /// the file that is checked. None of them imports `from`, so a `use` line of `from` that names one closes no cycle. And they follow
    /// from the texts alone: which other modules the graph holds goes by what is checked beside `from`.
    fn reached_from(&self, from: &str) -> Vec<usize> {
        let mut reached = std::collections::BTreeSet::new();
        let mut next: Vec<usize> = match self.index.get(from) {
            Some(k) => self.imports(*k).collect(),
            None => (self.entry_edges.iter())
                .filter_map(|(_, _, r)| r.as_ref().ok().copied())
                .collect(),
        };
        while let Some(k) = next.pop() {
            if reached.insert(k) {
                next.extend(self.imports(k));
            }
        }
        let mut reached: Vec<usize> = reached.into_iter().collect();
        reached.sort_by(|a, b| self.mods[*a].text.name.cmp(&self.mods[*b].text.name));
        reached
    }

    /// The first module of `reached` that the module `from` can name and that passes each definition of `all` on to it, to be
    /// unfolded there (by `unfoldable pub use` all the way; from below that module a private `unfoldable use` counts too); with the name that the last of them has there. A row says that of whoever
    /// holds it ([`crate::scope::Import::unfold`]). Where a definition comes with a name, the row is to have that spelling. The
    /// module that declares them is out of `from`'s reach, so it is not the one found. If `from` can name none of them, the result is the path through a row that
    /// leads there from a module that it can name, `lib.List.Perm` for a private `lib.List.Defs.Perm`.
    fn passes_on(
        &mut self,
        all: &[(crate::ast::GlobalId, Option<&str>)],
        reached: &[usize],
        from: &str,
        resolve: &mut Resolve<'_>,
    ) -> Option<(String, String)> {
        let mut behind_a_row = Vec::new();
        for &j in reached {
            let Some(Some(Ok(whole))) = self.done.get(j) else {
                continue;
            };
            let view = self.view(j, whole, from);
            #[expect(
                clippy::disallowed_fields,
                reason = "the unfolding help's words: it speaks of a declaration that was refused, and neither a checked file nor a record keeps those words"
            )]
            let rows: Option<Vec<&crate::scope::Import>> = (all.iter())
                .map(|(g, spelled)| {
                    let mut rows = match spelled {
                        Some(spelled) => view.names.named(spelled).iter(),
                        None => view.names.iter(),
                    };
                    rows.find(|row| row.global == *g && row.unfold)
                })
                .collect();
            let Some(spelling) = rows.and_then(|rows| Some(rows.last()?.spelling.clone())) else {
                continue;
            };
            let name = self.mods[j].text.name.clone();
            if self.names_by_its_path(&name, from, resolve) {
                return Some((name, spelling));
            }
            behind_a_row.push((name, spelling));
        }
        for (module, spelling) in behind_a_row {
            for &k in reached {
                let Some(Some(Ok(whole))) = self.done.get(k) else {
                    continue;
                };
                let view = self.view(k, whole, from);
                #[expect(
                    clippy::disallowed_fields,
                    clippy::disallowed_methods,
                    reason = "the unfolding help's words, as above"
                )]
                let row = (view.modules.iter().filter(|row| row.table.module == module))
                    .map(|row| row.spelling.characters().to_string())
                    // (behind a name that a type has too, the type's members come first)
                    .find(|row| {
                        let mut items = view.names.named(row).iter();
                        !items.any(|item| view.is_namespace(item))
                    });
                let holder = self.mods[k].text.name.clone();
                if let Some(row) = row
                    && self.names_by_its_path(&holder, from, resolve)
                {
                    return Some((format!("{holder}.{row}"), spelling));
                }
            }
        }
        None
    }

    /// Whether `from` can name `module` by its whole name.
    fn names_by_its_path(&mut self, module: &str, from: &str, resolve: &mut Resolve<'_>) -> bool {
        let named = resolve.resolve(Some(from), module);
        named.is_ok_and(|it| self.tree.out_of_a_texts_reach(&it, from, resolve).is_none())
    }

    /// Parse module `k`'s text now, unless it is held already: the checking loop calls this for a
    /// module it is about to elaborate, or whose declared names it needs.
    pub(super) fn ensure_parsed(
        &mut self,
        k: usize,
        parse: impl FnOnce(&str) -> Result<(Tokens, Cst), ElabError>,
    ) {
        // (the text of a module that its plug-in fills with groups is for places, and is not read)
        if self.mods[k].is_built() {
            self.mods[k].parsed = Some(Box::new(Ok(Default::default())));
        }
        if self.mods[k].parsed.is_none() {
            let m = &mut self.mods[k];
            let mut parsed = parse(&m.text.src);
            if let Err(e) = &mut parsed {
                crate::project::quote_nothing_through_a_link(
                    &mut e.message,
                    m.text.path.as_deref(),
                );
            }
            if let Ok((t, c)) = &parsed {
                // the graph was built from this same header, read by itself. A graph built from another is wrong
                // for this module, which is then reported rather than elaborated against missing imports
                m.facts_forged = tree::Header::of_cst(&m.text.src, t, c) != *m.facts.header;
                #[cfg(test)]
                if HEADER_TAKEN_FOR_ANOTHER.with_borrow(|of| of.as_deref() == Some(&*m.text.name)) {
                    m.facts_forged = true;
                }
            }
            m.parsed = Some(Box::new(parsed));
            m.was_parsed = true;
        }
    }

    /// Module `k`'s export set with what only its plug-in knows, if it is a plug-in's: its syntax,
    /// its identity, and the export sets of the modules that its own text imports, which
    /// [`crate::plugin::Plugin::build`] may name wherever the syntax is used: none, if the module keeps its imports.
    pub(super) fn supplied(
        &self,
        k: usize,
        mut exports: crate::scope::ModuleExports,
        covered: Covered,
        done: &[Option<crate::scope::Loaded>],
        session: (&Table, &Globals),
    ) -> crate::scope::ModuleExports {
        // (of a table that was opened from outside, or with rows to look up later, the node stands that the file's head gave)
        // (and of a part, whose blocks have rows on a shelf)
        let m = &self.mods[k];
        if m.is_part() {
            let head = (m.artifact.as_ref()).filter(|_| m.node.get().is_none());
            head.inspect(|it| self.keep_a_node_with(k, it.head().passes().to_vec()));
        } else if exports.whole && !m.lacks_its_text() && !exports.has_late_rows() {
            self.keep_a_node(k, &exports, covered, session);
        }
        #[expect(
            clippy::disallowed_fields,
            reason = "the module's own table, in the making: what its plug-in says of it is written in"
        )]
        if let Some(supplied) = &m.text.plugin {
            exports.syntax = supplied.syntax.clone();
            exports.identity = supplied.identity.clone();
            use crate::scope::{ReachedSet, SetToCome};
            exports.reach = crate::scope::Reach::with_sets_to_come(
                (m.edges.iter().filter(|_| !supplied.keeps_its_imports))
                    .filter_map(|(written, _, r)| {
                        let j = *r.as_ref().ok()?;
                        let set = match &done[j] {
                            Some(Ok(e)) => ReachedSet::Held(self.view(j, e, &m.text.name)),
                            None if self.met_for_opening.borrow().get(j) == Some(&true) => {
                                // (one for those that will see the whole table, and one for the others)
                                let module = &self.mods[j].text.name;
                                let whole = |by: usize| {
                                    let by = &self.mods[by].text.name;
                                    crate::scope::ModuleExports::seen_whole_from(module, by)
                                };
                                let mut waits = self.sets_to_come.borrow_mut();
                                let waits = waits.entry(j).or_default();
                                let its = whole(k);
                                let at = waits.iter().position(|it| whole(it.0) == its);
                                let at = at.unwrap_or_else(|| {
                                    let late = SetToCome {
                                        module: module.clone(),
                                        file: FileId(j as u32 + 1),
                                        set: Default::default(),
                                    };
                                    waits.push((k, late.into()));
                                    waits.len() - 1
                                });
                                ReachedSet::ToCome(waits[at].1.clone())
                            }
                            _ => return None,
                        };
                        Some((written.clone(), set))
                    })
                    .collect(),
                &mut self.reach_pieces.borrow_mut(),
            );
        }
        exports
    }

    /// What module `k`'s `use` lines may name, given the modules elaborated so far.
    pub(super) fn available(
        &self,
        k: usize,
        done: &[Option<crate::scope::Loaded>],
        builtins: &Builtins,
    ) -> crate::scope::LoadedModules {
        self.available_from(&self.mods[k].edges, &self.mods[k].text.name, done, builtins)
    }

    /// [`Behind`] for `edges`, the `use` lines of a file of this graph with what they lead to. A stop counts whether it
    /// ended the module in this call of the checking loop or in an earlier one.
    pub(super) fn behind(&self, edges: &[Edge]) -> Behind {
        // (a line at which the loader itself met a limit says as little against any text as one whose module did)
        let why = |to: Result<&usize, &WhyNot>| match to {
            Ok(k) => self.mods[*k].stopped_for.get(),
            Err(WhyNot::AtALimit { limit, .. }) => Some(NotTheTexts::Limit(*limit)),
            Err(_) => None,
        };
        Behind {
            not_the_texts: (edges.iter())
                .filter_map(|(link, _, to)| {
                    Some((link.written.clone(), why(to.as_ref().map_err(|no| &**no))?))
                })
                .collect(),
            nowhere: (edges.iter()).find_map(|(written, _, to)| {
                let no =
                    (to.as_ref().err()).filter(|no| !matches!(***no, WhyNot::AtALimit { .. }))?;
                Some(format!("module `{}`: {}", written.written, no.words()))
            }),
        }
    }

    /// What the lines of the entry file, the module `entry`, may name.
    pub(super) fn entry_available(
        &self,
        entry: &str,
        done: &[Option<crate::scope::Loaded>],
        builtins: &Builtins,
    ) -> crate::scope::LoadedModules {
        self.available_from(&self.entry_edges, entry, done, builtins)
    }

    /// Module `k`'s table `whole` as the module `viewer` sees it: all of it from `k` itself and from below, else the
    /// `pub` rows.
    pub(super) fn view(
        &self,
        k: usize,
        whole: &std::sync::Arc<crate::scope::ModuleExports>,
        viewer: &str,
    ) -> std::sync::Arc<crate::scope::ModuleExports> {
        // (a table that was opened from outside is that view already, and no module below it is checked)
        if !whole.whole || crate::scope::ModuleExports::seen_whole_from(&whole.module, viewer) {
            return std::sync::Arc::clone(whole);
        }
        std::sync::Arc::clone(
            (self.outside.borrow_mut().entry(k))
                .or_insert_with(|| std::sync::Arc::new(whole.outside())),
        )
    }

    /// The table of the module named `name`, if it is in, as a module sees it that is neither that one nor below it. A
    /// built-in module's is kept in that form.
    pub(super) fn outside_view(
        &self,
        name: &str,
        done: &[Option<crate::scope::Loaded>],
        builtins: &Builtins,
    ) -> Option<std::sync::Arc<crate::scope::ModuleExports>> {
        if is_builtin_module(name) {
            return match name {
                PRIM_MODULE_NAME => Some(std::sync::Arc::clone(&builtins.prim)),
                AXIOM_MODULE_NAME => Some(std::sync::Arc::clone(&builtins.axiom)),
                _ => {
                    let handed = |name: &str| builtins.natives.iter().find(|(it, _)| it == name);
                    had_by_name(|name| handed(name).map(|(_, table)| table), name)?.ok()
                }
            };
        }
        let k = *self.index.get(name)?;
        let whole = done.get(k)?.as_ref()?.as_ref().ok()?;
        // (no module's name is empty, so nothing is seen whole from there)
        Some(self.view(k, whole, ""))
    }

    fn available_from(
        &self,
        edges: &[Edge],
        viewer: &str,
        done: &[Option<crate::scope::Loaded>],
        builtins: &Builtins,
    ) -> crate::scope::LoadedModules {
        let mut a = crate::scope::LoadedModules::default();
        a.insert(
            PRIM_MODULE_NAME.to_string(),
            Ok(std::sync::Arc::clone(&builtins.prim)),
        );
        a.insert(
            AXIOM_MODULE_NAME.to_string(),
            Ok(std::sync::Arc::clone(&builtins.axiom)),
        );
        a.extend(builtins.natives.iter().cloned());
        for (name, _, r) in edges {
            let entry = match r {
                Err(why) => Err(WhyNot::clone(why)),
                Ok(k) => match &done[*k] {
                    Some(Ok(e)) => Ok(self.view(*k, e, viewer)),
                    Some(Err(why)) => Err(why.clone()),
                    // a dependency is elaborated before its dependents; one not done is on a
                    // cycle through this module, reported at the edge that closed it
                    None => Err(WhyNot::whole("part of an import cycle through this module")),
                },
            };
            a.insert(name.written.clone(), entry);
        }
        a
    }
}

#[cfg(test)]
mod source_facts_tests {
    /// What a header says is listed in the order written, through groups in one another.
    #[test]
    fn a_headers_paths_and_children_are_listed_in_the_order_written() {
        let src = "use A\npub mod X\nuse B.{c, D.{e as f, G.h}, syntax ⟦◌⟧}\nunfoldable pub use I.j\nmod Y\n\
                   data D1 : Type 0 where\n";
        let (toks, cst) =
            crate::parse_file(src, antt_terms::StackBudget::UNLIMITED).expect("parses");
        let header = super::tree::Header::of_cst(src, &toks, &cst);
        assert_eq!(
            header.paths.iter().map(|p| p.public).collect::<Vec<_>>(),
            [false, false, false, false, false, true]
        );
        let paths: Vec<(&str, usize, bool)> = (header.paths.iter())
            .map(|p| (&*p.whole, p.groups, p.syntax))
            .collect();
        assert_eq!(
            paths,
            [
                ("A", 0, false),
                ("B.c", 1, false),
                ("B.D.e", 3, false),
                ("B.D.G.h", 3, false),
                ("B.⟦◌⟧", 1, true),
                ("I.j", 0, false)
            ]
        );
        let mods: Vec<(&str, bool)> = (header.mods.iter().map(|m| (&*m.name, m.public))).collect();
        assert_eq!(mods, [("X", true), ("Y", false)]);
        assert!(!header.alone);
        for (text, alone) in [
            ("", true),
            ("use A\npub mod B\n", true),
            ("use A\n-- no more\n{- than this -}\n", true),
            ("use A", true),
            ("use A\nx : Type 1\nx = Type 0\n", false),
            ("use A\ninfixl 5 ◌+◌\n", false),
            ("mod M {u} (x : A) where\nuse A\n", true),
            ("use A\nmod M (x : A) where\nf = x\n", false),
            ("use A\nmod _ (x : A) where\n  f = x\n", false),
            (
                "use E\nmod B where\n  use A\n  pub use C.{d}\nmod F where\n  use A\n",
                true,
            ),
            ("mod B where\n  use A\npub x : Type 1\nx = Type 0\n", false),
            (
                "use E\npub mod B where\n  use A\n  pub x : Type 1\n  x = Type 0\n",
                false,
            ),
            ("module (\n  A : Type 0\n)\nuse A\n", true),
            ("mod M (\n  A : Type 0\n) where\nuse A\n", true),
        ] {
            let stack = antt_terms::StackBudget::UNLIMITED;
            let (toks, cst) = crate::parse_file(text, stack).expect("parses");
            let parsed = super::tree::Header::of_cst(text, &toks, &cst);
            assert_eq!(parsed.alone, alone, "{text:?}");
            assert_eq!(
                super::tree::Header::scanned(text, stack).ok(),
                Some(parsed),
                "{text:?}"
            );
        }
        let scanned = super::tree::Header::scanned(src, antt_terms::StackBudget::UNLIMITED);
        assert_eq!(scanned.ok(), Some(header));
    }
}
