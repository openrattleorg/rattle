// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! `antt info FILE:LINE:COL` and `antt tokens FILE` — the editor's questions asked from the command line
//! (`docs/tooling.md`: "every query it answers … is also a command-line/JSON query, because the
//! agent will mostly use the latter and reviewers the former"). Same front ends, same
//! [`antt_ide::Analysis`]; only the rendering differs: plain text for a terminal, or one JSON
//! object (`antt info --json`; `antt tokens` always). Kinds are named in antt's words (`constructor`,
//! `data-type`), not the editor legend's.

use antt_ide::{Analysis, Cut, DefSite, Diagnostic, FrontEnd, Hover, Severity, Token, TokenKind};
use serde_json::{Value, json};
use std::borrow::Cow;

/// A 1-based (line, column-in-characters) position, as people read it.
pub type Pos = (usize, usize);

/// For a text, the function that gives the [`Pos`] of a byte offset in it: the front end's convention,
/// passed in so that this crate does not restate it. It takes the text first and returns the function
/// from an offset, so that a text's line starts are found once, however many offsets are asked.
pub type LineCol<'a> = &'a dyn for<'t> Fn(&'t str) -> InText<'t>;

/// The [`Pos`] of a byte offset in one text.
pub type InText<'t> = Box<dyn Fn(usize) -> Pos + 't>;

/// For a path, the text that lies there; `None` if there is none, or it cannot be read.
pub type TextAt<'a> = &'a dyn Fn(&str) -> Option<String>;

/// What is at byte `offset` of `text` (the file `path`, analyzed by the first front end that
/// handles it): the token there, the hover, the definition site, and the file's diagnostics.
/// `None` if no front end reads the file.
pub fn info(
    front_ends: &[&dyn FrontEnd],
    path: &str,
    text: &str,
    offset: usize,
    line_col: LineCol<'_>,
) -> Option<Info> {
    let fe = front_ends.iter().find(|f| f.handles(path, text))?;
    let a = fe.analyze(path, text);
    let off = offset as u32;
    let token = (a.tokens().into_iter())
        .find(|t| t.span.start <= off && off < t.span.end.max(t.span.start + 1));
    let (hover, definitions, made_from) = (a.hover(off), a.definition(off), a.made_from(off));
    let (brings, joins) = (a.brings(off), a.joins(off));
    let in_the_hover = (hover.iter())
        .flat_map(|h| h.declared_names.iter().chain(&h.instantiated_names))
        .map(|name| &name.site);
    let brought = (brings.iter().chain(&joins).flatten()).flat_map(|name| &name.sites);
    let sites = (definitions.iter().chain(&made_from)).chain(brought);
    let others = read(
        sites.chain(in_the_hover).filter_map(|d| match d {
            DefSite::OtherFile { path, .. } => Some(path.clone()),
            _ => None,
        }),
        &from_disk,
    );
    let mut files = Files::default();
    let placer = Placer::new(path, text, &others, line_col);
    let place = placer.place(
        off,
        token,
        hover,
        &definitions,
        made_from.as_ref(),
        [brings.as_deref(), joins.as_deref()],
        &mut files,
    );
    Some(Info {
        path: path.to_owned(),
        files: files.listed,
        homes: files.homes,
        place,
        diagnostics: placer.diagnostics(&*a),
        refused: Refusal::of(&*a),
        caught: a.caught(),
    })
}

/// [`info`] for a chosen stretch of `text`, the bytes `from..to`: the type of the term that stands there ([`Analysis::type_of`]), and the
/// file's diagnostics. White space at the stretch's ends does not count. [`Place::term`] says which term the answer is about. Where that is one
/// token, a name for the most part, the answer has the token and its definition sites, as at a position; else it has neither.
pub fn info_of_a_stretch(
    front_ends: &[&dyn FrontEnd],
    path: &str,
    text: &str,
    (from, to): (usize, usize),
    line_col: LineCol<'_>,
) -> Option<Info> {
    let fe = front_ends.iter().find(|f| f.handles(path, text))?;
    let a = fe.analyze(path, text);
    let chosen = text.get(from..to).unwrap_or("");
    let from = from + (chosen.len() - chosen.trim_start().len());
    let chosen = antt_ide::Span::new(from, from + chosen.trim().len());
    let hover = a.type_of(chosen);
    let about = hover.as_ref().map_or(chosen, |h| h.span);
    // (a label written tight, `p.f`, is the token `.f`, and the term is `f`)
    let holds = |t: &Token| t.span.start <= about.start && about.end <= t.span.end;
    let token = (hover.as_ref()).and_then(|_| a.tokens().into_iter().find(holds));
    let definitions = token.map_or_else(Vec::new, |_| a.definition(about.start));
    let in_the_hover = (hover.iter())
        .flat_map(|h| h.declared_names.iter().chain(&h.instantiated_names))
        .map(|name| &name.site);
    let others = read(
        (definitions.iter().chain(in_the_hover)).filter_map(|d| match d {
            DefSite::OtherFile { path, .. } => Some(path.clone()),
            _ => None,
        }),
        &from_disk,
    );
    let mut files = Files::default();
    let placer = Placer::new(path, text, &others, line_col);
    let mut place = placer.place(
        about.start,
        token,
        hover,
        &definitions,
        None,
        [None, None],
        &mut files,
    );
    place.of_a_stretch = true;
    place.term = place.hover.is_some().then(|| {
        let term = text.get(about.start as usize..about.end as usize);
        (
            (placer.here)(about.end as usize),
            term.unwrap_or("").to_owned(),
        )
    });
    Some(Info {
        path: path.to_owned(),
        files: files.listed,
        homes: files.homes,
        place,
        diagnostics: placer.diagnostics(&*a),
        refused: Refusal::of(&*a),
        caught: a.caught(),
    })
}

