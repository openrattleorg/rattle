// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What a front end tells the language server about one analyzed file — `docs/tooling.md`, "One
//! server, two front doors". The server (`antt-lsp`) speaks LSP; the front ends (`antt-text`
//! for the core format today, the elaborator's `antt-elab` for the surface language) know the
//! file. This crate is the seam between them: plain data, byte offsets and no protocol
//! types, so that a front end implements [`FrontEnd`] without knowing about JSON-RPC
//! and the server renders [`Analysis`] without knowing which language it is showing.
//!
//! Positions are byte offsets into the file's UTF-8 text, half-open; the server converts to the
//! editor's line/UTF-16 positions. Everything a method returns is owned and immutable: the
//! server keeps the latest analysis per open document and queries it until the document is
//! analyzed again (an edit, or a save that reloads it).

#![forbid(unsafe_code)]

/// A byte range `start..end` in the analyzed text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl From<antt_bytes::span::Span> for Span {
    fn from(s: antt_bytes::span::Span) -> Span {
        Span {
            start: s.start,
            end: s.end,
        }
    }
}

impl Span {
    pub fn new(start: usize, end: usize) -> Span {
        Span {
            start: u32::try_from(start).expect("file under 4 GiB"),
            end: u32::try_from(end).expect("file under 4 GiB"),
        }
    }
    pub fn contains(self, offset: u32) -> bool {
        self.start <= offset && offset < self.end
    }
    pub fn len(self) -> u32 {
        self.end.saturating_sub(self.start)
    }
    pub fn is_empty(self) -> bool {
        self.end <= self.start
    }
    /// The range `start..end` of `text` made visible: clamped into the text, at least one
    /// character wide, starts and ends on character boundaries. Show an end-of-file diagnostic
    /// on the last non-blank character, but keep a range pointing at forbidden whitespace.
    pub fn visible(text: &str, start: usize, end: usize) -> Span {
        let mut s = text.floor_char_boundary(start);
        let mut e = end;
        // A nonempty range on a tab or Unicode whitespace can name the offending character
        // itself. Only spaces and line endings should stand in for EOF in that case.
        let content = text.trim_end().len();
        let blank = matches!(text.as_bytes().get(s), None | Some(b' ' | b'\r' | b'\n'));
        if s >= content && content > 0 && (start >= end || blank) {
            e = content;
            s = text.floor_char_boundary(content - 1);
        } else if s == text.len() && s != 0 {
            s = text.floor_char_boundary(s - 1);
        }
        Span::new(s, text.ceil_char_boundary(e.max(s + 1)))
    }
}

/// How a token should be colored: the resolution table's `kind` column plus what only the
/// lexer knows (`docs/elaborator` §3.3; `docs/tooling.md`, "Highlighting"). The server maps each
/// to an LSP semantic-token type; the mapping, not this enum, is where editor vocabulary lives.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TokenKind {
    Keyword,
    Comment,
    Number,
    String,
    /// A bound variable's use.
    Variable,
    /// A binding occurrence of a local: a λ/Π/let/pattern name. (A declared name at its
    /// declaration is colored by what it declares.)
    Binder,
    Definition,
    Constructor,
    DataType,
    Record,
    /// A record field at its declaration or in a record literal.
    Field,
    /// A projection `.f` / `.0`.
    Projection,
    /// A universe-level parameter or expression head.
    Level,
    /// An interval variable or endpoint.
    Dimension,
    /// A cofibration variable or connective.
    Cofibration,
    /// A hole `?` / `?n`.
    Hole,
    /// One piece of a mixfix name (`[[` or `]]` of `[[ t ]]`); it resolves like the whole name.
    OperatorPart,
    /// A module's name: on a `use` line, on the `mod` line that declares the module, or as the qualifier of `M.f`.
    Module,
    /// The name of a set of lemmas (`ruleset S = (a, b)`), or of definitions to unfold (`unfolding K = (f, g)`).
    Ruleset,
}

