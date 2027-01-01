// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The session (spec §1.2): drives one surface file through the phases in declaration order —
//! lexing, layout, parsing, then scope checking group by group with each group's names entering
//! scope as they are declared, ahead of its admission where its syntax gives them — and keeps what the later consumers read: the laid-out tokens and
//! the concrete syntax (the formatter, the editor's tokens), the resolution table (spec §3.3:
//! go-to-definition and coloring), the table of declared names with their signatures as
//! written (hover; read off the syntax after the pass, `declared_signatures`), and the first
//! error, from one pass ([`check_with`]): its admitter,
//! `Elaborating`, elaborates each group against the kernel (spec §4) and submits it through the
//! kernel's front door, recording a status per declaration — a rejected or hole-bearing
//! declaration keeps its name in scope and its dependents are rejected as such (spec §1.2),
//! and a declaration group's scope error rejects that group the same way, while a lexical,
//! layout or parse error still stops the file where it is.

use std::ops::ControlFlow;

use crate::hash::{Map, Set};
use antt_text::atoms::Unmarked;
use antt_text::names::Made as MadeSegment;

use crate::artifact::AskedOutside;
use crate::ast::{GlobalId, ImplicitBinder};
use crate::cst::Cst;
use crate::message::{Parts, WhyNot};
#[allow(unused_imports)]
use crate::scope::ResKind;
use crate::scope::{
    Admit, Announced, FileId, GlobalKind, GlobalTable, Resolution, ScopeError, Scoped, ScopedKind,
    Scoper, Site, Toks,
};
use crate::span::Span;
use crate::token::{self, TokIx, Tokens, Trivium};
use crate::{layout, parse};
use antt_text::refusal::Refusal;
use antt_text::show::Home;

use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

pub(crate) mod ahead;
mod below;
mod checking;
pub(crate) use below::Stated;
#[cfg(test)]
pub(crate) use checking::ListAhead;
pub mod entry;
mod fetched;
pub(crate) use fetched::ForLoads;
mod imported;
pub use imported::{Imported, Imports};
pub(crate) mod instances;
pub(crate) use found::{as_it_calls_itself, module as module_as_it_is_named};
pub mod native_walk;
pub mod operators;
mod record_use;
mod standing;
mod task;
mod to_come;
pub(crate) mod tree;
mod walks;
mod words;
use words::{found, stops, telling, unfolding_help};

mod admit;
mod checked;
mod checks;
mod declarations;
mod files;
mod functions;
mod graph;
mod groups;
mod held;
#[cfg(test)]
pub(crate) mod hooks;
pub(crate) mod host;
pub mod kernel;
mod options;
mod prelude;
mod recorded;
pub(crate) mod refining;
mod reports;
mod rests;
mod tactics;
mod texts;

use admit::*;
pub use checked::*;
pub use checks::*;
pub(crate) use files::*;
pub(crate) use functions::*;
pub(crate) use graph::*;
use groups::*;
pub use held::Held;
pub use options::*;
pub use prelude::*;
use recorded::*;
pub use reports::*;
pub use rests::*;
pub(crate) use stops::*;
pub use texts::*;

use crate::elab::around::Covered;
pub use below::{Archive, Below, FileBelow, HandedBack, Lent, Own};
pub(crate) use below::{Lower, ReadFrom};
#[cfg(test)]
pub(crate) use below::{lines_not_pub, part_names, parts_of};
use checking::elaborate_graph;
pub use record_use::{NotUsed, RecordFrom, RecordUse};
pub(crate) use standing::KeptRefusals;
#[cfg(test)]
pub(crate) use standing::MET_EARLIER;
pub use standing::have_moved;
pub(crate) use standing::room_for_terms;
use tree::Link;
pub use tree::afar::homes::{Reported, misses_a_name, tell_where_names_are};
pub(crate) use tree::afar::passed_on_beside;
pub use tree::{Child, Kept, afar::passed_on_below};
#[cfg(test)]
pub(crate) use walks::{Drawn, GIVEN};

/// What hover shows for each name a file declares (through `module _`, `mutual` and `private`;
/// inside `where` blocks too when `where_blocks`), by the declaring token's site: a signature,
/// or a data or record head, from its name through the end of its type; a constructor or field
/// as `c : T`. Behind it stands, in a comment, each head around it that binds what it may mention, as written, the outermost first, so that
/// the text explains its variables, and a signature's line is still text inside its block: `keep : A → A -- under module _ (A : Type 0)`. The heads are those of the `module _` blocks around the
/// declaration, and for a constructor or a field that of its `data` or `record`, if that has parameters.
/// All of it is read off the syntax alone, whether or not the file was scope-checked here.
fn declared_signatures(
    src: &str,
    toks: &Tokens,
    cst: &Cst,
    file: FileId,
    where_blocks: bool,
) -> Map<Site, String> {
    let comments = comments(toks);
    let site = |t: TokIx| Site {
        file,
        span: toks.span(t),
    };
    let text = |span: Span| one_line(src, &comments, &toks.layout_on_one_line(span), span);
    let head = |name: TokIx, ty| text(toks.span(name).join(cst.expr_span(toks, ty)));
    let sig = |name: TokIx, ty| {
        format!(
            "{} : {}",
            toks.written(src, name),
            text(cst.expr_span(toks, ty))
        )
    };
    let mut out = Map::default();
    // a head, from its keyword up to its `where`
    let from_to = |kw: TokIx, wh: TokIx| {
        text(Span {
            start: toks.span(kw).start,
            end: toks.span(wh).start,
        })
    };
    let under = |shown: String, around: &str, of: &str| match (around, of) {
        ("", "") => shown,
        ("", heads) | (heads, "") => format!("{shown} -- under {heads}"),
        _ => format!("{shown} -- under {around}; {of}"),
    };
    // (a worklist: blocks nest as deep as the text likes. With each declaration: the heads of the blocks around it, and where the innermost
    // was first opened)
    type Around = std::rc::Rc<str>;
    let below = |items: &[crate::cst::DeclId], around: &Around, within| -> Vec<_> {
        (items.iter().rev())
            .map(|d| (*d, Around::clone(around), within))
            .collect()
    };
    let mut work = below(&cst.file, &"".into(), None);
    let mut firsts = crate::hash::TextMap::default();
    while let Some((d, around, within)) = work.pop() {
        match cst.decl(d) {
            crate::cst::Decl::Sig { name, ty, .. } => {
                out.insert(site(*name), under(head(*name, *ty), &around, ""));
            }
            crate::cst::Decl::Data(dd) => {
                out.insert(site(dd.name), under(head(dd.name, dd.ty), &around, ""));
                let of = match dd.levels.is_some() || !dd.params.is_empty() {
                    true => from_to(dd.kw, dd.cons.kw),
                    false => String::new(),
                };
                for c in &dd.cons.items {
                    match c {
                        crate::cst::ConDecl::Con { names, ty, .. } => {
                            for &n in names {
                                out.insert(site(n), under(sig(n, *ty), &around, &of));
                            }
                        }
                        crate::cst::ConDecl::Fixity(_) => {}
                    }
                }
            }
            crate::cst::Decl::Record(rd) => {
                out.insert(site(rd.name), under(head(rd.name, rd.ty), &around, ""));
                let of = match rd.levels.is_some() || !rd.params.is_empty() {
                    true => from_to(rd.kw, rd.fields.kw),
                    false => String::new(),
                };
                for f in &rd.fields.items {
                    match f {
                        crate::cst::FieldDecl::Field { name, ty, .. } => {
                            out.insert(site(*name), under(sig(*name, *ty), &around, &of));
                        }
                        crate::cst::FieldDecl::Fixity(_) => {}
                    }
                }
            }
            crate::cst::Decl::Mutual(b) => work.extend(below(&b.items, &around, within)),
            crate::cst::Decl::Module {
                kw,
                underscore,
                name,
                again,
                levels,
                params,
                body,
                ..
            } => {
                // (a module's name leads to the file's start, and shows this line; one that a host states has no text)
                let line = underscore.is_none().then(|| from_to(*kw, body.kw));
                if let Some(line) = line.filter(|it| !it.is_empty()) {
                    let span = Span::new(0, 0);
                    out.insert(Site { file, span }, line);
                }
                // (the first opening of a named block has the types)
                let own = (*kw, body.kw, levels.is_some() || !params.is_empty());
                let (kw, wh, binds) = match name.map(|it| (within, toks.text(src, it))) {
                    Some(it) if again.is_empty() => *firsts.entry(it).or_insert(own),
                    it => it.and_then(|it| firsts.get(&it).copied()).unwrap_or(own),
                };
                // (blocks nested without end would else cost the square of their depth: past the bound the inner heads are left out, and a mark says so)
                let inside: Around = match from_to(kw, wh) {
                    // (a head that binds nothing explains nothing)
                    _ if !binds => around,
                    _ if around.ends_with(HEADS_LEFT_OUT) => around,
                    head if around.is_empty() => head.into(),
                    head if around.len() + head.len() > HEADS_SHOWN => {
                        format!("{around}; {HEADS_LEFT_OUT}").into()
                    }
                    head => format!("{around}; {head}").into(),
                };
                work.extend(below(&body.items, &inside, Some(kw)));
            }
            crate::cst::Decl::Marked { inner, .. } => work.push((*inner, around, within)),
            crate::cst::Decl::Def { wh: Some(b), .. } if where_blocks => {
                work.extend(below(&b.items, &around, within));
            }
            // (it stands for the `mod … where` line)
            crate::cst::Decl::Use(crate::cst::UseDecl {
                kw,
                applied: Some(it),
                ..
            }) if it.rest.is_some() => {
                let span = Span::new(0, 0);
                let (start, end) = (toks.span(*kw).end, toks.span(it.close).end);
                let line = || match text(Span { start, end }) {
                    applied if applied.is_empty() => applied,
                    applied => format!("use {applied}"),
                };
                out.entry(Site { file, span }).or_insert_with(line);
            }
            crate::cst::Decl::Def { .. }
            | crate::cst::Decl::Fixity(_)
            | crate::cst::Decl::Unfolding { .. }
            | crate::cst::Decl::Use(_)
            | crate::cst::Decl::Mod { .. }
            | crate::cst::Decl::Open(_) => {}
            // (what hovering a set's name shows: its declaration as written)
            crate::cst::Decl::Ruleset { kw, name, list, .. } => {
                out.insert(
                    site(*name),
                    text(toks.span(*kw).join(cst.expr_span(toks, *list))),
                );
            }
            crate::cst::Decl::Bundle { kw, name, last, .. } => {
                out.insert(site(*name), text(toks.span(*kw).join(toks.span(*last))));
            }
        }
    }
    out
}

/// How many bytes of the heads of `module _` blocks [`declared_signatures`] puts behind a declaration, at most. The outermost head is shown whatever
/// its length.
const HEADS_SHOWN: usize = 4096;

/// What stands for the heads that it leaves out.
const HEADS_LEFT_OUT: &str = "…";