/// Why an analysis could not begin or go on ([`antt_ide::Analysis::refused`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal {
    pub why: String,
    /// the kind of the diagnostic that says so (`NoModule`, `ResourceLimit`); empty if none does
    pub kind: String,
}

impl Refusal {
    fn of(a: &dyn Analysis) -> Option<Refusal> {
        let why = a.refused()?;
        let said = a.diagnostics().into_iter().find(|d| d.message == why);
        let kind = said.map_or_else(String::new, |d| d.kind);
        Some(Refusal { why, kind })
    }
}

/// [`info`] for a whole file, from one analysis of it, written to `out` as one JSON object: under `tokens`, what
/// stands at the first byte of each of its tokens ([`Analysis::tokens`]: what the editor colors, so no
/// punctuation), in source order, each with the keys of [`Info::json`] other than `version`, `file`, `files`, `files_in`,
/// `diagnostics`, `refused` and `caught`, which stand once. It is written token by token, so that one token's answer is
/// held at a time and not the file's. `None` if no front end reads the file; else, once all is written, why
/// the analysis was refused, as [`Info::refused`].
pub fn write_tokens(
    front_ends: &[&dyn FrontEnd],
    path: &str,
    text: &str,
    line_col: LineCol<'_>,
    out: &mut dyn std::io::Write,
) -> Option<std::io::Result<Option<Refusal>>> {
    let fe = front_ends.iter().find(|f| f.handles(path, text))?;
    let a = fe.analyze(path, text);
    Some(write_tokens_of(&*a, path, text, line_col, out))
}

/// [`write_tokens`] from an analysis that is already made: `a` is a front end's analysis of `text`, the file `path`. For a
/// caller that asks the analysis other things too, and would not make it twice.
pub fn write_tokens_of(
    a: &dyn Analysis,
    path: &str,
    text: &str,
    line_col: LineCol<'_>,
    out: &mut dyn std::io::Write,
) -> std::io::Result<Option<Refusal>> {
    write_tokens_reading(a, path, text, line_col, &from_disk, out)
}

/// [`write_tokens_of`] for a host some of whose texts are no files on disk: `read_by` gives the text at each path under which the
/// analysis places something ([`Analysis::other_files`]), or `None` if there is none, and the disk is not asked. `read_by` is asked once
/// for each path. The text is what a place's line and columns are counted in, so a place under a path with no text has none.
pub fn write_tokens_reading(
    a: &dyn Analysis,
    path: &str,
    text: &str,
    line_col: LineCol<'_>,
    read_by: TextAt<'_>,
    out: &mut dyn std::io::Write,
) -> std::io::Result<Option<Refusal>> {
    let others = read(a.other_files(), read_by);
    let placer = Placer::new(path, text, &others, line_col);
    let mut files = Files::default();
    let mut write = || {
        write!(
            out,
            "{{\"version\":{VERSION},\"file\":{},\"tokens\":[",
            json!(path)
        )?;
        for (k, token) in a.tokens().into_iter().enumerate() {
            if k > 0 {
                out.write_all(b",")?;
            }
            let off = token.span.start;
            (placer.place(
                off,
                Some(token),
                a.hover(off),
                &a.definition(off),
                a.made_from(off).as_ref(),
                [a.brings(off).as_deref(), a.joins(off).as_deref()],
                &mut files,
            ))
            .write_json(out)?;
        }
        write!(
            out,
            "],\"files\":{},\"files_in\":{},\"diagnostics\":{},\"refused\":{},\"caught\":{}}}",
            json!(files.listed),
            keys_sorted(homes_json(&files.homes)),
            keys_sorted(diagnostics_json(&placer.diagnostics(a))),
            json!(a.refused()),
            keys_sorted(caught_json(&a.caught())),
        )
    };
    write().map(|()| Refusal::of(a))
}

