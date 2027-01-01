// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What antt filled in: for each written `_` and each omitted implicit argument of a file, the
//! solution as an edit of the file's text, for `antt info`.
//!
//! EVERY EDIT IS CHECKED BEFORE IT IS GIVEN OUT. The text that [`source`] writes is a guess at what
//! a person would write; where it is inserted is worked out on the syntax tree. So the edited text
//! is elaborated again, here, and its kernel items are compared with the unedited file's
//! ([`tree`]). THE PROMISE of an [`Answer`]: all its edits, applied together to the text it was
//! asked about, give a text that this antt under these limits elaborates to the same statuses
//! and the same kernel items. Nothing is promised of some of them without the others. What cannot
//! be shown to keep the promise is declined, with a reason ([`Declined`]).

mod source;
pub mod tree;
mod whole_paths;

use crate::ast::{GlobalId, ImplicitBinder};
use crate::cst::{Cst, Decl, DeclId, Expr, Item};
use crate::elab::error::ElabErrorKind;
use crate::elab::{Blank, Filled, Gather, Global, KernelRef};
use crate::hash::{Map, Set};
use crate::scope::{ResKind, Resolution};
use crate::session::{self, CheckOptions, Checked, Status};
use crate::span::Span;
use crate::token::{TokIx, Tokens};
use antt_terms::syntax::{DefId, TmId};
use antt_text::names::{Made, Segment, bare, made_first, made_last, segments, where_bound};
pub(crate) use source::LONGEST;
use source::NameAs;

/// What to ask about.
pub struct Request<'a> {
    pub path: &'a std::path::Path,
    /// the file's text, which may be newer than the disk's
    pub text: &'a str,
    /// a byte offset: the blank there, the blanks of the application whose head is there, or those
    /// of the declaration whose name is there; `None`: every blank of the file
    pub at: Option<u32>,
    pub limits: antt_terms::store::Limits,
    /// the native extensions that every elaboration runs under
    pub natives: antt_terms::native::NativeSet,
    pub cache: Option<session::Cache>,
    /// the most elaborations of edited text, the closing ones apart: [`ROUNDS`], except in tests
    pub rounds: u32,
}

/// The fillings asked for, in source order.
#[derive(Debug)]
pub struct Answer {
    pub fillings: Vec<Filling>,
    /// what the fillings that have a text change in the text asked about, all together: by rising
    /// offset, none overlapping another. Besides the texts themselves: parentheses that one
    /// needs, `◌⊕◌ … (a) (b)` for `a ⊕ b`, and a `use` line for a name that the file does not bring in
    pub changes: Vec<Change>,
    /// why nothing could be said of the file at all
    pub stopped: Option<Stopped>,
    /// how many times the file was elaborated
    pub elaborations: u32,
    /// every panic of antt's own that those elaborations caught and went on from, each with the name of its module, in their order
    /// ([`session::Checked::all_caught`]). All but the first elaborate an edited text: a check of antt's that fails there has failed
    pub caught: Vec<(String, crate::report::Caught)>,
}

/// Why nothing could be said of a file.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Stopped {
    /// in words, after the line and column where there is a place
    pub why: String,
    /// a limit was met, or a bug stopped the check ([`crate::elab::error::ElabError::blames_antt`]), so antt could not tell;
    /// else the file is no module of a library, or does not parse, or something else in it stopped the check
    pub could_not_tell: bool,
}

/// One blank, and what stands for it.
#[derive(Clone, Debug)]
pub struct Filling {
    pub blank: Blank,
    /// the function or constructor whose argument was omitted; empty for a `_`
    pub of: String,
    /// the omitted argument's binder; its name is empty for a `_`
    pub binder: ImplicitBinder,
    /// the `_`, or the application
    pub at: Span,
    /// the byte to ask at for this blank and those of the same head ([`Request::at`]): the `_`, the
    /// head's name, or the operator between its operands; for a blank that has no place, its
    /// declaration's name
    pub ask: u32,
    /// what it was solved to, as source text, or why that is not given
    pub outcome: Result<String, Declined>,
}

/// At byte `offset` of the text asked about, take `delete` bytes out and put `insert` in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Change {
    pub offset: u32,
    pub delete: u32,
    pub insert: String,
}

/// Why a blank gets no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Declined {
    /// there is no place in the text where it can be written; which case it is
    Place(&'static str),
    /// the solution names something that cannot be written at the blank; what
    Name(String),
    /// the solution has a form that [`source`] does not write, and the text that a goal would show does not serve; which form
    Form(&'static str),
    /// the text would be longer than [`source::LONGEST`]
    Long,
    /// its declaration is not admitted, so there is nothing to compare an edited text with
    Unadmitted(String, Status),
    /// nothing solved the metavariable that stands for it
    Unsolved,
    /// a resource limit was met in filling in its solution, in writing that as text or in elaborating
    /// the edited text; which, in words
    Limit(String),
    /// with the text written, the file is refused: the text, and the refusal's kind and words
    Refused(String, ElabErrorKind, String),
    /// with the text written, alone or with the answer's other texts, some status or kernel item of
    /// the file does not come back the same
    Differs,
    /// the answer's elaborations ran out before it was settled: [`Request::rounds`] of trial, or
    /// [`CLOSINGS`] of closing
    Budget,
}

impl Declined {
    /// The reason's name, for a program.
    pub fn kind(&self) -> &'static str {
        match self {
            Declined::Place(_) => "place",
            Declined::Name(_) => "name",
            Declined::Form(_) => "form",
            Declined::Long => "long",
            Declined::Unadmitted(..) => "unadmitted",
            Declined::Unsolved => "unsolved",
            Declined::Limit(_) => "limit",
            Declined::Refused(..) => "refused",
            Declined::Differs => "differs",
            Declined::Budget => "budget",
        }
    }

    /// The reason in words, for a reader who sees only them and the blank's place.
    pub fn why(&self) -> String {
        match self {
            Declined::Place(case) => format!("`antt info` can't write it in: {case}"),
            Declined::Name(which) => format!("it uses {which}"),
            Declined::Form(what) => {
                format!("it contains {what}, and `antt info` found no text for it that elaborates as before")
            },
            Declined::Long => format!("as text it is longer than {} bytes", source::LONGEST),
            Declined::Unadmitted(name, status) => format!(
                "{} is not admitted ({}{}), so an edit has nothing to be compared with; mend what `antt check` reports, or if that is a limit raise --step-limit",
                if name.is_empty() { "a declaration of the file".into() } else { format!("`{name}`") },
                status.name(),
                if *status == Status::Skipped { ": it uses a definition with a hole or an error" } else { "" }
            ),
            Declined::Unsolved => {
                "antt left it unsolved here, though the declaration checks; there is nothing to write"
                    .into()
            }
            Declined::Limit(words) => format!("a resource limit was met {words}"),
            Declined::Refused(text, _, words) => format!(
                "written as `{text}` it is refused (the file as it stands is not in doubt): {words}"
            ),
            Declined::Differs => {
                "with it written out the file does not elaborate as before; leave it as it is".into()
            }
            Declined::Budget => "it was not settled: this answer's trial elaborations ran out first; if you asked for more than this place, ask here alone".into(),
        }
    }

    /// antt's own words for refusing the text, if that is the reason.
    pub fn refusal(&self) -> Option<&str> {
        match self {
            Declined::Refused(_, _, words) => Some(words),
            _ => None,
        }
    }
}

/// The most elaborations of edited text for one answer, the closing ones apart.
pub const ROUNDS: u32 = 32;

/// The most closing elaborations: after them nothing is given out.
const CLOSINGS: u32 = 8;

/// The most edited texts that may fail to parse: after them what is on trial is given up.
const UNPARSED: u32 = 256;

/// Answer `req`.
pub fn answer(req: &Request<'_>) -> Answer {
    answer_in(req, &session::Held::new(false))
}

/// [`answer`], in the session that is `held`.
pub fn answer_in(req: &Request<'_>, held: &session::Held) -> Answer {
    req.limits.stack.check_thread();
    let mut runs = Runs {
        req,
        held,
        count: 0,
        caught: Vec::new(),
        by_records: false,
    };
    // (by whichever way the answer ends, it has what its runs caught)
    let answer = answer_by(req, &mut runs);
    Answer {
        caught: runs.caught,
        ..answer
    }
}

/// The text of the declarations that touch `at`; or `at`, unless it lies in a line that binds or gives terms to those below it, which has its types from each of them.
/// With it, all the places that have types.
pub(crate) fn groups_at(
    text: &str,
    at: Span,
    stack: antt_terms::StackBudget,
) -> Option<(Option<Span>, Vec<Span>)> {
    let (toks, cst) = crate::parse_file(text, stack).ok()?;
    let syntax = Syntax::of(text, &toks, &cst);
    let touch = |it: &Span| it.start <= at.end && at.start < it.end;
    let regions = || syntax.regions.all.iter();
    let owners = Vec::from_iter(regions().filter(|it| touch(&it.0)).map(|it| &it.1));
    let for_all = |(d, it): (DeclId, &Decl)| match it {
        Decl::Module { kw, body, .. } => Some(toks.span(*kw).join(toks.span(body.kw))),
        Decl::Use(line) if line.applied.is_none() => None,
        Decl::Use(_) | Decl::Open(_) => Some(syntax.decl_span(d)),
        _ => None,
    };
    let mut all = Vec::from_iter((0..).map(DeclId).zip(&cst.decls).filter_map(for_all));
    let alone = (!owners.is_empty() || !all.iter().any(touch)).then(|| {
        let theirs = regions().filter(|it| owners.contains(&&it.1));
        theirs.fold(at, |all, it| all.join(it.0))
    });
    all.extend(regions().map(|it| it.0));
    Some((alone, all))
}