/// The comment spans among a file's trivia, in source order.
pub(crate) fn comments(toks: &Tokens) -> Vec<Span> {
    toks.trivia
        .iter()
        .filter_map(|t| match t {
            Trivium::Comment(c) => Some(*c),
            Trivium::Blank(_) => None,
        })
        .collect()
}

/// The source under `span` on one line: comments (given in source order) left out and each run
/// of whitespace, line breaks included, a single space — a signature written over several lines
/// hovers as one. A quoted text keeps its blanks: it would else be another text. `marks`: [`Tokens::layout_on_one_line`].
pub fn one_line(src: &str, comments: &[Span], marks: &[(u32, &str)], span: Span) -> String {
    // (what a host built stands in no text)
    if !span.holds_in(src) {
        return String::new();
    }
    let mut kept = String::new();
    let mut pos = span.start;
    let first = comments.partition_point(|c| c.start < span.start);
    let comments = comments[first..].iter().take_while(|c| c.end <= span.end);
    let marks = marks.iter().map(|(at, mark)| (*at, *at, *mark));
    let mut cuts: Vec<_> = marks
        .chain(comments.map(|c| (c.start, c.end, " ")))
        .collect();
    cuts.sort_by_key(|cut| cut.0);
    for (from, to, put) in cuts {
        kept.push_str(&src[pos as usize..from as usize]);
        kept.push_str(put);
        pos = to;
    }
    kept.push_str(&src[pos as usize..span.end as usize]);
    let (kept, mut line, mut at) = (kept.trim(), String::new(), 0);
    while let Some(c) = kept[at..].chars().next() {
        // (what is a quoted text goes by the lexer's own rule)
        let quoted = (c == '"').then(|| antt_text::quoted::extent(&kept[at..]));
        let byte = || Some(crate::token::byte_at(kept, at)?.0 - at);
        if let Some(len) = byte().or(quoted.flatten()) {
            line.push_str(&kept[at..at + len]);
            at += len;
            continue;
        }
        at += c.len_utf8();
        match c.is_whitespace() {
            true if line.ends_with(' ') => {}
            true => line.push(' '),
            false => line.push(c),
        }
    }
    line
}

use antt_terms::Globals;
use antt_terms::globals::TaskCost;
use antt_terms::store::Tables;

use crate::elab::OfTheHeader;
use crate::elab::error::{CutShort, ElabError, ElabErrorKind, Limit};
use crate::elab::{Filled, Gather, Global, Goal, Info, KernelRef, Table, Took};
use crate::report::CaughtDuring::{
    self, AHolesNormalForm, ASidesNormalForm, ItsOwnRun, Recording, ShowingAComparison,
};
use crate::report::{Note, NoteKind};

/// The built-in prelude's declarations as the kernel knows them (spec §1.4): elaborated before
/// every file from `prelude/Prim.antt`, visible unqualified (shadowable) and as `Prim.…` in the
/// kernel. The compiler of matches builds its index equations from these (matches §7, §6.7).
#[derive(Clone, Copy, Debug)]
pub struct Prim {
    pub id: antt_terms::syntax::SortRef,
    pub refl: antt_terms::syntax::ConRef,
    pub j: antt_terms::syntax::DefId,
    pub j_sym: antt_terms::syntax::DefId,
    pub tr: antt_terms::syntax::DefId,
    /// `coe` under a name, which `rw` and `simp` write
    pub coerced: antt_terms::syntax::DefId,
    /// `Unit {ℓ}`, the record with no fields (its element is `record {}`; `Prim.tt` names it)
    pub unit: antt_terms::syntax::RecordId,
    pub dec: antt_terms::syntax::SortRef,
}

/// The prelude's source, and the file id its sites carry (no file on disk).
pub const PRIM_SRC: &str = include_str!("../prelude/Prim.antt");
pub const PRIM_FILE: FileId = FileId(u32::MAX);
/// The built-in prelude's module name: open in every file, importable as itself, never a library's.
pub const PRIM_MODULE_NAME: &str = "Prim";
/// the kernel-side prefix of every prelude name
pub(crate) const PRIM_PREFIX: &str = "Prim.";
/// [`antt_text::show::ROOT_WORD`]: `package.lib.M.x` reads `lib` among the libraries alone, whatever the file binds.
/// It is a reserved word like any other: a thing so named is written `«package»`.
pub const ROOT_WORD: &str = antt_text::show::ROOT_WORD;

/// The built-in module `Prim.Axiom` (prelude/Axiom.antt; docs/elaborator/s1 §1.4): the classical
/// principles, their statements and the axioms `lem` and `ac`. Elaborated right after the prelude
/// into every session, under the kernel prefix `Prim.Axiom.`, but NOT open: a file writes
/// `use Prim.Axiom.{lem}`. No file on disk, like `Prim`.
pub const AXIOM_SRC: &str = include_str!("../prelude/Axiom.antt");
pub const AXIOM_MODULE_NAME: &str = "Prim.Axiom";
const AXIOM_PREFIX: &str = "Prim.Axiom.";
const AXIOM_FILE: FileId = FileId(u32::MAX - 3);
/// The axioms of [`AXIOM_MODULE_NAME`], by their whole names. The kernel of every session of this crate holds them with no body, and no module's report has a
/// row for them: [`axioms_rested_on`] names them where something rests on them.
pub const BUILT_IN_AXIOMS: [&str; 2] = ["Prim.Axiom.lem", "Prim.Axiom.ac"];

/// The prefix of every native extension's module name (`Prim.Native.Nat`;
/// `antt_terms::native::NativeExtension::module`). Such a module's text ships with its extension.
/// It is elaborated after `Prim.Axiom` into a session that enables the extension. A file names it by a
/// `use` line or by its path.
pub const NATIVE_MODULE_PREFIX: &str = "Prim.Native.";

/// What [`walk_antt`] will not pass over, each with the directory it stands in.
#[derive(Default)]
struct Refused {
    /// names that cannot be read by eye
    unreadable: Vec<(std::path::PathBuf, String)>,
    /// links that lead to no file, and what is named `X.antt` and is no file
    no_files: Vec<(std::path::PathBuf, String)>,
}

/// Why the declarations of a module, or of several together, are not all admitted.
#[derive(Clone, Copy, Default)]
struct Unadmitted {
    /// some declaration has an error, hole or undetermined implicit that may be the user's
    user: bool,
    /// some declaration was rejected by a bug in antt ([`DeclReport::antt_bug`]), or one stopped a file or module
    antt: bool,
    /// some declaration could not be checked because the run had too little memory, or stack; or because a task may
    /// hold no more, or take no more steps
    memory: bool,
    stack: bool,
    memory_limit: bool,
    step_limit: bool,
    no_body: bool,
    /// the file is no module of a library, and was not checked
    no_module: bool,
}

#[cfg(test)]
thread_local! {
    static PLANTED: std::cell::RefCell<Option<Fault>> = const { std::cell::RefCell::new(None) };
    /// [`FaultAt::Once`] has fired
    static FIRED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Of an import whose check had stopped: by what, and where it began ([`WhyNot::Stopped`]).
struct StoppedBelow {
    by: crate::message::StoppedBy,
    bottom: std::sync::Arc<crate::message::Bottom>,
}

#[cfg(test)]
thread_local! {
    /// Test hook: the module of this name counts as one whose header, read by itself, is not that of its parsed text. That is a
    /// bug in antt which stops the module.
    pub(crate) static HEADER_TAKEN_FOR_ANOTHER: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// Test hook: a module whose own mark holds stands, whatever has become of what it reaches.
    pub(crate) static EVERY_LINE_HOLDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Test hook: the unfolding help takes no whole path for a name ([`DepGraph::whole_path_for_a_line`]), and spells out `use` lines as it once did.
    /// It still does so for a plug-in's module and for a module of another library that passes a definition on. The older tests of those lines are
    /// written over one plain library, and run under this hook.
    pub(crate) static THE_HELP_TAKES_NO_WHOLE_PATH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Test hook: `on` of each [`WhyNot::Cycle`] that a mention in a term has closed on this thread ([`DepGraph::take_in_order`]). Such a reason is told in words alone so far, so no
    /// message shows it.
    pub(crate) static CYCLES_THAT_MENTIONS_CLOSE: std::cell::RefCell<Vec<Vec<String>>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Test hook: how often the checking loop has gone through all that is left of the graph because an edge came or went.
    pub(crate) static ALL_WAS_GONE_THROUGH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Test hook: a planted fault in the writer's caller. A checked file's axioms line is made empty, whatever the module declares.
    pub(crate) static THE_AXIOMS_LINE_IS_DROPPED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Why a module stopped, or was not stopped and yet gets no checked file, where that says nothing against its text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum NotTheTexts {
    /// a limit was met ([`ElabError::at_a_limit`])
    Limit(Limit),
    /// antt met a bug of its own ([`ElabError::blames_antt`])
    Antt,
}

/// The tables a session holds once the prelude and an entry's imports are admitted, which the
/// entry's own `Elaborating` takes over ([`Elaborating::for_entry`]).
struct EntryTables {
    globals: Globals,
    table: Table,
    prim: Prim,
    signatures: Map<Site, String>,
}

/// What [`elaborate_graph`] hands back: the session with every module of the graph in it, one
/// report per module in elaboration order, each module's export set (or why it has none) by graph
/// index, and what hover shows of the modules' names, marked with the module's name: the written signatures of the modules that were
/// elaborated, and every module's tactics.
struct Elaborated {
    globals: Globals,
    table: Table,
    modules: Vec<ModuleReport>,
    done: Vec<Option<crate::scope::Loaded>>,
    signatures: Map<Site, String>,
    /// Under `record_info`: the modules that were loaded from the cache and have a text, by graph index. Such a module's text has not
    /// been parsed, so its signatures are not among `signatures`. Whoever wants them has it parsed ([`signatures_led_into`]).
    loaded_texts: Vec<usize>,
    /// why some module's RECORD PACK could not be put in the cache directory although its check
    /// made (or dropped) records: the first such failure (the directory and the operating
    /// system's error); a module's artifact failing likewise is its report's origin
    packs_unwritten: Option<String>,
    /// `Some` if a module that was left unopened could not be loaded when it was wanted ([`open_unopened`]): the loop
    /// ended there, and the caller starts over ([`check_modules_on`]). The module's name, and why
    start_over: Option<(String, crate::artifact::Refused)>,
    /// why the check cannot be made again: a file that this attempt wrote could not be removed
    left_behind: Option<String>,
    /// [`FirstAttempt::came_upon`]
    came_upon: Option<String>,
    /// the dotted names that were read as paths in the entry file's text when it was read with nothing elaborated, by which its edges stand
    /// ([`EntryText`]); `None`: there is no such text, or that reading was cut short
    entry_paths: Option<Vec<crate::scope::PathRead>>,
    /// the limit that cut that reading short, if one did ([`ByNamesAlone::cut_short`])
    entry_limit: Option<ElabError>,
    /// [`ByNamesAlone::unused`] of that reading
    entry_unused: Vec<Span>,
}

/// The entry file's text, for [`elaborate_graph`]. What it names by a path is known once it is read, which takes the tables of the modules on its
/// `use` lines. So the checking loop reads it with nothing elaborated when it has come to the end of the order, fetches what the paths lead
/// to, and goes on if modules have entered.
#[derive(Clone, Copy)]
struct EntryText<'s> {
    src: &'s str,
    module: &'s str,
    header: &'s tree::Header,
}

/// What the checking loop knows of the modules that it has come to, for whoever judges or writes a cached file.
struct SoFar<'a> {
    graph: &'a DepGraph,
    done: &'a [Option<crate::scope::Loaded>],
    /// per module, the content hash of the file that this run wrote or found valid
    content: &'a [Option<String>],
    cells: &'a [ViewHashes],
    table: &'a Table,
    globals: &'a Globals,
}

