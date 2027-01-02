// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Which roots of a check STAND AS JUDGED, and what is said of them (`crate::judged` has the record and the rule).
//!
//! This stands in front of the checking loop and behind it. In front: the roots that stand, or wait ([`above`]), are taken out of what the loop is asked for, and where it comes to one all the same it may have it from its line ([`Unread`]). Behind: a
//! report is made for each of the others from its line, the reports are put in the order that a run over all roots gives, and a line is made for each module that the loop took from a valid file, or
//! made from source and wrote a file for.
//!
//! A run goes by several records: its own, and those of the other kind of run, with `--allow-holes` or without, that it can read ([`Front::sources`]).

pub(crate) use kept::KeptRefusals;
use kept::KeptStop;
#[cfg(test)]
pub(crate) use kept::MET_EARLIER;
pub(crate) use kept::room as room_for_terms;

mod kept;

use super::*;
use crate::elab::around::{Denotes, Row};
use crate::judged::{Edge, Face, Fixed, Ids, Line, NO_MARK, Of, Record, with_its_file};
use antt_text::hash::Digest;
use source::Source;

mod above;
mod source;

pub(super) use above::AtTheEnd;

/// The name of a line that is of no module. Under the run's key, its edges are the parts and the lower steps' modules that one run took with all of them in its graph; its `unread` lists [`short`] of each one's id, in the order of the edges.
const HELD_TOGETHER: &str = " held together";

/// Another. Under the run's key, its edges are [`tree::LinesByParts`]: those of the kind `Child` are the children that are not `pub`.
const LINES_BY_PARTS: &str = " lines by parts";

/// Another. It says that no check has written the record. A run that prints writes no other record: its key may be another, and what it prints gets no line.
const PRINTED: &str = " printed";

/// A mark that was stated for a module ([`Modules::mark`]), or (`summed`) the hash that stands for its source, as a line keeps it.
fn kept_as(summed: bool, mark: &str) -> Digest {
    let mut h = antt_text::hash::Sha256::new();
    h.u64(u64::from(summed));
    h.bytes(mark.as_bytes());
    h.finish()
}

/// A content hash as a line keeps it.
pub(super) fn content_as_kept(content: &str) -> Digest {
    kept_as(true, content)
}

/// Half of an id.
fn short(content: Fixed) -> u128 {
    u128::from_le_bytes(*content.id().0.first_chunk().expect("it has 32"))
}

/// Whether `name` can come as a part alone. The sums of the parts are in the key, so it has one mark; and one shape, unless its plug-in gives it children.
fn is_absent(name: &str, resolve: &mut Resolve<'_>) -> bool {
    resolve.plugins().lack(name) && resolve.no_module(name).is_some()
}

/// For the key: the libraries that are not at hand, and the sums of what the directories below carry. `None`: a sum is missing, and the check goes by no record.
pub(super) fn carried_below(opts: &CheckOptions, resolve: &Resolve<'_>) -> Option<Vec<Vec<u8>>> {
    let steps = opts.cache_below.iter().filter(|b| b.is_a_steps());
    carried_with(|| below::sums_of(steps), resolve)
}

fn carried_with(
    sums: impl FnOnce() -> Option<Vec<Vec<u8>>>,
    resolve: &Resolve<'_>,
) -> Option<Vec<Vec<u8>>> {
    let plugins = resolve.plugins();
    let mut all = Vec::from_iter(plugins.absent().iter().map(|it| it.as_bytes().to_vec()));
    if !all.is_empty() {
        all.extend(sums()?);
        // (so that no such list begins another)
        all.insert(0, all.len().to_string().into());
    }
    Some(all)
}

/// The mark of the module `name` as it is now; and the module, if it had to be handed over and hashed for that. `None`: the module cannot be had.
fn mark_now(name: &str, resolve: &mut Resolve<'_>) -> Option<(Digest, Option<ModuleText>)> {
    // (The name is a line's, which nobody wrote in this run: it may be of a library that the project no longer has.)
    resolve
        .named_whole(name)
        .ok()
        .filter(|whole| whole == name)?;
    if is_absent(name, resolve) {
        return Some((kept_as(false, crate::carried::NOTHING), None));
    }
    match resolve.mark(name) {
        // (a plug-in that states a mark vouches that the module can be had; antt does not ask)
        Some(mark) => Some((kept_as(false, &mark), None)),
        // (A module may be refused though its file can be read: a folder on the way to it may be a link.)
        None if resolve.no_module(name).is_some() => None,
        None => {
            let text = resolve.read(name).ok()?;
            Some((kept_as(true, &tree::hash_of(&text, resolve)), Some(text)))
        }
    }
}

/// Those of the modules `names` that have moved since a check under `opts` last judged them: no record that such a check goes by has a line for the module with the mark that it has now.
/// It goes by the module's own text or stated mark, and not by what lies beneath it. It is a hint for a host that plans its runs: no check goes by it.
/// (A check that carries, records info or hands its session back writes no line, so after such checks alone all have moved.)
pub fn have_moved(names: &[String], resolve: &mut Resolve<'_>, opts: &CheckOptions) -> Vec<String> {
    let dirs = (opts.cache.iter().map(|cache| &cache.dir)).chain(
        (opts.cache_below.iter())
            .filter(|below| opts.allow_holes && below.archive.is_none())
            .map(|below| &below.dir),
    );
    let of_the_flag = (opts.cache.iter()).map(|cache| Record::read_of(&cache.dir, Of::WithHoles));
    let records: Vec<Record> = (dirs.map(|dir| Record::read_of(dir, Of::Plain)))
        .chain(of_the_flag)
        .collect();
    let moved = |name: &&String| {
        let was = (records.iter()).filter_map(|record| record.mark(record.number(name)?));
        let was: Vec<Digest> = was.collect();
        was.is_empty() || mark_now(name, resolve).is_none_or(|(now, _)| !was.contains(&now))
    };
    names.iter().filter(moved).cloned().collect()
}

/// The mark of a module that the loop has come to, which went by `text`. `None`: a mark is stated for it that is not the identity under which `text` was handed over, or for a text that
/// its plug-in does not make ([`crate::plugin::Plugin::mark`] says what a mark is to be). Such a module gets no line.
fn mark_of(text: &ModuleText, resolve: &mut Resolve<'_>) -> Option<Digest> {
    if is_absent(&text.name, resolve) {
        return Some(kept_as(false, crate::carried::NOTHING));
    }
    let Some(mark) = resolve.mark(&text.name) else {
        return Some(kept_as(true, &tree::hash_of(text, resolve)));
    };
    let said = text.plugin.as_ref().filter(|said| said.built.is_some())?;
    (mark == format!("{}\0{}", said.by.as_ref()?, said.identity)).then(|| kept_as(false, &mark))
}

/// A module's shape ([`crate::judged::shape`]), of its children in any order. `given`: they are given for it, and not declared by its `mod` lines.
fn shape_of(given: bool, mut children: Vec<Child>) -> Digest {
    // (in the order of the names; of two lines for one name the one written first stands first, as in the tree of modules)
    children.sort_by(|a, b| a.name.cmp(&b.name));
    crate::judged::shape(given, children.iter().map(|c| (c.name.as_str(), c.public)))
}

/// THE KEY: all that bears on every module's check and is no module's, but for the tables by which names are written ([`Line::under`]). What the key of a record pack begins with ([`key_prefix`]: the build, the limits and the arena's room as they were
/// resolved, the native extensions that are enabled or added); the project's libraries by name, each with its dependencies and whether a plug-in serves it, and which of them is the session's own;
/// `carried`, which stands for the parts ([`carried_below`]). Where a library's files lie is not in it: the texts stand under their marks.
///
/// The options are taken apart with every field named and no `..`, as in [`key_prefix`]: whoever adds a field must say here whether it bears on what a check says of a module.
///
/// `allow_holes`: the key is that of a run under these options with `--allow-holes`, or without it. (A run also goes by lines that runs of the other kind have made.)
fn key(
    (opts, carried): (&CheckOptions, &[Vec<u8>]),
    resolve: &Resolve<'_>,
    allow_holes: bool,
) -> Digest {
    let CheckOptions {
        // under [`key_prefix`]
        limits: _,
        natives: _,
        folds: _,
        heads: _,
        parts_of_the_goal: _,
        kernel: _,
        // given apart
        allow_holes: _,
        // it decides which interfaces lie below, and whether any is taken: both are in `carried`
        interfaces: _,
        // with any of these three no check goes by the record ([`check_modules_once`])
        record_info: _,
        carry: _,
        session_wanted: _,
        // it moves no answer
        by_statement: _,
        // they act only on what is shown of the one file that `antt report` or the editor is given, or of a module that is printed
        for_a_report: _,
        implicits_shown: _,
        no_advice: _,
        whole_types: _,
        types_within: _,
        computed_types: _,
        normal_form_of: _,
        // where saved results lie, and which are kept: not what they are (but for `carried`)
        cache: _,
        cache_below: _,
        keeps_records: _,
        keeps_files: _,
        // antt-text's, unless a test puts a wrong one in its place
        item_encoder: _,
        // a line's goals say whether they were only counted ([`Found::said`])
        shows_goals: _,
        // a line says whether it has the list ([`Found::said`])
        lists_tactics: _,
        // under [`Source::with_tables`]
        passes: _,
        // it is told, and gives nothing back
        progress: _,
        places: _,
        // held against each report when the report is made, also one that is made from a line
        axioms: _,
    } = opts;
    let mut h = antt_text::hash::Sha256::new();
    h.bytes(b"antt-judged-key-1");
    h.bytes(&key_prefix_under(opts, allow_holes));
    if let Some((project, root)) = resolve.project() {
        h.u64(root.map_or(u64::MAX, |root| root as u64));
        h.u64(project.libraries.len() as u64);
        // (taken apart without `..`: a new field of `Library` does not compile here until someone has decided whether it belongs in the key)
        for crate::project::Library { name, source, deps } in &project.libraries {
            h.bytes(name.as_bytes());
            let of_files = matches!(source, crate::project::Source::Folder { .. });
            h.u64(u64::from(!of_files));
            h.u64(deps.len() as u64);
            deps.iter().for_each(|&dep| h.u64(dep as u64));
        }
        for mount in &project.mounts {
            h.bytes(format!("{mount:?}").as_bytes());
        }
    }
    carried.iter().for_each(|it| h.bytes(it));
    h.finish()
}

fn lets_stand_below(name: &str, resolve: &Resolve<'_>) -> bool {
    let plugins = resolve.plugins();
    plugins.leave_to_a_file(name) || plugins.of_module(name).is_some_and(|it| it.stands_below())
}

/// The proper beginnings of a module's name that are modules' names, the shortest first.
fn ancestors(name: &str) -> impl Iterator<Item = &str> {
    name.match_indices('.').map(|(at, _)| &name[..at])
}