/// [`answer`], but for [`Answer::caught`], which is left in `runs`.
fn answer_by(req: &Request<'_>, runs: &mut Runs<'_, '_>) -> Answer {
    let stopped = |why: String, could_not_tell: bool, count: u32| Answer {
        fillings: Vec::new(),
        changes: Vec::new(),
        stopped: Some(Stopped {
            why,
            could_not_tell,
        }),
        elaborations: count,
        caught: Vec::new(),
    };
    // (a file that is no module of a library is not checked, whatever its text holds)
    if let Err(why) = crate::session::resolver_for(req.path, req.limits.stack) {
        return stopped(placed(req.text, Span { start: 0, end: 0 }, &why), false, 0);
    }
    let (toks, cst) = match crate::parse_file(req.text, req.limits.stack) {
        Ok(parsed) => parsed,
        Err(mut e) => {
            let at_a_limit = e.kind == crate::error::SyntaxErrorKind::ResourceLimit;
            crate::project::quote_nothing_through_a_link(&mut e.message, Some(req.path));
            return stopped(
                placed(req.text, e.span, &e.message.finding()),
                at_a_limit,
                0,
            );
        }
    };
    let syntax = Syntax::of(req.text, &toks, &cst);
    // (asked at a place that is neither a `_` nor a name: nothing is elaborated for it)
    if req.at.is_some_and(|at| !syntax.may_hold_a_blank(at)) {
        return Answer {
            fillings: Vec::new(),
            changes: Vec::new(),
            stopped: None,
            elaborations: 0,
            caught: Vec::new(),
        };
    }
    let what = Gather::Fillings(syntax.asked_about(req.at));
    let owner = req.at.and_then(|at| syntax.owner(at));
    runs.by_records = owner.is_some();
    let mut base = match runs.check(req.text, what) {
        Ok(c) => c,
        // (the session was refused, or a limit was met outside any task)
        Err(why) => return stopped(why, true, runs.count),
    };
    if let Some(e) = &base.stopped {
        return stopped(
            placed(req.text, e.span, &e.words()),
            e.at_a_limit() || e.blames_antt(),
            runs.count,
        );
    }
    // (the other declarations may have come from their records)
    (base.filled).retain(|it| owner.is_none() || syntax.owner(it.site.start) == owner);
    let before = World::of(&base);
    let Rows {
        by_item: rows,
        by_number,
        by_name: rows_by_name,
        by_site,
        shared,
    } = rows_of(&base);
    // What to write before the declared name of another file's item: a qualifier of the file's header. It is read from the list of the header's
    // spellings that printed terms use (`antt_text::show::Home::texts`), so it may stand for a module that passes the
    // item on. A declared name that holds a dot (a field's `R.f`, a member's `C.encode`) is looked up by what it begins with: `Q.R` gives `Q`.
    // TODO: the names that pass levels alone, `Ways::at_levels_to`
    // (An item has one spelling in all texts of the answer: so none whose first name a named block takes.)
    let inside = toks.in_blocks.get().into_iter().flat_map(|it| &**it);
    let inside = inside.filter_map(|it| Some(it.1.trim_end().rsplit_once('.')?.1));
    let inside = crate::hash::TextSet::from_iter(inside);
    let free = |text: &&str| !inside.contains(antt_text::show::first_name(text));
    let by_a_qualifier = |g: &Global| -> Option<String> {
        let home = base.modules.iter().find(|m| m.file == g.site.file)?;
        let head = g.name.split_once('.').map_or(&*g.name, |(head, _)| head);
        let whole = format!("{}.{head}", home.name);
        (base.table.home.texts(&whole).filter(free))
            .find_map(|text| Some(text.strip_suffix(head)?.strip_suffix('.')?.to_string()))
    };
    // Or, for a constructor, its data type as the header writes it: `Q.N`, or `N` where the header brings the type alone. The header gives no spelling
    // for a constructor whose spelling another constructor of its module shares, and `N.c` is read for every constructor.
    #[allow(
        clippy::disallowed_methods,
        reason = "read after the end, never inside a group's elaboration"
    )]
    let qualifier = |g: &Global| -> Option<String> {
        by_a_qualifier(g).or_else(|| {
            let KernelRef::Con(c) = g.kernel else {
                return None;
            };
            base.modules.iter().find(|m| m.file == g.site.file)?;
            let data = base.globals.data(c.data)?;
            let sort = &data.sorts[data.con(c).sort as usize].name;
            base.table.home.texts(sort).find(free).map(str::to_string)
        })
    };
    // (No edit adds a `use` line: that would reach what is not compared, such as declarations that are not admitted and the file's child modules.)
    let paths = whole_paths::WholePaths::of(req, &toks, &cst, &base.table.home.mounts);
    let whole = |g: &Global| -> Option<String> {
        let home = base.modules.iter().find(|m| m.file == g.site.file)?;
        (!g.private).then(|| paths.to(&home.name, &g.name))
    };
    // (no probe: a leaf is one level deep. `fillings/source.rs` probes at every node before it asks for
    // one, and the margin below that probe covers it. A probe here could unwind where nothing catches it)
    let leaf = |t: antt_terms::syntax::TmId, levels: &[std::sync::Arc<str>]| {
        antt_text::print::Printer::of(&base.globals, antt_terms::StackBudget::UNLIMITED)
            .with_level_names(levels.to_vec())
            .term(&[], t)
    };
    #[allow(
        clippy::disallowed_methods,
        reason = "read after the end, never inside a group's elaboration"
    )]
    let parameters =
        |c: antt_terms::syntax::ConRef| base.globals.data(c.data).map_or(0, |d| d.params.len());
    #[allow(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "read after the end, never inside a group's elaboration"
    )]
    let twin = |d: antt_terms::syntax::DefId| {
        let h = crate::elab::twin::wrapper_name(&base.globals.def(d)?.name)?;
        let h = base.globals.lookup(h)?;
        let body = base.globals.def(h)?.body.term()?;
        Some((
            h,
            crate::elab::twin::wrapper_of(base.globals.terms(), body)?,
        ))
    };
    // (a name that another row has too may mean that one: written qualified from the first, unless the file has it by that name)
    let (mut name_as, mut doubtful) = (Map::default(), Set::default());
    for (g, plain) in shared {
        doubtful.insert(source::key(g));
        // (not behind its data type from the first: the declared name is tried before that)
        if !plain && by_a_qualifier(g).is_some() {
            name_as.insert(source::key(g), NameAs::Qualified);
        }
    }
    let names = source::Names {
        terms: base.globals.terms(),
        rows,
        qualifier: &qualifier,
        whole: &whole,
        leaf: &leaf,
        parameters: &parameters,
        twin: &twin,
        no_value: crate::session::names_a_module(&base.table),
        name_as: std::cell::RefCell::new(name_as),
        doubtful,
        stack: req.limits.stack,
    };
    let mut blanks = Blanks::new(
        req,
        (names, by_site),
        &base,
        (&by_number, &rows_by_name),
        &syntax,
        &before,
    );
    blanks.settle(runs, &syntax, &before);
    let (fillings, changes) = blanks.finish(&syntax);
    #[cfg(antt_second_reading)]
    crate::second_reading::twin(&base, &fillings, || {
        runs.check(&edited(req.text, &changes), Gather::Names)
    });
    Answer {
        fillings,
        changes,
        stopped: None,
        elaborations: runs.count,
        caught: Vec::new(),
    }
}

#[allow(
    clippy::disallowed_methods,
    reason = "read after the end, never inside a group's elaboration"
)]
fn rows_of(c: &Checked) -> Rows<'_> {
    use {antt_terms::syntax::Tm, std::collections::BTreeSet};
    let mut rows = Rows {
        by_item: Map::default(),
        by_number: Map::default(),
        by_name: Map::default(),
        by_site: Map::default(),
        shared: Vec::new(),
    };
    let homes: Map<_, _> = c.modules.iter().map(|m| (m.file, &m.name)).collect();
    let brought = (c.names_of_the_header.iter()).filter_map(|it| Some((it.item?, &*it.spelling)));
    let brought: Set<_> = brought.collect();
    let mut named = BTreeSet::from_iter(c.resolutions.iter().filter_map(|it| it.item));
    named.extend(c.names_of_the_header.iter().filter_map(|it| it.item));
    named.extend(c.filled.iter().filter_map(|it| it.head));
    let solutions = Vec::from_iter(c.filled.iter().filter_map(|it| it.solution));
    c.globals.terms().for_each_reachable(&solutions, |_, node| {
        let forms = |d| [KernelRef::Def(d), KernelRef::Field(d), KernelRef::Sealed(d)];
        let long = |d| {
            c.globals
                .lookup(crate::elab::twin::wrapper_name(&c.globals.def(d)?.name)?)
        };
        let mut row = |it: &[KernelRef]| named.extend(c.table.row_that_is(it).map(|it| it.0));
        match node {
            Tm::Def(d, _) => [d].into_iter().chain(long(d)).for_each(|d| row(&forms(d))),
            Tm::DataTy(s, _) | Tm::Elim(s, _) => row(&[KernelRef::Sort(s)]),
            Tm::Con(it, _) | Tm::PathCon(it, _) => row(&[KernelRef::Con(it)]),
            Tm::RecordTy(r, _) => row(&[KernelRef::Record(r)]),
            _ => {}
        }
    });
    // (its own and the built-in ones; in an order that does not go by the session, the file's own last)
    let of_no_import = |it: &(GlobalId, &Global)| !homes.contains_key(&it.1.site.file);
    let others = (named.into_iter()).filter_map(|it| Some((it, c.table.filled(it)?)));
    let others = others.filter(|it| !of_no_import(it));
    let mut all =
        Vec::from_iter((c.table.rows_with(Some(c.file)).filter(of_no_import)).chain(others));
    all.sort_by_key(|(_, g)| {
        (
            g.site.file == c.file,
            homes.get(&g.site.file),
            g.site.span.start,
        )
    });
    let mut met: Map<&str, u32> = Map::default();
    (all.iter()).for_each(|(_, g)| *met.entry(g.name.as_str()).or_default() += 1);
    for (number, g) in all {
        rows.by_number.insert(number, g);
        rows.by_site.entry(site_of(c, g)).or_default().push(g);
        if g.kernel != KernelRef::Unadmitted {
            rows.by_item.insert(g.kernel, g);
        }
        rows.by_name.insert(g.name.as_str(), g);
        if met[g.name.as_str()] > 1 {
            let plain = g.site.file == c.file || brought.contains(&(number, g.name.as_str()));
            rows.shared.push((g, plain));
        }
    }
    rows
}

/// Where `g` is declared, as the resolutions of `c` say it.
fn site_of(c: &Checked, g: &Global) -> (crate::scope::FileId, u32) {
    match g.site.file == c.file {
        true => (crate::scope::FileId(0), g.site.span.start),
        false => (g.site.file, g.site.span.start),
    }
}

/// The kernel's name for `item`. The types and constructors of one data declaration go by one name.
#[allow(
    clippy::disallowed_methods,
    reason = "read after the end, never inside a group's elaboration"
)]
fn kernel_name(c: &Checked, item: KernelRef) -> Option<std::sync::Arc<str>> {
    let data = |id| Some(c.globals.data(id)?.sorts.first()?.name.clone());
    match item {
        KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) => {
            Some(c.globals.def(d)?.name.clone())
        }
        KernelRef::Sort(s) => data(s.data),
        KernelRef::Con(con) => data(con.data),
        KernelRef::Record(r) => Some(c.globals.record(r)?.name.clone()),
        _ => None,
    }
}

/// The term that a `use` or `open` line of the file gives, if `d` is the definition that antt made of it.
#[allow(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "read after the end, never inside a group's elaboration"
)]
fn given_by_a_line(c: &Checked, d: DefId) -> Option<TmId> {
    use antt_terms::globals::{DefBody, ItemRef};
    let def = c.globals.def(d).filter(|_| c.made(ItemRef::Def(d)))?;
    let made = segments(&def.name).any(|it| it == Segment::Made(Made::Generated));
    match def.body {
        DefBody::Checked(t) if made && bare(&def.name) != crate::scope::PARAMETERS => Some(t),
        _ => None,
    }
}

/// Rows by where they are declared.
type BySite<'c> = Map<(crate::scope::FileId, u32), Vec<&'c Global>>;

/// The elaborator's rows, of what the file declares, names or sees, and of what was filled in: the same whatever else the session has opened.
struct Rows<'c> {
    /// by the kernel item each stands for
    by_item: Map<KernelRef, &'c Global>,
    by_number: Map<GlobalId, &'c Global>,
    /// by declared name: the last row of the name
    by_name: Map<&'c str, &'c Global>,
    by_site: BySite<'c>,
    /// those whose declared name another row has too, and whether the file has them by that name
    shared: Vec<(&'c Global, bool)>,
}

/// `message` after the line and column of `at` in `text`.
fn placed(text: &str, at: Span, message: &str) -> String {
    let (line, column) = crate::span::LineMap::new(text).line_col(text, at.start);
    format!("{line}:{column}: {message}")
}

/// `text` with `changes` made ([`Answer::changes`]).
pub fn edited(text: &str, changes: &[Change]) -> String {
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for c in changes {
        out.push_str(&text[from..c.offset as usize]);
        out.push_str(&c.insert);
        from = (c.offset + c.delete) as usize;
    }
    out.push_str(&text[from..]);
    out
}

/// The elaborations of one answer.
struct Runs<'r, 'a> {
    req: &'r Request<'a>,
    held: &'r session::Held,
    count: u32,
    /// [`Answer::caught`], so far
    caught: Vec<(String, crate::report::Caught)>,
    /// one declaration is asked about, so the others may come from the file's records
    by_records: bool,
}