/// For each module of the graph the number that its definitions carry in the kernel, each before its own place in the module
/// (`antt_terms::globals::Def::unfold_rank`; [`numbered`]): where conversion meets two different definitions, it unfolds first the one whose module has the
/// greater number. The number is a function of the import graph beneath the module,
/// whatever else the session holds and in whatever order that came in: the module's layer (6 bits), its height over the modules that it imports (12), and
/// bits of a hash of its name, which tell two modules of one height apart. The layer is its library's over the
/// libraries that it depends on, and at least that of every module that it imports (under a resolver that goes by no project
/// there are no libraries). "Imports" leaves out a module that only `use` lines which nothing uses name ([`DepGraph::imports_used`]). So a module
/// stands above all whose items its own can mention ([`DepGraph::no_two_tie`]), and a file checked alone and its directory take the same steps.
///
/// A module's number is worked out when the checking loop comes to it ([`UnfoldRanks::come_to`]), and not for the whole graph beforehand:
/// only then is it known which modules its text names by a path ([`DepGraph::go_by_the_paths_read`]).
#[derive(Default)]
struct UnfoldRanks {
    /// by library of the project: its layer
    layers: Vec<u64>,
    /// (by name, the first of a name, as [`crate::project::Project::library`] finds it, which walks them all: too slow for each module)
    library_named: crate::hash::TextMap<String, usize>,
    /// the session's own library
    root: Option<usize>,
    /// by module, once the loop has come to it; a height of 0 says that it has not
    layer: Vec<u64>,
    height: Vec<u64>,
    rank: Vec<u64>,
}

/// Whose a row or a kernel item is ([`DepGraph::owners`]): a module's, by its number; the build's own (the prelude,
/// `Prim.Axiom`, the derivation library, a native extension's module); or nobody's, as an entry file's is.
#[derive(Clone, Copy)]
enum Whose {
    Module(usize),
    TheBuilds,
    Nobodys,
}

/// By which road a session goes: who elaborates the imports ([`elaborate_graph`]), whether the
/// entry file gathers, and whether modules are printed.
#[derive(Clone, Copy)]
enum Road<'c> {
    /// a plain check
    Alone,
    /// as `Alone`, for [`try_check_path_gathering`]: the entry file gathers what its [`Gather`] names, and the imports' record
    /// packs are left alone, as an editor's session leaves them
    Gathering(Gather),
    /// As `Alone`, for the text that [`try_check_path`] or [`try_check_with`] is given: the module of this name is made from its text, and its checked file is left as it is. So is the record of what was judged, whose lines
    /// serve the checks of folders.
    Named(&'c str, &'c OfTheNamed),
    /// As `Alone`, for [`print_modules`]. Each of `modules` that a plug-in fills is filled, with a printer, also where its checked file
    /// holds; that file is left as it is; and its print is left in `prints`, with its name.
    Printing {
        modules: &'c [String],
        prints: &'c PrintsSoFar,
        /// whether `prints` keeps no places or types ([`print_texts`])
        texts_alone: bool,
    },
}

/// What a check on [`Road::Named`] tells beside its reports.
#[derive(Default)]
struct OfTheNamed {
    /// whether imports go round in a cycle
    a_cycle: std::cell::Cell<bool>,
    /// under [`CheckOptions::record_info`], once its text has been walked
    for_the_editor: std::cell::RefCell<Option<ForTheEditor>>,
    /// what its text gathers, as on [`Road::Gathering`]
    gather: std::cell::Cell<Gather>,
    /// what is to be printed after the check, of what is listed
    wanted: Option<Wanted>,
    /// whether the editor keeps the session
    kept: std::cell::Cell<bool>,
    /// the text
    text: std::cell::RefCell<std::sync::Arc<str>>,
    /// for whoever may ask about more texts of the module
    more: Option<held::More>,
    /// then, once its text has been walked: its home, and what its last `ruleset` lists
    listed: std::cell::RefCell<Option<(Home, LastListed, SealedAs)>>,
}

/// What the last `ruleset` of a text lists, if that is one name.
type LastListed = Option<(Span, crate::ast::Head)>;

impl OfTheNamed {
    /// The home of the text, if something is to be printed for it after the check.
    fn home(&self) -> Option<Home> {
        let mut seen = self.for_the_editor.borrow_mut();
        let mut listed = self.listed.borrow_mut();
        let home = seen.as_mut().map(|it| &mut it.home);
        home.or(listed.as_mut().map(|it| &mut it.0))
            .map(std::mem::take)
    }

    fn has_handed_over(&self) -> bool {
        (self.more.as_ref()).is_some_and(held::More::has_handed_over)
    }

    /// Notes a cycle of `graph`, and says whether one has been noted. It stays noted where its edge is dropped later.
    fn notes_a_cycle(&self, graph: &DepGraph) -> bool {
        self.a_cycle
            .set(self.a_cycle.get() || graph.has_met_a_cycle());
        self.a_cycle.get()
    }
}

/// What fills the fields of these names of [`Checked`], and of its table.
#[derive(Default)]
struct ForTheEditor {
    home: Home,
    toks: Tokens,
    cst: Cst,
    info: Vec<Info>,
    filled: Vec<crate::elab::Filled>,
    resolutions: Vec<Resolution>,
    globs: Vec<crate::scope::GlobRead>,
    names_of_the_header: Vec<crate::scope::Brought>,
    signatures: Map<Site, String>,
    headers: Vec<tree::HeaderRead>,
}

/// What the checked file of a module that was not admitted whole says of the declarations that were not.
struct InPart {
    /// those that were plainly skipped ([`crate::incr::reuse::is_plainly_skipped`]): their reports are kept, and a later run says them again
    skipped: Vec<DeclReport>,
    /// the others, by their declared names: every run checks them anew
    refused: Vec<String>,
}

#[cfg(test)]
thread_local! {
    /// The modules of which this thread has compared the scope check that elaborates nothing with the real one ([`elaborate_graph`]).
    pub(crate) static COMPARED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What a scope check of one text is given, whoever admits its groups ([`with_what_it_is_given`]).
struct Given<'s> {
    /// the module that the text is
    module: &'s str,
    /// [`crate::plugin::Supplied::keeps_its_imports`]
    keeps_its_imports: bool,
    header: &'s tree::Header,
    /// [`DepGraph::begun_with`]'s marks, with the built-in modules that the text names by a path
    begins: &'s [(Link, bool)],
    /// [`tree::Tree::heads`]
    heads: std::sync::Arc<tree::Heads>,
    /// [`DepGraph::mentioned_by`]
    mentioned: Vec<String>,
    /// [`tree::Tree::mod_lines`]
    mod_lines: std::sync::Arc<tree::ModLines>,
    /// [`DepGraph::available`]
    available: std::sync::Arc<crate::scope::LoadedModules>,
    /// which module each file is
    homes: std::sync::Arc<Map<FileId, String>>,
    prim_exports: &'s std::sync::Arc<crate::scope::ModuleExports>,
}

/// Where the names of a text lead ([`read_by_names_alone`]).
struct ByNamesAlone {
    /// the modules that a name led into ([`crate::scope::Led::ByName`]), in the order of their names
    led_into: Vec<String>,
    /// [`Scoper::sought`]
    asked_for: Vec<String>,
    /// [`Scoper::paths`], each spelling once
    paths: Vec<crate::scope::PathRead>,
    /// every declaration was read, and nothing in one was refused, as far as it was not `passed_over`
    whole: bool,
    /// [`Scoper::has_passed_over`]
    passed_over: bool,
    /// [`Scoper::unused_leaves`], if `whole`. Else none: behind a refusal names go unread
    unused: Vec<Span>,
    /// The reading stopped before the end of the text, or met a limit in a declaration: the check that elaborates may read more than it has, so
    /// nothing goes by its list. With the limit's refusal, if it was a limit: this reading's frames are deeper than the check's. Or the text has been read too often
    /// ([`readings_do_not_settle`]), with that refusal.
    cut_short: Option<Option<ElabError>>,
    /// [`Scoper::missed`]: if any, the text is to be read again
    missed: Vec<crate::scope::Missed>,
}

/// The modules on the way from a root of the graph to the module that is being visited, in order, and each one's place by
/// its name: so a cycle is seen without a walk of the way at every visit. No name stands on it twice.
#[derive(Default)]
struct Way {
    names: Vec<String>,
    places: crate::hash::TextMap<String, usize>,
}