/// What is now at the paths `lost` ([`KeptStop::lost`]) of the module `from`: all that the resolver says of each beginning of each, read from `from` and as a whole name. It goes under
/// the deep mark of `from`, as a head does.
fn what_is_at(
    (lost, from): (&[String], &str),
    resolve: &mut Resolve<'_>,
    shape: &mut dyn FnMut(&str, &mut Resolve<'_>) -> Option<Digest>,
) -> String {
    let mut all = String::new();
    for at in (lost.iter()).flat_map(|path| ancestors(path).chain([path.as_str()])) {
        let written = resolve.resolve_or_why(Some(from), at);
        for named in [written.map_err(|why| why.words()), resolve.named_whole(at)] {
            let said = named.as_deref().ok().map(|name| {
                let why_not = (resolve.read(name).err(), resolve.no_module(name));
                let mark = mark_now(name, resolve).map(|it| it.0);
                let wants = resolve.wants_its_text(name);
                (why_not, wants, mark, shape(name, resolve))
            });
            all.push_str(&format!("{named:?} {said:?}\n"));
        }
    }
    all
}

/// What has been asked of the project as it is now, by the modules' names. It is the same whichever record's walk asks, and is asked once.
struct Now {
    /// Whether several records are walked. With one, nothing is asked twice, and nothing is kept by name that the walk keeps by number.
    shared: bool,
    /// a module's mark; `None`: the module cannot be had
    marks: crate::hash::Map<String, Option<Digest>>,
    /// What was handed over of a module. It is here if the module's mark had to be summed (with one record: and is its line's), or if what its line says has places, which are
    /// places of the text.
    texts: crate::hash::Map<String, ModuleText>,
    /// a module's shape; `None`: it cannot be told
    shape: crate::hash::Map<String, Option<Digest>>,
    /// of a module that has been asked about: whether its children are given, and they in the order of their names; `None`: it cannot be told
    #[allow(clippy::type_complexity)]
    children: std::cell::RefCell<crate::hash::Map<String, Option<(bool, Vec<Child>)>>>,
    /// where checked files are looked for
    places: (Cache, Lower),
    /// the directories below that are no step's
    plain: Vec<std::path::PathBuf>,
    /// what the cache's own directory held when it was first asked for; `None`: it cannot be listed
    listed: std::cell::OnceCell<Option<below::Listed>>,
    /// whether a file may lie at its module's second place ([`Cache::second_place_of`])
    second_places: bool,
    /// [`CheckOptions::shows_goals`]
    shows_goals: fn(&str, bool) -> bool,
    /// [`CheckOptions::lists_tactics`]
    lists_tactics: fn(&str) -> bool,
    stack: antt_terms::StackBudget,
    ids: Ids,
}

impl Now {
    /// [`below::met_first`]. Most lower modules have no file in the cache's own directory, so that is listed once and not asked for each. A file that comes there later
    /// is not seen, as one that comes after a look is not: the module then goes by the file below, which was judged.
    fn met_first(&self, name: &str, also_below: bool) -> Option<(ReadFrom, u64)> {
        let (cache, below) = &self.places;
        let below = Some(below).filter(|below| also_below && !below.is_empty());
        let listed = || {
            self.listed
                .get_or_init(|| below::Listed::of(cache))
                .as_ref()
        };
        let lacks = below.is_some() && listed().is_some_and(|it| it.lacks(name));
        below::met_first((!lacks).then_some(cache), below, name)
    }

    /// For each module above `name` in the tree of modules, the [`crate::judged::shape`] that it would have with no child but the one on the way down to `name`.
    fn way_down_to(&self, name: &str, resolve: &mut Resolve<'_>) -> Option<Vec<Digest>> {
        let mut known = self.children.borrow_mut();
        let line = |above: &str| {
            if !known.contains_key(above) {
                let mut its = match resolve.children_given(above) {
                    Some(given) => Some((true, given)),
                    None if is_absent(above, resolve) => Some((false, Vec::new())),
                    None => declared_by(above, self.stack, resolve).map(|mods| (false, mods)),
                };
                (its.iter_mut()).for_each(|(_, all)| all.sort_by(|a, b| a.name.cmp(&b.name)));
                known.insert(above.to_string(), its);
            }
            let (given, all) = known[above].as_ref()?;
            let child = antt_text::show::first_name(&name[above.len() + 1..]);
            let at = all.partition_point(|it| *it.name < *child);
            let line = all.get(at).filter(|it| it.name == child);
            let line = line.map(|it| (child, it.public));
            Some(crate::judged::shape(*given, line.into_iter()))
        };
        ancestors(name).map(line).collect()
    }
}

/// The children that the `mod` lines of the module `name` declare. `None`: it cannot be had, or its header cannot be read.
fn declared_by(
    name: &str,
    stack: antt_terms::StackBudget,
    resolve: &mut Resolve<'_>,
) -> Option<Vec<Child>> {
    (resolve.named_whole(name).is_ok_and(|whole| whole == name)
        && resolve.no_module(name).is_none())
    .then(|| resolve.read(name).ok())
    .flatten()
    .and_then(|text| tree::Header::scanned(&text.src, stack).ok())
    .map(|header| header.mods)
}

/// What the walk over a record has found, by the record's numbers of the names.
struct Found {
    /// 0: not met; 1: in hand; 2: done
    met: Vec<u8>,
    /// whether the module's mark is its line's, once asked
    holds: Vec<Option<bool>>,
    /// of a module that is done: its deep mark as it comes out now, if all under it is as its line says
    deep: Vec<Option<Digest>>,
    /// of a module that has a deep mark: whether its line, or one beneath it, states a hole
    over_a_hole: Vec<bool>,
    /// of a line that goes by its head: where the walk has found its file
    lies: crate::hash::Map<u32, ReadFrom>,
    /// what [`Source::bind`] answers, once that is known
    fixed: Vec<Option<bool>>,
    /// the lines to which the walk in hand gave a deep mark, the lower first; [`Source::walk`] empties it
    open: Vec<u32>,
}

/// What a line says of its module ([`crate::artifact::Says`]), read as the head's lines are read.
#[derive(Clone, Default)]
struct Said {
    notes: Vec<crate::artifact::NotedDecl>,
    unused: Vec<Span>,
    warnings: Vec<crate::scope::HeaderWarning>,
    tactic_calls: Option<Vec<TacticCall>>,
    /// of a module that was stopped; of any other, [`Line::walked`] has it
    walked: Vec<crate::scope::Walked>,
    handles: Vec<crate::span::Handle>,
    /// The rows of the axioms that the module declares, from its file's `axioms` line. With `skipped`, `holes` and `resting` below they are all the rows that a run has of a module which
    /// it takes from the cache.
    axioms: Vec<DeclReport>,
    /// [`ModuleReport::rests_on`]
    rests_on: Vec<super::RestedOn>,
    /// The rows of its declarations that were plainly skipped. Where there is one, the module was not admitted whole, and stands so: refused as it was judged.
    skipped: Vec<DeclReport>,
    /// In a run under `--allow-holes`: the rows of its declarations that stand in by their signatures, goals and all; and what its declarations rest on that has no body.
    holes: Vec<DeclReport>,
    resting: Vec<crate::incr::reuse::Resting>,
    stopped: Option<ElabError>,
}

/// What a check's answer says, beside their reports, of the roots that stood.
#[derive(Default)]
pub(super) struct Stood {
    /// those whose files name a native extension ([`LibraryChecked::cached_with_natives`])
    pub(super) with_natives: crate::hash::TextSet<String>,
    pub(super) names: Vec<String>,
    /// of each of them ([`LibraryChecked::imports`])
    pub(super) imports: Imports,
}

/// A module that stands as judged, or holds, and is in the graph all the same, since something that is visited reaches it. Its file is not read until something is asked of it, nor is its plug-in asked to make it: the graph
/// has it from its line. Only a text is so, a part, or a module that can be opened late ([`DepGraph::to_open_late`]); and only one that lends no syntax, states no axiom and no hole, rests on no hole of which its line does not tell, and was admitted whole over files that were.
pub(super) struct Unread {
    /// of its checked file: the content hash; and how long the head is, with [`crate::artifact::seal_of`] the file
    pub content: String,
    /// [`below::Stated::tie`]
    pub tie: String,
    /// (Of a part: 0, and the word that stands for its table.)
    pub head: (usize, Box<[u8]>),
    /// of a hashed file: [`below::Stated::sum`], as it was when the file was judged
    pub list: u128,
    /// It does not stand, but holds ([`above`]): it has been judged in this run.
    pub held: bool,
    /// [`crate::artifact::Head::passes`]
    pub passes: Vec<Row>,
    /// its children are not given, and its text declares none
    pub no_mod_line: bool,
    /// whether it can be opened late
    pub waits: bool,
    /// whether its plug-in gives it tactics
    tactics: bool,
    /// its plug-in fills it, so the graph does not go by its text
    pub filled: bool,
    /// [`Line::by_its_head`]
    pub by_its_head: bool,
    /// the imports to which no line leads that is used
    pub idle: crate::hash::TextSet<String>,
    /// the modules that it only looked at
    pub saw: Vec<String>,
    /// where the file lies; `None`: it is a part
    pub at: Option<ReadFrom>,
    /// where a part is read
    pub parts: Option<std::sync::Arc<tree::Parts>>,
    /// which of [`Front::sources`] has its line, and under which number
    line: (usize, u32),
    /// its report, until its turn
    pub report: Option<Box<ModuleReport>>,
    /// the head of its file, once asked for; `None`: it is not the head that was judged
    file: std::cell::OnceCell<Option<CachedFile>>,
}

/// How the `unread` text of a line begins that states what its module passes on whole and nothing else: no run may leave such a module unread.
const PASSES_ONLY: char = '-';

/// Whether a line's `unread` text lets its module be left unread.
fn leaves_unread(stated: &str) -> bool {
    !stated.starts_with(PASSES_ONLY)
}

/// The `unread` text of the line of a module that no run may leave unread but that passes a module on whole: the six lines, which are the module's own, stay empty, and only the public rows that denote a module follow. [`passes_whole_of`] reads them; [`Unread::read`] refuses the text. `None`: the module passes none on.
fn passes_only(head: crate::artifact::Head<'_>) -> Option<String> {
    let mut all = String::new();
    for row in head.passes().iter().filter(|row| row.public) {
        if let Denotes::Module(name) = &row.denotes {
            all.push_str(&format!("\n1m{}\t{name}\t", row.spelling));
        }
    }
    (!all.is_empty()).then(|| format!("{PASSES_ONLY}\n\n\n\n\n{all}"))
}

/// The modules that the public rows of a line's `unread` text denote (the rows are those that [`Unread::read`] reads): what the module passes on whole (C104). The six lines before them are the line's own.
pub(super) fn passes_whole_of(stated: &str) -> Vec<String> {
    let rows = stated.split('\n').skip(6);
    let mut all: Vec<String> = rows
        .filter(|line| line.starts_with('1') && line.as_bytes().get(1) == Some(&b'm'))
        .filter_map(|line| line.get(2..)?.split_once('\t')?.1.split_once('\t'))
        .map(|(name, _gives)| name.to_string())
        .collect();
    all.sort();
    all.dedup();
    all
}

impl Unread {
    /// What the line of such a module states, a line of text for each thing.
    fn stated(
        head: crate::artifact::Head<'_>,
        bytes: &[u8],
        (list, waits, tactics): (u128, bool, bool),
    ) -> Option<String> {
        let (length, sum) = match head.part() {
            Some(_) => (0, head.tables()[0].clone()),
            None => (bytes.len(), below::mark_of(bytes)?.replace('\n', "\t")),
        };
        let content = head.content();
        let mut all = format!("{list}\n{waits}\n{tactics}\n{content}\n{length}\n{sum}");
        for row in head.passes() {
            let (kind, name) = match &row.denotes {
                Denotes::Item(name) => ('i', &**name),
                Denotes::Module(name) => ('m', &**name),
                Denotes::AMember => ('c', ""),
            };
            let (public, spelling) = (u8::from(row.public), &row.spelling);
            let gives = row.gives.as_deref().unwrap_or_default();
            all.push_str(&format!("\n{public}{kind}{spelling}\t{name}\t{gives}"));
        }
        Some(all)
    }

    fn read(stated: &str, at: Option<ReadFrom>, line: (usize, u32)) -> Option<Unread> {
        let mut lines = stated.split('\n');
        let list = lines.next()?.parse().ok()?;
        let waits = lines.next()?.parse().ok()?;
        let tactics = lines.next()?.parse().ok()?;
        let content = lines.next()?.to_string();
        let (length, sum) = (lines.next()?.parse().ok()?, lines.next()?);
        (at.is_none() == (length == 0)).then_some(())?;
        let row = |line: &str| {
            let (spelling, rest) = line.get(2..)?.split_once('\t')?;
            let (name, gives) = rest.split_once('\t')?;
            let (spelling, public) = (spelling.to_string(), line.starts_with('1'));
            let gives = (!gives.is_empty()).then(|| gives.to_string());
            Some(match line.as_bytes()[1] {
                b'c' => Row::covers(spelling, public),
                kind => Row::new(spelling, name.into(), public, kind == b'm').giving(gives),
            })
        };
        Some(Unread {
            content,
            tie: String::new(),
            head: (length, sum.replace('\t', "\n").into_bytes().into()),
            list,
            held: false,
            passes: lines.map(row).collect::<Option<_>>()?,
            no_mod_line: false,
            waits,
            tactics,
            filled: false,
            by_its_head: false,
            idle: Default::default(),
            saw: Vec::new(),
            at,
            parts: None,
            line,
            report: None,
            file: Default::default(),
        })
    }

    /// Which of [`Front::sources`] has its line.
    pub(super) fn source(&self) -> usize {
        self.line.0
    }

    /// Of a part: the word that stands for its table.
    pub(super) fn table_of_a_part(&self) -> Option<&str> {
        let word = self.at.is_none().then_some(self.head.1.trim_ascii_end())?;
        std::str::from_utf8(word).ok()
    }

    /// The head of the file of the module `name`, if it is the head that was judged; or its part.
    pub(super) fn file(&self, name: &str) -> Option<&CachedFile> {
        let read = || {
            let Some(at) = &self.at else {
                let part = self.parts.as_ref()?.of(name)?.ok()?;
                return (part.1.content == self.content).then_some(CachedFile::Part(part));
            };
            (CachedFile::read(at, true, false).ok()).filter(|file| {
                matches!(file, CachedFile::Head(head, _) if head.len() == self.head.0 && head.starts_with(&self.head.1))
            })
        };
        self.file.get_or_init(read).as_ref()
    }
}

/// The parts of the graph that are read once the loop is over.
struct Graph<'g> {
    mods: &'g [DepModule],
    index: &'g ByName,
    order: &'g [usize],
}