/// The text of each of `paths`, as `by` gives it, asked once (`None`: it cannot be read).
fn read(
    paths: impl IntoIterator<Item = String>,
    by: TextAt<'_>,
) -> std::collections::BTreeMap<String, Option<String>> {
    let mut texts = std::collections::BTreeMap::new();
    for path in paths {
        texts.entry(path).or_insert_with_key(|path| by(path));
    }
    texts
}

/// The text of the file at `path`.
fn from_disk(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Says where binding sites stand, in lines and columns.
struct Placer<'t> {
    path: &'t str,
    text: &'t str,
    line_col: LineCol<'t>,
    here: InText<'t>,
    /// by path, for each other file that could be read
    there: std::collections::BTreeMap<&'t str, (&'t str, InText<'t>)>,
    /// by name, for each text compiled into the front end that a site has been in so far
    built_in: std::cell::RefCell<std::collections::BTreeMap<&'static str, InText<'static>>>,
}

impl<'t> Placer<'t> {
    /// For the file `path`, which holds `text`; `others` are the other files in which a site may stand ([`read`]).
    fn new(
        path: &'t str,
        text: &'t str,
        others: &'t std::collections::BTreeMap<String, Option<String>>,
        line_col: LineCol<'t>,
    ) -> Placer<'t> {
        Placer {
            path,
            text,
            line_col,
            here: line_col(text),
            there: (others.iter())
                .filter_map(|(path, text)| {
                    let text = text.as_deref()?;
                    Some((path.as_str(), (text, line_col(text))))
                })
                .collect(),
            built_in: Default::default(),
        }
    }

    /// What a site lies in.
    fn home<'d>(&'d self, d: &'d DefSite) -> Home<&'d str> {
        match d {
            DefSite::ThisFile(_) => Home::File(self.path),
            DefSite::OtherFile { path, .. } => Home::File(path),
            DefSite::BuiltIn { name, .. } => Home::Prelude(name),
            DefSite::Built { module, .. } => Home::Built(module),
        }
    }

    /// A site as an answer gives it.
    fn site(&self, d: &DefSite) -> Site {
        (
            self.home(d).file().into_owned(),
            self.position(d),
            Self::item(d),
        )
    }

    /// Where a site starts, and the column just past its end if it ends on the line on which it starts. (A name
    /// does. A place that a host's plug-in gives may run over lines.) `None` if the file could not be read.
    fn position(&self, d: &DefSite) -> Option<(Pos, Option<usize>)> {
        let within = |lc: &dyn Fn(usize) -> Pos, s: &antt_ide::Span| {
            let (start, end) = (lc(s.start as usize), lc(s.end as usize));
            (start, (end.0 == start.0).then_some(end.1))
        };
        match d {
            DefSite::ThisFile(s) => Some(within(&*self.here, s)),
            DefSite::OtherFile { path, span } => {
                // A dependency may have changed between analysis and this read.
                let (text, lc) = self.there.get(path.as_str())?;
                text.get(span.start as usize..span.end as usize)?;
                Some(within(&**lc, span))
            }
            DefSite::BuiltIn { name, text, span } => {
                let mut built_in = self.built_in.borrow_mut();
                let lc = built_in
                    .entry(*name)
                    .or_insert_with(|| (self.line_col)(text));
                Some(within(&**lc, span))
            }
            // (there is no file to count lines in)
            DefSite::Built { .. } => None,
        }
    }

    /// The whole name of the item at a site in a module that a host built ([`DefSite::Built`]).
    fn item(d: &DefSite) -> Option<String> {
        match d {
            DefSite::Built { name, .. } => name.clone(),
            DefSite::ThisFile(_) | DefSite::OtherFile { .. } | DefSite::BuiltIn { .. } => None,
        }
    }

    /// What stands at the byte offset `off`, given the token there, if any, and the analysis's answers there. `of_a_glob`: what it brings, and what it joins.
    fn place(
        &self,
        off: u32,
        token: Option<Token>,
        hover: Option<Hover>,
        definitions: &[DefSite],
        made_from: Option<&DefSite>,
        of_a_glob: [Option<&[antt_ide::Brought]>; 2],
        files: &mut Files,
    ) -> Place {
        let mut rows = |names: &[antt_ide::NameInText]| {
            (names.iter())
                .map(|n| {
                    (
                        n.span,
                        files.place_of(self.home(&n.site)),
                        self.position(&n.site),
                    )
                })
                .collect()
        };
        let [brings, joins]: [Option<Vec<BroughtRow>>; 2] = of_a_glob.map(|names| {
            let sites = |n: &antt_ide::Brought| {
                (n.sites.iter().map(|d| (self.site(d), self.home(d).kept()))).collect()
            };
            let row = |n: &antt_ide::Brought| (n.name.clone(), n.kind, sites(n), n.unfoldable);
            names.map(|names| names.iter().map(row).collect())
        });
        Place {
            pos: (self.here)(off as usize),
            token: token.map(|t| {
                let s = (self.text)
                    .get(t.span.start as usize..t.span.end as usize)
                    .unwrap_or("")
                    .to_owned();
                (t, s)
            }),
            names: hover.as_ref().map_or_else(Default::default, |h| {
                [rows(&h.declared_names), rows(&h.instantiated_names)]
            }),
            hover: hover.map(|h| ((self.here)(h.span.start as usize), h)),
            definitions: definitions.iter().map(|d| self.site(d)).collect(),
            homes: definitions.iter().map(|d| self.home(d).kept()).collect(),
            made_from: made_from.map(|d| (self.site(d), self.home(d).kept())),
            brings,
            joins,
            of_a_stretch: false,
            term: None,
        }
    }

    fn diagnostics(&self, a: &dyn Analysis) -> Diagnostics {
        let lc = |o: u32| (self.here)(o as usize);
        (a.diagnostics().into_iter())
            .map(|d| {
                let places = (d.related.iter())
                    .map(|r| (lc(r.span.start), lc(r.span.end)))
                    .collect();
                (lc(d.span.start), lc(d.span.end), d, places)
            })
            .collect()
    }
}