/// The modules a file reaches through its `import`s, each read once and parsed only when it is elaborated (or the library has a sub-module of it), with the edges
/// between them resolved (or not, with the reason), and a dependencies-first order.
struct DepGraph {
    /// whether the run is under `--allow-holes`: no other goes into a cached file that states holes
    allow_holes: bool,
    /// the name of [`CheckOptions::kernel`]
    kernel: Option<&'static str>,
    /// [`files::added_natives`]
    added_natives: String,
    /// the loading thread's: [`DepGraph::visit`] goes as deep as imports chain
    budget: antt_terms::StackBudget,
    mods: Vec<DepModule>,
    /// the first segments of the modules' names, numbered ([`DepGraph::come_to`])
    heads: std::sync::Arc<crate::elab::reached::Heads>,
    /// how many modules the graph had when they were numbered
    heads_of: usize,
    /// name → node, for every module loaded; in the order of the names, in which the modules under one
    /// name stand together ([`DepGraph::under`])
    index: ByName,
    stated: graph::OfStatedImports,
    /// the `mod` lines read so far ([`tree`])
    tree: tree::Tree,
    /// per module, its table as a module sees it that is neither that one nor below it, once somebody asked
    /// ([`DepGraph::view`])
    outside: std::cell::RefCell<Map<usize, std::sync::Arc<crate::scope::ModuleExports>>>,
    /// of each module that the loop is done with, and that has a table or was left unopened: what the display may ask of it
    /// ([`DepGraph::keep_a_node`])
    nodes: std::sync::Arc<crate::elab::around::Nodes>,
    /// what the libraries pass on, for the display
    passes: std::sync::Arc<crate::passes::Tables>,
    /// the modules that the paths of the file's own `use` lines begin with, as written, the built-in ones too
    /// ([`DepGraph::begun_with`]); empty for an entry whose import lines are given as data
    entry_begins: Vec<(Link, bool)>,
    /// how many of them, from the first, the entry's `use` lines gave. The rest are what the paths of its text lead to ([`DepGraph::go_by_the_entrys_paths`])
    entry_begins_by_lines: usize,
    /// the file's own imports: name, where written, and what they resolved to
    entry_edges: Vec<Edge>,
    /// how many of those, from the first, its `use` lines wrote ([`DepModule::written`])
    entry_written: usize,
    /// [`crate::by_need::Loader::looks_up_late`], where modules are opened late
    looks_up_late: bool,
    /// [`crate::by_need::Loader::sets_wait`], likewise
    sets_wait: bool,
    /// modules that roots outside the graph reach, and that cannot be had: the check is to start over
    lost_beneath: Vec<String>,
    /// the modules that the edges for paths which were dropped led to ([`DepGraph::go_by_the_paths_read`]), or which failed as a cycle. The loop wakes by it what waits for an import, so whoever removes an edge adds its module here
    dropped: Vec<usize>,
    /// mentions that were edges have been settled anew, so what has not had its turn may stand in another order ([`DepGraph::settle_the_mentions`])
    settled_anew: bool,
    /// the mentions that are not yet edges ([`DepGraph::settle_the_mentions`])
    mentions: Vec<Mention<()>>,
    /// the entry file's module, if the graph has an entry ([`DepGraph::add_edges`])
    entry: Option<String>,
    /// whether an import of the entry, directly or through other modules, reached the entry's own
    /// name and was refused there as a cycle. Set only by [`DepGraph::add_imports`], which clears it
    /// first: read it only right after that call
    back_to_entry: bool,
    /// every loaded module once, dependencies before dependents (post-order)
    order: Vec<usize>,
    /// each module's place in `order`
    place: Vec<usize>,
    /// how many modules and how many `dropped` there were when `order` was last what [`DepGraph::put_in_order`] makes of it
    in_order: (usize, usize),
    /// the modules that came with a marker which retires a file ([`DepGraph::take_lower_files_from_below`])
    with_markers: Vec<usize>,
    /// the modules whose files a lower step wrote, and this check over parts could not read
    lost_files: Vec<usize>,
    /// [`elaborate_graph`]'s progress, kept with the graph so that a second call can go on
    /// over the modules that are admitted: per module
    /// its export set once elaborated or loaded (or why it has none), the hashes its importers'
    /// artifacts record for it, and how much of `order` has been admitted
    done: Vec<Option<crate::scope::Loaded>>,
    /// per module, its CONTENT hash ([`crate::artifact::content_hash`]: of what its readers can see of it)
    /// once loaded or written — what the `--@ import` and `--@ saw` lines of the modules that look at it
    /// record and are validated against (named `artifact_hash` from the formats before 12, when it was the
    /// file's digest)
    artifact_hash: Vec<Option<String>>,
    /// the numbers that the checking loop gave the modules' definitions ([`UnfoldRanks`]), once it has begun: each from the turn of its module
    /// on, and 0 until then
    ranks: Option<Vec<u64>>,
    /// whether a module could come as a part ([`crate::carried`], "which check that is"), or the check carries: settled before the first module is visited
    /// ([`DepGraph::lies_over`])
    over_parts: bool,
    /// whether a module whose cached file holds with nothing asked of the session may be left UNOPENED: nobody will ask the
    /// session about it after the loop ([`check_modules`] and its kin, which report and are done)
    leave_unopened: bool,
    /// the module whose checked file the visit does not take ([`Road::Named`])
    named: Option<String>,
    /// [`CheckOptions::session_wanted`] as the caller gave it: an attempt after the first sets the option for itself
    session_wanted: bool,
    /// whether one earlier run has compared the lists of all the parts and hashed files that are in the graph or stand ([`DepGraph::bring_the_lists_together`])
    lists_were_held: bool,
    /// the modules that have had their turns and reach a part
    over_a_part: std::cell::RefCell<Set<usize>>,
    /// whether the run takes files from the modules' second places, and puts its own there ([`Cache::second_place_of`]): it is not under `--allow-holes`, and carries nothing
    has_second_places: bool,
    /// [`GivenUp`]
    passed_over: Vec<(String, crate::artifact::Refused)>,
    /// whether the caller makes the lines of the record of what was judged when the loop is over ([`standing::Front::close`])
    goes_by_the_record: bool,
    /// the directories below that are no step's output
    plain_below: Vec<std::path::PathBuf>,
    /// the roots of the libraries that are not at hand ([`crate::plugin::Plugin::at_hand`])
    not_at_hand: Vec<String>,
    /// what the record says, until the loop is over; and whether modules are opened late, without which none is left unread
    front: Option<(standing::Front, bool)>,
    /// [`standing::Front::rests_as_said`]
    rests_as_said: crate::hash::TextMap<String, String>,
    /// the roots that were to enter late and could not be loaded, each with why
    refused_late: Vec<(String, WhyNot)>,
    /// [`DepGraph::take_what_is_shown`]
    shown_above: Result<std::collections::BTreeMap<usize, crate::carried::Shows>, String>,
    /// each lower module that [`DepGraph::take_what_is_shown`] met, with the modules that are shown through it; under the empty name, those that must be shown
    shown_through: std::collections::BTreeMap<String, Vec<String>>,
    /// the names of the modules that the check was asked for: whole, or as written where a root names nothing
    asked_for: crate::hash::TextSet<String>,
    /// the modules that the loop has come to and left unopened, in the order in which it came to them
    unopened: Vec<usize>,
    /// by module: whether [`DepGraph::to_open_for`] has met it
    met_for_opening: std::cell::RefCell<Vec<bool>>,
    /// shared with whoever opens modules late
    views: crate::by_need::SharedViews,
    /// by unopened module: at most two places that wait for its table (the whole view, the outside view), each with one importer that has that view
    sets_to_come: std::cell::RefCell<Map<usize, Vec<Waits>>>,
    /// for [`DepGraph::supplied`]
    reach_pieces: std::cell::RefCell<crate::scope::ReachPieces>,
    /// per module, once written, left unopened (but see `lists_gone`) or asked for: its content hash, and what it shows its readers under that hash
    /// ([`SoFar::shows`]); `None` if its file's list cannot be read
    #[allow(clippy::type_complexity)]
    shown: std::cell::RefCell<Map<usize, (String, Option<std::sync::Arc<crate::artifact::Shown>>)>>,
    /// [`DepGraph::let_go_of_the_list`]
    lists_gone: std::cell::RefCell<ListsGone>,
    /// the one link to each module that is imported by its whole name ([`DepGraph::link_to`])
    links: crate::hash::TextMap<String, Link>,
    /// by [`standing::Unread::source`], and by the number of a name in that record: the module, once it is in the graph, and the link to it ([`DepGraph::enters_unread`])
    by_number: Vec<Vec<Option<(usize, Link)>>>,
    /// [`crate::artifact::seal_of`] each checked file that this run wrote
    heads_written: std::cell::RefCell<Map<usize, Vec<u8>>>,
    /// Those files' whole heads, for a check that carries: it may share its cache directory with checks that write other files there.
    heads_for_an_interface: std::cell::RefCell<Map<usize, Vec<u8>>>,
    /// for the record of what was judged: the checksum of each file of the cache's own directory that this run wrote or took ([`crate::judged::Line::sum`])
    sums: std::cell::RefCell<Map<usize, String>>,
    /// the modules that stopped as they were read, before anything of them came in, each with the other modules that its check looked at, if all are known
    stopped_by_its_text: Map<usize, Vec<usize>>,
    /// per module, the hashes of its table's two views ([`SoFar::table_hash`]) once admitted and asked for —
    /// what its importers' `--@ import` lines record, each that of the view it went through
    export_hash: Vec<[Option<String>; 2]>,
    /// the modules whose artifact a run over this graph left unused only for its own options' sake,
    /// or for what else the graph holds ([`walks::Turn::for_other_limits`]), and those that it printed and has no file of. Where the
    /// run has no file of one, an importer's artifact is unusable, or cannot be written, for no fault of its own. It is left too, and joins them
    left_for_other_limits: crate::hash::Set<usize>,
    /// The two that follow are the loop's too, as far as it has come. What rests on which holes.
    rests_on_holes: RestsOn,
    /// in a run that allows holes: the modules that have a declaration which stands in by its signature, and those that reach one
    reach_a_hole: crate::hash::Set<usize>,
    /// of those: [`MayRest`]
    may_rest_on_a_hole: std::collections::BTreeMap<usize, MayRest>,
    told: Told,
    /// the way in for what the loop has left out of the kernel, where it loads by need (`crate::by_need`)
    loader: Option<crate::by_need::Loader>,
    admitted_upto: usize,
    /// the place of the module that is visited next, if it has one ([`DepGraph::takes_another_text`])
    again: Option<usize>,
    /// the mentions that would close a cycle, and those that came with them, until nothing else can be done ([`DepGraph::cut_the_cycles`])
    parked: Vec<Mention<usize>>,
    /// the module whose text has just been read, while the mentions that it led to are settled: they are parked if one would close a cycle
    asker: Option<usize>,
    /// [`DepGraph::is_laid_out`]; `None` while it is being laid out
    laid_out_from: Option<usize>,
    order_made_anew: bool,
    /// a mention has led to a module that has not had its turn
    some_waited: bool,
    /// by module: the bytes of its file, from its turn until it is opened ([`DepGraph::keep_whole`])
    kept_whole: std::cell::RefCell<Map<usize, Vec<u8>>>,
    /// what is fetched for the visits, from [`DepGraph::load_roots`] to the end of the loop, in a check on several threads
    for_visits: Option<fetched::ForVisits>,
    /// the threads for that, until the loop takes them
    workers: Option<walks::Employed>,
    /// what is fetched for the turns, while the loop runs
    for_turns: Option<fetched::ForTurns>,
    /// [`CheckOptions::cache_below`]
    below: Lower,
}

/// The places of the graph's modules: hashed for a look-up, which it derefs to, and in the order of the names.
#[derive(Default)]
struct ByName {
    hashed: crate::hash::TextMap<String, usize>,
    sorted: std::collections::BTreeMap<String, usize>,
}

/// What `ANTT_CACHE_DEBUG`'s lines on a whole check go by (docs/packaging.md): counts that nothing else reads. They are the graph's, so that a copy
/// of the process goes on from them.
#[derive(Default)]
struct Told {
    /// the modules that were loaded whole: how many, their kernel items, and the nodes of the term arena that those took
    whole: std::cell::Cell<(usize, usize, usize)>,
    /// how many MB were resident at the last line on the process's growth
    grown_to: std::cell::Cell<usize>,
}

/// Where the time of the thread that chooses goes, for a line under `ANTT_CACHE_DEBUG`. Nothing else goes by it.
struct TimeSpent {
    since: std::time::Instant,
    on: SpentOn,
    /// by [`SpentOn`]: how long, and how many times begun
    all: [(std::time::Duration, usize); 7],
}