impl Runs<'_, '_> {
    /// No run writes a record of the file into the cache. Over a cache the imports are opened by need, as in an editor's check.
    fn check(&mut self, text: &str, what: Gather) -> Result<Checked, String> {
        self.count += 1;
        let opts = CheckOptions {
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
            limits: self.req.limits,
            allow_holes: false,
            interfaces: crate::interface::Taken::Mounted,
            natives: self.req.natives,
            axioms: Default::default(),
            cache: self.req.cache.clone(),
            cache_below: Vec::new(),
            passes: Vec::new(),
            carry: None,
            item_encoder: Default::default(),
            session_wanted: true,
            by_statement: true,
            keeps_records: |_, _| true,
            keeps_files: |_| true,
            shows_goals: |_, _| false,
            lists_tactics: |_| false,
            progress: None,
            places: None,
            kernel: None,
        };
        let path = self.req.path;
        let by_need =
            (opts.cache.is_some()).then(|| session::resolver_for(path, opts.limits.stack).ok());
        match antt_terms::store::catch_resource_limit(|| match by_need.flatten() {
            Some((module, mut found)) => {
                // (recording gives the names; the span lies past the end, so no type is printed)
                let opts = CheckOptions {
                    record_info: true,
                    types_within: Some(Span::at(text.len() + 1)),
                    session_wanted: false,
                    keeps_records: match self.by_records {
                        true => |_, _| true,
                        false => |_, _| false,
                    },
                    ..opts
                };
                let (said, asked) = (crate::ide::said_of(path), (opts, false, what));
                let (of, at) = ((&*module, &mut *found), (&said, &Default::default()));
                (self.held.check((path, text), of, at, &asked)).unwrap_or_else(|| {
                    let asked = (asked.0, what, false);
                    session::try_check_gathering_by_need((path, text), &module, &mut *found, asked)
                })
            }
            None => session::try_check_path_gathering(path, text, opts, what),
        }) {
            Ok(Ok(checked)) => {
                let caught = checked.all_caught().into_iter();
                (self.caught).extend(caught.map(|(module, c)| (module.to_string(), c.clone())));
                Ok(checked)
            }
            Ok(Err(refused)) => Err(refused.to_string()),
            Err(limit) => Err(antt_text::words::in_words(&limit).to_string()),
        }
    }
}

// ------------------------------------------------------------------------ what is compared

/// Whether the kernel holds nothing to compare an edit of such a declaration with: it is neither admitted nor an axiom, of which the
/// kernel holds the type.
fn unadmitted(status: Status) -> bool {
    !matches!(status, Status::Admitted | Status::Axiom)
}

/// The unit that an item belongs to, by its kernel name after the file's prefix: a declaration, `f`,
/// or a `where`-bound function, `f.@where.g`, `f.@where.g.@where.h`. (What else follows a declared name was
/// generated under it.) `in_blocks`: what named blocks declare, `X.f`.
fn unit_of<'n>(rest: &'n str, in_blocks: &Set<&str>) -> &'n str {
    let dots = || rest.match_indices('.').map(|(dot, _)| dot);
    let declared = |end: &usize| in_blocks.contains(&rest[..*end]);
    let from = dots().chain([rest.len()]).rfind(declared);
    let ends = |dot: &usize| {
        let beside = [made_last(&rest[..*dot]), made_first(&rest[dot + 1..])];
        *dot >= from.unwrap_or(0) && !beside.contains(&Some(Made::Where))
    };
    &rest[..dots().find(ends).unwrap_or(rest.len())]
}

/// What one elaboration of the file left: each declaration's status, and a digest of each kernel
/// item under the unit it belongs to ([`unit_of`]).
struct World {
    decls: Vec<(String, Status)>,
    items: std::collections::BTreeMap<String, Vec<(String, tree::TreeDigest)>>,
}

impl World {
    #[allow(
        clippy::disallowed_methods,
        reason = "it lists the kernel's items after the end, never inside a group's elaboration"
    )]
    fn of(c: &Checked) -> World {
        use antt_terms::globals::ItemRef;
        use antt_terms::syntax::{DataId, RecordId};
        let g = &c.globals;
        let prefix = c.module.as_ref().map_or(String::new(), |m| format!("{m}."));
        // the part of a kernel name after the file's prefix
        let own = |name: &str| -> Option<String> {
            let rest = name.strip_prefix(prefix.as_str())?;
            (!rest.is_empty()).then(|| rest.to_string())
        };
        let defs = || {
            let all = (0..).map(DefId).zip(g.defs().iter());
            all.filter_map(|(id, d)| d.filter(|_| c.made(ItemRef::Def(id))))
        };
        // a numbered auxiliary, `f.@12`, is named by a metavariable's number, which any edit moves:
        // each is renamed by its place among its declaration's
        let mut renamed: Map<String, String> = Map::default();
        let mut count: Map<String, u32> = Map::default();
        for d in defs() {
            if let Some((of, _)) = d.name.rsplit_once('.')
                && antt_text::names::numbered_by_antt(&d.name)
                && own(&d.name).is_some()
            {
                let k = count.entry(of.to_string()).or_insert(0);
                // (no name holds a NUL, so no other item has the new name)
                renamed.insert(d.name.to_string(), format!("{of}.\0{k}"));
                *k += 1;
            }
        }
        fn renaming<F: for<'n> Fn(&'n str) -> std::borrow::Cow<'n, str>>(f: F) -> F {
            f
        }
        let rename = renaming(|n| match renamed.get(n) {
            Some(r) => std::borrow::Cow::Owned(r.clone()),
            None => std::borrow::Cow::Borrowed(n),
        });
        let mut walk = tree::Walk::new(g, &rename);
        let given = (0..).map(DefId).zip(g.defs().iter());
        let given: Map<_, _> =
            (given.filter_map(|(d, _)| Some((d, given_by_a_line(c, d)?)))).collect();
        let mut items: std::collections::BTreeMap<String, Vec<(String, tree::TreeDigest)>> =
            Default::default();
        let in_blocks = (c.decls.iter().map(|d| &*d.name)).filter(|it| bare(it) != *it);
        let in_blocks = Set::from_iter(in_blocks);
        let mut put = |rest: String, digest: tree::TreeDigest| {
            items
                .entry(unit_of(&rest, &in_blocks).to_string())
                .or_default()
                .push((rest, digest));
        };
        for d in defs() {
            if own(&d.name).is_some() {
                let shown = rename(&d.name).into_owned();
                let rest = own(&shown).unwrap_or(shown);
                put(rest, walk.definition_as_meant(d, &given, g.limits().stack));
            }
        }
        let datas = (0..).map(DataId).zip(g.datas().iter());
        for d in datas.filter_map(|(id, d)| d.filter(|_| c.made(ItemRef::Data(id)))) {
            // (the data types of a `mutual` block are one item: it stands under each one's name)
            let digest = walk.data(d);
            for rest in d.sorts.iter().filter_map(|s| own(&s.name)) {
                put(rest, digest);
            }
        }
        let records = (0..).map(RecordId).zip(g.records().iter());
        for r in records.filter_map(|(id, r)| r.filter(|_| c.made(ItemRef::Record(id)))) {
            if let Some(rest) = own(&r.name) {
                put(rest, walk.record(r));
            }
        }
        #[cfg(antt_second_reading)]
        crate::second_reading::statuses_alone(items.values_mut());
        World {
            decls: c.decls.iter().map(|d| (d.name.clone(), d.status)).collect(),
            items,
        }
    }

    /// Names of the unedited text, at `moved`, mean something else here: what holds them has not come out the same.
    fn with_names_moved(mut self, moved: &[u32], syntax: &Syntax<'_>) -> World {
        // (no unit is empty otherwise, and no name holds a NUL)
        let units = moved.iter().map(|at| syntax.unit(*at).unwrap_or("\0"));
        (self.items).extend(units.map(|it| (it.to_string(), Vec::new())));
        self
    }

    /// Whether the two have the same declarations in the same order.
    fn same_shape(&self, other: &World) -> bool {
        self.decls.len() == other.decls.len()
            && self.decls.iter().zip(&other.decls).all(|(a, b)| a.0 == b.0)
    }

    /// Whether everything came out the same in both.
    fn all_same(&self, other: &World) -> bool {
        self.decls == other.decls && self.items == other.items
    }

    /// Whether declaration number `k` came out the same in both, its `where`-bound functions too.
    fn same(&self, other: &World, k: usize) -> bool {
        let (name, status) = &self.decls[k];
        other.decls.get(k) == Some(&(name.clone(), *status))
            && self.units_under(name).eq(other.units_under(name))
    }

    /// The units that are `unit` or lie under it, with their items.
    fn units_under<'w>(
        &'w self,
        unit: &'w str,
    ) -> impl Iterator<Item = (&'w String, &'w Vec<(String, tree::TreeDigest)>)> {
        let below = where_bound(unit, "");
        (self.items.range(unit.to_string()..))
            .take_while(move |(u, _)| u.starts_with(unit))
            .filter(move |(u, _)| u.len() == unit.len() || u.starts_with(&below))
    }

    /// Whether the unit came out the same in both: its own items, and those of the units under it
    /// but for the ones that `apart` says are judged on their own.
    fn same_unit(&self, other: &World, unit: &str, apart: &dyn Fn(&str) -> bool) -> bool {
        let kept = |(u, _): &(&String, &Vec<(String, tree::TreeDigest)>)| *u == unit || !apart(u);
        (self.units_under(unit).filter(kept)).eq(other.units_under(unit).filter(kept))
    }
}

// ------------------------------------------------------------------------------ the syntax

/// The file's syntax tree, indexed for placing edits.
struct Syntax<'s> {
    text: &'s str,
    toks: &'s Tokens,
    cst: &'s Cst,
    /// for the first byte of each name that stands in an application sequence: the sequence, and
    /// the name's place in it
    names: std::collections::BTreeMap<u32, (&'s [Item], usize)>,
    /// for the first byte of each `_` in an application sequence: whether an application may stand in its place without parentheses
    underscores: std::collections::BTreeMap<u32, bool>,
    /// the first byte of each term that a keyword form takes as one word, `a` in `coe r s (i. A) a`: an application needs parentheses there
    atoms: Set<u32>,
    /// the texts of all declarations, `where`-bound ones too, each with the name of the top-level
    /// declaration that it belongs to
    regions: Texts<String>,
    /// the texts of the declarations and of the `where`-bound functions, each with its unit's name
    /// ([`unit_of`])
    units: Texts<String>,
    /// where a top-level declaration's name is written as what is declared: in its signature, at the
    /// start of a clause, after `data` or `record`
    declared: Texts<String>,
    /// for each such name, the first of those places
    named_first: Map<String, u32>,
    /// the left sides of the clauses and of the cases of an `elim`: a `_` there is a pattern
    patterns: Texts<()>,
}

/// [`Syntax`]'s texts while the tree is walked.
#[derive(Default)]
struct Walked {
    regions: Vec<(Span, String)>,
    units: Vec<(Span, String)>,
    left_sides: Vec<(Span, ())>,
    names: Vec<(Span, String)>,
}

/// Texts of the file, any two of them apart or nested, each with something known of it.
struct Texts<T> {
    /// by rising start
    all: Vec<(Span, T)>,
    /// for each, the furthest end among it and those before it
    reach: Vec<u32>,
}

impl<T> Texts<T> {
    fn of(mut all: Vec<(Span, T)>) -> Texts<T> {
        all.sort_by_key(|(s, _)| (s.start, std::cmp::Reverse(s.end)));
        let mut furthest = 0;
        let reach = (all.iter())
            .map(|(s, _)| {
                furthest = furthest.max(s.end);
                furthest
            })
            .collect();
        Texts { all, reach }
    }

    /// Those that hold byte `at`, the innermost first.
    fn around(&self, at: u32) -> impl Iterator<Item = &(Span, T)> {
        let upto = self.all.partition_point(|(s, _)| s.start <= at);
        (0..upto)
            .rev()
            .take_while(move |k| at < self.reach[*k])
            .map(|k| &self.all[k])
            .filter(move |(s, _)| at < s.end)
    }
}