/// Where something starts and ends.
pub type Range = (Pos, Pos);

/// Each diagnostic of a file: where it starts and ends, the diagnostic, and where each of its related
/// places ([`Diagnostic::related`], in that order) starts and ends.
pub type Diagnostics = Vec<(Pos, Pos, Diagnostic, Vec<Range>)>;

/// What stands at one position. Positions are 1-based (line, column in characters).
pub struct Place {
    /// The position, clamped into the text.
    pub pos: Pos,
    pub token: Option<(Token, String)>,
    pub hover: Option<(Pos, Hover)>,
    /// The names in the hover's `declared`, then those in its `instantiated` ([`Hover::declared_names`]).
    pub names: [Vec<NameRow>; 2],
    /// Each candidate binding site (one, except for a name not yet disambiguated).
    pub definitions: Vec<Site>,
    /// What each of `definitions` lies in, in their order.
    pub homes: Vec<Home>,
    /// What the declaration that is named here was made from ([`Analysis::made_from`]), and what that place lies in.
    pub made_from: Option<(Site, Home)>,
    /// What the glob that stands here brings into the file ([`Analysis::brings`]).
    pub brings: Option<Vec<BroughtRow>>,
    /// What that glob joins ([`Analysis::joins`]).
    pub joins: Option<Vec<BroughtRow>>,
    /// Whether the answer is about a chosen stretch ([`info_of_a_stretch`]) and not about a position.
    pub of_a_stretch: bool,
    /// In an answer about a chosen stretch: the term that the answer is about, which begins at `pos`: the position just past its end, and its
    /// text. `None` where no term holds the stretch, which then begins at `pos`.
    pub term: Option<(Pos, String)>,
}

/// A name in a hover's text: the bytes of that text at which it is written; its binding site's file, as a place in
/// the answer's list of files ([`Info::files`]); and the site's position, as in a [`Site`].
pub type NameRow = (antt_ide::Span, usize, Option<(Pos, Option<usize>)>);

/// A name that a glob brings or joins: the name as a text writes it, the kind that a token of it has, each of its binding sites with what that lies in, and
/// whether the glob passes on the right to unfold it ([`antt_ide::Brought::unfoldable`]).
pub type BroughtRow = (String, TokenKind, Vec<(Site, Home)>, bool);

/// A binding site: the file and, when it could be read, the position in it at which the site starts and the
/// column just past its end, if it ends on the same line. For a text compiled into the front end the file reads
/// `prelude:` and the text's name. For a module that a host built as data, which is no file, the file reads `built:` and the
/// module's name, there is no position, and the last part is the item's whole name, or `None` for the module as a whole
/// ([`DefSite::Built`]). The first part is for a person to read: a program goes by the site's [`Home`], which stands beside it.
pub type Site = (String, Option<(Pos, Option<usize>)>, Option<String>);