#[derive(Clone, Copy)]
enum SpentOn {
    Choosing,
    Waiting,
    Judging,
    Beginning,
    Closing,
    Lines,
    Filing,
}

/// A [`crate::by_need::Loader`]'s counts.
#[derive(Clone, Copy, Default)]
struct ByNeedTold {
    opened: usize,
    held: usize,
    /// kernel items, and the nodes of the term arena that they took
    entered: (usize, usize),
    /// of those, what came as a module was opened
    at_openings: (usize, usize),
    /// how many bodies were left in their files, and how many came after all
    bodies: (usize, usize),
}

struct DepModule {
    text: ModuleText,
    /// its number among [`DepGraph::nodes`], once it has one
    node: std::cell::Cell<Option<u32>>,
    /// sha256 of `text.src`, computed once when the module is read
    source_hash: String,
    /// the module's lexed and parsed text, held only while the checking loop is at the module: built
    /// when it turns out to need elaborating ([`DepGraph::ensure_parsed`]) and dropped after it.
    /// (Tokens and tree take tens of bytes for each byte of source.)
    parsed: Option<Box<Result<(Tokens, Cst), ElabError>>>,
    /// what the import graph needs of the module's source
    facts: SourceFacts,
    /// the module's artifact file as read while the graph was built, kept for the checking loop;
    /// `None` without a cache, when the file is absent, or when its header does not parse (why,
    /// for `ANTT_CACHE_DEBUG`, in `artifact_unusable`)
    artifact: Option<CachedFile>,
    /// where that file lies, or where it was looked for in vain ([`below::read_first`]); `None` without a cache
    cached_at: Option<ReadFrom>,
    /// where this run has written a file for it
    written_at: std::cell::OnceCell<ReadFrom>,
    /// of a module left unopened: the places of the modules on its file's `saw` lines, once the head has let go of them
    saw: Box<[u32]>,
    /// whether the file that this run takes or writes for it lies at [`Cache::second_place_of`]; settled at its turn
    at_its_second_place: std::cell::Cell<bool>,
    /// whether that file is in part
    filed_in_part: std::cell::Cell<bool>,
    /// [`crate::artifact::MadeUnder::bytes_alone`] of what this run takes or hands on of it
    bytes_alone: std::cell::Cell<bool>,
    /// whether its own check met the byte budget in this run
    met_the_budget: std::cell::Cell<bool>,
    /// of a file that was taken: [`crate::judged::Line::writes_names`]
    writes_names: std::cell::Cell<bool>,
    /// [`DepGraph::note_what_files_it_reaches`]
    over_files: std::cell::Cell<[bool; 2]>,
    /// [`crate::artifact::Stated::intact`]'s verdict on `artifact` — computed once, when the file
    /// is read (`None`: no artifact, or a source-only marker, which has no digest). In a graph that may leave modules
    /// unopened it is `head_intact`'s, and the whole file is held to its digest when it is opened
    artifact_intact: Option<Result<(), String>>,
    artifact_unusable: Option<String>,
    /// The module stands as judged, and its refusals are kept with `artifact`: so that file is judged and taken like one that states none.
    kept: Option<Box<KeptRefusals>>,
    /// whether this run has lexed and parsed the text ([`DepGraph::ensure_parsed`]); `parsed` itself is
    /// dropped once the checking loop is done with the module
    was_parsed: bool,
    /// whether the kernel got an item when the checking loop took the module in
    brought_items: bool,
    /// once the checking loop has come to the module: `Prim`, and the first segments of the names of those modules that it
    /// reaches through its imports, itself left out, and that brought the kernel an item ([`DepGraph::come_to`])
    heads: Option<crate::elab::reached::Numbers>,
    /// set by [`DepGraph::ensure_parsed`]: the header that the graph was built from is not the parsed
    /// text's — the module is reported, not elaborated over a wrong graph. It would be a fault of antt's
    facts_forged: bool,
    /// its own imports, resolved as the file's are; the span is the import's in the module's
    /// source when the list was read from the text, else `Span::default()` — nothing reads it today
    /// (the scope checker locates an import's errors from its own syntax tree)
    edges: Vec<Edge>,
    /// Of a lower step's module, in a check over parts: the modules of other libraries on its file's `saw` lines, and those of the axioms that it rests on. The parts that it imports need not lead there. (After [`DepGraph::the_loop_is_over`]: all its imports.)
    looked_at: Vec<usize>,
    /// once asked: [`below::Stated::is_there`]
    hashes_stated: std::cell::OnceCell<bool>,
    /// what was fetched with `artifact`, from [`DepGraph::read_whole`] until the module's turn is over
    for_its_turn: std::cell::RefCell<Option<Box<fetched::WithTheFile>>>,
    /// of a hashed file that was read and holds: [`below::Stated::sum`], for its line
    list: std::cell::Cell<u128>,
    /// [`below::Stated::natives`]
    natives_beneath: Vec<String>,
    /// how many of `edges`, from the first, its `use` lines wrote. The rest are for the modules that the paths of its text lead to
    /// ([`SourceFacts::paths`], [`DepGraph::settle_the_mentions`]), by name
    written: usize,
    /// Of the modules that its `use` lines name, as written, those that nothing uses: every leaf whose path begins with the module is unused
    /// ([`SourceFacts::unused`]). The edge stays, since the line must still resolve: the module is loaded and has its turn first, and a cycle
    /// through the line is refused. It counts for nothing in the unfolding order ([`DepGraph::imports_used`])
    idle: crate::hash::TextSet<String>,
    /// the checking loop is done with the module, and with all that stands before it in the order
    turn_over: bool,
    /// its edges are not settled anew any more
    is_begun: bool,
    /// the modules to which it got edges while the loop ran, in the order of the readings that found them; also where the edge went again; and before them those of [`DepModule::keeps_its_place`]
    came_late: Vec<usize>,
    /// [`DepGraph::is_laid_out`]
    laid_out_at: u32,
    /// Why the module stopped when the checking loop came to it, if it did and that says nothing against its text
    /// ([`DepGraph::behind`]). Or, of a module that did not stop, why it gets no checked file in this run, on the same condition
    /// ([`NotTheTexts::leaves_no_file`]).
    stopped_for: std::cell::Cell<Option<NotTheTexts>>,

    /// of a module that stands as judged and is not read: then `artifact` is `None`, `facts` has at most a text's header, and `text` has a source only if it is a text's
    unread: Option<Box<standing::Unread>>,
}

/// The built-in prelude, elaborated ([`prelude`]): the session it was checked into (which the
/// file then extends), the elaborator's table, its ids, its names as imports, and its written
/// signatures.
struct Prelude {
    globals: Globals,
    table: Table,
    prim: Prim,
    exports: std::sync::Arc<crate::scope::ModuleExports>,
    /// `Prim.Axiom`'s names ([`AXIOM_SRC`]): importable, not open
    axiom_exports: std::sync::Arc<crate::scope::ModuleExports>,
    /// the native extensions' modules ([`Builtins::natives`])
    native_exports: Vec<NativeModuleEntry>,
    signatures: Map<Site, String>,
}

/// How many instances stand above a place, and the innermost named block around it.
type InstancesSoFar = (usize, Option<crate::scope::ModuleId>);