impl<'s> Syntax<'s> {
    fn of(text: &'s str, toks: &'s Tokens, cst: &'s Cst) -> Syntax<'s> {
        let mut names = std::collections::BTreeMap::new();
        let mut underscores = std::collections::BTreeMap::new();
        let (mut patterns, mut atoms) = (Vec::new(), Vec::new());
        for e in cst.exprs() {
            let Expr::Seq(items) = e else { continue };
            for (i, it) in items.iter().enumerate() {
                match it {
                    Item::Name(t) | Item::QName(t) => {
                        names.insert(toks.span(*t).start, (items.as_slice(), i));
                    }
                    Item::Underscore(t) => {
                        underscores.insert(toks.span(*t).start, items.len() == 1);
                    }
                    Item::Elim {
                        scrut,
                        motives,
                        cases,
                        ..
                    } => {
                        patterns
                            .extend(cases.cases.iter().map(|c| (cst.expr_span(toks, c.lhs), ())));
                        atoms.extend(scrut.iter().chain(motives.iter().flat_map(|it| &it.1)));
                    }
                    Item::Coe { body: it, .. }
                    | Item::Hcom { cap: it, .. }
                    | Item::Com { cap: it, .. }
                    | Item::RecordUpdate { of: it, .. } => atoms.push(*it),
                    _ => {}
                }
            }
        }
        let atoms: Set<u32> = (atoms.iter().map(|e| cst.expr_span(toks, *e).start)).collect();
        for (at, alone) in &mut underscores {
            *alone &= !atoms.contains(at);
        }
        let mut s = Syntax {
            text,
            toks,
            cst,
            names,
            underscores,
            atoms,
            regions: Texts::of(Vec::new()),
            units: Texts::of(Vec::new()),
            declared: Texts::of(Vec::new()),
            named_first: Map::default(),
            patterns: Texts::of(Vec::new()),
        };
        let mut walked = Walked::default();
        s.blocks(&cst.file, &mut walked);
        patterns.append(&mut walked.left_sides);
        s.patterns = Texts::of(patterns);
        s.regions = Texts::of(walked.regions);
        s.declared = Texts::of(walked.names);
        for (span, n) in s.declared.all.iter().rev() {
            s.named_first.insert(n.clone(), span.start);
        }
        s.units = Texts::of(walked.units);
        s
    }

    fn word(&self, t: TokIx) -> &'s str {
        let s = self.toks.span(t);
        &self.text[s.start as usize..s.end as usize]
    }

    /// The name that token `t` spells: its text less the delimiters of an escape, `t` for `«t»`.
    fn name(&self, t: TokIx) -> std::borrow::Cow<'s, str> {
        crate::names::spelled(self.word(t))
    }

    /// Fills `out` from the declarations of the file and of every block within them.
    fn blocks(&self, file: &'s [DeclId], out: &mut Walked) {
        /// A block that is being walked.
        struct Open<'s> {
            rest: std::slice::Iter<'s, DeclId>,
            /// the top-level declaration that the block lies in, if it is a `where` block or lies in
            /// one: what it declares belongs to that one
            top: Option<String>,
            /// the unit that the block's clause belongs to
            under: Option<String>,
            /// the names that this block's signatures have declared so far
            signatures: Vec<&'s str>,
        }
        let within = |items: &'s [DeclId], top: Option<String>, under: Option<String>| Open {
            rest: items.iter(),
            top,
            under,
            signatures: Vec::new(),
        };
        // (a work list and not recursion: blocks nest as deep as the text does)
        let mut open = vec![within(file, None, None)];
        while let Some(b) = open.last_mut() {
            let Some(mut id) = b.rest.next().copied() else {
                open.pop();
                continue;
            };
            let (top, under) = (b.top.as_deref(), b.under.as_deref());
            let unit = |n: &str| match under {
                Some(u) => where_bound(u, n),
                None => n.to_string(),
            };
            // (a top-level declaration can be asked about at its name)
            let named = |out: &mut Walked, t: TokIx, n: &str| {
                if top.is_none() {
                    out.names.push((self.toks.span(t), n.to_string()));
                }
            };
            while let Decl::Marked { inner, .. } = self.cst.decl(id) {
                id = *inner;
            }
            let inner: Option<Open<'s>> = match self.cst.decl(id) {
                Decl::Sig { name, ty, .. } => {
                    let n = self.toks.declared(self.text, *name);
                    let span = (self.toks.span(*name)).join(self.cst.expr_span(self.toks, *ty));
                    out.regions.push((span, top.unwrap_or(n).to_string()));
                    out.units.push((span, unit(n)));
                    named(out, *name, n);
                    b.signatures.push(n);
                    None
                }
                Decl::Def { lhs, body, wh, .. } => {
                    let Expr::Seq(items) = self.cst.expr(*lhs) else {
                        continue;
                    };
                    let sig = (b.signatures.iter().rev()).find(|n| self.defines(items, bare(n)));
                    let name: &str = sig.map_or("", |n| n);
                    let mut span = (self.cst.expr_span(self.toks, *lhs))
                        .join(self.cst.expr_span(self.toks, *body));
                    if let Some(last) = wh.as_ref().and_then(|w| w.items.last()) {
                        span = span.join(self.decl_span(*last));
                    }
                    let head = match items.first() {
                        Some(Item::Name(t)) if self.name(*t) == bare(name) => Some(*t),
                        _ => None,
                    };
                    out.left_sides
                        .push((self.cst.expr_span(self.toks, *lhs), ()));
                    let owner = top.unwrap_or(name).to_string();
                    out.regions.push((span, owner.clone()));
                    out.units.push((span, unit(name)));
                    if let Some(t) = head {
                        named(out, t, name);
                    }
                    (wh.as_ref()).map(|w| within(&w.items, Some(owner), Some(unit(name))))
                }
                Decl::Data(crate::cst::DataDecl { name, .. })
                | Decl::Record(crate::cst::RecordDecl { name, .. })
                | Decl::Ruleset { name, .. }
                | Decl::Bundle { name, .. } => {
                    let n = self.toks.declared(self.text, *name);
                    out.regions
                        .push((self.decl_span(id), top.unwrap_or(n).to_string()));
                    out.units.push((self.decl_span(id), unit(n)));
                    named(out, *name, n);
                    None
                }
                Decl::Mutual(x) | Decl::Module { body: x, .. } => {
                    Some(within(&x.items, b.top.clone(), b.under.clone()))
                }
                Decl::Fixity(_)
                | Decl::Unfolding { .. }
                | Decl::Use(_)
                | Decl::Mod { .. }
                | Decl::Open(_)
                | Decl::Marked { .. } => None,
            };
            open.extend(inner);
        }
    }

    /// Whether a clause with the left side `items` defines `name`: it begins with the name, or
    /// `name` is an operator and its first part stands among the items.
    fn defines(&self, items: &[Item], name: &str) -> bool {
        let part = antt_text::atoms::atoms(name).next().unwrap_or(name);
        let is = |it: &Item, w: &str| matches!(it, Item::Name(t) if self.name(*t) == w);
        items.first().is_some_and(|it| is(it, name))
            || (antt_text::atoms::has_a_hole(name) && items.iter().any(|it| is(it, part)))
    }

    fn decl_span(&self, d: DeclId) -> Span {
        let (first, last) = (self.cst.first_of_a_decl(d), self.cst.last_of_a_decl(d));
        self.toks.span(first).join(self.toks.span(last))
    }

    /// Whether byte `at` may be a place to ask at: a `_`, a name in an application, or the first
    /// bytes of a declaration's text.
    fn may_hold_a_blank(&self, at: u32) -> bool {
        self.underscores.contains_key(&at)
            || (self.names.range(..=at).next_back())
                .is_some_and(|(_, (items, i))| at < self.end(&items[*i]))
            || self.declaration_named_at(at).is_some()
    }

    /// A span that touches every blank asked for at `at` ([`Request::at`]).
    fn asked_about(&self, at: Option<u32>) -> Span {
        let Some(at) = at else {
            return Span::new(0, self.text.len());
        };
        let name = self.names.range(..=at).next_back();
        let here = Span::new(name.map_or(at, |it| *it.0) as usize, at as usize);
        let whole = self.declaration_named_at(at);
        (self.regions.all.iter())
            .filter(|(_, of)| whole == Some(of))
            .fold(here, |all, (its, _)| all.join(*its))
    }

    /// The top-level declaration whose name, written as what is declared, holds byte `at`.
    fn declaration_named_at(&self, at: u32) -> Option<&str> {
        self.declared.around(at).next().map(|(_, n)| n.as_str())
    }

    /// Where the name of the top-level declaration that holds byte `at` is written first.
    fn declaration_of(&self, at: u32) -> Option<u32> {
        let name = self.owner(at)?;
        self.named_first.get(name).copied()
    }

    /// The name of the top-level declaration whose text holds byte `at`.
    fn owner(&self, at: u32) -> Option<&str> {
        self.regions.around(at).next().map(|(_, n)| n.as_str())
    }

    /// The innermost unit whose text holds byte `at`.
    fn unit(&self, at: u32) -> Option<&str> {
        self.units.around(at).next().map(|(_, n)| n.as_str())
    }

    fn end(&self, it: &Item) -> u32 {
        self.toks.span(self.cst.item_toks(it).1).end
    }
}

// ------------------------------------------------------------------------------ the blanks

/// Where a blank's text goes.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// in place of the `_`; `alone`: nothing stands beside it, so the text needs no parentheses
    Underscore { alone: bool },
    /// as ` {binder = text}` at `offset`, number `rank` among those that go there; `wrap`: the head
    /// is itself an argument, so parentheses go round it and its braces, from this byte on
    Braces {
        offset: u32,
        rank: usize,
        wrap: Option<u32>,
    },
    /// the head is a binary operator in operator form, `a ⊕ b`, where braces cannot be written: the
    /// application becomes `◌⊕◌ {binder = text} (a) (b)`. `whole`: the two operands and what lies
    /// between; `between`: from the end of the left one to the start of the right one; `wrap`:
    /// something stands beside the application, so it needs parentheses of its own
    Operator {
        whole: Span,
        between: Span,
        /// the operator's own token
        name: Span,
        rank: usize,
        wrap: bool,
    },
}

/// One blank on its way to an edit or a reason.
struct State<'b> {
    filled: Filled,
    /// its declaration's index in [`Checked::decls`]
    decl: Option<usize>,
    /// the unit that it stands in ([`unit_of`]); empty if none was found
    unit: String,
    /// where to ask for it if it has no place of its own: its declaration's name
    home: u32,
    place: Option<Place>,
    /// whether its text writes the implicit arguments inside it
    implicits: bool,
    /// `Some`: its text is [`Filled::shown`], and this is why it has no other
    shown_for: Option<Declined>,
    /// with `shown_for`: the items that its solution mentions, through what lines give, by [`kernel_name`]
    mentions: Set<std::sync::Arc<str>>,
    written: Option<source::Written<'b>>,
    declined: Option<Declined>,
}

/// Which of the pieces at one offset comes first. First what closes or follows text that ends
/// there, the shorter text first; then what opens text that begins there, the longer first. Within
/// one text: by `part`, then by `rank`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Order {
    opens: bool,
    /// the text's length if it ends here; `u32::MAX` less its length if it begins here
    length: u32,
    part: u8,
    rank: usize,
}

impl Order {
    /// After a text of `length` bytes that ends here.
    fn after(length: u32, part: u8, rank: usize) -> Order {
        Order {
            opens: false,
            length,
            part,
            rank,
        }
    }

    /// Before a text of `length` bytes that begins here.
    fn before(length: u32, part: u8, rank: usize) -> Order {
        Order {
            opens: true,
            length: u32::MAX - length,
            part,
            rank,
        }
    }
}

