// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What a name with no dot refers to, and the refusal of one that is not in scope.

use super::*;
use layers::{Below, Takes};

impl<'a, 't> Scoper<'a, 't> {
    /// In a pattern, the names that do not bind: the members of the group being defined (the function itself
    /// heads its clauses; a sibling is an error later), and what [`Self::may_be_a_constructor`] holds of.
    pub(super) fn is_pattern_head(&self, text: &str) -> bool {
        self.lookup_pending(text).is_some() || self.may_be_a_constructor(text)
    }

    /// Whether a glob offers a constructor as `text`, and the name is the file's, which gives it to something further down: [`Self::is_offered_alone`]. A pattern
    /// can mean neither, and a variable in its place would match what the constructor does not.
    fn is_a_covered_constructor(&self, text: &str) -> bool {
        self.is_offered_alone(text)
            && (self.hidden.offered(text))
                .is_some_and(|it| self.may_head_a_pattern(&Visible::Ambiguous(it.items.clone())))
    }

    /// Refuses a pattern's variable that is spelled like a constructor which a named block hides, or which [is covered](Self::is_a_covered_constructor).
    #[inline(never)]
    pub(super) fn no_table_hides_a_constructor(&self, text: &str, at: Span) -> SResult<()> {
        let a_table = |(at, f): (_, &Frame<'_>)| f.block.is_some() && f.has_a_module(at, text);
        let hidden = (self.frames.means_past(text, true))
            .filter(|_| self.frames.outward().any(a_table) && self.lookup_frames(text).is_none());
        let hidden = hidden.is_some_and(|it| self.may_head_a_pattern(&it.it));
        match hidden || self.is_a_covered_constructor(text) {
            true => self.err(at, self.is_not_in_scope_at(text, at)),
            false => Ok(()),
        }
    }

    /// Whether the blocks and imports make `text` a constructor's name, or leave it ambiguous between a
    /// constructor and something else (to use it is then an error, in a pattern too).
    fn may_be_a_constructor(&self, text: &str) -> bool {
        // (The answer goes by what the header brings under the spelling, also where it is "no": a definition that a line brings hides a
        // constructor of the prelude, so that a pattern binds the name. So whoever asks has used the line, and the look-up notes it.)
        // (a name that the host refuses does not turn a constructor's pattern into a variable: the pattern is refused)
        let behind =
            || (self.header().imports.denotes(text)).filter(|_| self.the_host_refuses(text));
        (self.lookup_frames(text).or_else(|| behind().cloned()))
            .is_some_and(|it| self.may_head_a_pattern(&it))
    }

    /// Whether `meant` is a constructor or a `pattern abbrev`, or may be one.
    pub(super) fn may_head_a_pattern(&self, meant: &Visible) -> bool {
        let is_con = |g: &GlobalId| {
            matches!(self.globals.get(*g).kind, GlobalKind::Con { .. })
                || self.globals.looks().is_a_pattern(*g)
        };
        match meant {
            Visible::Cons(_) => true,
            Visible::Global(g) => self.globals.looks().is_a_pattern(*g),
            Visible::Ambiguous(gs) => gs.iter().any(is_con),
            Visible::Where(_) | Visible::Opened(_) => false,
        }
    }

    /// For a name in a place that only binds (a component of a λ's or a `let`'s tuple pattern, the names of `(x → h)`): the
    /// refusal if the name means a constructor here, since a variable so called reads as a match.
    pub(super) fn binds_no_constructor(
        &mut self,
        t: TokIx,
        place: &crate::matter::scope::OnlyBindsNames,
    ) -> SResult<()> {
        let text = self.text(t);
        let con = match self.lookup_pending(text) {
            Some(p) => p.kind == ResKind::Con,
            None => self.may_be_a_constructor(text),
        };
        if self.lookup_local(text).is_some() || self.the_host_refuses(text) {
            return Ok(());
        }
        if !con {
            return match self.is_a_covered_constructor(text) {
                true => self.err(self.span(t), self.is_not_in_scope_at(text, self.span(t))),
                false => Ok(()),
            };
        }
        if matches!(self.lookup_frames(text), Some(Visible::Ambiguous(_))) {
            // (the error of its use)
            self.name(t, self.span(t))?;
        }
        self.finds_cold(self.span(t), |s| {
            crate::matter::scope::Finding::ConstructorWhereNamesAreBound {
                constructor: s.named_at(t),
                place: place.clone(),
                pattern_abbrev: s.lookup_pending(text).is_none()
                    && matches!(s.lookup_frames(text), Some(Visible::Global(_))),
            }
        })
    }

    /// Read by `read` the part of a declaration that comes before `names` are in scope, with them hidden
    /// ([`Hidden::Own`]): `part` says which part that is. A name of a `mutual` block is in scope there
    /// already, as its siblings are, and means itself. For the names that a declaration brings into the file's scope;
    /// a record's field is a label, and is not hidden in its own type.
    pub(super) fn before_in_scope<T>(
        &mut self,
        names: &[TokIx],
        part: crate::matter::scope::OwnPart,
        read: impl FnOnce(&mut Self) -> SResult<T>,
    ) -> SResult<T> {
        let hidden_before = self.hidden.len();
        for &name in names {
            if self.lookup_pending(self.text(name)).is_none() {
                let at = HiddenAt {
                    declared: Some(self.frames.top()),
                    hidden: self.frames.top(),
                };
                let name = self.text(name).to_string();
                (self.hidden).hide(name, Hidden::Own(part), at, &mut self.ops);
            }
        }
        let r = read(self);
        self.hidden.show_again(hidden_before, &mut self.ops);
        r
    }

    /// The refusal of `written` at `span` if `name` is [`Self::hidden`] here (not a constructor's, in its own type, that other types share), or is [`Self::covered_below`]: `written` is `name`, or a dotted name
    /// that begins with it. For a name that no binder has taken.
    pub(super) fn refuse_hidden(&self, name: &str, written: &str, span: Span) -> SResult<()> {
        self.refuse_hidden_as((name, written, span), false, self.covered_below(name))
    }

    /// `to_unfold`: as for [`Self::not_meant_either`]. `below`: what takes the name further down.
    pub(super) fn refuse_hidden_as(
        &self,
        (name, written, span): (&str, &str, Span),
        to_unfold: bool,
        below: Option<(TokIx, Takes, usize)>,
    ) -> SResult<()> {
        let hidden = self.is_hidden(name);
        let below = below.filter(|_| !hidden);
        if !hidden && below.is_none() {
            return Ok(());
        }
        self.finds_cold(span, |s| {
            let mut what = Box::new(s.unbound(written));
            if let Some((below, takes, at)) = below {
                let line = s.lines().line_col(s.src, s.span(below).start).0 as u64;
                what.name = Self::name_spelling(name);
                what.why = match takes.declares() {
                    true if at > FILE && s.lookup_blocks(name).is_some() => {
                        crate::matter::scope::Unbound::TakenByTheBlockFurtherDown { line }
                    }
                    true => crate::matter::scope::Unbound::DeclaredFurtherDown { line },
                    false => crate::matter::scope::Unbound::OpenedFurtherDown { line },
                };
            }
            what.also = (s.not_meant_either(name, to_unfold)).filter(|_| !s.the_host_refuses(name));
            crate::matter::scope::Finding::NotInScope { what }
        })
    }

    fn is_hidden(&self, name: &str) -> bool {
        self.hidden.hides(name, &self.frames)
    }

    /// Whether a glob offers `name`, which nothing has here, since the file gives it to something of its own further down. It is the file's name, so a use of it is refused here,
    /// and nothing else is read under it.
    pub(super) fn is_offered_alone(&self, name: &str) -> bool {
        self.hidden.offered(name).is_some()
            && self.lookup_pending(name).is_none()
            && self.lookup_frames(name).is_none()
    }

    /// Whether [`Self::refuse_hidden`] refuses `name`, or it [is only offered](Self::is_offered_alone).
    pub(super) fn is_refused_here(&self, name: &str) -> bool {
        self.is_hidden(name) || self.covered_below(name).is_some() || self.is_offered_alone(name)
    }

    /// [`Self::is_refused_here`] of an operator's part. Whatever the file declares further down counts, outside named blocks too: the text could be
    /// meant to be read with that name.
    pub(super) fn is_refused_beside_an_operator(&self, part: &str) -> bool {
        self.is_refused_here(part)
            || self.lookup_pending(part).is_none() && self.frames.declares_below(part)
    }

    /// What `name`, a name to unfold, means with no variable in scope. It is refused if it is being declared, is taken further down, or the host refuses it.
    pub(super) fn declared_above(&self, name: &str, span: Span) -> SResult<Option<Visible>> {
        let declared = self.is_hidden(name) && !self.the_host_refuses(name);
        if self.lookup_pending(name).is_none() && !declared {
            self.refuse_hidden_as((name, name, span), true, self.covered_below(name))?;
            return Ok(self.lookup_frames(name));
        }
        self.finds_cold(span, |s| {
            let mut what = Box::new(s.unbound(name));
            what.why = crate::matter::scope::Unbound::UnfoldedInItsOwnDeclaration;
            what.also = s.not_meant_either(name, true);
            crate::matter::scope::Finding::NotInScope { what }
        })
    }

    /// Whether `name` came with the prelude, and no line has asked for anything so named.
    pub(super) fn is_the_preludes(&self, name: &str) -> bool {
        let header = &self.header().imports;
        (self.frames.means(name)).is_some_and(|it| !header.is_asked_for(name, it.at > HEADER))
    }

    /// The names that the `open` and `use` lines of the block `decls` bring.
    pub(super) fn opened_by(&self, decls: &[DeclId]) -> Below<'a> {
        let names = |d: &DeclId| match self.marks(*d) {
            (_, d) if let cst::Decl::Open(o) = self.cst.decl(d) => {
                Vec::from_iter((o.using.items.iter()).map(|it| (it.local(), Takes::Open)))
            }
            (marks, d) if let cst::Decl::Use(u) = self.cst.decl(d) => {
                let public = marks.public.is_some();
                let takes = |it: cst::UseLeaf| {
                    let itself = |path| self.text(path) == self.text(it.path) && it.alias.is_none();
                    let takes = match (it.groups.first(), &u.applied) {
                        (None, _) => Takes::Alias,
                        (Some(path), None) => Takes::Line(public, itself(*path)),
                        (Some(path), Some(_)) => Takes::Applied(public, itself(*path)),
                    };
                    (it.local(), takes)
                };
                let named = |it: &cst::UseLeaf| u.in_the_body && !it.glob(self.src, self.toks);
                let all = u.leaves(false, false).into_iter();
                all.filter(named).map(takes).collect()
            }
            _ => Vec::new(),
        };
        self.by_name(decls.iter().flat_map(names))
    }