/// The elaborating admitter: owns the kernel session and the elaborator's global table while a
/// file is checked.
struct Elaborating {
    file: FileId,
    globals: Globals,
    table: Table,
    /// what the group being admitted READS of other declarations (crate::incr), collected from
    /// its scoping, its elaboration tasks and its items' kernel checks; sealed per group into
    /// `group_reads` — what the reuse rule's records are made from, also handed out in `Checked`/`ModuleReport`
    recorder: crate::incr::Recorder,
    /// the groups announced and kept, their names declared, in the order they came
    /// ([`Admit::announce`]): empty between files ([`Elaborating::nothing_kept`])
    kept: std::collections::VecDeque<(Scoped, Declared)>,
    door: refining::Door,
    /// [`Admit::rebinds`] of the group that is offered next; [`Elaborating::begin`] takes it
    next_rebinds: Vec<String>,
    /// [`Admit::binds`] of the group that is offered next
    next_binds: crate::elab::Binds,
    /// the globals and extent that the entry's check found of the group that is offered next; [`Elaborating::begin`] takes it
    next_walked: Option<crate::incr::key::KeyParts>,
    /// [`Admit::patterns_read`] of the group that is offered next; [`Elaborating::begin`] takes it
    next_patterns_read: Vec<crate::scope::PatternRead>,
    /// [`Admit::blocks_bind`] of the group that is offered next
    next_blocks_bind: Vec<String>,
    /// the spellings that an `unfolding` line of the file may write for the abstract definitions of other modules, an item's `as` name
    /// too, in the order told ([`Admit::can_stand_on_a_line`]): what a line that antt advises writes (`session/words/unfolding_help.rs`).
    /// `None`: no header of a text was read, as for a host's groups. (Each with its row, and not with the kernel's id: the header is read before
    /// the items of other modules have entered.)
    sealed_as: SealedAs,
    /// names that a new `use … as` line of the file could take ([`Admit::free_for_a_use_line`]), each with the module that a note of the
    /// unfolding help has given it to: one name for a module in the whole file, so that what two notes spell out can be written together.
    /// A module that the header brings in under a name already stands here with no name: it can have no second one
    free_names: Vec<(String, Option<String>)>,
    /// the table's rows by stable name, for the reuse rule's validity test
    row_index: crate::incr::NameIndex,
    /// per admitted group, in order: its name, KEY (crate::incr::key) and sealed reads
    group_reads: Vec<crate::incr::GroupRecord>,
    /// what the module's scope check, and the plug-in that fills it, looked at in the scope checker's table of globals
    /// ([`Scoper::looked_at`]), in a group or outside one: what the module's checked file holds reads of
    looked_at: crate::scope::LookedAt,
    /// the modules that the reading of the text's names has led into ([`ModuleReport::walked`]), sorted by name
    walked: Vec<crate::scope::Walked>,
    /// [`Scoper::asked_outside`]
    asked_outside: std::collections::BTreeSet<AskedOutside>,
    /// [`ModuleReport::header_warnings`]
    header_warnings: Vec<crate::scope::HeaderWarning>,
    /// [`ModuleReport::tactic_calls`]
    tactic_calls: Option<Vec<TacticCall>>,
    /// the texts `Q.x` that a member covers ([`Scoper::covered_for_good`])
    covered: Vec<String>,
    /// what enters the kernel before the next group, named there or not: what the header brings under the word `Path` ([`Admit::brought`]), its patterns and its instances
    brought_as_path: Vec<GlobalId>,
    /// [`Admit::names_pass`], until [`Admit::brought`] takes it
    names_pass: admit::NamesPass,
    /// what passes to each of the first `instances_brought` entries of `instances`, and the names and sets that bring it
    instances_pass: Vec<(crate::ast::Passes, Vec<(GlobalId, crate::ast::Passes)>)>,
    /// the definitions marked `instance` that are in scope: those that the header brings, by their whole names, then the module's own so far
    instances: Vec<GlobalId>,
    /// those that the scope check has refused: it runs ahead, so each joins `instances` when a group below it is admitted
    unscoped_instances: Vec<GlobalId>,
    /// how many of them the header brings
    instances_brought: usize,
    /// by `module _` block, or for the group in hand: [`Elaborating::instances_written_in`]
    instances_read: Map<Option<crate::scope::ModuleId>, (InstancesSoFar, crate::records::Read)>,
    /// the first segment of each qualifier of the header, with whether a module that this one reaches is named so: what
    /// [`Admit::brought`] asked of the session, which is no group's read either
    qualifiers_like_modules: std::collections::BTreeMap<String, bool>,
    /// If some of what the module read is on no group's record, the first such group's reason, worded
    /// to explain why the module gets no artifact. All causes are bugs in antt
    /// ([`Self::admit_recorded`]): a group admitted with no key, one that read a table row without
    /// recording the read, or one of which a run stopped on a caught panic.
    reads_missing: Option<String>,
    /// the declarations of groups that were plainly skipped and looked at a row that none of their reads holds: the module's checked file lists them as refused ([`InPart`])
    skipped_on_reads_unknown: crate::hash::TextSet<String>,
    /// what the session's OPTIONS fix for every group's key (crate::incr): kernel build,
    /// natives, allow_holes, the resource limits — serialized once by the caller
    /// ([`key_prefix`]); [`Elaborating::key_context`] adds what the Elaborating itself holds
    /// (whether types are recorded, the module)
    key_prefix: Vec<u8>,
    /// this file's RECORD PACK (crate::records; crate::incr::reuse): loaded when the session
    /// records, is not an editor's, keeps records and has a cache; consulted and
    /// extended per group, saved when the file is done — `None` otherwise
    pack: Option<crate::incr::reuse::PackFile>,
    /// how a record's items are encoded (`CheckOptions::item_encoder`)
    encode: crate::artifact::ItemEncoder,
    /// node lists of the file's items: made when a group's record is encoded, reused for the module's file
    lists: antt_text::binary::NodeLists,
    /// of each top-level group of the file that has brought the kernel more than one item: those items, for the directory of the module's checked
    /// file (`crate::by_need`)
    groups: Vec<Vec<antt_terms::globals::ItemRef>>,
    /// in a check that loads cached modules by need: the way in for their kernel items (`crate::by_need`). Lent by the checking loop for
    /// as long as the file is elaborated
    loader: Option<walks::Lent>,
    /// why an item that was needed did not come in, if one did not, and of which module it is: the loop ends, and the check starts over
    not_entered: Option<crate::by_need::NotEntered>,
    /// the tables of the modules that were opened on the way
    opened_late: crate::by_need::OpenedLate,
    /// where that is a group's coming upon an item that had not entered: the kernel's name for the item ([`FirstAttempt::came_upon`])
    came_upon: Option<String>,
    /// how many of the file's records were refused by their read-back (reported up to a few)
    not_read_back: u32,
    /// why the module gets no file, if a limit is the reason: a group felt one that no file states, has no key for want of stack ([`Self::admit_recorded`]), or the look for an `open`'s fields ended at one
    limit_felt: Option<Limit>,
    /// the limit that a group felt among those that a file states, bytes before steps: the module gets a whole file, and none in part
    felt_as_stated: Option<Limit>,
    /// where each open UNIT began, in the table's rows, in the reports and in the kernel's tables
    /// ([`Table::items_so_far`]), the innermost last
    /// ([`Self::begin_unit`]): one for each group that the kernel has open
    units: Vec<(crate::elab::RowMark, usize, usize)>,
    decls: Vec<DeclReport>,
    info: Vec<Info>,
    /// The `open` that was checked last was refused for an error that may be the user's,
    /// until the scope checker asks: [`Admit::refused_the_open`] takes it. For a group that a host hands over nobody
    /// asks.
    open_refused: bool,
    /// The limit that [`Admit::fields_ahead`] met for the group that is being scoped, or admitted ([`Declared::question_met`]): what that left unparsed is refused with it.
    question_met: Option<ElabError>,
    /// [`Admit::fields_of_the_open`], of the group admitted last
    fields_opened: Option<crate::scope::FieldsOpened>,
    /// whether the group in hand was handed over by a front end, and not read from a text
    group_is_built: bool,
    /// record the elaborated type at each name occurrence ([`Checked::info`]): the entry file
    /// only — the only positions the editor shows — under `CheckOptions::record_info`
    note_types: bool,
    /// nobody is shown the module's goals ([`CheckOptions::shows_goals`])
    counts_goals: bool,
    /// [`CheckOptions::no_advice`] holds for this module
    no_advice: bool,
    /// the group in hand is printed while its types are recorded ([`crate::elab::shows::Elab::for_a_print`]): an entry sets it for each group
    for_a_print: bool,
    /// under [`CheckOptions::whole_types`]: its bounds, and the room that is left
    whole_types: Option<crate::elab::HoverRoom>,
    filled: Vec<Filled>,
    /// what to gather: the entry file only ([`EntryFile::gather`])
    gather: Gather,
    /// spans of scope errors already reported through `unscoped`
    reported: Set<Span>,
    /// prepended to every name the KERNEL is given (the prelude's `Prim.`): the scope and
    /// elaborator tables keep the written spelling
    kernel_prefix: String,
    /// what has been worked out for `depends_on_holes` so far
    rests_on: RestsOn,
    /// the prelude's ids, for what is derived per data type (§6.7); `None` while the prelude
    /// itself is elaborated (its own data types get nothing derived)
    prim: Option<Prim>,
    /// what hover shows by declaring site, for an editor's session: the prelude's
    /// ([`declared_signatures`], and the kernel builtins' printed types), to which the entry
    /// file's check adds its imports' and its own
    signatures: Map<Site, String>,
    /// `CheckOptions::allow_holes`: admit a holed definition by its signature alone
    allow_holes: bool,
    /// a test's fault, if any (`check_with_fault`)
    fault: TestFault,
    /// every panic that was caught while this `Elaborating` elaborated, and gone on from, in order
    /// ([`TaskCx::caught`]). Nothing is ever taken off it, not even a trial run's: it answers "did a check of antt's own
    /// fail in this run at all?"
    caught: std::cell::RefCell<Vec<crate::report::Caught>>,
    /// `Some` under [`CheckOptions::for_a_report`], for the checked file: what is known so far of which block parameters the run's definitions use
    block_uses: Option<std::cell::RefCell<crate::elab::modules::BlockUses>>,
    /// while a trial run of the unfolding help is under way (`session/words/unfolding_help.rs`): how many steps each of its elaboration tasks may take
    in_a_trial: Option<u64>,
    /// the most level parameters that a declaration of the group in hand has
    most_levels: usize,
    /// [`crate::scope::Scoped::opened`] of the group that is being admitted
    opened_here: std::sync::Arc<[crate::scope::OpenedHere]>,
    /// where the group at hand stands ([`Self::place_here`]). Set while [`Self::admit_group_here`] runs, as `opened_here` is
    stands_here: crate::elab::Place,
    /// the probe whose contents stand in its place in the run under way ([`Self::judge_the_probes`]), and whether the run is made for notes alone
    judging_a_probe: Option<(Span, bool)>,
    shares: antt_text::door::parts::Shares,
    ahead: ahead::Ahead,
    /// hold each group to the session entry's checks before admitting it (session/entry.rs
    /// `check_group`: two passes over the group's terms, no kernel task), and in whose name a
    /// refusal speaks: set for a checked FILE's own groups, and for those of any module that imports
    /// syntax, parts of which a plug-in built; `None` for the prelude and for other modules
    /// elaborated as imports or by a library check, whose groups are antt's own scope checker's
    /// output by construction
    checks: Option<entry::Maker>,
    /// of a module that its plug-in fills with groups ([`entry::fill`]): which globals its groups may cite
    may_cite: Option<entry::MayCite>,
    /// what holds the parts of its groups that no scope check of antt's made to privacy: set wherever `checks` is, and for a module that its plug-in
    /// fills. `None` for an entry that a host opens, which states no module that it stands in
    privacy: Option<entry::Privacy>,
}

// What goes to a thread that checks a body, or comes back from it.
const _: () = {
    const fn send<T: Send>() {}
    const fn shared<T: Send + Sync>() {}
    send::<Table>();
    send::<Declared>();
    send::<crate::incr::Recorder>();
    send::<FunctionOutcome>();
    shared::<crate::elab::Shared>();
    shared::<crate::elab::hand::Stand>();
    shared::<crate::elab::Place>();
    shared::<Scoped>();
    shared::<Toks<'static>>();
    shared::<GlobalTable>();
    shared::<Keyed>();
    shared::<DeclReport>();
    shared::<Info>();
    shared::<Filled>();
    shared::<crate::incr::GroupRecord>();
    shared::<crate::records::Record>();
    shared::<crate::report::Caught>();
};

impl Elaborating {
    /// As for the prelude.
    fn over(file: FileId, globals: Globals, table: Table) -> Elaborating {
        Elaborating {
            file,
            globals,
            table,
            recorder: crate::incr::Recorder::default(),
            kept: Default::default(),
            door: Default::default(),
            next_rebinds: Vec::new(),
            next_binds: Default::default(),
            next_walked: None,
            next_patterns_read: Vec::new(),
            next_blocks_bind: Vec::new(),
            sealed_as: None,
            free_names: Vec::new(),
            instances: Vec::new(),
            instances_read: Default::default(),
            instances_brought: 0,
            unscoped_instances: Vec::new(),
            row_index: crate::incr::NameIndex::default(),
            group_reads: Vec::new(),
            looked_at: Default::default(),
            asked_outside: Default::default(),
            walked: Vec::new(),
            header_warnings: Vec::new(),
            tactic_calls: None,
            covered: Vec::new(),
            brought_as_path: Vec::new(),
            names_pass: Default::default(),
            instances_pass: Vec::new(),
            qualifiers_like_modules: Default::default(),
            reads_missing: None,
            skipped_on_reads_unknown: Default::default(),
            // (the prelude is fixed per build: its keys matter to nobody)
            key_prefix: Vec::new(),
            units: Vec::new(),
            pack: None,
            encode: crate::artifact::ItemEncoder::default(),
            lists: Default::default(),
            groups: Vec::new(),
            loader: None,
            not_entered: None,
            opened_late: Default::default(),
            came_upon: None,
            not_read_back: 0,
            limit_felt: None,
            felt_as_stated: None,
            decls: Vec::new(),
            info: Vec::new(),
            open_refused: false,
            question_met: None,
            fields_opened: None,
            group_is_built: false,
            note_types: false,
            counts_goals: false,
            no_advice: false,
            for_a_print: false,
            whole_types: None,
            filled: Vec::new(),
            gather: Gather::Nothing,
            reported: Set::default(),
            kernel_prefix: PRIM_PREFIX.to_string(),
            rests_on: RestsOn::default(),
            prim: None,
            signatures: Map::default(),
            // (the prelude has no holes)
            allow_holes: false,
            fault: TestFault::default(),
            caught: Default::default(),
            // (asked of the file that the report is of, and of nothing that it imports)
            block_uses: None,
            in_a_trial: None,
            most_levels: 0,
            opened_here: std::sync::Arc::new([]),
            stands_here: Default::default(),
            judging_a_probe: None,
            shares: Default::default(),
            ahead: Default::default(),
            checks: None,
            may_cite: None,
            privacy: None,
        }
    }
}