pub(super) struct Front {
    /// First the run's own record, which it writes when the loop is over. Then, in a run under `--allow-holes`, the plain records that it can read: that of the cache's own directory and
    /// those of the directories below, in their order. In a run without the flag, the flag's record in the cache's own directory. A root stands by the first that lets it.
    sources: Vec<Source>,
    now: Now,
    /// By the own record's numbers, of a module that is no root: whether it has been asked ([`Front::stands_below`]).
    lower: Vec<bool>,
    /// by the same numbers: what [`Front::beneath_the_steps`] has met. It is kept between calls, since what the walk starts from only grows.
    beneath: std::cell::RefCell<Vec<bool>>,
    /// the roots' whole names, in the order given; `None`: it names nothing
    roots: Vec<Option<String>>,
    above: above::Above,
    roots_may: RootsMay,
    /// an attempt before this one was given up
    again: bool,
    /// If the key has the lower steps' sums: those sums. The inner `None`: a step ran while the key was made.
    sums: Option<Option<Vec<Vec<u8>>>>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum RootsMay {
    StandOrWait,
    Stand,
    /// They are to be printed, so they are filled, and only what lies beneath them can be left unread.
    Neither,
}

impl Found {
    /// What the line of the module `k` says of it. `Some(None)`: nothing. `None`: it cannot be read, the module's text cannot be had, of which its places are places, or it lacks goals or calls of tactics that the caller wants.
    fn said(
        (k, is_root): (u32, bool),
        record: &Record,
        now: &mut Now,
        resolve: &mut Resolve<'_>,
    ) -> Option<Option<Said>> {
        let name = record.name(k);
        let says = record.rest(k)?.says;
        if let Some(kept) = KeptStop::read(says) {
            now.texts.insert(name.to_string(), resolve.read(name).ok()?);
            return Some(Some(Said {
                stopped: Some(kept.stopped),
                walked: kept.walked,
                handles: kept.handles,
                ..Default::default()
            }));
        }
        let Some(
            [
                noted,
                unused,
                warnings,
                handles,
                axioms,
                rests_on,
                skipped,
                holes,
                resting,
                tactics,
            ],
        ) = says
        else {
            return (!(now.lists_tactics)(name)).then_some(None);
        };
        let resting = resting.split(BEHIND_THE_ROWS).next()?;
        let numbers = |line: &str| -> Option<Vec<u32>> {
            line.split_whitespace().map(|w| w.parse().ok()).collect()
        };
        let (unused, handles) = (numbers(unused)?, numbers(handles)?);
        let none = |list: &str| list == "[]" || list.is_empty();
        // (the text is wanted only for what is shown at a place in it)
        let placed = !(unused.is_empty()
            && [noted, warnings, axioms, skipped, holes, resting, tactics]
                .into_iter()
                .all(none));
        if placed && !now.texts.contains_key(name) && !is_absent(name, resolve) {
            now.texts.insert(name.to_string(), resolve.read(name).ok()?);
        }
        let src = now.texts.get(name).map_or("", |text| &*text.src);
        let said = Said {
            notes: crate::artifact::NotedDecl::parse_line(noted).ok()?,
            unused: (unused.len().is_multiple_of(2)).then(|| {
                (unused.as_chunks::<2>().0.iter())
                    .map(|at| Span {
                        start: at[0],
                        end: at[1],
                    })
                    .collect()
            })?,
            warnings: match none(warnings) {
                true => Vec::new(),
                false => crate::artifact::warnings_of_json(warnings)?,
            },
            tactic_calls: match tactics.is_empty() {
                true => (!(now.lists_tactics)(name)).then_some(None)?,
                false => Some(TacticCall::read(tactics)?),
            },
            walked: Vec::new(),
            axioms: match none(axioms) {
                true => Vec::new(),
                false => crate::artifact::axioms_on(axioms, src, handles.len()).ok()?,
            },
            rests_on: crate::artifact::rested_on(rests_on).ok()?,
            skipped: match none(skipped) {
                true => Vec::new(),
                false => crate::artifact::skipped_on(skipped, src, handles.len()).ok()?,
            },
            holes: match none(holes) {
                true => Vec::new(),
                false => crate::artifact::holes_on(holes, src, handles.len()).ok()?,
            },
            resting: crate::incr::reuse::decode_resting(resting, src, handles.len())?,
            handles: handles.into_iter().map(crate::span::Handle).collect(),
            stopped: None,
        };
        let mut goals = (said.skipped.iter().chain(&said.holes)).flat_map(|d| &d.goals);
        let serves = !(goals.any(|g| g.counted) && (now.shows_goals)(name, is_root));
        serves.then_some(Some(said))
    }

    fn holds(&mut self, k: u32, record: &Record, now: &mut Now, resolve: &mut Resolve<'_>) -> bool {
        if let Some(known) = self.holds[k as usize] {
            return known;
        }
        let name = record.name(k);
        let was = record.mark(k);
        let mark = match now.marks.get(name).filter(|_| now.shared) {
            Some(known) => *known,
            None => {
                let (mark, text) = mark_now(name, resolve).unzip();
                if now.shared {
                    now.marks.insert(name.to_string(), mark);
                }
                // (a text whose mark is not the line's is of use only to another record's walk)
                if let Some(text) = text.flatten().filter(|_| now.shared || mark == was) {
                    now.texts.insert(name.to_string(), text);
                }
                mark
            }
        };
        let holds = mark.is_some() && mark == was;
        self.holds[k as usize] = Some(holds);
        holds
    }

    fn shape(
        &mut self,
        name: &str,
        record: &Record,
        now: &mut Now,
        resolve: &mut Resolve<'_>,
    ) -> Option<Digest> {
        if let Some(known) = now.shape.get(name) {
            return *known;
        }
        let line = record.number(name).filter(|&k| record.has_a_line(k));
        let shape = match resolve.children_given(name) {
            Some(given) => Some(shape_of(true, given)),
            None if is_absent(name, resolve) => Some(shape_of(false, Vec::new())),
            // (a text's `mod` lines stand under its mark; children that were given, and are given no more, do not)
            None => match line.filter(|&k| {
                self.holds(k, record, now, resolve)
                    && record.rest(k).is_some_and(|line| !line.given)
            }) {
                Some(k) => record.shape(k),
                // (another text than the line's, or a module that paths only go through, which has no line: its header is read)
                None => declared_by(name, now.stack, resolve).map(|mods| shape_of(false, mods)),
            },
        };
        now.shape.insert(name.to_string(), shape);
        shape
    }

    /// The deep mark of `k`, all of whose edges are done. `as_recorded`: over the deep marks that the lines of those edges state, and not over those that have come out now.
    fn deep_of(
        &mut self,
        (k, as_recorded): (u32, bool),
        key: &Digest,
        record: &Record,
        now: &mut Now,
        resolve: &mut Resolve<'_>,
    ) -> Option<Digest> {
        let line = record.rest(k)?;
        let lost = KeptStop::read(line.says).map(|kept| {
            let mut shape =
                |of: &str, resolve: &mut Resolve<'_>| self.shape(of, record, now, resolve);
            what_is_at((&kept.lost, record.name(k)), resolve, &mut shape)
        });
        let (head, length) = (line.below.filter(|_| line.by_its_head))
            .map(|head| (head, line.bytes))
            .unzip();
        if let Some(head) = head {
            let (at, bytes) = now.met_first(record.name(k), true)?;
            // (it is forgiven nothing where it is no step's)
            at.is_a_steps(&now.plain, record.name(k)).then_some(())?;
            (Some(bytes) == length && at.is_marked(head)).then_some(())?;
            self.lies.insert(k, at);
        }
        let mut above = Vec::new();
        for ancestor in ancestors(record.name(k)) {
            above.push(self.shape(ancestor, record, now, resolve)?);
        }
        let own = self.shape(record.name(k), record, now, resolve)?;
        let mut below = Vec::new();
        self.over_a_hole[k as usize] = line.says.is_some_and(|says| !says[7].is_empty());
        for (to, edge) in record.edges(k) {
            self.over_a_hole[k as usize] |= edge != Edge::Child && self.over_a_hole[to as usize];
            below.push(match edge {
                Edge::Child => Err(self.child(k, to, record, resolve)?),
                _ if as_recorded => Ok(record.deep(to)?),
                _ => Ok(self.deep[to as usize]?),
            });
        }
        Some(crate::judged::deep(
            key,
            record.name(k),
            &with_its_file(record.mark(k)?, line.face.content, head.or(lost.as_deref())),
            &own,
            above.into_iter(),
            below.into_iter(),
        ))
    }

    /// The name of `to`, a child that `k` declares, if it can be had.
    fn child<'r>(
        &self,
        k: u32,
        to: u32,
        record: &'r Record,
        resolve: &mut Resolve<'_>,
    ) -> Option<&'r str> {
        let child = record.name(to);
        let there = self.holds[to as usize] == Some(true)
            || resolve.mounts(record.name(k)).child(child).is_some()
            || (resolve.named_whole(child).is_ok_and(|whole| whole == child)
                && resolve.no_module(child).is_none());
        there.then_some(child)
    }

    /// Walks from `root` down the record's lines, each module after what its line imports.
    fn walk(
        &mut self,
        root: u32,
        key: &Digest,
        record: &Record,
        now: &mut Now,
        resolve: &mut Resolve<'_>,
    ) {
        if self.met[root as usize] != 0 {
            return;
        }
        self.met[root as usize] = 1;
        let mut stack: Vec<(u32, u32)> = vec![(root, 0)];
        while let Some(&(k, next)) = stack.last() {
            let moved = next == 0 && !self.holds(k, record, now, resolve);
            match record.edge(k, next).filter(|_| !moved) {
                Some((to, edge)) => {
                    stack.last_mut().expect("not empty").1 += 1;
                    if edge != Edge::Child && self.met[to as usize] == 0 {
                        self.met[to as usize] = 1;
                        stack.push((to, 0));
                    }
                }
                None => {
                    if !moved {
                        self.deep[k as usize] = self.deep_of((k, false), key, record, now, resolve);
                        (self.open).extend(self.deep[k as usize].map(|_| k));
                    }
                    self.met[k as usize] = 2;
                    stack.pop();
                }
            }
        }
    }
}