impl State<'_> {
    /// It has no text by [`source`], for the reason `why`. The last spelling to try is the one that a goal would show; if that fails too, the first reason is given.
    fn show_or_decline(&mut self, (base, names): (&Checked, &source::Names<'_>), why: Declined) {
        use antt_terms::syntax::Tm as K;
        let tried = self.written.take().map(|w| w.text);
        let (Some(mut text), Some(solution)) = (self.filled.shown.take(), self.filled.solution)
        else {
            return self.decline(why);
        };
        let (written, mut levels) = (&self.filled.written, Set::<u32>::default());
        let depth = written.len() as u32;
        crate::elab::derived::free_levels(names.terms, solution, depth, &mut |l| {
            _ = levels.insert(l)
        });
        let name = |l: u32| written[l as usize].as_ref().map(|it| it.0.clone()).ok_or(l);
        let a_form = matches!(why, Declined::Form(_));
        let variables = match levels.into_sorted().map(name).collect() {
            Err(l) if a_form => {
                let bound_as = self.filled.bound_as.get(l as usize);
                return self.decline(source::cannot_be_named(bound_as));
            }
            Ok(_) if a_form && text.ends_with(antt_text::print::CUT_MARKER) => {
                return self.decline(Declined::Long);
            }
            Err(_) => return self.decline(why),
            Ok(variables) => variables,
        };
        let cut = text.ends_with(antt_text::print::CUT_MARKER);
        if matches!(self.place, Some(Place::Underscore { .. })) && text.contains(' ') {
            text = format!("({text})");
        }
        let again = tried.as_ref() == Some(&text) || matches!(why, Declined::Limit(_));
        if cut || again || !crate::ide::is_whole(&text) {
            return self.decline(why);
        }
        let (mut roots, mut met) = (vec![solution], Set::<DefId>::default());
        while let Some(root) = roots.pop() {
            names.terms.for_each_reachable(&[root], |_, node| {
                let item = match node {
                    K::Def(d, _) => {
                        roots.extend(given_by_a_line(base, d).filter(|_| met.insert(d)));
                        KernelRef::Def((names.twin)(d).map_or(d, |(h, _)| h))
                    }
                    K::DataTy(s, _) | K::Elim(s, _) => KernelRef::Sort(s),
                    K::Con(c, _) | K::PathCon(c, _) => KernelRef::Con(c),
                    K::RecordTy(r, _) => KernelRef::Record(r),
                    _ => return,
                };
                self.mentions.extend(kernel_name(base, item));
            });
        }
        let items = Vec::new();
        self.written = Some(source::Written {
            text,
            variables,
            items,
        });
        self.shown_for = Some(why);
    }

    /// The first reason stands.
    fn decline(&mut self, why: Declined) {
        let why = self.shown_for.take().unwrap_or(why);
        self.declined.get_or_insert(why);
    }

    /// The operator whose argument it is, which its edit writes in front of the operands.
    fn operator(&self) -> Option<&str> {
        self.filled.named.as_ref()?.operator.as_deref()
    }

    /// [`Filling::ask`].
    fn ask(&self) -> u32 {
        match self.place {
            Some(Place::Operator { name, .. }) => name.start,
            Some(_) => self.filled.site.start,
            None => self.home,
        }
    }
}

/// One piece of an edited text.
struct Piece {
    offset: u32,
    delete: u32,
    /// at one offset ([`Order`])
    order: Order,
    insert: String,
    /// the blanks it is there for
    owners: Vec<usize>,
}

/// The blanks of one unit ([`unit_of`]): those shown to keep the promise together, and the sets still to
/// be tried on top of them.
#[derive(Default)]
struct Group {
    held: Vec<usize>,
    waiting: std::collections::VecDeque<Vec<usize>>,
}

struct Blanks<'b> {
    names: source::Names<'b>,
    by_site: BySite<'b>,
    all: Vec<State<'b>>,
    /// the unedited text's elaboration
    base: &'b Checked,
    /// the items whose names have been written another way since the last elaboration: what else that elaboration
    /// refused at such a name was written the old way, and moves the name no further
    moved: Vec<source::ItemKey>,
    /// the blanks whose texts were written anew since the last elaboration, because a name in them moved
    rewritten: Vec<usize>,
}

/// How an edited text failed.
#[derive(Clone)]
enum Failure {
    Refused(ElabErrorKind, String),
    Otherwise,
}

impl<'b> Blanks<'b> {
    fn new(
        req: &Request<'_>,
        (names, by_site): (source::Names<'b>, BySite<'b>),
        base: &'b Checked,
        (by_number, rows_by_name): (&Map<GlobalId, &'b Global>, &Map<&str, &'b Global>),
        syntax: &Syntax<'_>,
        before: &World,
    ) -> Blanks<'b> {
        // asked at a declaration's name: all of that declaration's
        let whole = req.at.and_then(|at| syntax.declaration_named_at(at));
        let wanted = |f: &Filled, place: Option<Place>| {
            match (req.at, whole) {
                (None, _) => true,
                (_, Some(name)) => syntax.owner(f.site.start) == Some(name),
                (Some(at), None) => match place {
                    Some(Place::Operator { name, .. }) => name.start <= at && at < name.end,
                    _ if f.blank == Blank::Underscore => f.site.start <= at && at < f.site.end,
                    Some(_) => (syntax.names.get(&f.site.start)).is_some_and(|(items, i)| {
                        f.site.start <= at && at < syntax.end(&items[*i])
                    }),
                    // (one that has no place is given only with its declaration's or the file's)
                    None => false,
                },
            }
        };
        let parts = (base.resolutions.iter()).filter(|r| r.kind == ResKind::OperatorPart);
        let parts = Set::from_iter(parts.map(|r| r.occurrence.start));
        let mut blanks = Blanks {
            names,
            by_site,
            all: Vec::new(),
            base,
            moved: Vec::new(),
            rewritten: Vec::new(),
        };
        let mut first_of: Map<(Blank, (u32, Span), String, ImplicitBinder), usize> = Map::default();
        // Each declaration's index in `Checked::decls`. Of several of one name, one that is not
        // admitted: which of them a text belongs to is not told apart.
        let mut number: Map<&str, usize> = Map::default();
        for (k, d) in before.decls.iter().enumerate().rev() {
            let worse = number
                .get(d.0.as_str())
                .is_some_and(|j| unadmitted(before.decls[*j].1));
            if !worse || unadmitted(d.1) {
                number.insert(d.0.as_str(), k);
            }
        }
        // What stands in no declaration, as a `module _` block's header does, bears on any of them.
        let first_unadmitted = before.decls.iter().position(|d| unadmitted(d.1));
        for f in &base.filled {
            let owner = syntax.owner(f.site.start);
            let decl = owner.and_then(|n| number.get(n).copied());
            let guard = decl.or(first_unadmitted);
            let mut s = State {
                filled: f.clone(),
                decl,
                unit: syntax.unit(f.site.start).unwrap_or_default().to_string(),
                home: syntax.declaration_of(f.site.start).unwrap_or(f.site.start),
                place: None,
                implicits: false,
                shown_for: None,
                mentions: Set::default(),
                written: None,
                declined: None,
            };
            // (a member of the declaration's own group is the last row of its name)
            let row = (f.head.and_then(|it| by_number.get(&it)))
                .or_else(|| rows_by_name.get(f.of.as_str()));
            match place(f, row.copied(), &parts, syntax) {
                // (an implicit that the text does write: a metavariable was made for it ahead of
                // its argument)
                Ok(None) => continue,
                Ok(Some(p)) => s.place = Some(p),
                Err(why) => s.declined = Some(why),
            }
            if !wanted(f, s.place) {
                continue;
            }
            match guard.map(|k| &before.decls[k]) {
                Some((name, status)) if unadmitted(*status) => {
                    s.declined = Some(Declined::Unadmitted(name.clone(), *status));
                }
                // (the check is a comparison of items: where there is none, it would pass anything)
                Some((name, _)) if decl.is_some() && before.units_under(name).next().is_none() => {
                    s.declined = Some(Declined::Place(
                        "there is no kernel item of the declaration to compare an edit with",
                    ));
                }
                _ if f.solution.is_none() && s.declined.is_none() => {
                    s.declined = Some(if f.at_a_limit {
                        Declined::Limit(
                            "in filling in its solution; try a larger --step-limit".into(),
                        )
                    } else {
                        Declined::Unsolved
                    });
                }
                _ => {}
            }
            blanks.all.push(s);
            let last = blanks.all.len() - 1;
            blanks.write(last);
            // (some text is elaborated more than once, in other contexts: of the metavariables that
            // stand for one blank, the first whose solution can be written stands for it, by `source` if any can)
            let s = &blanks.all[last];
            let key = (
                s.filled.blank,
                (s.ask(), s.place.map_or(s.filled.site, |_| Span::default())),
                s.filled.of.clone(),
                s.filled.binder.clone(),
            );
            if let Some(&t) = first_of.get(&key) {
                let s = blanks.all.pop().expect("just pushed");
                let rank = |s: &State<'_>| (s.declined.is_some(), s.shown_for.is_some());
                if rank(&s) < rank(&blanks.all[t]) {
                    blanks.all[t] = s;
                }
            } else {
                first_of.insert(key, last);
            }
        }
        // A written `_` of a declaration that is not admitted, which its elaboration did not reach.
        // (What such a declaration omits cannot be known.)
        let met: Set<u32> = (base.filled.iter())
            .filter(|f| f.blank == Blank::Underscore)
            .map(|f| f.site.start)
            .collect();
        for &at in syntax.underscores.keys() {
            let site = Span::new(at as usize, at as usize + 1);
            let unmet = !met.contains(&at) && syntax.patterns.around(at).next().is_none();
            let decl = syntax.owner(at).and_then(|n| number.get(n).copied());
            let guard = decl.or(first_unadmitted);
            let Some((name, status)) = guard.map(|k| &before.decls[k]).filter(|_| unmet) else {
                continue;
            };
            let f = Filled {
                blank: Blank::Underscore,
                of: String::new(),
                head: None,
                named: None,
                blocks: Default::default(),
                by_lines: Vec::new(),
                shown: None,
                binder: ImplicitBinder::default(),
                site,
                written: Vec::new(),
                bound_as: Vec::new(),
                solution: None,
                at_a_limit: false,
                level_names: Vec::new(),
            };
            let place = Some(Place::Underscore { alone: true });
            if unadmitted(*status) && wanted(&f, place) {
                blanks.all.push(State {
                    filled: f,
                    decl,
                    unit: String::new(),
                    home: at,
                    place,
                    implicits: false,
                    shown_for: None,
                    mentions: Set::default(),
                    written: None,
                    declined: Some(Declined::Unadmitted(name.clone(), *status)),
                });
            }
        }
        blanks
            .all
            .sort_by_key(|s| (s.filled.site.start, s.filled.site.end));
        blanks
    }

    /// Write blank `b`'s text, or decline it.
    fn write(&mut self, b: usize) {
        let s = &mut self.all[b];
        let (None, Some(t), Some(place)) = (&s.declined, s.filled.solution, s.place) else {
            return;
        };
        // (a `let`'s body would take in what follows the blank, an arrow for one)
        let a_let = matches!(self.names.terms.get(t), antt_terms::syntax::Tm::Let(..));
        let atom = matches!(place, Place::Underscore { alone } if !alone || a_let);
        match source::write(&self.names, s.implicits, &s.filled, t, atom) {
            Ok(w) => s.written = Some(w),
            Err(why) => s.show_or_decline((self.base, &self.names), why),
        }
    }

    /// Blank `b`'s text failed, at the word `word` of it if the refusal names a place in it. Write it
    /// another way if one is left that may help, else decline it. A name that is refused is written
    /// another way in every text of the answer: qualified, then by its whole path.
    fn failed(&mut self, b: usize, how: Failure, word: Option<&str>) {
        let s = &mut self.all[b];
        // (a refusal that begins at a name is laid to the name only if it is about scope, or if the
        // name may mean something else here: any refusal of an application begins at its head)
        let scope = matches!(&how, Failure::Refused(ElabErrorKind::Scope, _));
        let item = word.and_then(|w| {
            let items = &s.written.as_ref()?.items;
            let (_, g) = items.iter().find(|(name, _)| name == w)?;
            (scope || self.names.doubtful.contains(&source::key(g))).then_some(*g)
        });
        if let Some(g) = item {
            let k = source::key(g);
            // (another blank's refusal in the same elaboration has moved the name on, and this text is written anew)
            if self.moved.contains(&k) {
                return;
            }
            self.moved.push(k);
            let now = self.names.name_as.borrow().get(&k).copied();
            let next = match now.unwrap_or(NameAs::Declared) {
                NameAs::Declared if (self.names.qualifier)(g).is_some() => NameAs::Qualified,
                NameAs::Declared | NameAs::Qualified if (self.names.whole)(g).is_some() => {
                    NameAs::Whole
                }
                _ => NameAs::Unwritable,
            };
            self.names.name_as.borrow_mut().insert(k, next);
            for other in 0..self.all.len() {
                let names_it = (self.all[other].written.as_ref())
                    .is_some_and(|w| w.items.iter().any(|(_, i)| std::ptr::eq(*i, g)));
                if self.all[other].declined.is_none() && names_it {
                    // (another's text has not failed: at its place it may serve)
                    self.all[other].written.take_if(|_| other != b);
                    self.write(other);
                    self.rewritten.push(other);
                }
            }
            return;
        }
        // (what was refused is the text as it was before)
        if self.rewritten.contains(&b) {
            return;
        }
        let s = &mut self.all[b];
        if !s.implicits && s.shown_for.is_none() {
            s.implicits = true;
            let old = s.written.as_ref().map(|w| w.text.clone());
            self.write(b);
            // (it reads the same: nothing new to try)
            let s = &self.all[b];
            if s.declined.is_some() || s.written.as_ref().map(|w| &w.text) != old.as_ref() {
                return;
            }
        }
        let s = &mut self.all[b];
        let text = s.written.as_ref().map_or(String::new(), |w| w.text.clone());
        use antt_terms::ErrorKind::ResourceLimit;
        let why = match how {
            Failure::Refused(
                ElabErrorKind::ResourceLimit | ElabErrorKind::KernelRejected(ResourceLimit),
                words,
            ) => Declined::Limit(format!("in elaborating the edited file: {words}")),
            Failure::Refused(kind, words) => Declined::Refused(text, kind, words),
            Failure::Otherwise => Declined::Differs,
        };
        s.show_or_decline((self.base, &self.names), why);
    }

    /// The pieces that put the blanks `live` into the text, in order.
    fn pieces(&self, live: &[usize], syntax: &Syntax<'_>) -> Vec<Piece> {
        let mut out: Vec<Piece> = Vec::new();
        // (a piece that several blanks want is made once)
        let mut made: Map<(u32, u32, Order, String), usize> = Map::default();
        let mut put = |p: Piece| {
            let key = (p.offset, p.delete, p.order, p.insert.clone());
            match made.get(&key) {
                Some(&at) => out[at].owners.extend(&p.owners),
                None => {
                    made.insert(key, out.len());
                    out.push(p);
                }
            }
        };
        for &b in live {
            let s = &self.all[b];
            let (Some(w), Some(place)) = (&s.written, s.place) else {
                continue;
            };
            let piece = |offset, delete, order, insert| Piece {
                offset,
                delete,
                order,
                insert,
                owners: vec![b],
            };
            let braces = format!(" {}", s.filled.binder.given(&w.text));
            match place {
                Place::Underscore { .. } => {
                    let at = s.filled.site;
                    put(piece(
                        at.start,
                        at.end - at.start,
                        Order::before(0, 0, 0),
                        w.text.clone(),
                    ));
                }
                Place::Braces { offset, rank, wrap } => {
                    let length = offset - s.filled.site.start;
                    put(piece(offset, 0, Order::after(length, 0, rank), braces));
                    if let Some(open) = wrap {
                        put(piece(open, 0, Order::before(length, 0, 0), "(".into()));
                        put(piece(offset, 0, Order::after(length, 1, 0), ")".into()));
                    }
                }
                Place::Operator {
                    whole,
                    between,
                    name,
                    rank,
                    wrap,
                } => {
                    let length = whole.end - whole.start;
                    let head = s.operator().unwrap_or_default().to_string();
                    let open = if wrap { format!("({head}") } else { head };
                    put(piece(whole.start, 0, Order::before(length, 0, 0), open));
                    put(piece(
                        whole.start,
                        0,
                        Order::before(length, 1, rank),
                        braces,
                    ));
                    put(piece(
                        whole.start,
                        0,
                        Order::before(length, 2, 0),
                        " (".into(),
                    ));
                    // (only the operator's own token goes, with one space after it: a comment between
                    // the operands stays)
                    let left = between.start - whole.start;
                    put(piece(
                        between.start,
                        0,
                        Order::after(left + 1, 0, 0),
                        ")".into(),
                    ));
                    let space = syntax.text[name.end as usize..].starts_with(' ');
                    let gone = name.end - name.start + u32::from(space);
                    put(piece(
                        name.start,
                        gone,
                        Order::before(0, 0, 0),
                        String::new(),
                    ));
                    let right = whole.end - between.end;
                    put(piece(
                        between.end,
                        0,
                        Order::before(right + 1, 0, 0),
                        "(".into(),
                    ));
                    let close = if wrap { "))" } else { ")" };
                    put(piece(
                        whole.end,
                        0,
                        Order::after(length, 2, 0),
                        close.into(),
                    ));
                }
            }
        }
        out.sort_by_key(|p| (p.offset, p.order));
        out
    }
}