impl TokenKind {
    /// Every kind, in a fixed order: the server's token legend is built from this list, so a
    /// kind's position here is its wire index.
    pub const ALL: [TokenKind; 19] = [
        TokenKind::Keyword,
        TokenKind::Comment,
        TokenKind::Number,
        TokenKind::String,
        TokenKind::Variable,
        TokenKind::Binder,
        TokenKind::Definition,
        TokenKind::Constructor,
        TokenKind::DataType,
        TokenKind::Record,
        TokenKind::Field,
        TokenKind::Projection,
        TokenKind::Level,
        TokenKind::Dimension,
        TokenKind::Cofibration,
        TokenKind::Hole,
        TokenKind::OperatorPart,
        TokenKind::Module,
        TokenKind::Ruleset,
    ];
    pub fn index(self) -> u32 {
        TokenKind::ALL
            .iter()
            .position(|k| *k == self)
            .expect("every kind is in ALL") as u32
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Token {
    pub span: Span,
    pub kind: TokenKind,
}

/// Where a name is bound.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DefSite {
    /// In the analyzed file.
    ThisFile(Span),
    /// In another file (imports; the surface language).
    OtherFile { path: String, span: Span },
    /// In a text compiled into the front end, not a file on disk: the surface language's prelude or `Prim.Axiom`, whose
    /// `name` is its file name (`Prim.antt`), or a native extension's module, whose `name` is the module's
    /// (`Prim.Native.Nat`); the text; and the place in it.
    BuiltIn {
        name: &'static str,
        text: &'static str,
        span: Span,
    },
    /// In a module that a host handed to the front end as data and not as a file, where the host names no place for the site in a file
    /// of its own: the module's name, and the item's whole name, `lib.M.x`. A constructor's stands behind its data type's,
    /// `lib.M.List.[]`, since two data types of a module may share one. `None`: the module as a whole. (The surface front end's print of
    /// such a module says where it declares each whole name.)
    Built {
        module: String,
        name: Option<String>,
    },
}

/// What hovering a position shows (`docs/tooling.md`, "Type of any term"; `docs/elaborator` §7.3).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Hover {
    /// The node the answer is about (the editor highlights it).
    pub span: Span,
    /// What is known statically about the node, one item per line: its type as declared or
    /// expected, pretty-printed, or the goal for a hole — or, from a front end that has not
    /// elaborated the file, the signature as written of the declaration(s) the name resolves to
    /// (several lines while an overloaded name is not disambiguated) or a binder's annotation.
    pub declared: String,
    /// Its type under the current substitution — instantiated at this use site's level
    /// arguments, parameters and implicits — when the front end has it.
    pub instantiated: Option<String>,
    /// The local context, one binding per line, when worth showing (holes).
    pub context: Option<String>,
    pub doc: Option<String>,
    /// Where `declared` names something that has a binding site, in the text's order. The surface front end
    /// fills it for a type that it printed, and leaves it empty for a signature or an annotation as written and
    /// for a goal. The core front end leaves it empty.
    pub declared_names: Vec<NameInText>,
    /// The same for `instantiated`.
    pub instantiated_names: Vec<NameInText>,
    /// If `declared` is only the beginning of its text: the bound at which the front end stopped printing. The text
    /// itself does not say so ([`Hover::shown`]). It does not speak of a hole's goal, which is a text for a display
    /// and says in words where it is cut.
    pub declared_cut: Option<Cut>,
    /// The same for `instantiated`.
    pub instantiated_cut: Option<Cut>,
}

/// A bound at which a front end stops printing a text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cut {
    /// what a display shows of one text
    Display,
    /// the front end's own bound on one text that is given to a program
    Type,
    /// its bound on all such texts of one analysis together
    Answer,
    /// a bound on one text that whoever asked for the analysis set
    Caller,
}

/// What a display puts after a text that is cut.
pub const CUT_MARKER: &str = "…[cut: the text would exceed the display's cap]";