impl Front {
    /// Reads the records that the run goes by ([`Front::sources`]), and finds which of `roots` stand, or wait if they may ([`above`]). Gives with it the roots that the checking loop is to be asked for at first, as they
    /// were given; and, by their whole names, the modules that the standing roots' lines lead to and that are no roots, which are judged as ever, and those that are fetched.
    pub(super) fn new(
        roots: &[String],
        as_written: bool,
        (cache, lower, carried): (&Cache, &Lower, &[Vec<u8>]),
        (opts, roots_may, again): (&CheckOptions, RootsMay, bool),
        resolve: &mut Resolve<'_>,
    ) -> (Front, Vec<String>, [Vec<String>; 2]) {
        let own = match opts.allow_holes {
            true => Of::WithHoles,
            false => Of::Plain,
        };
        let steps = || lower.steps().map(|it| it.0);
        let sums = (!resolve.plugins().absent().is_empty()).then(|| {
            let sums = below::sums_of(steps());
            carried_with(|| sums.clone(), resolve).filter(|again| carried.starts_with(again))?;
            sums
        });
        let tables: Vec<String> = opts.passes.iter().map(|it| it.mark()).collect();
        let mut sources = vec![Source::over(
            Record::read_of(&cache.dir, own),
            (key((opts, carried), resolve, opts.allow_holes), &tables),
            None,
        )];
        if opts.allow_holes {
            let plain = key((opts, carried), resolve, false);
            // (the directory of an archive is not looked at)
            let below = opts.cache_below.iter().filter(|b| b.archive.is_none());
            let dirs = std::iter::once(&cache.dir).chain(below.map(|b| &b.dir));
            for dir in dirs.filter(|dir| dir.join(Of::Plain.file()).is_file()) {
                let record = Record::read_of(dir, Of::Plain);
                sources.push(Source::over(record, (plain, &tables), Some(dir.clone())));
            }
        } else if cache.judged_with_holes_path().is_file() {
            let record = Record::read_of(&cache.dir, Of::WithHoles);
            let theirs = key((opts, carried), resolve, true);
            sources.push(Source::over(
                record,
                (theirs, &tables),
                Some(cache.dir.clone()),
            ));
        }
        // (An attempt was given up for [`Front::had_its_turn`] or [`Front::was_raced`]. This one walks no line, so no deep mark comes out: each module has its turn, or holds: [`above`].)
        if again {
            sources.truncate(1);
            sources[0].found.met.fill(2);
        }
        let plain = lower.plain();
        // (over parts a step's file goes before a plain directory's, as in the graph)
        let lower = match resolve.plugins().absent().is_empty() {
            true => lower.clone(),
            false => lower.with_last(|b| plain.contains(&b.dir)),
        };
        let mut now = Now {
            shared: sources.len() > 1,
            marks: Default::default(),
            texts: Default::default(),
            shape: Default::default(),
            children: Default::default(),
            places: (cache.clone(), lower),
            plain,
            listed: Default::default(),
            second_places: !opts.allow_holes,
            shows_goals: opts.shows_goals,
            lists_tactics: opts.lists_tactics,
            stack: opts.limits.stack,
            ids: Ids::with_room_for(sources[0].record.names()),
        };
        let names: Vec<Option<String>> = (roots.iter())
            .map(|root| match as_written {
                true => resolve.resolve(None, root).ok(),
                false => Some(root.clone()),
            })
            .collect();
        // (the walks below, or the visits, ask as a rule for the text of all that the roots' lines lead to)
        let record = &sources[0].record;
        let mut todo = Vec::from_iter(names.iter().flatten().filter_map(|it| record.number(it)));
        let (mut met, mut led_to) = (vec![false; record.names()], Vec::new());
        while let Some(k) = todo.pop().filter(|_| !again) {
            if !std::mem::replace(&mut met[k as usize], true) {
                led_to.push(record.name(k));
                todo.extend(
                    record
                        .edges(k)
                        .filter(|it| it.1 != Edge::Child)
                        .map(|it| it.0),
                );
            }
        }
        tree::read_ahead(led_to.into_iter(), resolve, cache.threads);
        let mut asked = Vec::new();
        for (root, name) in roots.iter().zip(&names) {
            let (mut known, mut named_before) = (false, false);
            for s in &mut sources {
                s.roots_are_made = roots_may == RootsMay::Neither;
                s.in_hand = name.as_deref().and_then(|name| s.record.number(name));
                if let Some(k) = s.in_hand {
                    known = true;
                    named_before |= std::mem::replace(&mut s.is_root[k as usize], true);
                }
            }
            let Some(name) = name.as_deref().filter(|_| known) else {
                asked.push((root.clone(), None));
                continue;
            };
            // (a root that is named twice, or in two spellings, is one module)
            if named_before {
                continue;
            }
            if roots_may == RootsMay::Neither
                || !(sources.iter_mut())
                    .any(|s| s.lets_stand(name, &mut now, opts.allow_holes, resolve))
            {
                asked.push((root.clone(), sources[0].in_hand));
            }
        }
        // What the roots that STAND lead to and is no root. (Their lines hold, and so do all the lines beneath them. What a root that is asked for reaches, the loop finds by itself: its line
        // may be stale, and lead to a module that nothing reaches any more.)
        let mut also: Vec<String> = Vec::new();
        for s in &mut sources {
            also.extend(s.leads_to(s.standing.clone(), &ByName::new()));
        }
        if sources.len() > 1 {
            also.sort();
            also.dedup();
        }
        let mut front = Front {
            lower: vec![false; sources[0].record.names()],
            beneath: Default::default(),
            sources,
            now,
            roots: names,
            above: Default::default(),
            roots_may,
            again,
            sums,
        };
        also.retain(|name| !front.stands_below(name, resolve));
        let record = &front.sources[0].record;
        let roots_wait = roots_may == RootsMay::StandOrWait;
        let may_wait = |k: &Option<u32>| k.filter(|&k| roots_wait && record.has_a_line(k));
        let wait: Vec<u32> = asked.iter().filter_map(|(_, k)| may_wait(k)).collect();
        front.wait(wait, resolve);
        let [enter, led_to, fetched] = front.settle(None, false, resolve);
        also.extend(led_to);
        let record = &front.sources[0].record;
        let mut wait: Set<u32> = front.above.roots.iter().copied().collect();
        (enter.iter().filter_map(|name| record.number(name))).for_each(|k| _ = wait.remove(&k));
        front.above.roots.retain(|k| wait.contains(k));
        asked.retain(|(_, k)| !k.is_some_and(|k| wait.contains(&k)));
        let asked: Vec<String> = asked.into_iter().map(|it| it.0).collect();
        // (The texts are for the reports of what stands; what is visited is read by the loop. With one record the others are left, as they ever were: to find them costs more than it saves.)
        if front.now.shared {
            let above = front.above.roots.iter().chain(&front.above.hold);
            let above = above.chain(front.above.waits.sorted());
            let above = above.map(|&k| front.sources[0].record.name(k));
            let stands: crate::hash::TextSet<&str> = (front.sources.iter())
                .flat_map(|s| s.standing.iter().map(|&k| s.record.name(k)))
                .chain(above)
                .collect();
            (front.now.texts).retain(|name, _| stands.contains(name.as_str()));
        }
        (front, asked, [also, fetched])
    }

    /// Whether the module `name` is no root and stands by the run's own record: over its file in a directory below ([`lets_stand_below`]), or as a part.
    fn stands_below(&mut self, name: &str, resolve: &mut Resolve<'_>) -> bool {
        let own = &mut self.sources[0];
        let settled = |&k: &u32| !own.is_root[k as usize] && !self.above.waits.contains(&k);
        let Some(k) = own.record.number(name).filter(settled) else {
            return false;
        };
        let asked = std::mem::replace(&mut self.lower[k as usize], true);
        if !asked && self.above.held.contains_key(&k) {
            own.standing.push(k);
        } else if !asked
            && ((own.record.rest(k)).is_some_and(|line| line.below.is_some())
                && lets_stand_below(name, resolve)
                || is_absent(name, resolve))
        {
            own.in_hand = Some(k);
            own.lets_stand(name, &mut self.now, true, resolve);
        }
        own.at.contains_key(&k)
    }

    /// The modules that stand as parts, or over hashed files of the lower steps. (One that holds above an edit is neither: a root's file lies in the cache's own directory, and [`Front::may_hold`] wants a lower one to go by its reads.)
    pub(super) fn of_the_steps(&self) -> impl Iterator<Item = &str> {
        (self.sources.iter()).flat_map(|s| s.of_the_steps.iter().map(|&k| s.record.name(k)))
    }

    /// A test of a module. First: whether it is among those, the lower modules to which waiting roots may lead, or what these reach by the run's own record. Second: whether a line of that
    /// record also leaves it unread, so that all its edges in the graph are among them too. Drop the test before the next call: it holds what was met.
    pub(super) fn beneath_the_steps(&self) -> impl Fn(&DepModule) -> [bool; 2] {
        let record = &self.sources[0].record;
        let mut met = self.beneath.borrow_mut();
        met.resize(record.names(), false);
        let steps = self.of_the_steps().filter_map(|it| record.number(it));
        let mut is_new = |k: &u32| !std::mem::replace(&mut met[*k as usize], true);
        let mut todo: Vec<u32> = (steps.chain(self.above.lower.iter().copied()))
            .filter(&mut is_new)
            .collect();
        while let Some(k) = todo.pop() {
            let edges = record.edges(k).filter(|it| it.1 != Edge::Child);
            todo.extend(edges.map(|it| it.0).filter(&mut is_new));
        }
        move |m| {
            let line = (m.unread.as_ref().map(|it| it.line)).filter(|it| it.0 == 0);
            let k = line.map(|it| it.1).or_else(|| record.number(&m.text.name));
            let met = k.is_some_and(|k| met[k as usize]);
            [met, met && line.is_some()]
        }
    }

    /// Whether the parts may be others than when the key was made. They are read as they are wanted, so what the run has read may not be what its key speaks of.
    /// `surely`: a folder that could not be held open does not count as moved.
    fn a_lower_step_has_run(&self, surely: bool) -> bool {
        let lower = &self.now.places.1;
        let now = || below::sums_of(lower.steps().map(|it| it.0));
        (self.sums.as_ref()).is_some_and(|then| {
            then.is_none() || !lower.folders_have_stayed(surely) || *then != now()
        })
    }

    /// The first root, if the first attempt has gone by lines while a lower step ran. New files may then be refused beside old parts.
    pub(super) fn was_raced(&self) -> Option<&str> {
        let by_lines = !self.again && self.sources.iter().any(|it| it.record.names() > 0);
        let mut roots = self.roots.iter().flatten().map(String::as_str);
        roots
            .find(|_| by_lines)
            .filter(|_| self.a_lower_step_has_run(true))
    }

    /// What the line [`LINES_BY_PARTS`] says.
    pub(super) fn lines_by_parts(&self) -> tree::LinesByParts {
        let Source { record, key, .. } = &self.sources[0];
        let line = (record.number(LINES_BY_PARTS)).filter(|&k| record.deep(k) == Some(*key));
        let mut said = tree::LinesByParts::default();
        for (to, edge) in line.into_iter().flat_map(|k| record.edges(k)) {
            let among = match edge {
                Edge::Child => &mut said.not_pub,
                _ => &mut said.of,
            };
            among.insert(record.name(to).to_string());
        }
        said
    }