const NOT_BY_NAME: Declined = Declined::Place(
    "the application does not begin with its function's name (it is a projection, a section, an operator not written as plain `a ⊕ b`, or text that antt generated)",
);

/// Where an implicit argument of the binary operator `g` goes, whose token in the application
/// `f.site` begins at `token`.
fn operator_form(
    f: &Filled,
    g: &Global,
    (passed, rank): (usize, usize),
    token: u32,
    syntax: &Syntax<'_>,
) -> Result<Place, Declined> {
    if g.telescope[passed..rank].iter().any(|b| b.is_none()) {
        return Err(Declined::Place(
            "in the operator's signature it comes after an operand, and `antt info` writes only those before both",
        ));
    }
    let (items, at) = *syntax.names.get(&token).ok_or(NOT_BY_NAME)?;
    let start = |it: &Item| syntax.toks.span(syntax.cst.item_toks(it).0).start;
    // the operands: the items of that sequence that the application's text reaches
    let first = (items.iter()).position(|it| syntax.end(it) > f.site.start);
    let last = items.iter().rposition(|it| start(it) < f.site.end);
    let (Some(first), Some(last)) = (first, last) else {
        return Err(NOT_BY_NAME);
    };
    if !(first < at && at < last) {
        return Err(NOT_BY_NAME);
    }
    Ok(Place::Operator {
        whole: Span::new(
            start(&items[first]) as usize,
            syntax.end(&items[last]) as usize,
        ),
        between: Span::new(
            syntax.end(&items[at - 1]) as usize,
            start(&items[at + 1]) as usize,
        ),
        name: Span::new(start(&items[at]) as usize, syntax.end(&items[at]) as usize),
        rank,
        wrap: first > 0 || last + 1 < items.len(),
    })
}

/// Where the blank `f` is written; `Ok(None)`: the text writes it already. `row`: the declaration of the function that takes it; `parts`: where
/// the text's words begin that are parts of operators.
fn place(
    f: &Filled,
    row: Option<&Global>,
    parts: &Set<u32>,
    syntax: &Syntax<'_>,
) -> Result<Option<Place>, Declined> {
    if f.blank == Blank::Underscore {
        let alone = *(syntax.underscores.get(&f.site.start)).ok_or(Declined::Place(
            "this `_` is not one that the file writes as a term",
        ))?;
        return Ok(Some(Place::Underscore { alone }));
    }
    const UNKNOWN: Declined = Declined::Place(
        "write it by hand, `f {x = …}` or `f ⦃x = …⦄`. It finds no signature with this argument, as for an earlier field of a record or a `where` helper",
    );
    let g = row.ok_or(UNKNOWN)?;
    let rank = (g.telescope.iter())
        .position(|b| b.as_ref() == Some(&f.binder))
        .ok_or(UNKNOWN)?;
    let named = f.named.as_ref().ok_or(NOT_BY_NAME)?;
    let silent = match g.kernel {
        KernelRef::Con(_) => 0,
        _ => named.passed as usize,
    };
    if named.operator.is_some() {
        let token = named.at.start;
        return operator_form(f, g, (silent.min(rank), rank), token, syntax).map(Some);
    }
    // the head's name is written at the application's start: prefix form
    let prefix = (syntax.names.get(&f.site.start)).filter(|_| named.at.start == f.site.start);
    let (items, head) = *prefix.ok_or(NOT_BY_NAME)?;
    if rank < silent {
        return Err(Declined::Place(
            "it is a parameter of a `mod _` block that holds both this use and the declaration used; inside the block it is never written",
        ));
    }
    let explicit = g.telescope[silent..rank]
        .iter()
        .filter(|b| b.is_none())
        .count();
    let position =
        |name: &str| (g.telescope.iter()).position(|b| b.as_ref().is_some_and(|b| b.name == name));
    // an operator's part ends the application that the head begins
    let part = |it: &Item| match it {
        Item::Name(t) | Item::QName(t) => parts.contains(&syntax.toks.span(*t).start),
        _ => matches!(it, Item::Times(_)),
    };
    const TOO_FEW: Declined =
        Declined::Place("it comes after an explicit argument that is not written here");
    if f.site.end < syntax.end(&items[head]) {
        let (offset, wrap) = (f.site.end, Some(f.site.start));
        return match explicit {
            0 => Ok(Some(Place::Braces { offset, rank, wrap })),
            _ => Err(TOO_FEW),
        };
    }
    let (mut seen, mut at) = (0, head);
    // past the level arguments, the explicit arguments before it, and the braces of earlier ones
    loop {
        match items.get(at + 1).filter(|it| !part(it)) {
            Some(Item::Levels { .. }) if at == head => at += 1,
            Some(Item::NamedArg { name, .. }) => {
                let n = syntax.word(*name);
                if n == &*crate::names::written(&f.binder.name) {
                    return Ok(None);
                }
                if seen == explicit && position(n).is_none_or(|p| p > rank) {
                    break;
                }
                at += 1;
            }
            Some(Item::Proj(_)) => at += 1,
            Some(_) if seen < explicit => {
                seen += 1;
                at += 1;
            }
            _ if seen < explicit => return Err(TOO_FEW),
            _ => break,
        }
    }
    // a name that does not begin its application is an argument of it: it needs parentheses
    let bare = (head > 0 && !part(&items[head - 1])) || syntax.atoms.contains(&f.site.start);
    if bare && explicit > 0 {
        return Err(TOO_FEW);
    }
    Ok(Some(Place::Braces {
        offset: syntax.end(&items[at]),
        rank,
        wrap: bare.then_some(f.site.start),
    }))
}

// ------------------------------------------------------------------------------ the rounds

/// An edited text, and for each inserted piece where it lies in it and whose it is.
struct Edited {
    text: String,
    inserted: Vec<(Span, Vec<usize>)>,
    /// how much longer the edited text is than the unedited one before each of `inserted`, and after
    /// the last (an edit can shorten it)
    grown: Vec<i64>,
}

/// `text` with `pieces` made; or the blanks of a piece that reaches into what an earlier one takes
/// out.
fn apply(text: &str, pieces: &[Piece]) -> Result<Edited, Vec<usize>> {
    let (mut out, mut inserted, mut from) = (String::with_capacity(text.len()), Vec::new(), 0);
    let mut grown = vec![0i64];
    for p in pieces {
        if (p.offset as usize) < from {
            return Err(p.owners.clone());
        }
        out.push_str(&text[from..p.offset as usize]);
        let start = out.len();
        out.push_str(&p.insert);
        inserted.push((Span::new(start, out.len()), p.owners.clone()));
        let before = grown.last().copied().unwrap_or_default();
        grown.push(before + p.insert.len() as i64 - i64::from(p.delete));
        from = (p.offset + p.delete) as usize;
    }
    out.push_str(&text[from..]);
    Ok(Edited {
        text: out,
        inserted,
        grown,
    })
}

/// A name, and the blanks whose texts are at fault for it.
type Wrong<'e> = (Vec<usize>, &'e str);

impl Edited {
    /// The blanks whose inserted text holds the place `at`.
    fn owners(&self, at: Span) -> Vec<usize> {
        (self.inserted.iter())
            .filter(|(s, _)| s.start <= at.start && at.start < s.end)
            .flat_map(|(_, o)| o.iter().copied())
            .collect()
    }