/// What a site lies in, with that thing's own name, whole. `S` is the type of the name: an answer keeps `String`s, and
/// [`Home::read`] lends what it was given.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Home<S = String> {
    /// a file: its path
    File(S),
    /// a text compiled into the front end: its name ([`DefSite::BuiltIn`])
    Prelude(S),
    /// a module that a host built as data, which is no file: the module's name ([`DefSite::Built`])
    Built(S),
}

impl Home {
    /// The same, with the name borrowed.
    pub fn lent(&self) -> Home<&str> {
        match self {
            Home::File(path) => Home::File(path),
            Home::Prelude(name) => Home::Prelude(name),
            Home::Built(module) => Home::Built(module),
        }
    }
}

impl<'a> Home<&'a str> {
    /// The same, with a copy of the name.
    pub fn kept(self) -> Home {
        match self {
            Home::File(path) => Home::File(path.to_owned()),
            Home::Prelude(name) => Home::Prelude(name.to_owned()),
            Home::Built(module) => Home::Built(module.to_owned()),
        }
    }

    /// In one string, for a person: the first part of a [`Site`], and an answer's `file`.
    pub fn file(self) -> Cow<'a, str> {
        match self {
            Home::File(path) => path.into(),
            Home::Prelude(name) => format!("prelude:{name}").into(),
            Home::Built(module) => format!("built:{module}").into(),
        }
    }

    /// For a program: `in` says which case it is and `name` has the name. A file has no `name`: its path is the `file` that stands
    /// beside these keys.
    fn json(self) -> Value {
        match self {
            Home::File(_) => json!({"in": "file"}),
            Home::Prelude(name) => json!({"in": "prelude", "name": name}),
            Home::Built(module) => json!({"in": "built", "name": module}),
        }
    }

    /// The inverse of what an answer writes ([`Info::json`], [`write_tokens`]): the home that a site's keys `in`, `file` and `name`
    /// state, or an entry of `files_in` with the entry of `files` at its place. `None` if no answer writes those three together: a
    /// word that none writes under `in`; a file with a `name`, or anything else without one; a `file` that is not [`Home::file`] of the
    /// home.
    pub fn read(within: &str, file: &'a str, name: Option<&'a str>) -> Option<Home<&'a str>> {
        let home = match (within, name) {
            ("file", None) => Home::File(file),
            ("prelude", Some(name)) => Home::Prelude(name),
            ("built", Some(module)) => Home::Built(module),
            _ => return None,
        };
        (home.file() == file).then_some(home)
    }
}

/// Which form [`Info::json`] and [`write_tokens`] give (docs/tooling.md says what each form held). It goes up when a
/// reader of the form before could misread the answer.
const VERSION: u32 = 3;

/// [`info`]'s answer, before rendering.
pub struct Info {
    pub path: String,
    /// the files that the names in the hover are bound in, each once
    pub files: Vec<String>,
    /// what each of `files` is, in their order
    pub homes: Vec<Home>,
    /// what stands at the requested position
    pub place: Place,
    pub diagnostics: Diagnostics,
    /// why the analysis could not begin or go on; else `None`
    pub refused: Option<Refusal>,
    /// the panics of its own that the front end caught while it analyzed the file, and went on from ([`Analysis::caught`])
    pub caught: Vec<antt_ide::Caught>,
}