    pub(super) fn by_name(&self, all: impl Iterator<Item = (TokIx, Takes)>) -> Below<'a> {
        let mut below = Below::default();
        all.for_each(|it| below.entry(self.last_name(it.0)).or_default().push(it));
        below
    }

    /// The line that brings `names` is being read.
    pub(super) fn uncover(&mut self, names: impl Iterator<Item = TokIx>) {
        for at in names {
            self.frames.uncover(self.last_name(at), |it| it.0 == at);
        }
    }

    /// [`Frames::below`]. A name that is being declared is never taken.
    pub(super) fn covered_below(&self, name: &str) -> Option<(TokIx, Takes, usize)> {
        (self.frames.below(name)).filter(|_| self.lookup_pending(name).is_none())
    }

    /// Whether the `row` of `table` gives its item what `name` gives it here.
    pub(super) fn passes_alike(&self, table: &ModuleExports, row: &Import, name: &str) -> bool {
        self.is_a_constructor(row.global)
            || table.passes(row) == self.frames.passes(name, row.global)
    }

    /// The refusal `why` of a use of `name`, which the file is declaring. If something else has the spelling, it is
    /// not meant in silence: one more sentence says whose it is and how to mean it.
    pub(super) fn not_meant(
        &self,
        name: &str,
        span: Span,
        mut why: crate::message::Parts,
    ) -> SResult<()> {
        let others = match self.lookup_frames(name) {
            Some(Visible::Global(g)) => vec![g],
            Some(Visible::Cons(gs) | Visible::Ambiguous(gs)) => gs,
            Some(Visible::Where(_) | Visible::Opened(_)) => Vec::new(),
            None if self.frames.qualifier(name).is_some() => {
                why.push(format!(
                    ". `{name}` also names a module here, which is not meant either: bring the module in `as` another name",
                    name = crate::names::shown(&name)
                ));
                return self.err(span, why);
            }
            None => return self.err(span, why),
        };
        // (each as its module exports it: an import may have renamed it)
        let mut qualified: Vec<String> = (others.iter())
            .filter_map(|g| {
                (self.frames.qualifiers().into_iter()).find_map(|(q, e)| {
                    let export = (self.asked.all_of(e).names().iter()).find(|i| i.global == *g)?;
                    (self.passes_alike(e, export, name)).then(|| format!("{q}.{}", export.spelling))
                })
            })
            .collect();
        let imported = !qualified.is_empty();
        // (a qualifier of the hidden spelling is hidden with it)
        qualified.retain(|q| q.split('.').next() != Some(name));
        let name = crate::names::shown(&name);
        why.push(match (imported, qualified.is_empty()) {
            (true, false) => crate::m![
                ". A ",
                crate::message::Notion::IMPORT_LINE,
                format!(
                    " or the prelude also brings a `{name}`, which is not meant here either: to mean it, write {}",
                    (qualified.iter().map(|q| format!("`{}`", crate::names::shown(q)))).collect::<Vec<_>>().join(" or ")
                )
            ],
            (true, true) => crate::m![
                ". A ",
                crate::message::Notion::IMPORT_LINE,
                format!(" also brings a `{name}`, which is not meant here either, and its module is brought in under `{name}` too: to mean it, bring the module in `as` another name and write it qualified by that")
            ],
            (false, _) => format!(". This file also has another `{name}`, which is not meant here either: rename one of the two").into(),
        });
        self.err(span, why)
    }

    /// The path before a list of this file's header that takes names from the module at `q`, a path from a library's name on: as the file writes it, which may be
    /// short or behind `package.`. With no such list: as a new line would write it.
    pub(super) fn group_as_written(&self, q: &str) -> String {
        let leaves = self.whole.uses();
        let written = leaves.iter().find_map(|leaf| {
            if !self.stands_in_a_group_of(leaf, q) {
                return None;
            }
            let groups: Vec<&str> = (leaf.groups.iter())
                .map(|group| self.toks.written(self.src, *group))
                .collect();
            Some(match leaf.rooted(self.src, self.toks) {
                true => format!("package.{}", groups.join(".")),
                false => groups.join("."),
            })
        });
        written.unwrap_or_else(|| self.on_a_line(q))
    }

    fn stands_in_a_group_of(&self, leaf: &cst::UseLeaf, q: &str) -> bool {
        let whole = self.path_from_a_library_on(leaf).0;
        let group = whole.strip_suffix(&format!(".{}", self.text(leaf.path)));
        !leaf.groups.is_empty() && group.map(Unmarked::of) == Some(Unmarked::of(q))
    }

    /// The line that brings `name` in from the module that a `use` line of this file names as `q`.
    pub(super) fn line_bringing(&self, q: &str, name: &str) -> crate::message::Import {
        let whole = (self.taken_from.get(&Unmarked::of(q))).map_or(q, |e| e.module.as_str());
        let line = crate::message::Import::of(whole, name);
        match self.applied_as_written(q, name) {
            Some((applied, _)) => line.by_the_path_as_written(&applied),
            None => line.by_the_path(q),
        }
    }

    /// The module's path in the advised line, if not `q`; and whether the file has a list of names that begins so. It is copied from a line whose names hold here, and that applies the
    /// module or goes through the name of a line that does. It is `(a.b …)` if that line has a line break or arguments that fit no `from` line, or if `name` needs arguments that no line gives.
    pub(super) fn applied_as_written(&self, q: &str, name: &str) -> Option<(String, bool)> {
        let table = self.taken_from.get(&Unmarked::of(q));
        let module = table.map_or(q, |e| e.module.as_str());
        let lacks = |e: &ModuleExports| match self.asked.passes_of_a_late_row(e, name) {
            Some(passes) => !passes.all_given(),
            None => (self.asked.named(e, name).iter())
                .any(|row| !self.levels_passed(e, row).all_given()),
        };
        let path = |u: &cst::UseDecl| u.tree.span_tokens().0;
        let late =
            || (self.frames.lines().flat_map(|it| &it.read)).filter(|it| it.1.module == module);
        let is_late = |u: &cst::UseDecl| late().find(|it| std::ptr::eq(it.0, u));
        let applies = |u: &cst::UseDecl, leaf: &cst::UseLeaf| {
            let whole = self.path_from_a_library_on(leaf).0;
            let rest = &leaf.whole(self.src, self.toks)[self.text(path(u)).len()..];
            whole.strip_suffix(rest).map(Unmarked::of) == Some(Unmarked::of(q))
        };
        // (a line that gives terms counts once it has been read)
        let takes = |u: &&cst::UseDecl| match is_late(u) {
            Some((_, table)) => !lacks(table),
            None => u.leaves(false, false).iter().any(|leaf| match &u.applied {
                Some(it) => it.levels.is_some() && applies(u, leaf),
                None => !table.is_some_and(|e| lacks(e)) && self.stands_in_a_group_of(leaf, q),
            }),
        };
        let a_group = |u: &&cst::UseDecl| matches!(u.tree, cst::UseTree::Group { .. });
        let in_the_body = |u: &&cst::UseDecl| u.in_the_body;
        let header = || self.whole.use_lines().filter(takes);
        let line = (late().rev().map(|it| it.0).filter(in_the_body).find(takes))
            .or_else(|| header().find(a_group))
            .or_else(|| header().next());
        let written = |first: TokIx, last: TokIx| {
            &self.src[self.span(first).start as usize..self.span(last).end as usize]
        };
        let left_open = |path: &str| Some((format!("({path} …)"), false));
        let Some(u) = line else {
            let open = |e: &ModuleExports| lacks(e) && e.taken_at.is_empty();
            return match late().find(|it| open(&it.1)) {
                Some((u, _)) => left_open(written(path(u), path(u))),
                // (not in a term that a host hands over)
                None if self.mentioned.is_some() && open(table?) => left_open(&self.on_a_line(q)),
                None => None,
            };
        };
        let rooted = crate::token::behind_package(self.src, self.span(path(u)));
        let root = if rooted { "package." } else { "" };
        match &u.applied {
            Some(it)
                if written(it.open, it.close).contains('\n') || !it.fits_a_from_line(self.toks) =>
            {
                left_open(&format!("{root}{}", written(path(u), path(u))))
            }
            Some(it) if it.open == path(u) => {
                let applied = format!("({root}{})", written(it.open, it.close));
                Some((applied, a_group(&u)))
            }
            Some(it) => Some((written(it.open, it.close).to_string(), a_group(&u))),
            None => {
                let first = antt_text::show::first_name(self.text(path(u)));
                let applied =
                    (self.frames.qualifier(first)).is_some_and(|e| !e.taken_at.is_empty());
                (applied && !rooted || is_late(u).is_some())
                    .then(|| written(path(u), path(u)).trim_end_matches(".*"))
                    .map(|path| (path.to_string(), a_group(&u)))
            }
        }
    }

    /// The modules that `use` lines name, each with the path by which advice names it. A line below the header counts from there to the end of its block.
    pub(super) fn named_on_lines(&self) -> impl Iterator<Item = (&str, &Arc<ModuleExports>)> {
        let mut met = TextSet::default();
        let late = (self.frames.lines().flat_map(|it| &it.read))
            .map(|(_, table)| (table.module.as_str(), table))
            .filter(move |it| self.taken_from.of_module(it.0).is_none() && met.insert(it.0));
        self.taken_from.in_words().chain(late)
    }

    /// The line of the first declaration below `at` that declares `name`, in a named block around or at the file's top level: a signature, a `data` or a `record`.
    pub(super) fn declared_below(&self, name: &str, at: Span) -> Option<usize> {
        if let Some(line) = self.declared_below_in_a_block(name, at) {
            return Some(line);
        }
        // (the file's own tree: while a term that is read later is scoped, `self.cst` is that term's)
        let whole = self.whole;
        let named = |mut d: DeclId| {
            while let cst::Decl::Marked { inner, .. } = whole.decl(d) {
                d = *inner;
            }
            match whole.decl(d) {
                cst::Decl::Sig { name, .. } => Some(*name),
                cst::Decl::Data(d) => Some(d.name),
                cst::Decl::Record(r) => Some(r.name),
                _ => None,
            }
        };
        let t = (whole.file.iter().filter_map(|&d| named(d)))
            .find(|&t| self.text(t) == name && self.span(t).start >= at.end)?;
        Some(self.lines().line_col(self.src, self.span(t).start).0)
    }

    /// Does the file, or the term that is being read, bind or declare `name` somewhere ([`Cst::binds`]), or an operator that has it for
    /// a part, as `◌>◌` has `>`? An operator that neither begins nor ends with a hole does not count.
    #[cold]
    #[inline(never)]
    pub(super) fn is_the_files_own(&self, name: &str) -> bool {
        use antt_text::atoms::HOLE;
        let words = |t: TokIx| {
            let whole = self.text(t);
            let operator = whole.starts_with(HOLE) || whole.ends_with(HOLE);
            whole.split(HOLE).filter(move |_| operator).chain([whole])
        };
        let in_the_file = self.bound_in_the_file.get_or_init(|| {
            let all = std::cell::RefCell::new(crate::hash::TextSet::default());
            self.whole.binds(|t| {
                words(t).for_each(|word| _ = all.borrow_mut().insert(word));
                false
            });
            all.into_inner()
        });
        in_the_file.contains(name)
            || !std::ptr::eq(self.cst, self.whole)
                && self.cst.binds(|t| words(t).any(|word| word == name))
    }

    /// The message of a name that nothing binds, by [`Self::unbound_if_told`] alone. (Out of line, so that what it makes lies in no caller's frame.)
    #[cold]
    #[inline(never)]
    pub(super) fn is_not_in_scope(&self, text: &str) -> crate::message::Message {
        let what = Box::new(self.unbound_if_told(text));
        crate::message::Message::of(crate::matter::scope::Finding::NotInScope { what })
    }

    /// [`Self::is_not_in_scope`] of `text` at `at`. If the file declares the name below, that is told: a line that brings the name would be refused beside the declaration.
    #[cold]
    #[inline(never)]
    pub(super) fn is_not_in_scope_at(&self, text: &str, at: Span) -> crate::message::Message {
        let mut what = Box::new(self.unbound_if_told(text));
        if !self.refusals_are_untold()
            && let Some(line) = self.declared_below(text, at)
        {
            what.why = crate::matter::scope::Unbound::DeclaredFurtherDown { line: line as u64 };
        }
        crate::message::Message::of(crate::matter::scope::Finding::NotInScope { what })
    }

    /// The refusal of a name that nothing binds ([`Self::unbound`]), for a name in a term, or a mark's first word in a pattern, where the operators usable are those at `start`
    /// ([`Self::ops_at`]). When nothing better was found to say and the name can be cut at parts
    /// of such operators, with no letter or digit in them, into numerals and names in scope
    /// (`n+n`, `¬p`, `a≡n+1`; not `length-map`, a dash between declared names), it goes on with what to write if the operator was meant (at several parts, only if no name at hand is near). A fact about what is in
    /// scope; whether it was meant is the reader's to say (`lo≢mid` may be a lemma's name). Failing
    /// that, a name that begins `⟨` is told how antt's printed path abstraction is written, and `‹private` or `‹where-bound` what antt's mark for a private
    /// item, or for a `where`-bound function, is, and so `‹out`. Before any of these, a name that the file declares below `at`, where the name stands, is
    /// told so, and then a spelling from another language ([`crate::habits`]) that is not [`Self::is_the_files_own`] is told antt's way.
    /// (A numeral behind a minus is told so only if the cut does not serve, and a sign in front is cut off only where the text would then read.)
    /// Where all of that finds nothing to add, the message says what the name is if a goal showed it ([`Self::as_a_goal_shows_it`]), or gives the hint of [`crate::habits::NAMES`], or else advises the one
    /// name at hand that is nearest, if one is ([`Self::the_nearest_name`]). An option's word of a tactic's call is told besides what the option wants
    /// ([`Self::a_word_with_no_numeral`]).
    pub(super) fn not_in_scope_at(
        &self,
        text: &str,
        start: usize,
        at: Span,
    ) -> crate::message::Message {
        let what = Box::new(self.unbound_at(text, start, at));
        let finding = crate::matter::scope::Finding::NotInScope { what };
        crate::message::Message::of(finding)
    }

    /// Resolve a plain name occurrence (recording the resolution) and make its node, or `None` if
    /// it is not in scope (the caller may still read it as a section or bind it as a pattern
    /// variable).
    ///
    /// The node is made at `at` (the item's place: the name's own token, or the parentheses around
    /// it); the resolution is recorded at the name's token, which is also where every node of a
    /// rebuilt opened value stands.
    #[inline]
    pub(super) fn name(&mut self, t: TokIx, at: Span) -> SResult<Option<crate::build::Node>> {
        let (text, span) = (self.text(t), self.span(t));
        self.name_spelled(text, span, at, usize::MAX)
    }

    /// [`Self::name`] of the spelling `text`, whose occurrence is `span`, with only the first `among`
    /// locals in scope.
    pub(super) fn name_spelled(
        &mut self,
        text: &str,
        span: Span,
        at: Span,
        among: usize,
    ) -> SResult<Option<crate::build::Node>> {
        match self.named_spelled(text, span, at, among)? {
            Some(Named::Term(n)) => Ok(Some(n)),
            // (no item can follow here: the name is a call if the tactic has the shape with no place)
            Some(Named::Tactic(t)) => match t.shapes.iter().position(|s| s.places.is_empty()) {
                Some(shape) => {
                    let call = grp!(self).tactic(t.row, shape, span, Vec::new(), at);
                    Ok(Some(self.with_its_own_set(call, &t, span)))
                }
                None => self.err(span, Self::tactic_wants(text, t.shapes, 0)),
            },
            Some(Named::Part) => unreachable!("no module stands before it"),
            None => Ok(None),
        }
    }

    pub(super) fn refuse_a_bundle(&self, g: GlobalId, span: Span) -> SResult<()> {
        let entry = self.globals.get(g);
        if entry.kind != GlobalKind::Bundle {
            return Ok(());
        }
        let bundle = self.named_by(entry.name, &[]);
        self.finds(
            span,
            crate::matter::scope::Finding::BundleAsATerm { bundle },
        )
    }

    /// The tactic that `g` is, if it is one. Each name that means a tactic comes here, however it is written.
    pub(super) fn tactic_at(
        &self,
        g: GlobalId,
        site: Site,
        span: Span,
    ) -> SResult<Option<TacticAt>> {
        self.refuse_a_bundle(g, span)?;
        let entry = self.globals.get(g);
        let GlobalKind::Tactic(shapes, besides) = entry.kind else {
            return Ok(None);
        };
        if self.tactics_refused.contains(&g) {
            let tactic = self.named_by(entry.name, &[]);
            let found = crate::matter::scope::Finding::TacticThatTheFrontEndRefuses { tactic };
            return self.finds(span, found);
        }
        Ok(Some(TacticAt {
            row: g,
            shapes,
            options: besides.options,
            set: besides.set,
            site,
        }))
    }

    /// [`Self::name_spelled`] where a tactic's name may stand: at an item of a sequence.
    pub(super) fn named_spelled(
        &mut self,
        text: &str,
        span: Span,
        at: Span,
        among: usize,
    ) -> SResult<Option<Named>> {
        use crate::names::NameRef;
        if let Some((_, l)) = self.locals.lookup_among(text, among) {
            let var = l.var;
            let (site, kind) = (self.site(l.site), l.kind);
            self.record(span, site, ResKind::Local(kind));
            return Ok(Some(Named::Term(self.group_mut().local(var, at))));
        }
        self.refuse_hidden(text, text, span)?;
        if let Some(p) = self.lookup_pending(text) {
            let (tok, kind) = (p.tok, p.kind);
            // a constructor of the declaration being scoped, met in a pattern, is a pattern
            let s = self.site(self.span(tok));
            self.record(span, s, kind);
            return Ok(Some(Named::Term(
                self.group_mut().sibling(NameRef::of_name_tok(tok), at),
            )));
        }
        if let Some(v) = self.lookup_frames(text) {
            return Ok(Some(Named::Term(match v {
                Visible::Global(g) => {
                    let (to, kind) = (self.globals.for_the_editor(g), self.global_res_kind(g));
                    self.record(span, to, kind);
                    if let Some(it) = self.tactic_at(g, to.site, span)? {
                        return Ok(Some(Named::Tactic(it)));
                    }
                    let passes = self.frames.passes(text, g);
                    self.group_mut().global_at(g, passes, at)
                }
                Visible::Cons(cs) => {
                    // one row per candidate: which one is meant is the elaborator's to say
                    for site in self.con_sites(&cs) {
                        self.record(span, site, ResKind::Con);
                    }
                    self.group_mut().constructor_ref(cs, at)
                }
                Visible::Where(tok) => {
                    let s = self.site(self.span(tok));
                    self.record(span, s, ResKind::Lifted);
                    self.group_mut().where_ref(NameRef::of_name_tok(tok), at)
                }
                // an opened name: the field projected from the opened value, `t'.f`
                Visible::Opened(k) => {
                    let name = self.opened[k as usize].name;
                    self.record_opened(k, span);
                    let v = self.openee_term(k, span);
                    self.group_mut().proj(v, NameRef::of_name_tok(name), at)
                }
                Visible::Ambiguous(gs) => {
                    // which modules: the qualifiers whose export sets hold each candidate (the
                    // prelude's count as `Prim`)
                    let mut from: Vec<String> = gs
                        .iter()
                        .map(|g| {
                            (self.header().qualifiers.sorted())
                                .find(|(_, e)| {
                                    (self.asked.all_of(e).names().iter()).any(|i| i.global == *g)
                                })
                                .map_or_else(
                                    || "?".to_string(),
                                    |(q, _)| Self::module_between_ticks(&q),
                                )
                        })
                        .collect();
                    from.sort();
                    from.dedup();
                    return self.err(span, format!("`{text}` is ambiguous: brought in from {} ({} declarations); write it qualified, or bring one of them in `as` another name", from.join(" and "), gs.len(), text = crate::names::shown(&text)));
                }
            })));
        }
        if self.level_index(text).is_some() {
            return self.finds_cold(span, |_| {
                crate::matter::scope::Finding::LevelParameterAsATerm {
                    name: Self::name_spelling(text),
                }
            });
        }
        Ok(None)
    }
}