impl Hover {
    /// `declared` and `instantiated` for a person to read: a text that is cut ends in [`CUT_MARKER`].
    pub fn shown(&self) -> (String, Option<String>) {
        let marked = |text: &str, cut: Option<Cut>| match cut {
            Some(_) => format!("{text}{CUT_MARKER}"),
            None => text.to_owned(),
        };
        let instantiated = self.instantiated.as_deref();
        (
            marked(&self.declared, self.declared_cut),
            instantiated.map(|text| marked(text, self.instantiated_cut)),
        )
    }
}

/// A name inside a text that a hover shows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NameInText {
    /// The bytes of that text at which the name is written.
    pub span: Span,
    /// Its binding site, as [`Analysis::definition`] gives one for a name in the file.
    pub site: DefSite,
}

/// A name that a line of the file does not write, and either brings in ([`Analysis::brings`]) or shares with a line that does write it ([`Analysis::joins`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Brought {
    /// The name, as a text writes it.
    pub name: String,
    /// The kind that a token has where a text writes the name.
    pub kind: TokenKind,
    /// Its binding sites, as [`Analysis::definition`] gives them for a name in the file.
    pub sites: Vec<DefSite>,
    /// Whether this line passes on, with the name, the right to unfold what it means (the surface language's `unfoldable use`). The line's own mark does not
    /// tell: a marked line passes the right on only for a name that comes to it with the right.
    pub unfoldable: bool,
}