impl Info {
    /// For a terminal: the position and token, then what hover shows (a `type:` line per line of
    /// it; `declared:` for a set of lemmas), each definition site, each name that a glob brings or joins, the diagnostics at that position and the first few errors and
    /// warnings elsewhere (in `antt check`'s format), and how many more the file has.
    pub fn render(&self) -> String {
        let place = &self.place;
        let (l, c) = place.pos;
        let mut out = String::new();
        // (a file that was not analyzed has no token to speak of, not even "none here")
        if self.refused.is_none() {
            // (of a stretch: the term's own stretch, in the form in which it can be asked again)
            out += &match &place.term {
                Some(((to_l, to_c), _)) => format!("{}:{l}:{c}-{to_l}:{to_c}: ", self.path),
                None => format!("{}:{l}:{c}: ", self.path),
            };
            // a text's first line only, so that every item stays on one line
            let first_line = |s: &str| {
                let first = s.lines().next().unwrap_or("");
                let more = if first.len() < s.len() { "…" } else { "" };
                format!("`{first}{more}`")
            };
            match (&place.token, &place.term) {
                (Some((t, s)), _) => {
                    out += &format!("{} {}\n", kind_name(t.kind), first_line(s));
                }
                (None, Some((_, s))) => out += &format!("the term {}\n", first_line(s)),
                (None, None) if place.of_a_stretch => {
                    out += "no term that was elaborated holds this stretch\n";
                }
                (None, None) => out += "no token here\n",
            }
        }
        if let Some((_, h)) = &place.hover {
            let (declared, instantiated) = h.shown();
            // (a set of lemmas and a module have no type: hover shows a line as written)
            let label = match &place.token {
                Some((t, _)) if matches!(t.kind, TokenKind::Ruleset | TokenKind::Module) => {
                    "declared:    "
                }
                _ => "type:        ",
            };
            // (One line per candidate while an overloaded name is not disambiguated. A goal that is laid out by shape has further lines, which are set
            // in: they stand under its first.)
            for line in declared.lines() {
                match line.starts_with(' ') {
                    true => out += &format!("  {:1$}{line}\n", "", label.len()),
                    false => out += &format!("  {label}{line}\n"),
                }
            }
            if let Some(i) = &instantiated {
                out += &format!("  at this use: {i}\n");
            }
            for line in h.context.iter().flat_map(|cx| cx.lines()) {
                out += &format!("  context:     {line}\n");
            }
        }
        let at = |site: &Site, home: &Home| match (site, home) {
            ((p, Some(((l, c), _)), _), _) => format!("{p}:{l}:{c}"),
            ((_, None, Some(item)), Home::Built(module)) => {
                format!("{item}, in the built module {module}")
            }
            ((_, None, None), Home::Built(module)) => format!("the built module {module}"),
            ((p, None, _), _) => format!("{p} (position unavailable)"),
        };
        for (site, home) in place.definitions.iter().zip(&place.homes) {
            out += &format!("  defined at:  {}\n", at(site, home));
        }
        // (a glob: a line for each name, with every place that the name leads to)
        if place.brings.as_ref().is_some_and(|names| names.is_empty()) {
            out += "  brings:      nothing\n";
        }
        let brings = place.brings.iter().flatten().map(|row| ("brings:", row));
        let joins = (place.joins.iter().flatten()).map(|row| ("joins leaf:", row));
        for (label, (name, kind, sites, unfoldable)) in brings.chain(joins) {
            let sites: Vec<String> = sites.iter().map(|(site, home)| at(site, home)).collect();
            let (mark, kind, sites) = (
                if *unfoldable {
                    ", passed on unfoldable"
                } else {
                    ""
                },
                kind_name(*kind),
                match sites.is_empty() {
                    true => "which has no place".to_owned(),
                    false => format!("defined at {}", sites.join(", ")),
                },
            );
            out += &format!("  {label:12} {kind} `{name}`, {sites}{mark}\n");
        }
        // What stands at the position asked about, whole. Of the rest: the first few errors and
        // warnings, since they bear on what is said above, and the counts. A file of erased proofs
        // has a hundred goals; `antt check --allow-holes` lists them.
        const ELSEWHERE: usize = 3;
        let here = |start: &Pos, end: &Pos| *start <= place.pos && place.pos <= *end;
        let (mut shown, mut faults, mut others) = (0usize, 0usize, 0usize);
        for (start @ (l, c), end, d, _) in &self.diagnostics {
            let fault = d.severity != Severity::Information;
            if !here(start, end) {
                // (A declaration not checked because another was not admitted is a consequence. A warning on a leaf of a `use` line stands at the
                // top of the file, and would take the places of what bears on the position.)
                let told = fault
                    && d.kind != "DependsOnUnadmitted"
                    && d.kind != "UnusedUse"
                    && d.kind != "CoveredName"
                    && shown < ELSEWHERE;
                shown += usize::from(told);
                faults += usize::from(fault && !told);
                others += usize::from(!fault);
                if !told {
                    continue;
                }
            }
            out += &format!("{}:{l}:{c}: {}: {}\n", self.path, d.kind, d.message);
        }
        if faults + others > 0 {
            out += &format!(
                "  (elsewhere in the file: {faults} more errors or warnings, {others} goals or notes; antt check --allow-holes {} lists the errors, antt report everything)\n",
                self.path
            );
        }
        // (whatever else is said: a check of the front end's own failed)
        if !self.caught.is_empty() {
            out += &format!(
                "{}: internal checks of the tool failed while this file was analyzed, {} time(s), and the analysis went on: some of its answers may be missing. That is a bug in the tool, not a mistake in your source. Please report the lines below, with the file, to the tool's owners.\n",
                self.path,
                self.caught.len()
            );
        }
        for c in &self.caught {
            out += &format!(
                "{}:   in `{}` of module `{}` ({}): {}\n",
                self.path, c.declaration, c.module, c.during, c.what
            );
        }
        out
    }