type SealedAs = Option<std::sync::Arc<[(String, crate::scope::OnALine)]>>;

/// What is told of a run: its refusal, goals, notes and hovers.
struct Built<T> {
    result: Result<T, ElabError>,
    /// what the run left open (spec §5.7)
    unsolved: Vec<crate::elab::meta::Unsolved>,
    /// metavariables created (holes apart) and solved
    metas: (u32, u32),
    goals: Vec<Goal>,
    /// how each shown goal's normal form is to be computed after the task (`Elab::nf_jobs`,
    /// indexing `goals` as the task left them — before `dedup_goals`)
    nf_jobs: Vec<crate::elab::NfJob>,
    notes: Vec<Note>,
    /// what is to be said of the terms that wait or waited (`Elab::waiting`): those that the report shows become notes
    /// ([`notes_on_what_is_shown`]), and the rest are dropped. Whoever makes a report of this and does not deal them out drops all
    waiting: Vec<crate::report::Waits>,
    info: Vec<Info>,
    filled: Vec<Filled>,
    spans: crate::elab::Spans,
    /// the definitions that were admitted beside the declaration's own
    auxiliary: Vec<AuxReport>,
}

/// What a declaration's task leaves for a refusal at a resource limit, most of it for the message, kept
/// outside the task (whose own state is lost when it unwinds). One per declaration, handed to each run of its task.
#[derive(Clone, Default)]
struct GiveupSink {
    /// in a run that has only a part of the step limit: the limit, and the steps after which it was met
    whole_limit: std::cell::Cell<Option<(u64, u64)>>,
    /// after a limit in the kernel's check: the clause on what it had unfolded
    unfolded: std::cell::RefCell<String>,
    at: std::rc::Rc<std::cell::Cell<Option<Span>>>,
    /// (`Elab::keep_comparison_in`)
    comparison: std::rc::Rc<crate::elab::ComparisonSink>,
    /// what the task was deciding when it stopped (`elab::Deciding`, `Elab::keep_question_in`)
    question: crate::elab::QuestionSink,
    /// the task's steps by phase: for the report, and for the message
    /// ([`crate::matter::at_a_limit::WhereATaskStopped`]'s `phases`)
    phases: std::cell::Cell<crate::elab::PhaseSteps>,
    /// what would fit the blanks that are left open
    /// (`MetaCxt::keep_waiting_in`)
    waited: crate::elab::meta::StillWaiting,
    /// the goals of the holes that the task had met (`Elab::keep_goals_in`; [`GiveupSink::goals_met`])
    goals: crate::elab::GoalSink,
    /// the first thing that the task had asked for and that was not admitted (`Elab::keep_what_was_not_admitted_in`)
    not_admitted: crate::elab::NotAdmittedSink,
}

/// What a refusal at a limit says of the comparison that it stopped in ([`limit_built`]).
#[derive(Default)]
struct Compared {
    /// each way of telling of the two calls that the comparison had gone on to compute, the fullest first, marked `true` where it
    /// is said whatever else the message holds ([`Compared::ways`])
    calls: Vec<(bool, Parts)>,
    /// the two types, and what is said of them. Empty if no comparison is shown
    types: Parts,
}

/// Why a declaration's elaboration task ended with no result.
enum TaskStopped {
    /// the task outgrew one of its resource limits: the limit's sentence as a refusal, and the limit with its figures
    Limit(Refusal, crate::elab::error::LimitMet),
    /// the task unwound for another reason, an internal invariant of antt's: the panic's sentence
    Bug(String),
}

/// What has come of [`long_sides`]' jobs.
#[derive(Default)]
struct LongSides {
    both: Vec<crate::elab::NfSide>,
    /// each that is long is shown computed in its quote's place
    in_place: bool,
    /// those that could not take their quotes' places, and are still to be told in front
    in_front: Vec<(crate::elab::NfSide, crate::matter::ShownTerm)>,
}

#[cfg(test)]
thread_local! {
    /// (test hook) The steps that the computed forms of goals have taken on this thread.
    pub(crate) static COMPUTED_FORMS_TOOK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// (test hook) How many tasks have begun a normal form on this thread.
    pub(crate) static NORMAL_FORMS_BEGUN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// What a declaration group will report besides its steps, gathered as it goes (the `pending`
/// half of its [`Figures`]).
#[derive(Clone, Copy, Debug)]
struct Pending {
    kind: crate::report::DeclKind,
    signature: crate::report::Signature,
    counters: DeclCounters,
}

/// What one declaration group will report besides its goals, errors and notes: its kernel steps
/// and the rest ([`Pending`]: kind, signature state, counters), gathered as the group is
/// elaborated and admitted and read when its reports are built ([`Figures::report`]). One per
/// group, made when its admission starts and carried in its `Elaborated*` value — never session
/// state, so no group's figures can reach another group's report.
#[derive(Clone, Debug, Default)]
struct Figures {
    steps: DeclSteps,
    memory: DeclMemory,
    spent: Option<Box<crate::elab::Spent>>,
    block_use: Option<Box<crate::elab::modules::BlockUse>>,
    pending: Pending,
}

/// What the copy of a normal form tells beside its text ([`TaskCx::normal_forms`]), each with its job's `goal`.
#[derive(Default)]
struct Beside {
    /// [`what_the_calls_wait_for`]
    waits: Vec<(usize, String)>,
    /// of a refusal's side whose normal form is not shown as it is (an eliminator is shown as a call; a stuck eliminator's cases are read back as
    /// they were written): the normal form as it is, printed with no call shown
    plain: Vec<(usize, String)>,
    /// each normal form as it is SHOWN, as a term: the same value, with the own arguments of each stuck eliminator as they were written, by which the
    /// function that it was compiled from is known again
    shown: Vec<(usize, antt_terms::syntax::TmId)>,
    /// the calls that stand for parts of those terms ([`crate::values::calls::WrittenCalls`])
    written: Vec<antt_text::readback::WrittenCall>,
    /// of a refusal's side: the copy itself, of which the side's text was made. A clause that quotes the side whole holds it as a term
    copies: Vec<(usize, antt_text::show::Term)>,
    /// Set by the caller: of each job only the computed form is wanted, and its copy goes into `copies` if it is whole and at most three quarters as long as the type as it is stated;
    /// or, if it is to be told beside a short quote, no longer than [`MOST_TOLD_BESIDE`].
    computed_alone: bool,
    /// Set by the caller, with `computed_alone`: the copy is wanted whatever its length.
    however_long: bool,
    /// Set by the caller: of each job only the normal form is wanted, copied as a hole's is, in `copies`. No text is made of it.
    normal_alone: bool,
    /// Set by the caller: a side that is written in full has no fold ([`CheckOptions::folds`]).
    no_fold: bool,
    /// Set by the caller: the sides are printed further than a message quotes, for the question where they part.
    further: bool,
    /// Of a refusal's side: its term and what computing it gave. A caller that has the sides printed again hands these on.
    known: Vec<(
        usize,
        antt_terms::syntax::TmId,
        Result<Forms, antt_terms::Error>,
    )>,
}

/// A normal form, if there is one; what is shown of it, with the calls that stand for parts of that; and the bodies that count as read.
type Forms = (
    Option<antt_terms::syntax::TmId>,
    antt_terms::syntax::TmId,
    Vec<antt_text::readback::WrittenCall>,
    crate::elab::BodiesRead,
);

/// What the admission of one function declaration leaves in the session besides the kernel's items:
/// written by `Elaborating::commit_function`.
struct FunctionOutcome {
    name: TokIx,
    report: DeclReport,
    info: Vec<Info>,
    filled: Vec<Filled>,
    /// what its row refers to: what the kernel admitted for it
    kernel: KernelRef,
    /// its row's implicit skeleton
    skeleton: Vec<Option<ImplicitBinder>>,
    /// how each implicit of the skeleton is determined
    determined: Vec<Option<crate::elab::determined::How>>,
    /// admitted by its signature under `--allow-holes`: its entry in [`crate::elab::Shared::assumed`]
    assumed: Option<AssumedEntry>,
    /// In-memory C116 Layer 3a choice-sensitivity marks.
    choice: antt_tree::made::ChoiceMarks,
}

/// What a `mutual` function block's task hands over per member: its
/// implicit skeleton and §4.11's verdicts.
struct MemberOut {
    skeleton: Vec<Option<ImplicitBinder>>,
    determined: Vec<Option<crate::elab::determined::How>>,
}

/// The definitions of one `mutual` block, elaborated.
struct ElaboratedFunctionGroup<'g> {
    specs: Vec<MemberSpec<'g>>,
    /// which member the elaboration error arose in, when `built.result` is an error (0 — the
    /// first member — also for an error of the block as a whole; for the error of a hole's broken
    /// normal form, the member the hole lies in); meaningless otherwise
    failed: usize,
    figs: Figures,
    built: Built<Vec<MemberOut>>,
    /// what the kernel has already of each member
    admitted: Vec<KernelRef>,
    /// In-memory C116 Layer 3a choice-sensitivity marks per member.
    choices: Vec<antt_tree::made::ChoiceMarks>,
}

/// Which member of a `mutual` block of functions a thing belongs to.
struct Owners<'g> {
    /// where each member's name stands
    names: Vec<Span>,
    /// each member's arenas: its own, and those of the `where` functions below it
    arenas: Vec<Vec<&'g crate::ast::Ast>>,
    /// for each ticket at which something of the block stands: the first member that has a node there, or its name. Made when first asked for.
    at_tickets: std::cell::OnceCell<Map<Span, usize>>,
}

/// What running an elaboration task needs of the session: fields of [`Elaborating`], described
/// there, borrowed or copied. The methods that run a task are methods of this.
struct TaskCx<'s> {
    globals: &'s Globals,
    table: &'s Table,
    recorder: &'s crate::incr::Recorder,
    kernel_prefix: &'s str,
    note_types: bool,
    counts_goals: bool,
    no_advice: bool,
    whole_types: &'s Option<crate::elab::HoverRoom>,
    #[cfg_attr(not(test), expect(dead_code))]
    fault: &'s TestFault,
    caught: &'s std::cell::RefCell<Vec<crate::report::Caught>>,
    in_a_trial: Option<u64>,
    judging_a_probe: Option<(Span, bool)>,
}