    /// Whether the line [`HELD_TOGETHER`] lists all of `names` and [`Front::of_the_steps`], each with the id that it has now. It walks `names`, which may bind their lines.
    pub(super) fn were_held_together<'n>(
        &mut self,
        mut names: impl Iterator<Item = &'n str>,
        resolve: &mut Resolve<'_>,
    ) -> bool {
        let Source { record, key, .. } = &self.sources[0];
        let line = (record.number(HELD_TOGETHER)).filter(|&k| record.deep(k) == Some(*key));
        let ids = line
            .and_then(|k| record.rest(k)?.unread)
            .unwrap_or_default();
        let (mut listed, mut ids) = (vec![None; record.names()], ids.split(' '));
        for (to, _) in line.into_iter().flat_map(|k| record.edges(k)) {
            listed[to as usize] = ids.next().and_then(|it| it.parse::<u128>().ok());
        }
        let is = |k: u32, id: Option<Fixed>| id.is_some() && listed[k as usize] == id.map(short);
        let mut stand = self.of_the_steps();
        let stands = |it| (record.number(it)).is_some_and(|k| is(k, self.now.ids.of(it)));
        let all = stand.all(stands);
        drop(stand);
        let own = &mut self.sources[0];
        all && names.all(|name| {
            own.record.number(name).is_some_and(|k| {
                own.walk(k, &mut self.now, resolve);
                is(k, self.now.ids.of(name))
            })
        })
    }

    /// Whether the record may leave a module unread. It needs nothing of the graph, so a job of the pool can ask.
    pub(super) fn may_be_unread(&self) -> impl Fn(&str) -> bool + Send + Sync + 'static {
        let none =
            self.above.roots.is_empty() && self.sources.iter().all(|s| s.standing.is_empty());
        let records = Vec::from_iter(self.sources.iter().map(|s| s.record.clone()));
        move |name| {
            let line = |it: &std::sync::Arc<Record>| {
                Some(it.rest(it.number(name)?)?.unread.is_some_and(leaves_unread))
            };
            !none && records.iter().any(|it| line(it) == Some(true))
        }
    }

    /// The whole names of the roots that stand, or wait above an edit.
    pub(super) fn roots_not_asked(&self) -> impl Iterator<Item = String> + '_ {
        let stand = (self.sources.iter()).flat_map(|s| {
            (s.standing.iter().filter(|&&k| s.is_root[k as usize])).map(|&k| s.record.name(k))
        });
        let above = (self.above.roots.iter()).map(|&k| self.sources[0].record.name(k));
        stand.chain(above).map(str::to_string)
    }

    /// The roots that waited lose their lines: what they led to late may be what the attempt was given up for, and the next run is to meet it at once.
    pub(super) fn is_given_up(&self, cache: &Cache) {
        if !self.above.roots.is_empty() {
            let (record, named) = (&self.sources[0].record, Default::default());
            record.write(&cache.dir, &named, Vec::new(), &self.above.roots);
        }
    }

    /// How many modules of the record may yet enter the graph, for the roots that wait.
    pub(super) fn may_enter(&self) -> usize {
        match self.above.roots.is_empty() {
            true => 0,
            false => self.sources[0].record.names(),
        }
    }

    /// Whether a run under this key, with `--allow-holes` or without, has taken or written the checked file of the module `name` whose seal is `sum` ([`Line::sum`]) while each of `parts` was what it is now. That is so if
    /// the module's line was made over the lines that the record has of its edges, and the deep marks of `parts`, which are among those, come out as recorded. It binds the lines of `parts` ([`Source::bind`]), and no others.
    pub(super) fn held_over(
        &mut self,
        (name, sum, a_steps): (&str, &str, bool),
        parts: &[&str],
        resolve: &mut Resolve<'_>,
    ) -> bool {
        let now = &mut self.now;
        self.sources.iter_mut().any(|s| {
            let record = &s.record;
            // (a step's file that was held to hashes had its reads skipped)
            let line = |k: &u32| {
                (record.rest(*k)).is_some_and(|it| (it.sum, it.by_its_head) == (Some(sum), a_steps))
            };
            let Some(k) = record.number(name).filter(line) else {
                return false;
            };
            s.walk(k, now, resolve);
            let edges = s.record.edges(k).filter(|it| it.1 != Edge::Child);
            let edges: Set<u32> = edges.map(|it| it.0).collect();
            parts.iter().all(|part| {
                let to = s.record.number(part).filter(|to| edges.contains(to));
                to.is_some_and(|to| s.unmoved(to) && s.bind(to, now))
            }) && (s.found).deep_of((k, true), &s.key, &s.record, now, resolve) == s.record.deep(k)
        })
    }

    /// The turn of the module `name`, which was read, is over, and its file has `content` (`None`: it has no file). False: it has another id, so the attempt is to be given up.
    pub(super) fn had_its_turn(&mut self, name: &str, content: Option<&str>) -> bool {
        let id = content.map_or(NO_MARK, content_as_kept);
        self.now.ids.fix(name, id).is_some()
    }

    /// The refusals that are kept on the line by which `name` stands: for the loop, which comes to it when something that was edited imports it.
    pub(super) fn refusals_of(&self, name: &str) -> Option<&str> {
        let line = self.line_it_stands_by(name);
        Some(line.filter(|it| it.keeps_refusals())?.says?[6])
    }

    /// Whether the module `name` stands over a file at its second place.
    pub(super) fn stands_at_its_second_place(&self, name: &str) -> bool {
        let own = &self.sources[0];
        let at = own
            .record
            .number(name)
            .and_then(|k| own.at.get(&k)?.as_ref());
        at.is_some_and(ReadFrom::is_a_second_place)
    }

    /// By name, what the lines of the run's own record say of what rests on a hole, whether their modules stand or not ([`MayRest::as_said`]).
    pub(super) fn rests_as_said(&self) -> crate::hash::TextMap<String, String> {
        let record = &self.sources[0].record;
        let said = |k| Some(record.rest(k)?.says?[8]).filter(|it| it.contains(BEHIND_THE_ROWS));
        (0..record.names() as u32)
            .filter_map(|k| Some((record.name(k).to_string(), said(k)?.to_string())))
            .collect()
    }

    /// WHAT COUNTS IN THE VERDICT is what the roots reach. A module in the graph leads on by its edges there. One that is reported from outside the graph, which a root always reaches, leads on by
    /// its line. This gives the modules at which that walk enters the graph, but for the roots that were asked for.
    pub(super) fn counted_in(&self, graph: &DepGraph) -> Vec<usize> {
        let own = &self.sources[0].record;
        let waited = self.above.roots.iter().map(|&k| own.name(k));
        let mut all: Vec<usize> = waited
            .filter_map(|it| graph.index.get(it).copied())
            .collect();
        for s in &self.sources {
            let mut met = vec![false; s.record.names()];
            for &k in &s.standing {
                if let Some(&j) = graph.index.get(s.record.name(k)) {
                    all.extend(s.is_root[k as usize].then_some(j));
                    continue;
                }
                let fetched = s.record.edges(k).filter(|it| it.1.fetches());
                let new = fetched.filter(|it| !std::mem::replace(&mut met[it.0 as usize], true));
                all.extend(new.filter_map(|it| graph.index.get(s.record.name(it.0))));
            }
        }
        all
    }

    /// What stands in the graph for the module `name`, if it need not be read; the modules that it imports, and those that its file brings, by their numbers in the record of [`Unread::source`] ([`Front::named_by`]); and its text, which is empty if its plug-in fills it and gives it no tactic.
    pub(super) fn unread(
        &mut self,
        name: &str,
        resolve: &mut Resolve<'_>,
    ) -> Option<(Unread, [Vec<u32>; 2], ModuleText)> {
        let own = &self.sources[0].record;
        let line = own.number(name).and_then(|k| own.rest(k));
        if line.is_some_and(|line| line.unread.is_some_and(leaves_unread)) {
            self.stands_below(name, resolve);
        }
        // (A module that is no root, and whose file lies below, may also have a line that is lent.)
        let stands = |s: &Source| (s.record.number(name)).is_some_and(|k| s.at.contains_key(&k));
        if !self.sources.iter().any(stands) && lets_stand_below(name, resolve) {
            let now = &mut self.now;
            let _ = self.sources.iter_mut().skip(1).any(|s| {
                let spared = |&k: &u32| {
                    let line = s.record.rest(k);
                    line.is_some_and(|it| it.unread.is_some_and(leaves_unread))
                };
                s.in_hand =
                    (s.record.number(name).filter(spared)).filter(|&k| !s.is_root[k as usize]);
                s.lets_stand(name, now, true, resolve)
            });
        }
        let (s, k, at) = (self.sources.iter().enumerate()).find_map(|(s, source)| {
            let k = source.record.number(name)?;
            Some((s, k, source.at.get(&k)?.clone()))
        })?;
        let held = self.above.held.get(&k).filter(|_| s == 0);
        held.is_none_or(|held| !held.in_part).then_some(())?;
        let source = &mut self.sources[s];
        let mut unread = Unread::read(source.record.rest(k)?.unread?, at, (s, k))?;
        unread.held = held.is_some();
        let mut report = source.report(k, &mut self.now, false, resolve)?;
        let handed = match &report.plugin {
            Some(_) if unread.at.is_none() => None,
            Some(it) if it.built.is_some() || resolve.mark(name).is_some() => None,
            _ => Some(resolve.read(name).ok()?),
        };
        let handed = handed.filter(|text| !text.is_built());
        unread.filled = handed.is_none();
        if let Some(text) = &handed {
            (report.path, report.src) = (text.path.clone(), text.src.clone());
            report.plugin = text.plugin.clone();
        }
        // (No file holds a tactic's code. So the plug-in is asked for a module that has tactics, though its mark holds.)
        let with_tactics = (unread.tactics && unread.filled).then(|| resolve.read(name));
        let handed = handed.or(with_tactics.transpose().ok()?);
        let text = handed.unwrap_or_else(|| ModuleText {
            name: name.to_string(),
            path: None,
            library: report.library.clone(),
            src: "".into(),
            plugin: report.plugin.clone(),
        });
        unread.tie = below::Stated::tie(&unread.content, &report.rests_on);
        unread.report = Some(Box::new(report));
        let record = &source.record;
        let of_kinds = |kinds: &[Edge]| -> Vec<u32> {
            let edges = record.edges(k).filter(|(_, edge)| kinds.contains(edge));
            edges.map(|(to, _)| to).collect()
        };
        let imports = of_kinds(&[Edge::Import, Edge::Idle]);
        let (brought, saw) = (of_kinds(&[Edge::Brought]), of_kinds(&[Edge::Saw]));
        let named = |to: u32| record.name(to).to_string();
        unread.saw = saw.into_iter().map(named).collect();
        unread.idle = of_kinds(&[Edge::Idle]).into_iter().map(named).collect();
        if !unread.idle.is_empty() {
            let used = of_kinds(&[Edge::Import]);
            (used.iter()).for_each(|&used| _ = unread.idle.remove(record.name(used)));
        }
        let line = record.rest(k)?;
        unread.by_its_head = line.by_its_head;
        unread.no_mod_line = !line.given && record.edges(k).all(|it| it.1 != Edge::Child);
        Some((unread, [imports, brought], text))
    }

    /// The name that has the number `to` in the record of the source `s`, and how many names that record has.
    pub(super) fn named_by(&self, s: usize, to: u32) -> (&str, usize) {
        let record = &self.sources[s].record;
        (record.name(to), record.names())
    }

    /// After the checking loop. Puts into `modules`, its reports, one for each root that stands and that the loop did not come to; puts all in the order that a run over all roots gives; and
    /// writes the run's own record (but see [`CheckOptions::keeps_records`]), with a line for each module that the loop took from a valid file, or made from source and wrote a file for. It gives what else the check's answer says of
    /// those that stood.
    pub(super) fn close(
        mut self,
        graph: &mut DepGraph,
        modules: &mut Vec<ModuleReport>,
        cache: &Cache,
        opts: &CheckOptions,
        resolve: &mut Resolve<'_>,
    ) -> Stood {
        let mut of_them = Stood::default();
        let cache_debug = std::env::var_os("ANTT_CACHE_DEBUG").is_some();
        // the reports of those that stand
        let mut next_file = graph.mods.len() as u32 + 1;
        // (which of the sources, and the line's number in its record)
        let mut stood: Vec<(usize, u32)> = Vec::new();
        let standing: Vec<(usize, u32)> = (self.sources.iter().enumerate())
            .flat_map(|(s, source)| source.standing.iter().map(move |&k| (s, k)))
            .collect();
        modules.reserve(standing.len());
        // (by each record's numbers: the place in `standing` of the last line that imports the module)
        let mut met: Vec<Vec<usize>> = (self.sources.iter())
            .map(|s| vec![usize::MAX; s.record.names()])
            .collect();
        // (and its number among the imports)
        let mut numbers: Vec<Vec<Option<u32>>> =
            (met.iter().map(|it| vec![None; it.len()])).collect();
        for (nth, &(s, k)) in standing.iter().enumerate() {
            let record = &self.sources[s].record;
            let name = record.name(k).to_string();
            let in_the_graph = graph.index.get(&name).map(|&k| &graph.mods[k]);
            if in_the_graph.is_none_or(|m| m.unread.is_some())
                && record.rest(k).is_some_and(|line| line.natives)
            {
                of_them.with_natives.insert(name.clone());
            }
            if in_the_graph.is_some() {
                continue;
            }
            // (each once: a text can reach one module through a `pub use` line and by its own path)
            let mut is_new = |to: u32| std::mem::replace(&mut met[s][to as usize], nth) != nth;
            let imports = (record.edges(k))
                .filter(|(to, edge)| edge.fetches() && is_new(*to))
                .map(|(to, _)| {
                    let number = || of_them.imports.number(record.name(to));
                    *numbers[s][to as usize].get_or_insert_with(number)
                })
                .collect();
            let Some(mut report) = self.sources[s].report(k, &mut self.now, true, resolve) else {
                continue;
            };
            if let Some(held) = self.above.held.get(&k).filter(|_| s == 0) {
                report.over_a_file_in_part = held.over_in_part;
            }
            report.file = FileId(next_file);
            next_file += 1;
            report.hold_to(&opts.axioms);
            if cache_debug {
                let why = match s == 0 && self.above.held.contains_key(&k) {
                    true => "nothing that it read has changed",
                    false => "it and all that it reaches are unchanged",
                };
                crate::report::say(format_args!(
                    "antt: cache: {name}: stands as judged; {why}; not visited"
                ));
            }
            of_them.imports.set(&name, imports);
            of_them.names.push(name);
            modules.push(report);
            stood.push((s, k));
        }
        // (the list of each report, with what its module passes on whole: those that stood come from their lines, and may pass on what the loop made)
        graph.settle_lists(modules, 0, opts);
        let mut together: Vec<String> = (modules.iter())
            .filter(|m| graph.over_parts && m.origin.taken_from_its_file().is_some())
            .filter(|m| {
                let k = graph.index.get(&m.name);
                k.is_some_and(|&k| graph.mods[k].is_part() || graph.of_a_step(k))
            })
            .map(|m| m.name.clone())
            .collect();
        if self.were_held_together(together.iter().map(String::as_str), resolve) {
            together.clear();
        }
        together.sort_unstable();
        let (record, key) = (&self.sources[0].record, self.sources[0].key);
        let with_tables = self.sources[0].with_tables;
        let lower = self.now.places.1.clone();
        // the lines
        let taken: crate::hash::Map<&str, &ModuleReport> = (modules.iter())
            .filter(|m| m.origin.taken_from_its_file().is_some() || m.origin.wrote_its_file())
            .map(|m| (m.name.as_str(), m))
            .collect();
        // whether the module, or one that it reaches, has a refusal at the step limit
        let mut over_a_limit = vec![false; graph.mods.len()];
        let mut deep: Vec<Option<Digest>> = vec![None; graph.mods.len()];
        // (of the roots that were stopped: only the line of another such root may rest on one)
        let mut deep_of_a_stop = deep.clone();
        let stopped = std::mem::take(&mut graph.stopped_by_its_text);
        let stopped: crate::hash::Map<usize, (&ModuleReport, &[usize])> = (modules.iter())
            .filter(|m| m.asked_for)
            .filter_map(|m| {
                let k = *graph.index.get(&m.name)?;
                Some((k, (m, &stopped.get(&k)?[..])))
            })
            .collect();
        let (mut made, mut dropped) = (Vec::new(), Vec::new());
        let held_by_no_hash: Vec<bool> = (graph.mods.iter().enumerate())
            .map(|(k, m)| {
                graph.of_a_step(k) && !m.is_part() && !(graph.over_parts && graph.is_hashed(k))
            })
            .collect();
        let of_a_step: Vec<bool> = (0..graph.mods.len()).map(|k| graph.of_a_step(k)).collect();
        let tree = std::cell::RefCell::new(&mut graph.tree);
        let (heads_written, shown) = (graph.heads_written.borrow(), graph.shown.borrow());
        let may_rest = &graph.may_rest_on_a_hole;
        let (passes, nodes) = (&graph.passes, &graph.nodes);
        let (sums, lists_gone) = (graph.sums.borrow(), graph.lists_gone.borrow());
        let graph = Graph {
            mods: &graph.mods,
            index: &graph.index,
            order: &graph.order,
        };
        // (A module's shape: of the children that are given for it; else of its header's `mod` lines, which the graph has, or, for a module that paths only went through, the tree of modules.)
        let mut shapes: crate::hash::Map<String, Option<Digest>> = Default::default();
        let mut shape_now = |name: &str, resolve: &mut Resolve<'_>| match shapes.get(name) {
            Some(known) => *known,
            None => {
                let shape = match resolve.children_given(name) {
                    Some(given) => Some(shape_of(true, given)),
                    None if is_absent(name, resolve) => Some(shape_of(false, Vec::new())),
                    None => (graph.index.get(name))
                        .map(|&k| graph.mods[k].facts.header.mods.clone())
                        .or_else(|| Some(tree.borrow_mut().children_of(name, resolve)?.to_vec()))
                        .map(|declared| shape_of(false, declared)),
                };
                shapes.insert(name.to_string(), shape);
                shape
            }
        };
        // (the new lines' names, and by place in the graph a module's number among them)
        let mut named = crate::judged::Named::default();
        let mut number_here = vec![u32::MAX; graph.mods.len()];
        // (of the roots outside the graph that hold, or stand by a line that is lent, once their lines are made)
        let mut deep_outside: crate::hash::Map<&str, Digest> = Default::default();
        // [`crate::judged::seen`] of a module as it is now, by name; with its face
        let mut seen: crate::hash::Map<&str, Option<(Digest, Face<Fixed>)>> = Default::default();
        macro_rules! seen {
            ($name:expr) => {{
                let name: &str = $name;
                *seen.entry(name).or_insert_with(|| {
                    let face = match graph.index.get(name) {
                        Some(&j) => self.above.in_the_graph.get(j)?.as_ref()?.face?,
                        None => match record.number(name) {
                            Some(r) => self.seen_now(r, graph.index)?.face?,
                            None => (self.now.ids)
                                .as_stated(name, self.line_it_stands_by(name)?.face)?,
                        },
                    };
                    let mut shapes = self.now.way_down_to(name, resolve)?;
                    shapes.push(shape_now(name, resolve)?);
                    let seen = crate::judged::seen(name, &shapes, &face.with(face.content.id()));
                    Some((seen, face))
                })
            }};
        }
        // The line `r` of the source `s`, of a module that was not read, over what this run holds. `below`: [`Line::below`]. Its deep mark is [`NO_MARK`] if one beneath it is not known.
        macro_rules! renewed {
            ($line:expr, $below:expr) => {
                (|| {
                    let ((s, r), below): ((usize, u32), Option<String>) = ($line, $below);
                    let its = &self.sources[s].record;
                    let name = its.name(r);
                    let (mark, shape, line) = (its.mark(r)?, its.shape(r)?, its.rest(r)?);
                    let mut shapes = Vec::new();
                    for ancestor in ancestors(name) {
                        shapes.push(shape_now(ancestor, resolve)?);
                    }
                    let (mut deeps, mut faces) = (Vec::new(), Vec::new());
                    for (to, edge) in its.edges(r) {
                        let to = its.name(to);
                        if edge == Edge::Child {
                            deeps.push(Some(Err(to)));
                            faces.push(Err(to));
                            continue;
                        }
                        let outside = || {
                            deep_outside.get(to).copied().or_else(|| {
                                let r = record.number(to)?;
                                record.deep(r).filter(|_| self.sources[0].is_as_stated(r))
                            })
                        };
                        let deep = graph.index.get(to).map_or_else(outside, |&j| deep[j]);
                        deeps.push(deep.filter(|it| *it != NO_MARK).map(Ok));
                        faces.push(Ok(seen!(to)?.0));
                    }
                    let head = line.below.filter(|_| line.by_its_head);
                    let face = seen!(name)?.1;
                    let held = with_its_file(mark, face.content.id(), head);
                    let deep = (deeps.into_iter().collect::<Option<Vec<_>>>()).map(|deeps| {
                        let (above, below) = (shapes.iter().copied(), deeps.into_iter());
                        crate::judged::deep(&key, name, &held, &shape, above, below)
                    });
                    let mut shapes = self.now.way_down_to(name, resolve)?;
                    shapes.push(shape);
                    let over_in_part =
                        (self.above.held.get(&r)).is_some_and(|it| s == 0 && it.over_in_part);
                    Some(Line {
                        deep: deep.unwrap_or(NO_MARK),
                        near: crate::judged::near((&key, name, &mark), &shapes, faces.into_iter()),
                        face,
                        writes_names: line.writes_names,
                        under: line.under.map(|_| with_tables),
                        name: named.number(name),
                        mark,
                        shape,
                        given: line.given,
                        edges: (its.edges(r))
                            .map(|(to, edge)| (named.number(its.name(to)), edge))
                            .collect(),
                        walked: (its.walked(r))
                            .map(|(to, at, by)| (named.number(its.name(to)), at, by))
                            .collect(),
                        library: line.library.map(str::to_string),
                        declarations: line.declarations,
                        items: line.items,
                        bytes: line.bytes,
                        sum: line.sum.map(str::to_string),
                        natives: line.natives,
                        visited: false,
                        over_in_part,
                        below,
                        by_its_head: line.by_its_head,
                        says: line.says.map(|says| says.map(str::to_string)),
                        unread: (line.unread)
                            .filter(|it| !over_in_part || !leaves_unread(it))
                            .map(str::to_string),
                    })
                })()
            };
        }
        // (A host that keeps records of no module is taken to throw the directory away, so no record is begun there. One that is there is kept up.)
        let names = (graph.mods.iter().map(|m| &m.text.name)).chain(self.roots.iter().flatten());
        let is_wanted = record.names() > 0 || { names }.any(|it| (opts.keeps_records)(it, true));
        // (the heads of the files that this run wrote are read side by side, some hundreds at a time, by as many threads as the process's limits leave room for)
        let helpers = antt_text::Pool::new(cache.threads).helpers();
        let heads = graph.order.chunks(512).flat_map(|these| {
            let wrote = |m: &DepModule| {
                let report = taken.get(m.text.name.as_str());
                (report.is_some_and(|it| it.origin.wrote_its_file())).then(|| m.place(cache))
            };
            let places = Vec::from_iter(these.iter().map(|&k| wrote(&graph.mods[k])));
            let many = places.iter().flatten().count() >= 64;
            side_by_side(if many { helpers } else { 0 }, places, |place| {
                let bytes = crate::artifact::read_head(&place?).ok()?;
                Some((crate::artifact::HeadAlone::parse(&bytes).ok()?, bytes))
            })
        });
        for (&k, written) in graph.order.iter().filter(|_| is_wanted).zip(heads) {
            let m = &graph.mods[k];
            let name = m.text.name.as_str();
            let mut in_the_graph = |j: usize, named: &mut crate::judged::Named| {
                if number_here[j] == u32::MAX {
                    number_here[j] = named.number(&graph.mods[j].text.name);
                }
                number_here[j]
            };
            if let Some(unread) = m.unread.as_deref()
                && (unread.line.0, unread.held) == (0, false)
            {
                deep[k] = record.deep(unread.line.1);
                continue;
            }
            // (a line that was lent is copied under this record's key, so that what stands above it can have one; and so is the line of one that holds)
            if let Some(unread) = &m.unread {
                let below = below::mark_of(&unread.head.1)
                    .filter(|_| unread.at.as_ref().is_some_and(ReadFrom::lies_below));
                let copied = renewed!(unread.line, below).filter(|line| line.deep != NO_MARK);
                deep[k] = copied.as_ref().map(|line| line.deep);
                made.extend(copied);
                continue;
            }
            // The head of its checked file: as the graph holds it, of a module that was taken from the file, or read again where the graph kept only the last line; read ahead, of one that this run made from source and wrote a file for.
            // (Another run may have written there since, of the same text too: under other options more is admitted, or less.)
            let written = written.filter(|(_, bytes)| {
                let now = crate::artifact::seal_of(bytes);
                (heads_written.get(&k)).is_some_and(|wrote| now == Some(wrote))
            });
            let read_again = match (&m.artifact, &m.cached_at) {
                (Some(CachedFile::Head(kept, head)), Some(at)) if kept.len() < head.ends_at() => {
                    (at.head().ok())
                        .filter(|now| now.len() == head.ends_at() && head.begins(kept, now))
                }
                _ => None,
            };
            let head = match (
                taken.get(name).map(|report| &report.origin),
                &written,
                &m.artifact,
            ) {
                (Some(origin), Some((head, bytes)), _) if origin.wrote_its_file() => {
                    Some((head.head(), &bytes[..]))
                }
                (Some(origin), _, Some(CachedFile::Head(bytes, head)))
                    if origin.taken_from_its_file().is_some() =>
                {
                    (read_again.as_ref())
                        .or((bytes.len() >= head.ends_at()).then_some(bytes))
                        .map(|bytes| (head.head(), &bytes[..]))
                }
                (Some(_), _, Some(CachedFile::Part(part))) => {
                    Some((part.1.head(), part.1.head_in(&part.0)))
                }
                _ => None,
            };
            let by_its_head = (head.filter(|_| held_by_no_hash[k] && !taken[name].file_written))
                .map(|(_, bytes)| below::mark_of(bytes).unwrap_or_default());
            let stop = (stopped.get(&k)).filter(|_| m.stopped_for.get().is_none());
            let mut lost: Vec<String> = Vec::new();
            let face_of = |j: usize| self.above.in_the_graph.get(j)?.as_ref()?.face;
            // What its line is made of.
            let marked = (|| {
                let deep_at = |j: usize| deep[j].or(stop.and(deep_of_a_stop[j]));
                let mark = mark_of(&m.text, resolve)?;
                let shape = shape_now(name, resolve)?;
                let mut above = Vec::new();
                for ancestor in ancestors(name) {
                    above.push(shape_now(ancestor, resolve)?);
                }
                // (by their places in the graph: they get names only if a line is made)
                let (mut edges, mut below) = (Vec::new(), Vec::new());
                for (at, (link, _, to)) in m.edges.iter().enumerate() {
                    match to.as_ref().map_err(|why| &**why) {
                        Ok(&j) => {
                            below.push(Ok(deep_at(j)?));
                            let idle = at < m.written && m.idle.contains(&link.written);
                            edges.push((j, if idle { Edge::Idle } else { Edge::Import }));
                        }
                        // (what closes a cycle lies beyond the path)
                        Err(WhyNot::Cycle { .. }) => return None,
                        Err(why) => {
                            stop.filter(|_| why.limit().is_none())?;
                            let named = [&link.written, link.module()].map(String::clone);
                            lost.extend(named.into_iter().chain(why.module()));
                        }
                    }
                }
                let saw = (head.iter().flat_map(|(head, _)| head.saw_modules()))
                    .map(|module| graph.index.get(module).copied())
                    .chain(m.saw.iter().map(|&j| Some(j as usize)))
                    .chain(stop.iter().flat_map(|it| it.1).map(|&j| Some(j)))
                    .map(|j| Some((j?, Edge::Saw)));
                let brought = m.looked_at.iter().map(|&j| Some((j, Edge::Brought)));
                let mut met: crate::hash::Set<usize> = edges.iter().map(|&(to, _)| to).collect();
                for edge in brought.chain(saw) {
                    let (j, edge) = edge?;
                    if met.insert(j) {
                        below.push(Ok(deep_at(j)?));
                        edges.push((j, edge));
                    }
                }
                // (the loop has asked that each can be had, or the module would have no file)
                let mut declared: Vec<String> = (m.facts.header.mods.iter())
                    .map(|c| format!("{name}.{}", c.name))
                    .collect();
                let at_the_lost = stop.map(|_| {
                    lost.append(&mut declared);
                    lost.dedup();
                    what_is_at((&lost, name), resolve, &mut shape_now)
                });
                below.extend(declared.iter().map(|child| Err(child.as_str())));
                let content =
                    (face_of(k).filter(|_| stop.is_none())).map_or(NO_MARK, |it| it.content.id());
                let head_or_lost = by_its_head.as_deref().or(at_the_lost.as_deref());
                let now = crate::judged::deep(
                    &key,
                    name,
                    &with_its_file(mark, content, head_or_lost),
                    &shape,
                    above.into_iter(),
                    below.into_iter(),
                );
                Some((mark, shape, now, edges, declared))
            })();
            if let Some(&(report, _)) = stop
                && let Some((mark, shape, now, edges, _)) = &marked
                && let Some(says) = KeptStop::saying(report, lost)
            {
                deep_of_a_stop[k] = Some(*now);
                let was = (record
                    .number(name)
                    .filter(|&r| record.deep(r) == Some(*now)))
                .and_then(|r| {
                    record
                        .rest(r)
                        .filter(|it| it.under == Some(with_tables))?
                        .says
                });
                if was != Some(says.each_ref().map(String::as_str)) {
                    made.push(Line {
                        given: resolve.children_given(name).is_some(),
                        edges: (edges.iter())
                            .map(|&(j, edge)| (in_the_graph(j, &mut named), edge))
                            .collect(),
                        library: report.library.clone(),
                        says: Some(says),
                        under: Some(with_tables),
                        ..Line::of_no_file(in_the_graph(k, &mut named), [*mark, *shape, *now])
                    });
                }
                continue;
            }
            // (No line for any other module with no checked file, nor for a file that does not know all that its check looked at; nor, in the plain record, for one whose file states a hole. And then
            // none for what imports it.)
            let line = marked.zip(head).and_then(|(marked, (head, bytes))| {
                // Under `--allow-holes`: what the module's declarations rest on, if it states a hole or rests on one. That is read off its report, which every road makes: the rows of a
                // module that is in the kernel have the kernel's own answer, and one that was left unopened has those of its line, or none.
                let rows = &taken[name].decls;
                let rests = opts.allow_holes
                    && (head.states_holes()
                        || (rows.iter()).any(|d| d.stands_in() || !d.depends_on_holes.is_empty()));
                let mut resting = match rests {
                    true => crate::incr::reuse::encode_resting(rows),
                    false => String::new(),
                };
                // (and item by item, under a mark that takes the file's directory, if the file that lies there is this one)
                if let Some(it) = may_rest.get(&k).filter(|it| !it.items.is_empty()) {
                    let mark = it.said.or_else(|| {
                        let (at, _) = below::met_first(Some(cache), Some(&lower), name)?;
                        let file = at.bytes().ok()?;
                        let header = crate::artifact::Header::parse(&file).ok()?;
                        let there = header.head();
                        let listed = header.directory_bytes(&file);
                        let directory = crate::by_need::Directory::decode(listed).ok()?;
                        let beneath = |of: &str| may_rest.get(graph.index.get(of)?);
                        (there.seal() == head.seal())
                            .then(|| MayRest::mark(head, &directory, &beneath))
                    });
                    resting.extend(mark.map(|mark| it.saying(mark)));
                }
                let walks = !(m.text.src.is_empty() || taken[name].walked.is_empty());
                let said = crate::artifact::said_by(head, bytes, opts.allow_holes, walks, resting)?;
                // (a file that serves its module's readers alone is never judged, so it need not know what its check read)
                (head.knows_what_it_read() || !head.refused().is_empty()).then_some((
                    marked,
                    (head, bytes),
                    said,
                ))
            });
            let Some(((mark, shape, now, edges, declared), (head, of_head), said)) = line else {
                dropped.extend(record.number(name).filter(|&r| record.has_a_line(r)));
                continue;
            };
            deep[k] = Some(now);
            let faces = (edges.iter()).all(|&(j, _)| face_of(j).is_some());
            let Some(face) = face_of(k).filter(|_| faces) else {
                deep[k] = None;
                dropped.extend(record.number(name).filter(|&r| record.has_a_line(r)));
                continue;
            };
            let near = (|| {
                let seen = edges.iter().map(|&(j, _)| seen!(&graph.mods[j].text.name));
                let seen: Vec<(Digest, Face<Fixed>)> = seen.collect::<Option<_>>()?;
                let mut shapes = self.now.way_down_to(name, resolve)?;
                shapes.push(shape);
                let children = declared.iter().map(|child| Err(child.as_str()));
                let edges = seen.iter().map(|it| Ok(it.0)).chain(children);
                Some(crate::judged::near((&key, name, &mark), &shapes, edges))
            })();
            let near = near.unwrap_or(NO_MARK);
            let below =
                (by_its_head.is_some() || lets_stand_below(name, resolve) || opts.allow_holes)
                    .then_some(&lower);
            let (bytes, below) = match m.at_its_second_place.get() {
                true => (ReadFrom::second_place(cache, name).length().ok().flatten())
                    .map(|bytes| (bytes, false)),
                false => (below::met_first(Some(cache), below, name))
                    .map(|(at, bytes)| (bytes, at.lies_below())),
            }
            .unwrap_or_default();
            let sum = sums.get(&k);
            let below = below.then(|| below::mark_of(of_head).unwrap_or_default());
            // (the record has this very line already)
            let was = (record.number(name))
                .filter(|&r| (record.deep(r), record.near(r)) == (Some(now), Some(near)))
                .and_then(|r| record.rest(r));
            let file = (written.as_ref().map(|(_, bytes)| &bytes[..]))
                .or(read_again.as_deref())
                .or(m.artifact.as_ref().map(CachedFile::bytes))
                .unwrap_or_default();
            let (visited, said) =
                kept::on_the_line(taken[name], (head, file), said, opts.allow_holes);
            // (The class of a module that only waits is read over the modules that its names led to, which not every line states.)
            let rows = &taken[name].decls;
            over_a_limit[k] = rows.iter().any(DeclReport::not_checked)
                || edges.iter().any(|&(j, _)| over_a_limit[j]);
            let waits = |d: &DeclReport| matches!(d.blame(), Blame::Nobody | Blame::Others);
            // (a way that the modules which it reaches give is under the deep mark)
            let mut afar = head.written_otherwise();
            afar.retain(|(item, _)| passes.files_may_tell(item, name));
            if !afar.is_empty() {
                let parts = (nodes, graph.mods, &**tree.borrow());
                let near = DepGraph::reached_around(parts, name, &m.edges, resolve);
                afar.retain(|(item, way)| {
                    way.is_out_of_reach() || near.way_to(item).as_ref() != Some(way)
                });
            }
            let visited = visited
                || over_a_limit[k] && head.in_part() && rows.iter().all(waits)
                || !afar.is_empty();
            let over_in_part = taken[name].over_a_file_in_part;
            let natives =
                head.natives().is_some_and(|n| !n.is_empty()) || !m.natives_beneath.is_empty();
            // (of a module that was loaded at its own turn nobody may have asked what it shows)
            let waits = || {
                let a_row = |seen| {
                    if let Some(known) = lists_gone.a_row_for_a_module(k, seen) {
                        return Some(known);
                    }
                    match shown.get(&k).filter(|(of, _)| of == head.content()) {
                        Some(kept) => Some(kept.1.as_ref()?.a_row_for_a_module(seen)),
                        None => Some(m.shown_by_file(head.content())?.a_row_for_a_module(seen)),
                    }
                };
                m.may_wait(&tree.borrow(), a_row).is_some()
            };
            let unread = (m.text.plugin.as_ref())
                .is_none_or(|said| said.syntax.is_empty())
                .then_some(())
                .filter(|_| {
                    let told = (said.as_ref()).is_some_and(|it| it[8].contains(BEHIND_THE_ROWS));
                    let rests = may_rest.get(&k).is_some_and(|it| !it.items.is_empty());
                    (told || !rests)
                        && (taken[name].decls.iter()).all(|d| {
                            d.status == Status::Admitted && (told || d.depends_on_holes.is_empty())
                        })
                })
                .filter(|_| !head.in_part() && !over_in_part)
                // (its table's hash has the imports as they were stated, and its line their whole names)
                .filter(|_| {
                    (m.text.plugin.as_ref()).is_none_or(|said| said.keeps_its_imports)
                        || (m.edges.iter()).all(|(link, _, to)| {
                            matches!(to, Ok(j) if *link.module() == graph.mods[*j].text.name)
                        })
                })
                .map(|_| match m.artifact.as_ref().and_then(CachedFile::whole) {
                    Some((_, part)) if m.is_part() => !crate::carried::shows_a_module(part),
                    _ => waits(),
                })
                .filter(|waits| !m.is_built() || *waits || m.is_part())
                .and_then(|waits| {
                    Unread::stated(head, of_head, (m.list.get(), waits, m.has_tactics()))
                });
            // (What a module passes on whole is read from its line's `unread` text alone ([`passes_whole_of`]), so the line of one that may not be left unread states that and nothing else: a line without it would say "nothing" for "not stated" (C104).)
            let unread = unread.or_else(|| passes_only(head));
            let says_the_same = |was: Option<[&str; crate::artifact::SAID]>| match (was, &said) {
                (None, None) => true,
                (Some(was), Some(said)) => was.iter().zip(said).all(|(was, said)| was == said),
                _ => false,
            };
            let writes_names = match written.is_some() {
                true => head.asks_how_items_are_written(),
                false => m.writes_names.get(),
            };
            // (A visit asks again how names are written, unless a step's file is forgiven that; and it would word kept refusals anew. All other words it takes from the file.)
            let forgiven = of_a_step[k]
                && !taken[name].file_written
                && (by_its_head.is_none() || head.over_parts());
            let keeps = |says: &crate::artifact::Says| KeptRefusals::is_said_by(&says[6]);
            let under = (writes_names && !forgiven || said.as_ref().is_some_and(keeps))
                .then_some(with_tables);
            let walked = (taken[name].walked.iter()).filter(|_| !m.text.src.is_empty());
            let walked = walked.map(|it| (&*it.module, it.at, it.by));
            let walked_then = (record
                .number(name)
                .into_iter()
                .flat_map(|r| record.walked(r)))
            .map(|(to, at, by)| (record.name(to), at, by));
            if was.is_some_and(|was| {
                (was.bytes, was.sum, was.face)
                    == (bytes, sum.map(String::as_str), face.with(face.content.id()))
                    && walked_then.eq(walked.clone())
                    && (was.visited, was.over_in_part, was.under) == (visited, over_in_part, under)
                    && was.below == below.as_deref()
                    && says_the_same(was.says)
                    && was.unread == unread.as_deref()
            }) {
                continue;
            }
            let mut edges: Vec<(u32, Edge)> = (edges.into_iter())
                .map(|(j, edge)| (in_the_graph(j, &mut named), edge))
                .collect();
            edges.extend(
                declared
                    .iter()
                    .map(|child| (named.number(child), Edge::Child)),
            );
            made.push(Line {
                name: in_the_graph(k, &mut named),
                mark,
                shape,
                given: resolve.children_given(name).is_some(),
                deep: now,
                near,
                face,
                writes_names,
                under,
                edges,
                walked: (walked.map(|(to, at, by)| (named.number(to), at, by))).collect(),
                library: taken[name].library.clone(),
                declarations: head.declarations(),
                items: head.items(),
                bytes,
                sum: sum.cloned(),
                natives,
                visited,
                over_in_part,
                by_its_head: by_its_head.is_some(),
                below,
                says: said,
                unread,
            });
        }
        // (A line that is lent from the same directory is copied too, each after those beneath it: only by a line of the own record can a root wait above a later edit.)
        let lent = (self.sources.iter().enumerate().skip(1))
            .filter(|(_, its)| its.lent.as_ref() == Some(&cache.dir))
            .flat_map(|(s, its)| its.standing_from_below().into_iter().map(move |r| (s, r)));
        for (s, r) in lent.chain(self.above.hold.iter().map(|&r| (0, r))) {
            let name = self.sources[s].record.name(r);
            if !graph.index.contains_key(name)
                && let below = self.sources[s].record.rest(r).and_then(|line| line.below)
                && let Some(line) = renewed!((s, r), below.map(str::to_string))
            {
                deep_outside.insert(name, line.deep);
                made.push(line);
            }
        }
        if !together.is_empty() {
            let id = |it: &String| self.now.ids.of(it).map_or(0, short).to_string();
            made.push(Line {
                edges: (together.iter().map(|it| (named.number(it), Edge::Saw))).collect(),
                unread: Some(Vec::from_iter(together.iter().map(id)).join(" ")),
                ..Line::of_no_file(named.number(HELD_TOGETHER), [key; 3])
            });
        }
        let [had, found] = &tree.borrow().by_parts;
        if !found.of.is_empty() {
            let mut edges = Vec::new();
            for it in [had, found] {
                edges.extend(it.of.sorted().map(|of| (named.number(of), Edge::Saw)));
                edges.extend((it.not_pub.sorted()).map(|child| (named.number(child), Edge::Child)));
            }
            made.push(Line {
                edges,
                ..Line::of_no_file(named.number(LINES_BY_PARTS), [key; 3])
            });
        }
        // One order: the walk of a run over all roots, over the loop's edges where it came and the lines' elsewhere. It is made wherever a root was not asked for, also where the loop came to
        // each such root by another way: it came to it at another place then. (By number: a module of the graph has its place there; a root that stood, which the graph lacks, a number past
        // all of those. What a line of a root that stood imports is the one or the other.)
        if !standing.is_empty() || !self.above.roots.is_empty() {
            const NONE: u32 = u32::MAX;
            let in_graph = graph.mods.len() as u32;
            // (by each record's numbers: the number here of a root that stood by it)
            let mut stood_at: Vec<Vec<u32>> = (self.sources.iter())
                .map(|s| vec![NONE; s.record.names()])
                .collect();
            for (&(s, k), id) in stood.iter().zip(in_graph..) {
                stood_at[s][k as usize] = id;
            }
            let numbered = |name: &str| match graph.index.get(name) {
                Some(&k) => Some(k as u32),
                None => (self.sources.iter().zip(&stood_at)).find_map(|(s, stood_at)| {
                    let id = stood_at[s.record.number(name)? as usize];
                    Some(id).filter(|&id| id != NONE)
                }),
            };
            // (a record's number is looked up by its name once; the outer `None`: not yet)
            let mut number_of: Vec<Vec<Option<Option<u32>>>> = (self.sources.iter())
                .map(|s| vec![None; s.record.names()])
                .collect();
            let mut edge = |id: u32, i: u32| -> Option<Option<u32>> {
                match id.checked_sub(in_graph) {
                    None => (graph.mods[id as usize].comes_after(i as usize))
                        .map(|to| to.map(|j| j as u32)),
                    Some(at) => {
                        let (s, k) = stood[at as usize];
                        let record = &self.sources[s].record;
                        let (to, edge) = record.edge(k, i)?;
                        let known = number_of[s][to as usize].get_or_insert_with(|| match stood_at
                            [s][to as usize]
                        {
                            NONE => numbered(record.name(to)),
                            id => Some(id),
                        });
                        Some(known.filter(|_| edge.fetches()))
                    }
                }
            };
            let all = graph.mods.len() + stood.len();
            let mut place: Vec<u32> = vec![NONE; all];
            let (mut met, mut placed) = (vec![false; all], 0u32);
            let mut stack: Vec<(u32, u32)> = Vec::new();
            for root in self.roots.iter().flatten() {
                // (By its line only a root that stood: the line of any other may be stale. A root that could not be loaded has no place, and is reported last, as ever.)
                let Some(id) =
                    numbered(root).filter(|&id| !std::mem::replace(&mut met[id as usize], true))
                else {
                    continue;
                };
                stack.push((id, 0));
                while let Some(&(id, next)) = stack.last() {
                    match edge(id, next) {
                        Some(to) => {
                            stack.last_mut().expect("not empty").1 += 1;
                            if let Some(to) =
                                to.filter(|&to| !std::mem::replace(&mut met[to as usize], true))
                            {
                                stack.push((to, 0));
                            }
                        }
                        None => {
                            place[id as usize] = placed;
                            placed += 1;
                            stack.pop();
                        }
                    }
                }
            }
            // (the loop's reports first, then those that stood, as they were pushed)
            let visited = modules.len() - stood.len();
            let places = (modules.iter().enumerate()).map(|(at, m)| {
                let id = match at.checked_sub(visited) {
                    Some(s) => Some(in_graph + s as u32),
                    None => graph.index.get(m.name.as_str()).map(|&k| k as u32),
                };
                (id.map_or(NONE, |id| place[id as usize]), at)
            });
            let mut places: Vec<(u32, usize)> = places.collect();
            places.sort_unstable();
            let mut all: Vec<Option<ModuleReport>> = modules.drain(..).map(Some).collect();
            modules.extend(places.into_iter().filter_map(|(_, at)| all[at].take()));
        }
        if opts.allow_holes {
            let mut refused = Default::default();
            for m in modules.iter_mut() {
                super::name_the_refused(&mut refused, &format!("{}.", m.name), &mut m.decls);
            }
        }
        // (told when all that was visited has been told, in the order of their reports: [`Event::Done`])
        let stood: crate::hash::TextSet<&str> = of_them.names.iter().map(String::as_str).collect();
        let mut more = of_them.names.len();
        for m in modules.iter().filter(|m| stood.contains(m.name.as_str())) {
            more = more.saturating_sub(1);
            opts.tell_of(std::slice::from_ref(m), more);
        }
        let printed = record.number(PRINTED).filter(|&k| record.has_a_line(k));
        if self.roots_may != RootsMay::Neither {
            dropped.extend(printed);
        } else if printed.is_none() && record.names() > 0 {
            (made, dropped) = Default::default();
        } else if printed.is_none() {
            made.push(Line::of_no_file(named.number(PRINTED), [key; 3]));
        }
        let below = &self.now.places.1;
        let unsure = below.unread().is_some() || below.damaged.get().is_some();
        if self.a_lower_step_has_run(false) || unsure {
            made.clear();
            if cache_debug {
                crate::report::say(format_args!(
                    "antt: cache: a lower step's parts may have changed during this check, or could not be held open or read, or are damaged: nothing of this run is recorded as judged"
                ));
            }
        }
        if is_wanted && !(made.is_empty() && dropped.is_empty()) {
            record.write(&cache.dir, &named, made, &dropped);
        }
        of_them
    }
}