    /// For a program: one object.
    pub fn json(&self) -> Value {
        let mut written = Vec::new();
        (self.place.write_json(&mut written)).expect("a vector takes every write");
        let mut j: Value = serde_json::from_slice(&written).expect("what was written is JSON");
        j["version"] = json!(VERSION);
        j["file"] = json!(self.path);
        j["files"] = json!(self.files);
        j["files_in"] = homes_json(&self.homes);
        j["diagnostics"] = diagnostics_json(&self.diagnostics);
        j["refused"] = json!(self.refused.as_ref().map(|r| &r.why));
        j["caught"] = caught_json(&self.caught);
        j
    }
}

/// [`Analysis::caught`], for a program: an array, empty where nothing was caught.
fn caught_json(caught: &[antt_ide::Caught]) -> Value {
    (caught.iter())
        .map(|c| json!({"module": c.module, "declaration": c.declaration, "during": c.during, "what": c.what}))
        .collect()
}

fn pos_json((l, c): &Pos) -> Value {
    keys_sorted(json!({"line": l, "column": c}))
}

/// `v` with each object's keys sorted, so that the text is the same in every build. serde_json does this itself unless it is built with `preserve_order`, as a workspace around this one may build it.
fn keys_sorted(mut v: Value) -> Value {
    v.sort_all_objects();
    v
}

/// The files that the names in an answer's hovers are bound in, each once, in the order in which the answer comes
/// to them. A name gives its file by the file's place in this list, so that a path is written once and not for
/// each name.
#[derive(Default)]
struct Files {
    listed: Vec<String>,
    /// what each of `listed` is
    homes: Vec<Home>,
    /// The place of each in `listed`, by its name: the files, the compiled-in texts, the built modules. They are kept apart: a file at the path
    /// `prelude:X` and the compiled-in text `X` have the same string in `listed`, and a place each.
    at: [std::collections::HashMap<String, usize>; 3],
}

impl Files {
    fn place_of(&mut self, home: Home<&str>) -> usize {
        let (at, name) = match home {
            Home::File(path) => (&mut self.at[0], path),
            Home::Prelude(name) => (&mut self.at[1], name),
            Home::Built(module) => (&mut self.at[2], module),
        };
        if let Some(&place) = at.get(name) {
            return place;
        }
        at.insert(name.to_owned(), self.listed.len());
        self.listed.push(home.file().into_owned());
        self.homes.push(home.kept());
        self.listed.len() - 1
    }
}

/// An answer's `files_in`: for each entry of `files`, at the same place, what it is.
fn homes_json(homes: &[Home]) -> Value {
    homes.iter().map(|home| home.lent().json()).collect()
}

impl Place {
    /// One JSON object. The names' rows, of which a long type has millions, are written one by one.
    fn write_json(&self, out: &mut dyn std::io::Write) -> std::io::Result<()> {
        let token = self.token.as_ref().map(|(t, s)| {
            json!({
                "kind": kind_name(t.kind),
                "text": s,
                // byte offsets into the file, half-open
                "span": [t.span.start, t.span.end],
            })
        });
        let definitions: Value = (self.definitions.iter().zip(&self.homes))
            .map(|(site, home)| site_json(site, home))
            .collect();
        write!(
            out,
            "{{\"line\":{},\"column\":{},\"token\":{},\"definitions\":{definitions},",
            self.pos.0,
            self.pos.1,
            keys_sorted(json!(token)),
        )?;
        // (the key stands only in an answer about a chosen stretch)
        if let Some((end, _)) = &self.term {
            write!(out, "\"term_ends\":{},", pos_json(end))?;
        }
        // (the key stands only at a declaration that is said to be made from something)
        if let Some((site, home)) = &self.made_from {
            write!(out, "\"made_from\":{},", site_json(site, home))?;
        }
        // (the keys stand only at a glob that was read)
        for (key, names) in [("brings", &self.brings), ("joins", &self.joins)] {
            let Some(names) = names else { continue };
            write!(out, "\"{key}\":[")?;
            for (k, (name, kind, sites, unfoldable)) in names.iter().enumerate() {
                let definitions: Value = (sites.iter())
                    .map(|(site, home)| site_json(site, home))
                    .collect();
                let comma = if k > 0 { "," } else { "" };
                let row = json!({"name": name, "kind": kind_name(*kind), "definitions": definitions, "unfoldable": unfoldable});
                write!(out, "{comma}{}", keys_sorted(row))?;
            }
            out.write_all(b"],")?;
        }
        out.write_all(b"\"hover\":")?;
        let Some((p, h)) = &self.hover else {
            return out.write_all(b"null}");
        };
        write!(
            out,
            "{{\"at\":{},\"span\":[{},{}]",
            pos_json(p),
            h.span.start,
            h.span.end
        )?;
        for (key, text) in [
            ("declared", Some(&h.declared)),
            ("instantiated", h.instantiated.as_ref()),
            ("context", h.context.as_ref()),
            ("doc", h.doc.as_ref()),
        ] {
            write!(out, ",\"{key}\":")?;
            serde_json::to_writer(&mut *out, &text)?;
        }
        let cut = |by: Option<Cut>| json!(by.map(cut_name));
        write!(
            out,
            ",\"cut\":{{\"declared\":{},\"instantiated\":{}}},\"names\":{{\"declared\":",
            cut(h.declared_cut),
            cut(h.instantiated_cut)
        )?;
        write_rows(&self.names[0], out)?;
        out.write_all(b",\"instantiated\":")?;
        write_rows(&self.names[1], out)?;
        out.write_all(b"}}}")
    }
}