impl Brought {
    /// A name with which no right to unfold is passed on. A call of this still compiles when the type gains a field, and a literal does not.
    pub fn new(name: String, kind: TokenKind, sites: Vec<DefSite>) -> Brought {
        Brought {
            name,
            kind,
            sites,
            unfoldable: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
    Information,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Diagnostic {
    pub span: Span,
    pub severity: Severity,
    /// The front end's or the kernel's error kind, as fixtures write it (`TypeMismatch`, `Parse`, …).
    pub kind: String,
    pub message: String,
    /// Other places in the same file that the message speaks of, each with a few words saying
    /// what it is (LSP's `relatedInformation`); empty for most diagnostics.
    pub related: Vec<RelatedPlace>,
}

/// A place a diagnostic's message speaks of ([`Diagnostic::related`]): `message` is a few words
/// that make sense read alone, since an editor lists each place on its own line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RelatedPlace {
    pub span: Span,
    pub message: String,
}

/// A file that an analysis rests on besides the text it was given: what
/// [`Analysis::changed_files`] names when the analysis would no longer find what it found there.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ReadFile {
    /// The source of an imported module, a place where a module's file has come or gone, or an interface file, which is called by its path.
    Module {
        path: String,
        /// What a message calls it: the module's name.
        name: String,
        /// Where the analyzed text imports it, if it does so itself (a module reached only through
        /// another module has no place there, nor has one whose file has come or gone).
        import: Option<Span>,
    },
    /// The project file: it says which files are modules, which of them the analyzed text may
    /// import, and what else a check of it goes by. It has changed when it says other things of the
    /// analyzed text, and when another file is now the project file, or none is.
    Project {
        /// The project file now, or else the one that the analysis read. `None`: the front end
        /// cannot tell (it could read the file neither then nor now).
        path: Option<String>,
    },
}

/// Disk observations shared by analyses during one check of open files. Drop before the next
/// check. Keys are exact path spellings. Each analysis compares with its own saved state.
#[derive(Default)]
pub struct FilePoll {
    /// SHA-256 of successfully read source files.
    pub sha256: std::collections::HashMap<std::ffi::OsString, String>,
    /// File types from symlink_metadata, without following links.
    pub file_types: std::collections::HashMap<std::ffi::OsString, Option<std::fs::FileType>>,
}

/// One analyzed file. Every method returns the same answer each time, except
/// [`Analysis::changed_files`] and [`Analysis::changed_files_in`], which look at the disk. Offsets are byte offsets into the text it
/// was built from.
pub trait Analysis {
    fn diagnostics(&self) -> Vec<Diagnostic>;
    /// In source order, non-overlapping.
    fn tokens(&self) -> Vec<Token>;
    /// The binding site(s) of the identifier (or operator part) containing `offset`: none when
    /// unknown, several when the name is not yet disambiguated (an overloaded constructor
    /// before elaboration picks one).
    fn definition(&self, offset: u32) -> Vec<DefSite>;
    /// Written uses in this analysis, in source order. The caller decides how to
    /// compare sites across files. An ambiguous name points to no single binding.
    /// The declaration itself is separate, since it may be in a closed file.
    fn references(&self, matches: &dyn Fn(&DefSite) -> bool) -> Vec<Span> {
        self.tokens()
            .into_iter()
            .filter_map(|token| {
                let at = token.span;
                if at.is_empty()
                    || matches!(
                        token.kind,
                        TokenKind::Comment
                            | TokenKind::String
                            | TokenKind::Number
                            | TokenKind::Hole
                    )
                {
                    return None;
                }
                let sites = self.definition(at.start);
                let [site] = sites.as_slice() else {
                    return None;
                };
                (*site != DefSite::ThisFile(at) && matches(site)).then_some(at)
            })
            .collect()
    }
    /// Names to offer here, nearest first. Front ends that do not know the scope
    /// offer nothing. At a goal this can include variables of the goal's context.
    fn completions(&self, _offset: u32) -> Vec<(String, TokenKind)> {
        Vec::new()
    }
    /// Written holes ending in the requested stretch and a short goal for each.
    /// Hover at the start gives the full context, including any other branches.
    fn goal_hints(&self, _range: Span) -> Vec<(Span, String)> {
        Vec::new()
    }
    /// Whether this is a near analysis with some answers missing. A client
    /// looking for uses throughout a file needs a full analysis in that case.
    fn is_partial(&self) -> bool {
        false
    }
    /// What the declaration whose name contains `offset` was made from, in a text that a host made from something of its own: a
    /// place in what the host's author wrote. It is no binding site, so it is not among [`Analysis::definition`]'s. `None` for any
    /// other position, and everywhere for a front end whose texts are all written by their authors. One that wraps another's
    /// analysis passes it on.
    fn made_from(&self, _offset: u32) -> Option<DefSite> {
        None
    }
    /// What the glob whose token contains `offset` brings into the file (the surface language's `use a.b.*`), which writes none of
    /// those names: an entry for each name, in the order of the names' bytes. Where an item and a module share a name, each has an
    /// entry, the item's first. Empty for a glob that brings nothing. `None` for any other position, for a glob that was refused or
    /// was never read, and everywhere for a front end whose language has no glob. One that wraps another's analysis passes it on.
    fn brings(&self, _offset: u32) -> Option<Vec<Brought>> {
        None
    }
    /// What the glob whose token contains `offset` joins: the names that it does not bring, so that they are not among [`Analysis::brings`]'s, because another
    /// line of the file writes the name for the very same thing. The two lines make one entry in what the file passes on, with the marks of both.
    /// [`Brought::unfoldable`] is the glob's part alone: the entry may have the right by the other line. In the form and the order of [`Analysis::brings`], and
    /// `None` where that is. One that wraps another's analysis passes it on.
    fn joins(&self, _offset: u32) -> Option<Vec<Brought>> {
        None
    }
    /// The smallest node containing `offset` that has a type to show. `None` in a comment, whatever stands around it.
    fn hover(&self, offset: u32) -> Option<Hover>;
    /// The type of the term in a chosen stretch of the text, for whoever selects a term and asks. The term is the node that the stretch holds whole, if
    /// every token of the stretch lies in it (so white space and parentheses around a term may be chosen with it), or else the smallest node
    /// that holds the stretch. [`Hover::span`] says which node the answer is about. `None` where there is no such node, and from a front end that
    /// keeps no nodes. One that wraps another's analysis passes it on.
    fn type_of(&self, _chosen: Span) -> Option<Hover> {
        None
    }
    /// Why the front end could not begin (its session could not be opened; the file is no module of a
    /// library) or could not go on (a limit of the session met outside any declaration): the message
    /// of the one diagnostic it then holds. `None` for an analysis that ran to its end, whatever it found.
    fn refused(&self) -> Option<String> {
        None
    }
    /// The files, other than the analyzed one, in which a place that this analysis gives may stand
    /// ([`DefSite::OtherFile`]): a binding site, a module that a `mod` line declares, what a glob brings or joins, or what a declaration was made from. Empty for a front end whose
    /// files name no other file.
    fn other_files(&self) -> Vec<String> {
        Vec::new()
    }
    /// The files this analysis read from disk, besides the text it was given, that no longer hold
    /// what it read (changed, unreadable or gone), the modules whose file has come or gone, and the project file if that has changed: the
    /// analysis is then out of date. Empty for a front end whose files rest on no other file.
    fn changed_files(&mut self) -> Vec<ReadFile> {
        Vec::new()
    }
    /// Like [`Analysis::changed_files`], sharing disk observations across the analyses checked
    /// in one pass. Front ends that do not share observations can keep the default.
    fn changed_files_in(&mut self, _poll: &mut FilePoll) -> Vec<ReadFile> {
        self.changed_files()
    }
    /// The checks of its own that failed while the front end made this analysis, after which it went on: panics that it caught,
    /// for the most part. A test that analyzes texts can fail on it if it is not empty. Empty for a front end that catches none.
    /// One that wraps another's analysis passes it on. It tells of what this analysis worked out itself: nothing of what it took
    /// from a cache.
    fn caught(&self) -> Vec<Caught> {
        Vec::new()
    }
    /// Whether hovers and definitions at `offset` are all there ([`FrontEnd::analyze_near`]).
    fn answers_at(&self, _offset: u32) -> bool {
        true
    }
    /// Whether each further analysis would have to repeat long work, so that one whole analysis is better than several near ones. `asked`: as for [`FrontEnd::analyze_near`].
    fn is_long_again(&self, _asked: bool) -> bool {
        false
    }
}

/// A check of the front end's own failed while it analyzed a file: a panic, which it caught, and went on ([`Analysis::caught`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Caught {
    /// the module in which it happened: the analyzed file's, or one that it imports
    pub module: String,
    /// the declaration that was being worked on, as a text writes its name
    pub declaration: String,
    /// in a word of the front end's, which of its runs of that declaration stopped
    pub during: String,
    /// the panic's words
    pub what: String,
}