    /// The byte of the unedited text that byte `at` of the edited one comes from; for a byte of an
    /// inserted text, where that was inserted.
    fn original(&self, at: u32) -> u32 {
        let upto = self.inserted.partition_point(|(s, _)| s.start <= at);
        let Some(last) = upto.checked_sub(1) else {
            return at;
        };
        let s = self.inserted[last].0;
        match at < s.end {
            true => (i64::from(s.start) - self.grown[last]) as u32,
            false => (i64::from(at) - self.grown[last + 1]) as u32,
        }
    }

    /// The word of the edited text that begins at `at`.
    fn word(&self, at: Span) -> &str {
        let rest = &self.text[at.start as usize..];
        let end = rest.find(|c: char| c.is_whitespace() || "(){}⦃⦄".contains(c));
        &rest[..end.unwrap_or(rest.len())]
    }

    /// The names that mean something else in the edited text than they should, each with the blanks
    /// whose texts are at fault; and, by their places in the unedited text, those that no text has taken.
    /// `after`: the edited text's elaboration; `blanks`: the blanks and the unedited text's elaboration.
    ///
    /// The comparison of kernel items does not see this where antt checks a text and then keeps it
    /// out of every item (the type at a λ's binder, say).
    fn misnamed<'e>(&'e self, after: &Checked, blanks: &Blanks<'_>) -> (Vec<Wrong<'e>>, Vec<u32>) {
        // where a row's site lies in the unedited text, if it is the file's own
        let own = |r: &Resolution| r.site.file == crate::scope::FileId(0);
        // (the first session may have filled the cache, and the two then number the files otherwise)
        let by_name = (blanks.base.modules.iter()).map(|m| (m.name.as_str(), m.file));
        let by_name: Map<&str, _> = by_name.collect();
        let files = (after.modules.iter()).filter_map(|m| Some((m.file, *by_name.get(&*m.name)?)));
        let files: Map<_, _> = files.collect();
        let site = |r: &Resolution| match own(r) {
            true => (r.site.file, self.original(r.site.span.start)),
            false => (
                *files.get(&r.site.file).unwrap_or(&r.site.file),
                r.site.span.start,
            ),
        };
        let (mut out, rows, before) = (Vec::new(), &after.resolutions, &blanks.base.resolutions);
        let (mut k, mut moved) = (0, Vec::new());
        while k < rows.len() {
            let occurrence = rows[k].occurrence;
            // (an overloaded constructor's name has a row for each candidate)
            let upto = k + rows[k..].partition_point(|r| r.occurrence == occurrence);
            let candidates = &rows[k..upto];
            k = upto;
            let word = &self.text[occurrence.start as usize..occurrence.end as usize];
            let Some((_, owners)) = self.piece_at(occurrence.start) else {
                // a name of the unedited text means what it meant
                let at = self.original(occurrence.start);
                let from = before.partition_point(|r| r.occurrence.start < at);
                let old = &before[from..];
                let old = &old[..old.partition_point(|r| r.occurrence.start == at)];
                // (two names may begin at one place: on a `use` line, the module's part of a path and the whole path)
                let long = occurrence.end - occurrence.start;
                let as_long = |r: &&Resolution| r.occurrence.end - r.occurrence.start == long;
                let old: Vec<&Resolution> = old.iter().filter(as_long).collect();
                let same = old.len() == candidates.len()
                    && (old.iter().zip(candidates)).all(|(o, c)| {
                        (o.site.file, o.site.span.start, o.kind) == (site(c).0, site(c).1, c.kind)
                    });
                if !same {
                    let taken_by =
                        |c: &Resolution| self.piece_at(c.site.span.start).filter(|_| own(c));
                    let guilty: Vec<usize> = (candidates.iter().filter_map(taken_by))
                        .flat_map(|(_, o)| o.iter().copied())
                        .collect();
                    match guilty.is_empty() {
                        true => moved.push(at),
                        false => out.push((guilty, word)),
                    }
                }
                continue;
            };
            for &b in owners {
                let Some(w) = &blanks.all[b].written else {
                    continue;
                };
                let meant = w
                    .items
                    .iter()
                    .find(|(name, _)| name == word)
                    .map(|(_, g)| site_of(blanks.base, g));
                let binder = (blanks.all[b].filled.written.iter().flatten())
                    .find(|(v, _)| w.variables.contains(v) && *crate::names::written(v) == *word)
                    .map(|(_, binder)| *binder);
                let right = match (meant, binder) {
                    (Some(m), _) => candidates.iter().any(|r| site(r) == m),
                    // a variable of the blank's context is bound by the binder that the elaborator
                    // knew it by
                    (None, Some(binder)) => {
                        candidates.iter().all(|r| own(r) && site(r).1 == binder)
                    }
                    (None, None) if blanks.all[b].shown_for.is_none() => true,
                    // In a text as a goal shows it: a binder of the text's own, a variable that is an operator, or an item that the solution mentions.
                    // (Or the operator whose argument it is, which its edit writes in front.)
                    (None, None) => {
                        let s = &blanks.all[b];
                        let named = |(v, binder): &(String, u32), r: &Resolution| {
                            w.variables.contains(v) && site(r).1 == *binder
                        };
                        let bound = |r: &Resolution| {
                            self.piece_at(r.site.span.start).is_some()
                                || s.filled.written.iter().flatten().any(|it| named(it, r))
                        };
                        let mentioned = |g: &&Global| {
                            matches!(g.kernel, KernelRef::Field(_))
                                || kernel_name(blanks.base, g.kernel)
                                    .is_some_and(|it| s.mentions.contains(&it))
                        };
                        use ResKind::{Field, LevelParam, Module, Tactic};
                        s.operator() == Some(word)
                            || candidates.iter().any(|r| {
                                matches!(r.kind, Field | LevelParam | Module | Tactic)
                                    || own(r) && bound(r)
                                    || (blanks.by_site.get(&site(r)))
                                        .is_some_and(|rows| rows.iter().any(mentioned))
                            })
                    }
                };
                if !right {
                    out.push((vec![b], word));
                }
            }
        }
        (out, moved)
    }

    /// The inserted text that holds byte `at` of the edited text.
    fn piece_at(&self, at: u32) -> Option<&(Span, Vec<usize>)> {
        let upto = self.inserted.partition_point(|(s, _)| s.start <= at);
        let last = self.inserted[..upto]
            .iter()
            .rev()
            .find(|(s, _)| s.start < s.end);
        last.filter(|(s, _)| at < s.end)
    }

    /// The blanks of the last inserted text that begins before `at`.
    fn before(&self, at: Span) -> Vec<usize> {
        (self.inserted.iter().rev())
            .find(|(s, o)| s.start < at.start && !o.is_empty())
            .map_or(Vec::new(), |(_, o)| o.clone())
    }

    /// The blanks whose inserted text lies within `at`.
    fn within(&self, at: Span) -> Vec<usize> {
        (self.inserted.iter())
            .filter(|(s, _)| at.start <= s.start && s.end <= at.end)
            .flat_map(|(_, o)| o.iter().copied())
            .collect()
    }
}