/// Each name as six numbers: where it starts and ends in its text (byte offsets, half-open), its binding site's
/// file, and the line, the column and the end column there (`null` where there is none).
fn write_rows(rows: &[NameRow], out: &mut dyn std::io::Write) -> std::io::Result<()> {
    out.write_all(b"[")?;
    for (k, (at, file, position)) in rows.iter().enumerate() {
        let comma = if k > 0 { "," } else { "" };
        write!(out, "{comma}[{},{},{file},", at.start, at.end)?;
        match position {
            Some(((line, column), Some(end))) => write!(out, "{line},{column},{end}]")?,
            Some(((line, column), None)) => write!(out, "{line},{column},null]")?,
            None => out.write_all(b"null,null,null]")?,
        }
    }
    out.write_all(b"]")
}

fn site_json((p, lc, item): &Site, home: &Home) -> Value {
    let mut site = home.lent().json();
    site["file"] = json!(p);
    site["line"] = json!(lc.map(|x| x.0.0));
    site["column"] = json!(lc.map(|x| x.0.1));
    site["end_column"] = json!(lc.and_then(|x| x.1));
    // (the key stands only in a site of a built module)
    if let Some(item) = item {
        site["item"] = json!(item);
    }
    keys_sorted(site)
}

fn diagnostics_json(diagnostics: &Diagnostics) -> Value {
    (diagnostics.iter())
        .map(|(s, e, d, places)| {
            let mut j = json!({
                "start": pos_json(s),
                "end": pos_json(e),
                "severity": severity_name(d.severity),
                "kind": d.kind,
                "message": d.message,
            });
            // the places the message speaks of, in this file: absent when there are none
            if !places.is_empty() {
                j["related"] = (places.iter().zip(&d.related))
                    .map(
                        |((s, e), r)| json!({"start": pos_json(s), "end": pos_json(e), "message": r.message}),
                    )
                    .collect::<Vec<_>>()
                    .into();
            }
            j
        })
        .collect::<Vec<_>>()
        .into()
}

/// antt's word for each token kind (the editor legend's names live in `server`).
pub fn kind_name(k: TokenKind) -> &'static str {
    use TokenKind::*;
    match k {
        Keyword => "keyword",
        Comment => "comment",
        Number => "numeral",
        String => "string",
        Variable => "variable",
        Binder => "binder",
        Definition => "definition",
        Constructor => "constructor",
        DataType => "data-type",
        Record => "record",
        Field => "field",
        Projection => "projection",
        Level => "level",
        Dimension => "dimension",
        Cofibration => "cofibration",
        Hole => "hole",
        OperatorPart => "operator-part",
        Module => "module",
        Ruleset => "ruleset",
    }
}

/// The kind that an answer writes as `word` ([`kind_name`]); `None` for any other word.
pub fn kind_named(word: &str) -> Option<TokenKind> {
    (TokenKind::ALL.into_iter()).find(|k| kind_name(*k) == word)
}

/// An answer's word for each bound at which a text is cut.
pub fn cut_name(by: Cut) -> &'static str {
    match by {
        Cut::Display => "display",
        Cut::Type => "type",
        Cut::Answer => "answer",
        Cut::Caller => "caller",
    }
}

/// The bound that an answer writes as `word` ([`cut_name`]); `None` for any other word.
pub fn cut_named(word: &str) -> Option<Cut> {
    let all = [Cut::Display, Cut::Type, Cut::Answer, Cut::Caller];
    all.into_iter().find(|by| cut_name(*by) == word)
}

/// An answer's word for each severity of a diagnostic.
pub fn severity_name(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Information => "information",
    }
}

/// The severity that an answer writes as `word` ([`severity_name`]); `None` for any other word.
pub fn severity_named(word: &str) -> Option<Severity> {
    let all = [Severity::Error, Severity::Warning, Severity::Information];
    all.into_iter()
        .find(|severity| severity_name(*severity) == word)
}