impl Elaborating {
    /// The reading of names has led to `more` too ([`ModuleReport::walked`]). Of a module that is there already the first place stays, unless
    /// it was known by an item alone and a name has now led into it.
    fn led_into(&mut self, more: Vec<crate::scope::Walked>) {
        use crate::scope::Led;
        for walked in more {
            match (self.walked).binary_search_by(|w| w.module.cmp(&walked.module)) {
                Err(place) => self.walked.insert(place, walked),
                Ok(place) if (self.walked[place].by, walked.by) == (Led::ByAnItem, Led::ByName) => {
                    self.walked[place] = walked;
                }
                Ok(_) => {}
            }
        }
    }

    /// The session as an elaboration task sees it.
    fn cx(&self) -> TaskCx<'_> {
        TaskCx {
            globals: &self.globals,
            table: &self.table,
            recorder: &self.recorder,
            kernel_prefix: &self.kernel_prefix,
            note_types: self.note_types,
            counts_goals: self.counts_goals,
            no_advice: self.no_advice,
            whole_types: &self.whole_types,
            fault: &self.fault,
            caught: &self.caught,
            in_a_trial: self.in_a_trial,
            judging_a_probe: self.judging_a_probe,
        }
    }
}

#[cfg(test)]
thread_local! {
    /// For tests: after each group that was kept on this thread, how many were then waiting.
    pub(crate) static KEPT_AT_ONCE: std::cell::RefCell<Vec<usize>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// What is to be told of a record pack's save that failed ([`pack_saved`]).
enum PackLost {
    /// the pack could not be put in the cache directory: the directory and the operating system's error
    Unwritten(String),
    /// the pack's own read-back refused it, which is a fault of antt's own: how the cache's writer and reader disagree
    NotReadBack(String),
}

/// The modules' record packs, saved one at a time on a thread of their own beside the driver
/// (which goes on to the module's artifact and the next module), when the cache was given extra
/// threads ([`Cache::threads`]); on the calling thread otherwise, or when the pack has nothing
/// to write, or when the system refuses the thread. A save reads nothing the driver writes. Its
/// outcome is reported, in the modules' order, when the next pack is handed over or by
/// [`PackSaver::finish`] after the module loop; a drop waits too, so no save outlives the graph's
/// elaboration.
///
/// Under `ANTT_CACHE_DEBUG` the line of a pack saved this way comes later than it did: after its
/// module's artifact line, among the lines of the next module that hands over a pack; and the
/// time it gives is no longer time the driver waited.
struct PackSaver {
    in_flight: Option<(
        String,
        usize,
        std::thread::JoinHandle<std::io::Result<crate::incr::reuse::PackStats>>,
    )>,
    /// the modules whose pack was not read back, each with [`PackLost::NotReadBack`]'s words: for whoever holds the modules' reports, to
    /// take after [`PackSaver::finish`]
    not_read_back: Vec<(String, String)>,
}

/// The names a group has declared and not yet filled, oldest first ([`declare_rows`]).
#[derive(Default)]
struct Declared {
    waiting: std::cell::RefCell<std::collections::VecDeque<(TokIx, crate::elab::Unfilled)>>,
    any: std::cell::Cell<bool>,
    /// [`Admit::rebinds`] of the group
    rebinds: Vec<String>,
    /// [`Admit::binds`] of the group
    binds: crate::elab::Binds,
    /// [`Admit::blocks_bind`] of the group
    blocks_bind: Vec<String>,
    /// [`Admit::patterns_read`] of the group
    patterns_read: Vec<crate::scope::PatternRead>,
    /// it is a function cut off for [`Admit::fields_ahead`], which declares nothing
    ahead: bool,
    /// the limit that [`Admit::fields_ahead`] met for this group
    question_met: Option<ElabError>,
    /// [`Elaborating::next_walked`] of the group
    walked: std::cell::Cell<Option<crate::incr::key::KeyParts>>,
}

/// In a run that allows holes: which kernel items of a module MAY REST ON A HOLE. It is kept for each module that has a hole or reaches one by its imports, for the
/// modules above to ask ([`crate::by_need::Directory::may_rest`]): a cached module none of whose items may rest on a hole is left unopened, and has no row to tell.
#[derive(Default)]
struct MayRest {
    /// its items that are holes, or rest on one, by the names that a directory has for them, each with a sum of those holes' names
    items: std::collections::BTreeMap<String, u128>,
    /// whether the module's line in the record said so ([`MayRest::as_said`]), and with which mark
    said: Option<u128>,
}

/// What a session keeps for [`settle_depends_on_holes`] from one call to the next. It goes with that session's globals and
/// table, from module to module too.
#[derive(Default)]
struct RestsOn {
    known: Known,
    /// how many of the kernel's definitions [`RestsOn::with_no_body`] has looked at
    looked_at: usize,
    /// how many of those have no body
    with_no_body: usize,
    /// a module's prefix, and the names that its reports give each list that holds axioms alone
    named: (String, Map<Vec<u32>, Vec<String>>),
    /// a module's prefix, and names of other modules' items that rest on no hole, and of their sets of such items
    whole: (String, crate::hash::TextSet<std::sync::Arc<str>>),
}

/// What admitting a holed declaration by its signature alone came to.
struct Assumed {
    kref: KernelRef,
    took: Took,
    micros: u64,
}

/// The probes `{! e !}` of a function's declaration, or of a `mutual` block of functions, and what its runs have found out about them
/// (spec §4.7).
struct Probes {
    /// where they stand
    at: Vec<Span>,
    /// those that stand where a type is SYNTHESIZED. There the contents are part of the text, and a bare hole has nothing to go on
    synthesized: Vec<Span>,
}

/// What [`TaskCx::the_one_unlike_pair`] gives: the two halves, and at how many places the two sides have them.
#[derive(Clone)]
struct UnlikePair {
    one: crate::message::Part,
    other: crate::message::Part,
    places: usize,
    /// neither half, as it reads with no call shown, is longer than [`crate::report::UNLIKE_CAP`]
    short: bool,
}

/// A session for a result that holds no declarations (a library or module that stopped before
/// anything was elaborated): the kernel's prelude over the smallest arena a session takes, a few
/// MiB of address space, so that it is almost never refused, even on an error path. `Err` if it is.
/// `stack` is the budget of the check that stopped.
fn placeholder_globals(stack: antt_terms::StackBudget) -> Result<Globals, SessionRefused> {
    let arena = antt_terms::syntax::ArenaCapacity::with_nodes(1 << 16);
    let limits = antt_terms::store::Limits::on(stack).with_arena(arena);
    Globals::try_with_limits(limits).map_err(|why| {
        SessionRefused::Arena(ArenaRefused {
            arena,
            why,
            placeholder: true,
        })
    })
}

/// Why a session could not be opened. Nothing was read, checked or written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SessionRefused {
    /// for want of room
    Arena(ArenaRefused),
    /// The options name directories below the cache that do not lie apart from it ([`Below::dir`]), or an interface cannot be used: the session was called
    /// incorrectly. The words say which.
    NotApart(String),
}

impl std::fmt::Display for SessionRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionRefused::Arena(refused) => refused.fmt(f),
            SessionRefused::NotApart(words) => f.write_str(words),
        }
    }
}

/// [`SessionRefused::Arena`]: the reservation of the session's term arena was refused — an
/// address-space limit such as `ulimit -v`, the system's commit limit, or sizes that do not fit —
/// or the kernel's built-in definitions could not be admitted (no room in the arena, or a stack
/// budget all but spent).
/// Its `Display` is the text, remedies included, that `antt check` and its kin print before
/// exiting 3 (2 for a size that can never fit); see `placeholder`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArenaRefused {
    /// what was asked for
    pub arena: antt_terms::syntax::ArenaCapacity,
    pub why: antt_terms::ReserveError,
    /// the session was the small one of fixed size given to a result that holds no declarations,
    /// which no flag sizes: the text then says so
    pub placeholder: bool,
}

impl std::fmt::Display for ArenaRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use antt_terms::ReserveError;
        use antt_terms::syntax::ArenaCapacity;
        let gib = |b: usize| b as f64 / (1u64 << 30) as f64;
        let total = ArenaCapacity::reserved_bytes(self.arena);
        write!(f, "{}. ", antt_text::arena_refused(self.arena, &self.why))?;
        if self.placeholder {
            return write!(
                f,
                "The check stopped before elaborating anything (a library with no modules, a file \
                 that does not parse), and this is the small fixed-size session antt opens then; \
                 the `antt` command's `--arena-nodes` does not size it. Under a higher address-space limit (ulimit -v) \
                 or memory limit the check would say why it stopped"
            );
        }
        match self.why {
            ReserveError::NoRoom => write!(
                f,
                "Free memory on the machine or raise the process's memory limit. A program that \
                 sizes the arena's tables by hand must give each at least what \
                 `ArenaCapacity::with_nodes(0)` gives, and one that opens a session deep in its own \
                 stack must leave more of its stack free"
            ),
            ReserveError::CommitRefused { .. } => write!(
                f,
                "Free memory on the machine or raise the process's memory limit, or ask for a \
                 smaller arena (the `antt` command's `--arena-nodes N`; the indexes are sized from \
                 it; the default is {})",
                ArenaCapacity::LARGE.nodes
            ),
            ReserveError::TooLarge => write!(
                f,
                "Ask for a smaller arena (the `antt` command's `--arena-nodes N`)"
            ),
            ReserveError::Refused { .. } => write!(
                f,
                "Either raise the process's address-space limit (ulimit -v) above {:.0} GiB \
                 per session open at once (the space \
                 is reserved, not used; where no size is asked for, each arena is a quarter of a \
                 limit below about 77 GiB, so at most three fit), or ask for a smaller arena (the \
                 `antt` command's `--arena-nodes N`; \
                 the largest library session measured, about 25 thousand \
                 kernel items, held 35 million nodes; the default is {})",
                gib(total).ceil() + 1.0,
                ArenaCapacity::LARGE.nodes
            ),
        }
    }
}

impl std::error::Error for SessionRefused {}

impl SessionRefused {
    /// Panic with the text of [`Globals::with_limits`]'s panic: for the front doors that return no
    /// `Result`.
    fn panic(self) -> ! {
        match self {
            SessionRefused::Arena(refused) => panic!("cannot open a session: {}", refused.why),
            SessionRefused::NotApart(words) => panic!("cannot open a session: {words}"),
        }
    }
}

/// How the session under the built-in prelude can fail to come up: its arena refused (the
/// environment's doing, reported as such), or the prelude failing to elaborate (the elaborator's
/// bug, reported as an internal error), or native extensions named by the project file that cannot be had (the
/// project file's fault, in [`natives_of`]'s words).
enum PreludeError {
    Refused(SessionRefused),
    Bug(ElabError),
    Project(ElabError),
}

impl From<SessionRefused> for PreludeError {
    fn from(r: SessionRefused) -> Self {
        PreludeError::Refused(r)
    }
}