impl Blanks<'_> {
    /// Try the blanks' texts until each is held or declined, then close: only what stood in an
    /// elaboration in which every declaration came back the same stays undeclined.
    ///
    /// A text with a whole path is tried only when all the others are settled, on top of them: if it fails, that costs
    /// its neighbors none of the answer's budget. A text that stands in no declaration bears on all below it: where something fails beside it, it is tried alone.
    fn settle(&mut self, runs: &mut Runs<'_, '_>, syntax: &Syntax<'_>, before: &World) {
        let mut groups = Groups::default();
        self.enter(&mut groups, 0..self.all.len());
        // the blanks that go last, until their turn comes; whether it has come
        let (mut put_off, mut their_turn): (Vec<usize>, bool) = (Vec::new(), false);
        // the last text in whose elaboration everything came back the same. (The TEXT, not the set of
        // blanks: a blank's text can be written anew after it was held.)
        let mut proved: Option<String> = None;
        let (first, mut unparsed) = (runs.count, 0);
        // the declarations' groups, while the others are tried alone
        let mut aside = Groups::default();
        loop {
            if !their_turn {
                for g in groups.values_mut() {
                    for set in g.waiting.iter_mut().chain([&mut g.held]) {
                        put_off.extend(set.extract_if(.., |b| self.goes_last(*b)));
                    }
                }
                drop_declined(self, &mut groups);
            }
            let spent = runs.count - first >= runs.req.rounds;
            if !aside.is_empty() && (spent || tried(&groups).is_empty()) {
                groups.append(&mut aside);
                drop_declined(self, &mut groups);
                continue;
            }
            if groups.values().all(|g| g.waiting.is_empty()) {
                if put_off.is_empty() {
                    break;
                }
                their_turn = true;
                self.enter(&mut groups, put_off.drain(..));
                continue;
            }
            if spent {
                let waiting = groups.values_mut().flat_map(|g| g.waiting.drain(..));
                for b in waiting.flatten().chain(put_off.drain(..)) {
                    self.all[b].declined = Some(Declined::Budget);
                }
                break;
            }
            self.moved.clear();
            self.rewritten.clear();
            let live = live(&groups, true);
            let edited = match apply(syntax.text, &self.pieces(&live, syntax)) {
                Ok(e) => e,
                Err(clash) => {
                    self.no_place(&clash, &mut groups);
                    continue;
                }
            };
            // what stops the whole file is laid to the text that holds it, or to all that is tried
            let stops = |this: &mut Self, groups: &mut Groups, at: Span, how: Failure| {
                // (an insertion moves what follows it on its line, and with that the layout)
                let mut guilty = edited.owners(at);
                if guilty.is_empty() {
                    guilty = edited.before(at);
                }
                if guilty.is_empty() {
                    guilty = tried(groups);
                }
                for b in guilty {
                    this.failed(b, how.clone(), Some(edited.word(at)));
                }
                drop_declined(this, groups);
            };
            if let Err(e) = crate::parse_file(&edited.text, runs.req.limits.stack) {
                // (a text that does not parse costs no elaboration, so these are counted apart)
                unparsed += 1;
                if unparsed > UNPARSED {
                    for b in tried(&groups) {
                        self.all[b].declined = Some(Declined::Budget);
                    }
                    drop_declined(self, &mut groups);
                    continue;
                }
                let how = Failure::Refused(ElabErrorKind::Parse, e.message.finding());
                stops(self, &mut groups, e.span, how);
                continue;
            }
            let after = match runs.check(&edited.text, Gather::Names) {
                Ok(c) => c,
                Err(why) => {
                    for b in tried(&groups) {
                        let words = format!("in elaborating the edited file: {}", first_line(&why));
                        self.all[b].declined = Some(Declined::Limit(words));
                    }
                    drop_declined(self, &mut groups);
                    continue;
                }
            };
            if let Some(e) = &after.stopped {
                let how = Failure::Refused(e.kind.clone(), first_line(&e.plain_words()));
                stops(self, &mut groups, e.span, how);
                continue;
            }
            let Some(moved) = self.rightly_named(&edited, &after) else {
                drop_declined(self, &mut groups);
                continue;
            };
            let world = World::of(&after).with_names_moved(&moved, syntax);
            let shape = before.same_shape(&world);
            let all_same = before.all_same(&world);
            if all_same {
                proved = Some(edited.text.clone());
            } else if live.iter().any(|b| self.all[*b].decl.is_some())
                && tried(&groups).iter().any(|b| self.all[*b].decl.is_none())
            {
                aside = groups.split_off(&(Some(0), String::new()));
                continue;
            }
            // the units that have something on trial: each is judged by its own items
            let on_trial: std::collections::BTreeSet<(Option<usize>, String)> = (groups.iter())
                .filter(|(_, g)| !g.waiting.is_empty())
                .map(|(key, _)| key.clone())
                .collect();
            for ((decl, unit), g) in groups.iter_mut() {
                let Some(front) = g.waiting.front().cloned() else {
                    continue;
                };
                let apart = |u: &str| on_trial.contains(&(*decl, u.to_string()));
                // the units under this one that have something on trial
                let prefix = where_bound(unit, "");
                let mut inner = (on_trial.range((*decl, prefix.clone())..))
                    .take_while(|(d, t)| d == decl && t.starts_with(&prefix));
                let unit_same = |u: &str| before.same_unit(&world, u, &apart);
                let verdict_same = decl.is_some_and(|k| shape && world.decls[k] == before.decls[k]);
                let same = match decl {
                    Some(_) => verdict_same && unit_same(unit),
                    None => all_same,
                };
                if same {
                    g.held.extend(front);
                    g.waiting.pop_front();
                    continue;
                }
                let report = decl.and_then(|k| after.decls.get(k));
                // (not judged: something before it was refused)
                if report.is_some_and(|r| r.status == Status::Skipped) {
                    continue;
                }
                // (not judged: a function under it moved, which may be all that moved it)
                if verdict_same && inner.any(|(_, t)| !unit_same(t)) {
                    continue;
                }
                // (not judged: the refusal lies in another unit that has something on trial)
                let elsewhere = |e: &crate::elab::error::ElabError| {
                    let at = syntax
                        .unit(edited.original(e.span.start))
                        .unwrap_or_default();
                    at != unit && apart(at)
                };
                if report.is_some_and(|r| r.errors.first().is_some_and(elsewhere)) {
                    continue;
                }
                let reports = match decl {
                    Some(_) => report.map_or(&[][..], std::slice::from_ref),
                    None => &after.decls,
                };
                let errors = Vec::from_iter(reports.iter().flat_map(|r| &r.errors));
                let refusal = |e: &crate::elab::error::ElabError| {
                    Failure::Refused(e.kind.clone(), first_line(&e.plain_words()))
                };
                let how = errors.first().map_or(Failure::Otherwise, |e| refusal(e));
                let guilty: Vec<(usize, Failure, &str)> = (errors.iter())
                    .flat_map(|e| {
                        let owners = edited.owners(e.span).into_iter();
                        owners.map(|b| (b, refusal(e), edited.word(e.span)))
                    })
                    .filter(|(b, ..)| front.contains(b))
                    .collect();
                if !guilty.is_empty() {
                    let mut seen = Vec::new();
                    for (b, how, word) in guilty {
                        if !seen.contains(&b) {
                            seen.push(b);
                            self.failed(b, how, Some(word));
                        }
                    }
                } else if let [b] = front[..] {
                    self.failed(b, how, None);
                } else {
                    // in two: those that the refused text holds and the others, if that parts them;
                    // else the halves
                    let suspects: Vec<usize> = (errors.iter())
                        .flat_map(|e| edited.within(e.span))
                        .collect();
                    let (mut a, mut b): (Vec<usize>, Vec<usize>) =
                        front.iter().partition(|b| !suspects.contains(b));
                    if a.is_empty() || b.is_empty() {
                        let (x, y) = front.split_at(front.len() / 2);
                        (a, b) = (x.to_vec(), y.to_vec());
                    }
                    g.waiting.pop_front();
                    g.waiting.push_front(b);
                    g.waiting.push_front(a);
                }
            }
            drop_declined(self, &mut groups);
        }
        for pass in 0.. {
            let held = live(&groups, false);
            if held.is_empty() {
                return;
            }
            if pass == CLOSINGS {
                for b in held {
                    self.all[b].declined = Some(Declined::Budget);
                }
                return;
            }
            self.moved.clear();
            self.rewritten.clear();
            let edited = match apply(syntax.text, &self.pieces(&held, syntax)) {
                Ok(e) => e,
                Err(clash) => {
                    self.no_place(&clash, &mut groups);
                    continue;
                }
            };
            if proved.as_ref() == Some(&edited.text) {
                return;
            }
            let after = runs
                .check(&edited.text, Gather::Names)
                .ok()
                .filter(|c| c.stopped.is_none());
            let named = |c| self.rightly_named(&edited, c);
            let Some(moved) = after.as_ref().map_or(Some(Vec::new()), named) else {
                drop_declined(self, &mut groups);
                continue;
            };
            let world = (after.map(|c| World::of(&c).with_names_moved(&moved, syntax)))
                .filter(|w| before.same_shape(w));
            let bad = match &world {
                Some(w) if before.all_same(w) => None,
                // (an item that belongs to no declaration: as if the last one had moved)
                Some(w) => Some(
                    (0..before.decls.len())
                        .find(|k| !before.same(w, *k))
                        .unwrap_or(usize::MAX),
                ),
                None => Some(usize::MAX),
            };
            let Some(bad) = bad else { return };
            // withdraw the declaration's own edits; if it has none, all that stand before it. Of those, first the texts that are as a goal shows them
            let own = (groups.iter()).any(|((d, _), g)| *d == Some(bad) && !g.held.is_empty());
            let goes = |decl: &Option<usize>| match own {
                true => *decl == Some(bad),
                false => decl.is_none_or(|k| k <= bad),
            };
            let going = (groups.iter().filter(|((decl, _), _)| goes(decl)))
                .flat_map(|(_, g)| g.held.iter().copied());
            let (shown, others): (Vec<usize>, _) =
                going.partition(|b| self.all[*b].shown_for.is_some());
            for b in if shown.is_empty() { others } else { shown } {
                self.all[b].decline(Declined::Differs);
            }
            drop_declined(self, &mut groups);
        }
    }

    /// Put those of `blanks` that are not declined into their groups, to be tried: in each group one set.
    fn enter(&self, groups: &mut Groups, blanks: impl Iterator<Item = usize>) {
        for b in blanks {
            let s = &self.all[b];
            if s.declined.is_none() {
                let g = groups.entry((s.decl, s.unit.clone())).or_default();
                if g.waiting.is_empty() {
                    g.waiting.push_back(Vec::new());
                }
                g.waiting[0].push(b);
            }
        }
    }

    /// Whether blank `b`'s text is as a goal shows it, or writes a name by its whole path.
    fn goes_last(&self, b: usize) -> bool {
        let name_as = self.names.name_as.borrow();
        let whole = |g: &Global| name_as.get(&source::key(g)) == Some(&NameAs::Whole);
        let written = self.all[b].written.as_ref();
        self.all[b].shown_for.is_some()
            || written.is_some_and(|w| w.items.iter().any(|(_, g)| whole(g)))
    }

    /// `None`: by some text's fault a name means something else in `edited` than it should ([`Edited::misnamed`]). A
    /// declared name that a text writes is written qualified or by its whole path from now on, if it can be;
    /// else the blanks at fault are written as a goal shows them, or declined. Else the places of the names that have moved by no text's taking.
    fn rightly_named(&mut self, edited: &Edited, after: &Checked) -> Option<Vec<u32>> {
        // whether [`Blanks::failed`] has something to do for the name
        let moves = |g: &Global| match self.names.name_as.borrow().get(&source::key(g)) {
            None => ((self.names.qualifier)(g).or_else(|| (self.names.whole)(g))).is_some(),
            Some(_) => false,
        };
        // (settled before anything is written anew)
        let (wrong, moved) = edited.misnamed(after, self);
        let wrong: Vec<(Vec<usize>, String, Option<&Global>)> = (wrong.into_iter())
            .map(|(guilty, word)| {
                let items = guilty.first().and_then(|b| self.all[*b].written.as_ref());
                let item = items.and_then(|w| w.items.iter().find(|(name, _)| name == word));
                (
                    guilty,
                    word.to_string(),
                    item.map(|(_, g)| *g).filter(|g| moves(g)),
                )
            })
            .collect();
        let mut qualified: Vec<source::ItemKey> = Vec::new();
        for (guilty, word, item) in &wrong {
            match item {
                Some(g) if qualified.contains(&source::key(g)) => {}
                Some(g) => {
                    qualified.push(source::key(g));
                    let how = Failure::Refused(ElabErrorKind::Scope, String::new());
                    self.failed(guilty[0], how, Some(word));
                }
                None => {
                    for &b in guilty {
                        // (what was wrong is the text as it was before)
                        if !self.rewritten.contains(&b) {
                            self.rewritten.push(b);
                            let why = format!(
                                "`{word}`, which would mean something else once it is written"
                            );
                            (self.all[b])
                                .show_or_decline((self.base, &self.names), Declined::Name(why));
                        }
                    }
                }
            }
        }
        wrong.is_empty().then_some(moved)
    }

    /// The blanks `clash` cannot be written beside the others.
    fn no_place(&mut self, clash: &[usize], groups: &mut Groups) {
        for b in clash {
            self.all[*b].declined = Some(Declined::Place("its place overlaps another blank's"));
        }
        for g in groups.values_mut() {
            g.held.retain(|b| !clash.contains(b));
        }
        drop_declined(self, groups);
    }

    /// The answer's fillings, and the changes that its edits make together.
    fn finish(self, syntax: &Syntax<'_>) -> (Vec<Filling>, Vec<Change>) {
        let kept: Vec<usize> = (0..self.all.len())
            .filter(|b| self.all[*b].declined.is_none())
            .collect();
        let mut changes: Vec<Change> = Vec::new();
        for p in self.pieces(&kept, syntax) {
            match changes.last_mut() {
                // (what goes in at one place is one change)
                Some(c) if c.offset == p.offset && c.delete == 0 => {
                    c.insert.push_str(&p.insert);
                    c.delete = p.delete;
                }
                _ => changes.push(Change {
                    offset: p.offset,
                    delete: p.delete,
                    insert: p.insert,
                }),
            }
        }
        let fillings = (self.all.into_iter())
            .map(|s| Filling {
                ask: s.ask(),
                blank: s.filled.blank,
                of: s.filled.of,
                binder: s.filled.binder,
                at: s.filled.site,
                outcome: match (s.declined, s.written) {
                    (Some(why), _) => Err(why),
                    (None, Some(w)) => Ok(w.text),
                    (None, None) => Err(Declined::Unsolved),
                },
            })
            .collect();
        (fillings, changes)
    }
}

/// A message's first line, cut after 300 characters.
fn first_line(message: &str) -> String {
    let line = message.lines().next().unwrap_or_default();
    match line.char_indices().nth(300) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line.to_string(),
    }
}

/// By declaration (`None`: those whose declaration was not found) and unit.
type Groups = std::collections::BTreeMap<(Option<usize>, String), Group>;

/// What stands in the next elaboration: all that is held, and with `trying` each group's next set.
fn live(groups: &Groups, trying: bool) -> Vec<usize> {
    let mut out: Vec<usize> = (groups.values())
        .flat_map(|g| {
            let front = g.waiting.front().filter(|_| trying);
            g.held.iter().chain(front.into_iter().flatten()).copied()
        })
        .collect();
    out.sort_unstable();
    out
}

/// Each group's next set.
fn tried(groups: &Groups) -> Vec<usize> {
    (groups.values())
        .filter_map(|g| g.waiting.front())
        .flatten()
        .copied()
        .collect()
}

/// Take the declined out of the sets that wait and of those that are held.
fn drop_declined(blanks: &Blanks<'_>, groups: &mut Groups) {
    for g in groups.values_mut() {
        g.held.retain(|b| blanks.all[*b].declined.is_none());
        for set in g.waiting.iter_mut() {
            set.retain(|b| blanks.all[*b].declined.is_none());
        }
        g.waiting.retain(|set| !set.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2,000 `module _` blocks in one another are walked on a thread with 256 KiB of stack, where a
    /// frame for each block would overflow.
    #[test]
    fn the_walk_over_a_files_blocks_takes_no_stack_for_their_nesting() {
        let n = 2_000;
        let mut text = String::new();
        for depth in 0..n {
            text += &format!("{}module _ where\n", "  ".repeat(depth));
        }
        let indent = "  ".repeat(n);
        text += &format!("{indent}abbrev x : Type 1\n{indent}x = Type 0\n");
        // (parsing on a large stack; only the walk on the small one)
        antt_terms::with_large_stack(move |stack| {
            let (toks, cst) = crate::parse_file(&text, stack).expect("the text parses");
            let regions = std::thread::scope(|s| {
                std::thread::Builder::new()
                    .stack_size(256 << 10)
                    .spawn_scoped(s, || Syntax::of(&text, &toks, &cst).regions.all.len())
                    .expect("a thread")
                    .join()
                    .expect("the walk")
            });
            // (the signature's and the clause's)
            assert_eq!(regions, 2);
        });
    }
}