/// A language front end, as the server sees it.
pub trait FrontEnd {
    /// A short name for logs (`"core"`, `"surface"`).
    fn name(&self) -> &str;
    /// Whether this front end reads this file. The convention is by path alone: `.antt` for the
    /// surface language, `.core.antt` for the core text format (kernel fixtures included); `text` is
    /// at hand at every call site should a front end ever need it. The binary asks its front ends
    /// in order and takes the first that says yes.
    fn handles(&self, path: &str, text: &str) -> bool;
    /// Analyze `text` (the editor's current contents of `path`, saved or not).
    fn analyze(&self, path: &str, text: &str) -> Box<dyn Analysis>;
    /// [`Self::analyze`], but hovers and definitions may be missing away from byte `at` ([`Analysis::answers_at`]). With `asked`, they are all there at `at`.
    fn analyze_near(&self, path: &str, text: &str, _at: u32, _asked: bool) -> Box<dyn Analysis> {
        self.analyze(path, text)
    }
    /// The canonically formatted text. `None`: this front end has no formatter, or `text` does not
    /// parse, which a diagnostic says. `Err`: why a text that parses is not formatted.
    fn format(&self, _path: &str, _text: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn visible_diagnostic_spans_always_slice_the_source() {
    for text in ["", "   ", "𝕀λx", "λ𝕀\r\n", " \u{2003}"] {
        for start in 0..=text.len() + 2 {
            for end in 0..=text.len() + 2 {
                let span = Span::visible(text, start, end);
                assert!(
                    text.get(span.start as usize..span.end as usize).is_some(),
                    "{text:?} {start}..{end}: {span:?}"
                );
                assert!(text.is_empty() || !span.is_empty());
            }
        }
    }
}

#[test]
fn reversed_spans_are_empty() {
    let span = Span::new(3, 1);
    assert!(span.is_empty());
    assert_eq!(span.len(), 0);
    assert!(!span.contains(2));
}
