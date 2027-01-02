// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Imported syntax (`crate::plugin`), and antt as the guest of another front end's text (`crate::session::entry`).

use super::*;

impl<'a, 't> Scoper<'a, 't> {
    /// A `using` item marked `syntax`: the module must export it as that. (Every import stands above
    /// the first declaration, which is where the lexer looks for marked items: so it
    /// has read the text below with this pair in force.)
    pub(super) fn import_syntax(
        &mut self,
        i: &ImportWords<'_>,
        it: &ImportItem<'_>,
        exports: &Arc<ModuleExports>,
    ) -> SResult<()> {
        use crate::matter::scope::Finding;
        let name = it.name.text;
        // (what a plug-in says of its module is held whole)
        let exports = &Arc::clone(exports);
        // (what a finding here holds of the line; `rows`: the rows for items that answer to the name)
        let leaf = |s: &Self, rows: &[&Import]| {
            // (where a row for an item answers to it, it is an ordinary name)
            let asked = match rows {
                [] => Self::name_of_syntax(name),
                rows => s.named_by(name, rows),
            };
            s.leaf_read(i, it, exports, exports, asked)
        };
        if !self
            .asked
            .all_of(exports)
            .syntax()
            .iter()
            .any(|s| s == name)
        {
            let rows = self.asked.named(exports, name);
            let leaf = leaf(self, &rows);
            let finding = match (rows.is_empty(), self.asked.all_of(exports).syntax()) {
                (false, _) => Finding::NameAsSyntax { leaf },
                (true, []) => Finding::NoSyntax { leaf },
                (true, all) => Finding::NoSuchSyntax {
                    leaf,
                    has: (all.iter()).map(|s| Self::name_of_syntax(s)).collect(),
                },
            };
            return self.finds(it.name.at, finding);
        }
        // (of a written line the lexer has asked this already)
        let local = it.local();
        let Some(shape) = crate::plugin::shape(local.text) else {
            return self.finds(
                local.at,
                Finding::CannotNameSyntax {
                    leaf: leaf(self, &[]),
                    local: Self::name_of_syntax(local.text),
                },
            );
        };
        // (what the uses are known by: the word if there is one, which no two imports of a text share, and else the opener)
        let known_by = shape.word.unwrap_or(shape.open);
        (self.syntax).push((
            known_by.to_string(),
            Arc::clone(exports),
            name.to_string(),
            local.text.to_string(),
            local.at,
        ));
        Ok(())
    }

    pub(super) fn syntax_is_no_term(&self, export: &str, module: &str) -> String {
        format!(
            "`{export}` is syntax that module `{module}` exports, not a term: it cannot be named by itself, passed or applied in part; write it around a body, and to pass it as a function write a λ whose body uses it",
            module = crate::names::written(&self.mounts.written(module))
        )
    }

    /// The syntax whose uses are known by `word`, its word or else its opener. The lexer reads every `word` of the text as that syntax's. So if an operator here has it for a part
    /// too, one text has two meanings.
    fn syntax_opened_by(&self, word: &str) -> Lookup<(&Arc<ModuleExports>, &str)> {
        match self.syntax.iter().find(|(o, ..)| o == word) {
            None => Lookup::Nothing,
            Some(_) if self.ops_at(self.locals.len()).is_part(word) => Lookup::Several,
            Some((_, exports, export, ..)) => Lookup::One((exports, export)),
        }
    }

    /// The refusal of a use for which [`Self::syntax_opened_by`] finds an operator too.
    #[cold]
    fn opens_an_operator_too(&self, word: &str) -> String {
        use fixity::Operators;
        let here = self.ops_at(self.locals.len());
        let operators = here.with_part(word).into_iter();
        let operators = operators.map(|op| format!("`{}`", crate::names::shown(&here.name(op))));
        format!(
            "`{word}` begins a use of imported syntax, and is a name part of an operator in scope too ({}): bring one of them in `as` another name",
            Vec::from_iter(operators).join(", ")
        )
    }

    /// One use of imported syntax: the node that the exporting module's plug-in builds for it.
    /// Never inlined, as [`Self::item_qname`] is not.
    #[inline(never)]
    pub(super) fn syntax_use(&mut self, open: TokIx, body: TokIx, whole: Span) -> SResult<Node> {
        self.uses_met += 1;
        self.probe(whole)?;
        let opener = self.text(open);
        // (an opener with a word: `quote {`, the spaces as they are written)
        let known_by = opener.split(' ').next().unwrap_or(opener);
        let known_by = known_by
            .strip_suffix(['(', '{'])
            .filter(|w| !w.is_empty())
            .unwrap_or(known_by);
        let (exports, export) = match self.syntax_opened_by(known_by) {
            Lookup::One((exports, export)) => (Arc::clone(exports), export.to_string()),
            Lookup::Several => return self.err(whole, self.opens_an_operator_too(known_by)),
            // (the lexer took the pair from a header line, and a line that is refused stops the file)
            _ => {
                return self.internal(whole, format_args!("`{opener}` was read as the opener of imported syntax, and no import brought it in"));
            }
        };
        if self.pattern_mode {
            return self.finds_cold(whole, |_| crate::matter::scope::Finding::SyntaxInAPattern {
                syntax: Self::as_it_is_kept(&export),
            });
        }
        if self.text(body) == "◌" {
            return self.err(whole, self.syntax_is_no_term(&export, &exports.module));
        }
        let Some(plugin) = self.plugins.of_module(&exports.module).cloned() else {
            return self.internal(
                whole,
                format_args!(
                    "module `{}` exports syntax and the session has no plug-in for it",
                    crate::names::written(&exports.module)
                ),
            );
        };
        let file = self.module_name.clone();
        let body = self.span(body);
        let at = crate::plugin::Bracket {
            module: &exports.module,
            export: &export,
            file: file.as_deref(),
            src: self.src,
            written: self.src,
            whole,
            body,
        };
        let by = std::sync::Arc::new(crate::ast::ByPlugin {
            at: whole,
            export: export.clone(),
            module: exports.module.clone(),
            plugin: plugin.describe(),
        });
        // (a host's group may come with a misuse of the host's own, which stays where it is)
        let group = self.group_mut();
        let (clean, from) = (!group.is_misused(), group.nodes());
        // (it places what is made from here on, and nothing older)
        let floor = group.raise_floor(from);
        // (it is lent the group by `&mut`, and could leave another in its place)
        let lent = group.own().clone();
        let around = self.uses_at_work;
        self.uses_at_work = around + 1;
        let built = plugin.build(
            &at,
            &mut crate::plugin::Scope::new(
                self,
                Arc::clone(&exports),
                by.plugin.as_str().into(),
                whole,
                lent.clone(),
            ),
        );
        // (set, not counted down: a use within this one that a panic left has not counted itself off, if
        // the plug-in caught the panic)
        self.uses_at_work = around;
        if around == 0 {
            self.asked.after_a_refusal.set(false);
        }
        // what the plug-in got wrong is said as its fault, at the use, and not as antt's: here what
        // can be seen here, and the rest when the group is checked (`session/entry.rs`
        // `check_group`), which is told whose the nodes are
        let blame = |what: String| ScopeError {
            span: whole,
            message: by.blamed(what).into(),
            kind: ScopeErrorKind::Scope,
        };
        let swapped = *self.group_mut().own() != lent;
        let fault = if swapped {
            // (what antt has made so far means nothing in that group, and antt does not go on in it)
            self.group_mut().left_by_a_plugin(&by.plugin, whole);
            Some(blame(
                "left another group in the place of the one that antt lent it".into(),
            ))
        } else {
            self.group_mut().raise_floor(floor);
            self.group_mut()
                .made(from, crate::ast::Maker::Plugin(std::sync::Arc::clone(&by)));
            let misuse = self.group_mut().misuse().filter(|_| clean);
            misuse.map(|m| match m.kind {
                // (the one misuse that the text's author may have caused)
                crate::build::MisuseKind::TooDeep {
                    limit,
                    of: crate::build::Nested::Terms,
                } => ScopeError {
                    span: whole,
                    message: format!(
                        "deep nesting: the term that the plug-in ({}) gives for this use of `{}` nests deeper than {limit} levels, more than the checker's stack can follow (a limit of this build of the checker, not a judgment about the input: the same syntax written for a smaller term passes)",
                        by.plugin, by.export
                    )
                    .into(),
                    kind: ScopeErrorKind::ResourceLimit,
                },
                _ => blame(format!("misused the surface builder ({m})")),
            })
        };
        let sticks = self.sticks.take();
        // The report that is kept is the first one found. Every use around that one is refused with the
        // same report, whatever its plug-in made of the refusal that `Scope::term` handed it. A misuse
        // stays on the group until the outermost of them has returned, so none of them builds anything
        // more: the nodes made since the misuse are placeholders, and in a group without a misuse a
        // plug-in that had kept such a placeholder could place it.
        if let Some(fault) = self.use_at_fault.take().or(fault) {
            self.a_plugin_was_at_fault = true;
            if around > 0 {
                self.use_at_fault = Some(fault.clone());
            } else if clean && !swapped {
                // (a misuse on a group that was clean when the plug-in was called is a plug-in's)
                self.group_mut().take_misuse();
            }
            return Err(fault);
        }
        if let Some(refusal) = sticks {
            return Err(refusal);
        }
        match built {
            Ok(n) if self.group_mut().made_since(&n, from) => Ok(n),
            Ok(_) => Err(blame(
                "returned a node of another group, or one that it did not make for this use".into(),
            )),
            // (a body sees nothing of the text around it, so neither is anything wrong there)
            Err(r) if !(r.at.holds_in(self.src) && whole.covers(r.at)) => Err(blame(format!(
                "refused this at bytes {}..{}, which lie outside this use of its syntax, saying \"{}\"",
                r.at.start, r.at.end, r.message
            ))),
            Err(r) => Err(ScopeError {
                span: r.at,
                message: r.message,
                kind: r.kind,
            }),
        }
    }

    /// [`crate::plugin::Scope::group`].
    pub(crate) fn syntax_group(&mut self) -> &mut crate::build::Group<'t> {
        self.group_mut()
    }

    /// [`crate::plugin::Scope::local`].
    pub(crate) fn syntax_local(
        &mut self,
        name: &str,
        at: Span,
    ) -> Result<Option<Node>, crate::plugin::Refusal> {
        if !at.holds_in(self.src) {
            return Err(crate::plugin::Refusal::no_place(at));
        }
        let Some((_, local)) = self.lookup_local(name) else {
            return Ok(None);
        };
        let (var, site, kind) = (local.var, self.site(local.site), local.kind);
        self.record(at, site, ResKind::Local(kind));
        let from = self.group_mut().nodes();
        let n = self.group_mut().local(var, at);
        self.group_mut().made(from, crate::ast::Maker::Antt(at));
        Ok(Some(n))
    }

    /// [`crate::plugin::Scope::term`]: the stretch is lexed and parsed now, its tokens numbered on
    /// from the text's and its tree kept beside the text's, and scoped where the scope checker stands.
    /// `refused`: why antt reads nothing for the plug-in there, if it does not.
    pub(crate) fn syntax_term(
        &mut self,
        at: Span,
        refused: Option<Box<crate::message::Message>>,
    ) -> Result<Node, crate::plugin::Refusal> {
        let read = match refused {
            Some(why) => Err(crate::plugin::Refusal::new(at, *why)),
            None => self.read_a_plugins_term(at),
        };
        if let Err(refusal) = &read {
            self.a_plugin_was_refused(Some(refusal));
        }
        read
    }

    /// A call of [`crate::plugin::Scope`] has refused the plug-in something: a term, the end of a stretch of antt's text, a name. The plug-in may drop the
    /// refusal and go on, and nobody knows what it then leaves unasked. So something of the text counts as unread, and no leaf of its `use` lines
    /// is called unused. A refusal that says nothing of the text is not the plug-in's to drop ([`crate::plugin::Refusal::sticks`]). At a limit the check may have more
    /// stack left than this reading had, and so read further, so the reading counts as cut short ([`Scoper::met_a_limit`]), in a probe's contents too.
    pub(crate) fn a_plugin_was_refused(&mut self, refusal: Option<&crate::plugin::Refusal>) {
        if let Some(refusal) = refusal.filter(|it| it.sticks()) {
            self.at_a_limit |= refusal.kind == ScopeErrorKind::ResourceLimit;
            self.sticks.get_or_insert_with(|| refusal.clone().into());
        }
        self.uses.unread.set(true);
    }

    fn read_a_plugins_term(&mut self, at: Span) -> Result<Node, crate::plugin::Refusal> {
        if !at.holds_in(self.src) {
            return Err(crate::plugin::Refusal::no_place(at));
        }
        let guests = crate::token::Guests::new(&self.plugins, self.stack);
        let toks =
            crate::token::lex_stretch(self.src, at, &self.toks.syntax, self.lines(), guests)?;
        let toks = crate::layout::layout_term(self.src, toks)?;
        let (tree, e) = crate::parse::parse_term(self.src, &toks, self.toks.end(), self.stack)?;
        self.toks.grow(toks);
        let outer = std::mem::replace(&mut self.cst, self.whole.adopt(tree));
        // (they name expressions of the tree that stepped aside)
        let signatures = std::mem::take(&mut self.signatures);
        let from = self.group_mut().nodes();
        let gone_on_past = self.refusals_passed.len();
        // (A plug-in may make something else of a term that is refused, so here a refusal stays one, as it is outside a probe.)
        let passes = std::mem::take(&mut self.passes_unknown_members);
        let n = self.scoped(|s| s.term(e));
        self.passes_unknown_members = passes;
        self.group_mut().made(from, crate::ast::Maker::Antt(at));
        self.signatures = signatures;
        self.cst = outer;
        // (A reading that goes on has read the term to its end. The plug-in is told what the check that elaborates would tell it, since
        // it may make something else of a term that is refused: read another stretch, say.)
        // (What it is told of counts no more: a plug-in around this one hears only of what this one passes on.)
        if let Some(first) = self.refusals_passed.drain(gone_on_past..).next() {
            self.asked.after_a_refusal.set(true);
            // (the plug-in hears of the first refusal, and not of a limit at which the term then ended)
            self.at_a_limit |= matches!(&n, Err(e) if e.kind == ScopeErrorKind::ResourceLimit);
            return Err(first.into());
        }
        Ok(n?)
    }

    /// [`crate::plugin::Scope::antt`]; `within` is the use in hand.
    pub(crate) fn syntax_antt(
        &self,
        from: usize,
        until: &str,
        within: Span,
    ) -> Result<usize, crate::plugin::Refusal> {
        if !Span::at(from).holds_in(self.src) {
            return Err(crate::plugin::Refusal::no_place(Span::at(from)));
        }
        let guests = crate::token::Guests::new(&self.plugins, self.stack);
        let src = &self.src[..within.end as usize];
        Ok(crate::token::antt_end(
            src,
            from,
            until,
            &self.toks.syntax,
            guests,
        )?)
    }

    /// [`crate::plugin::Scope::name`].
    pub(crate) fn syntax_name(
        &mut self,
        name: &crate::names::Name,
        at: Span,
    ) -> Result<crate::names::NameRef<'t>, crate::names::NameRefused> {
        crate::names::stands_at(self.src, name, at)?;
        let tok = TokIx(self.toks.end());
        (self.toks).grow(crate::token::one_name_spelling(
            self.src,
            at,
            self.lines(),
            std::borrow::Cow::Borrowed(name.canonical()),
        ));
        Ok(crate::names::NameRef::of_name_tok(tok))
    }

    /// [`crate::plugin::Scope::generated`] and, with `given`, [`crate::plugin::Scope::given`]: a name
    /// that stands in no text, as [`crate::names::NameTable`] makes them. The
    /// scope checker holds the text's tokens shared and has no table, so the name is one more
    /// piece that the tokens grow by.
    /// `text` is the name's canonical spelling.
    pub(crate) fn syntax_unwritten(
        &mut self,
        text: &str,
        by: &std::sync::Arc<str>,
        anchor: Span,
        given: bool,
    ) -> Result<TokIx, crate::names::NameRefused> {
        crate::names::may_generate(self.src, text, anchor)?;
        let tok = TokIx(self.toks.end());
        let lines = self.lines();
        (self.toks).grow(crate::token::one_unwritten(
            self.src, text, by, anchor, given, lines,
        ));
        Ok(tok)
    }

    /// The id of the binder whose name is token `tok`.
    pub(crate) fn syntax_binder_id(&self, tok: TokIx) -> BinderId {
        self.toks.binder_id(tok)
    }

    /// The export set of a module that this text imports, by the name written; the prelude's too.
    /// (Not of all that an import here COULD name: `Prim.Axiom` is importable in every file.) It is handed to a plug-in, which may go
    /// through its rows: so all that it says counts ([`Asked::hands_over`]).
    pub(crate) fn syntax_available(&self, module: &str) -> Option<Arc<ModuleExports>> {
        let found = self.syntax_imported(module)?;
        self.asked.hands_over(found);
        Some(Arc::clone(found))
    }

    /// A plug-in asks for `name`, or for all, in the table of the exporter of the syntax in use or of a module that this imports. Such a table counts whole already. So the question is
    /// written down only where a part lacks rows ([`AskedOfView::in_vain`]).
    pub(crate) fn a_plugin_asks(&self, table: &ModuleExports, name: Option<&str>) {
        #[expect(clippy::disallowed_fields, reason = "it is written down just below")]
        let lacks_rows = table.hidden.lacks_rows();
        match name {
            Some(name) if lacks_rows => _ = self.asked.named(table, name),
            Some(_) => {}
            None => self.asked.may_miss(table),
        }
    }

    /// What such a module ([`Self::syntax_available`]) exports as `name`. The plug-in is handed the ids and no table, so only what the
    /// table says of that spelling counts ([`Asked::named`]).
    pub(crate) fn syntax_named(&self, module: &str, name: &str) -> Vec<GlobalId> {
        let rows = (self.syntax_imported(module)).map(|found| self.asked.named(found, name));
        rows.into_iter().flatten().map(|i| i.global).collect()
    }

    /// The export set of a module that this text imports, by the name written; the prelude's too. Nothing is written down.
    fn syntax_imported(&self, module: &str) -> Option<&Arc<ModuleExports>> {
        let found = self.available.get(module)?.as_ref().ok()?;
        // (By the name and the view, not by the address: a child's row for its parent has a table of its own if the child was made in this check, and the graph's if it was loaded.)
        let is_it = |it: &ModuleExports| (&it.module, it.whole) == (&found.module, found.whole);
        // (In a term that a front end hands over, a leaf that brings an item of the module counts too. A file's plug-in is lent only the modules that its lines bring.)
        let by_an_item =
            || self.mentioned.is_none() && (self.taken_from).any(|_, from| is_it(from));
        let imported = module == crate::session::PRIM_MODULE_NAME
            || self.frames.outward().any(|(at, f)| {
                let holds = |it: &str| self.frames.module_past(it, true).map(|it| it.0) == Some(at);
                (f.lines.qualifiers).any(|name, table| is_it(table) && holds(name))
            })
            || by_an_item();
        // (a use of the line that brought the module, with no name of the text behind it: [`Scoper::unused_leaves`])
        if imported {
            (self.asked.stepped_into.borrow_mut()).insert(found.module.clone());
        }
        imported.then_some(found)
    }

    /// [`crate::plugin::Scope::global`].
    pub(crate) fn syntax_global(&self, g: GlobalId) -> Option<&GlobalEntry> {
        self.globals.looks().whole_row(g)
    }

    /// [`crate::plugin::Scope::handed`].
    pub(crate) fn syntax_handed(&self, key: &str) -> Option<Var<'t>> {
        let found = self.handed.iter().rev().find(|(k, _)| k == key);
        found.map(|(_, var)| *var)
    }

    // ---- antt as the guest of another front end's text (crate::session::entry::Entry::term)

    /// A leaf of a `use` tree that a host's text holds, which comes with a term or is stated with the module: it is read as a leaf of a file's `use` line is
    /// ([`Self::words_of_a_leaf`], [`Self::import_line`]). Its first name is a library's. A glob is refused: it must name a module below the file's own, and
    /// this leaf stands in no file. `at`: where a leaf that no text wrote is reported.
    pub(crate) fn guest_use(
        &mut self,
        u: &crate::session::entry::GuestUse,
        at: Span,
    ) -> SResult<()> {
        use crate::session::entry::GuestBrings;
        let (whole, last) = (u.whole(), u.places.last().copied().unwrap_or(at));
        let whole = whole.as_str();
        if u.path.is_empty() {
            let no_names = "a leaf of a `use` tree has a path of no names (a bug in the front end)";
            return self.err(last, no_names.to_string());
        }
        if u.applied.as_ref().is_some_and(|it| it.1.is_same()) {
            let why = "a leaf for a term cannot be stated as `use a.b ..`: only a line of the module can (a bug in the front end)";
            return self.err(last, why.to_string());
        }
        let (syntax, rename) = match &u.brings {
            // (whoever lets globs in: mind how they meet what is opened outermost)
            GuestBrings::Glob => {
                return self.err(
                    last,
                    format!(
                        "the glob of `{}` is refused: a glob can stand only in the header of an antt file. List the names that are wanted",
                        crate::names::shown(&self.mounts.written(whole))
                    ),
                );
            }
            GuestBrings::Syntax { name, rename } => (Some(name), rename.as_deref()),
            GuestBrings::Module { rename } | GuestBrings::Item { rename } => {
                (None, rename.as_ref().map(crate::names::Name::canonical))
            }
        };
        let with_the_syntax = syntax.map(|name| format!("{whole}.{name}"));
        let leaf = Leaf {
            whole: with_the_syntax.as_deref().unwrap_or(whole),
            within: whole.len(),
            settled: 0,
            syntax: syntax.is_some(),
            alias: rename.map(|text| ImportWord::given(text, u.rename_at.unwrap_or(last))),
            at: last,
            public: false,
            unfoldable: false,
            form: match &u.brings {
                GuestBrings::Module { .. } => Some(LeafForm::Module),
                _ => Some(LeafForm::Item),
            },
            written: Some(if u.rooted { "package." } else { "" }),
            applied: Applied::given(&u.applied, last),
        };
        let place = |names: usize| u.places.get(names - 1).copied().unwrap_or(last);
        let plain = Unmarked::of(whole);
        let mut beginnings =
            std::iter::successors(Some(plain.characters()), |b| Some(b.rsplit_once('.')?.0));
        if !beginnings.any(|b| self.available.get(b).is_some()) {
            return self.err(
                last,
                format!(
                    "`{}`: no module that this path begins with is at hand for the term. The plug-in is to state the leaf in `BuiltModule::reads`, or its module among `BuiltModule::imports` (a bug in the plug-in)",
                    crate::names::shown(&self.mounts.written(whole))
                ),
            );
        }
        let line = self.words_of_a_leaf(&leaf, place)?;
        self.import_line(&line)
    }

    /// A leaf of a `use` line of the module itself, given as data, read as a written one is ([`Self::words_of_a_leaf`],
    /// [`Self::import_line`]): it makes a row of the module's table ([`Self::module_exports`]).
    /// `Ok`: whether it brought a module, and whether it brought an item. A line that does not say its form may have brought both.
    pub(crate) fn use_line(&mut self, u: &crate::session::entry::UseLine) -> SResult<(bool, bool)> {
        if (u.applied.iter()).any(|it| it.1.binder().is_some() || !it.1.has_no_later_let()) {
            let why = "a line of the module cannot take its arguments from a `let`: only a leaf for a term can (a bug in the front end)";
            return self.err(u.at, why.to_string());
        }
        // (a path is a string: where the module ends in it only the lookup knows. It is read as a file's is)
        let path = crate::token::name_spelled(&u.path);
        let alias = (u.rename.as_ref()).map(|y| ImportWord::given(y.canonical(), u.at));
        let leaf = Leaf {
            whole: &path,
            within: path.len(),
            settled: 0,
            syntax: false,
            alias,
            at: u.at,
            public: u.public,
            unfoldable: u.unfoldable,
            form: u.form,
            written: None,
            applied: Applied::given(&u.applied, u.at),
        };
        let line = self.words_of_a_leaf(&leaf, |_| u.at)?;
        self.leaf_brought = (line.qualifier.is_some(), false);
        self.import_line(&line)?;
        Ok(self.leaf_brought)
    }

    /// A name of the session that the host lends under a spelling of its choice: what an earlier group
    /// of its module declared, say. It is bound in the text's own block, where a declaration of the
    /// text's would be. So it hides whatever the imports bring under that spelling, an imported
    /// constructor (which a text's own constructor would share it with) and a module's qualifier of that first segment
    /// among them. Constructors of different types lent under one spelling overload, and an
    /// operator has the fixity that it is lent with. Lent twice it is lent once. Refused: two other
    /// things under one spelling, and one operator lent with two fixities, or with one and with
    /// none. (Any row can be lent, a field's too, which a text's own block never binds bare.) A
    /// refusal is reported at `at`.
    pub(crate) fn guest_global(&mut self, i: &Import, at: Span) -> SResult<()> {
        // (a row's spelling is a string, since a table's rows go out as they are: one that is lent comes from [`Import::lent`], or is a row)
        if let Err(e) = crate::names::spells_a_name(&i.spelling, at) {
            return self.err(at, e.why);
        }
        if atoms::has_a_hole(&i.spelling) && !crate::fixity::is_operator_name(&i.spelling) {
            return self.finds_cold(at, |_| {
                crate::matter::scope::Finding::LentUnderNoCanonicalSpelling {
                    given: Self::as_the_host_gave_it(&i.spelling),
                }
            });
        }
        let Some(row) = self.globals.looks().row(i.global) else {
            return self.finds_cold(at, |_| crate::matter::scope::Finding::LentGlobalIsNoRow {
                under: Self::name_spelling(&i.spelling),
            });
        };
        let lent = match row.kind {
            GlobalKind::Con { .. } => Visible::Cons(vec![i.global]),
            _ => Visible::Global(i.global),
        };
        let bound = self.lookup_blocks(&i.spelling);
        let again = match &bound {
            Some(Visible::Global(g)) => *g == i.global,
            Some(Visible::Cons(cs)) => cs.contains(&i.global),
            _ => false,
        };
        // (only the expected data type tells apart constructors that share a name)
        if let (false, GlobalKind::Con { sort }, Some(Visible::Cons(cs))) =
            (again, &row.kind, &bound)
            && (cs.iter()).any(
                |c| matches!(&self.globals.get(*c).kind, GlobalKind::Con { sort: s } if s == sort),
            )
        {
            return self.finds_cold(at, |s| {
                crate::matter::scope::Finding::TwoConstructorsOfOneTypeLent {
                    data_type: s.item_by_its_own_name(*sort),
                    under: Self::name_spelling(&i.spelling),
                }
            });
        }
        let refused = self.the_host_refuses(&i.spelling);
        if refused
            || matches!(lent, Visible::Global(g) if again && self.frames.passes(&i.spelling, g) != i.passes)
            || !again
                && (self.frames)
                    .bind_top(i.spelling.clone(), lent, &mut self.ops)
                    .is_err()
        {
            return self.finds_cold(at, |_| {
                crate::matter::scope::Finding::TwoThingsLentUnderOneName {
                    under: Self::name_spelling(&i.spelling),
                }
            });
        }
        self.frames.lines_mut(HEADER).imports.pass(i);
        self.guest_fixity(&i.spelling, i.fixity, bound.is_none(), at)
    }

    /// The fixity with which a name that the host lends or opens is read, if it is an operator's.
    /// `first`: nothing was bound under the name before. What joins a name that is bound (a second
    /// constructor) comes with the same fixity, or with none if that had none.
    fn guest_fixity(
        &mut self,
        name: &str,
        fixity: Option<Fixity>,
        first: bool,
        at: Span,
    ) -> SResult<()> {
        if !fixity::is_operator_name(name) {
            return Ok(());
        }
        match (first, fixity) {
            (true, None) => Ok(()),
            (true, Some(fixity)) => {
                // (a block keeps each fixity with the token that declares it: here one that stands in
                // no text)
                let tok = self.guest_token(name, at)?;
                (self.frames).declare_fixity(name.to_string(), fixity, tok, &mut self.ops);
                Ok(())
            }
            (false, _) if self.frames.fixity(self.frames.len() - 1, name) == fixity => Ok(()),
            (false, _) => {
                self.finds_cold(at, |s| crate::matter::scope::Finding::LentWithTwoFixities {
                    name: Self::name_spelling(name),
                    first: Self::fixity_declared(s.frames.fixity(s.frames.len() - 1, name)),
                    then: Self::fixity_declared(fixity),
                })
            }
        }
    }

    /// A token for `name`, which the host's scope gives as data and no text holds, anchored at `at`.
    pub(super) fn guest_token(&mut self, name: &str, at: Span) -> SResult<TokIx> {
        (self.syntax_unwritten(name, &"a front end's scope".into(), at, true)).map_err(|e| {
            ScopeError {
                span: at,
                message: e.why.into(),
                kind: ScopeErrorKind::Scope,
            }
        })
    }

    /// `open value use {field [as name], …}`, given as data: each name stands for the field
    /// projected from the value, built again at each use, with the fixity that the record declares
    /// for the field. The names are bound as a written `open` binds them, so they hide imports.
    /// That the value is of the record the caller has seen to ([`crate::session::entry::Entry::term`]). Call
    /// it after the variables are lent. A refusal is reported at `place`, or where the host's text writes
    /// the field's name or its rename, if the item says where; `at` is the term's place, where the tokens
    /// that stand for the fields' names are anchored.
    pub(crate) fn guest_open(
        &mut self,
        o: &crate::session::entry::GuestOpen,
        place: Span,
        at: Span,
    ) -> SResult<()> {
        let whole = place;
        for item in &o.using {
            let written = |at: Option<Span>| at.filter(|at| at.holds_in(self.src));
            let place = written(item.name_at).unwrap_or(whole);
            let crate::session::entry::Brings::Item { path, rename } = &item.brought;
            let [name] = &path[..] else {
                return self.finds_cold(place, |_| {
                    crate::matter::scope::Finding::OpenedFieldIsAPath {
                        given: Self::as_the_host_gave_it(&item.brought.name()),
                    }
                });
            };
            let field_name = name.canonical();
            let found =
                (self.globals.looks().field_of(o.record, field_name)).map(|field| {
                    match self.globals.get(field).kind {
                        GlobalKind::Field { fixity, .. } => (field, fixity),
                        _ => unreachable!("a field's row"),
                    }
                });
            let Some((field, fixity)) = found else {
                return self.finds_cold(place, |s| {
                    crate::matter::scope::Finding::RecordHasNoFieldThatAHostOpens {
                        record: s.item_by_its_own_name(o.record),
                        field: Self::label_spelling(field_name),
                    }
                });
            };
            let local = rename
                .as_ref()
                .map_or(field_name, |rename| rename.canonical());
            // (from here on what is refused is the name that the field gets)
            let place = match rename {
                Some(_) => written(item.rename_at).unwrap_or(whole),
                None => place,
            };
            // (as a written `open` holds the name that it binds: `Self::check_fresh`)
            self.check_usable_word(local, place)?;
            if self.lookup_local(local).is_some() {
                return self.finds_cold(place, |_| {
                    crate::matter::scope::Finding::OpenedNameIsALentVariable {
                        name: Self::name_spelling(local),
                    }
                });
            }
            let name = self.guest_token(field_name, at)?;
            self.opened.push(Opened {
                field: Some(field),
                name,
                head: OpenedHead::Global(o.value),
                projs: Vec::new(),
                labels: Vec::new(),
                written: None,
                untyped: false,
                of_a_clause: false,
            });
            let k = (self.opened.len() - 1) as u32;
            let bound =
                (self.frames).bind_top(local.to_string(), Visible::Opened(k), &mut self.ops);
            if bound.is_err() || self.the_host_refuses(local) {
                return self.finds_cold(place, |_| crate::matter::scope::Finding::OpenedAndLent {
                    name: Self::name_spelling(local),
                });
            }
            self.guest_fixity(local, fixity, true, at)?;
        }
        Ok(())
    }

    /// A variable that the host binds around the term: in scope under `name`, innermost last. It enters
    /// as a term variable: a host cannot lend a dimension or a cofibration variable. A refusal is
    /// reported at `at`; one that the text's author can mend, at the variable's own place, if it has one.
    pub(crate) fn guest_local(
        &mut self,
        name: &crate::names::Name,
        var: Var<'t>,
        at: Span,
    ) -> SResult<()> {
        let name = name.canonical();
        self.check_in_the_table(
            var,
            crate::matter::scope::HowAHostGaveAVariable::LentAs,
            &crate::names::shown(name),
            at,
        )?;
        // (as a binder that the text writes is held: `Self::check_bindable`; the elaborator's specification,
        // §2.4, R1. A lent global and an opened field are not, as a text's own declaration is not)
        if let Some(op) = {
            use fixity::Operators;
            let here = self.ops_at(self.locals.len());
            (here.with_part(name).first()).map(|op| here.name(*op).to_string())
        } {
            // (The words are for the author of the host's text, whose parameter and whose import these are.)
            let site = self.span(var.tok());
            let place = if site == Span::default() { at } else { site };
            return self.finds_cold(place, |_| {
                crate::matter::scope::Finding::LentVariableIsANamePart {
                    variable: Self::name_spelling(name),
                    operator: Self::name_spelling(&op),
                }
            });
        }
        self.locals.push(
            Local {
                name: Some(name.to_string()),
                site: self.span(var.tok()),
                kind: LocalKind::Term,
                module_param: false,
                op_fixity: false,
                var,
            },
            &mut self.ops,
        );
        Ok(())
    }

    /// Whether `name` means the lent `var` where the host's term begins, and if so whether it is the name of that variable's own binder.
    pub(crate) fn guest_means(&self, name: &str, var: Var<'t>) -> Option<bool> {
        let (_, local) = self.lookup_local(name)?;
        (local.var == var).then(|| self.text(var.tok()) == name)
    }

    /// The names of the prelude, whose table is `prim`, that mean something else in a host's term, by what is lent or brought for it, be it a part of an operator. (A definition that is called `Path` is taken for a
    /// library's own, which is the same type.)
    #[expect(
        clippy::disallowed_fields,
        reason = "the build's own table: it goes with the build, which every cached file states"
    )]
    pub(crate) fn covered_for_a_guest(&self, prim: &ModuleExports) -> Vec<String> {
        let covered = |i: &&Import| {
            let another = |g: GlobalId| {
                let a_path = || {
                    let row = self.globals.get(g);
                    row.name == "Path" && row.kind == GlobalKind::Def
                };
                g != i.global && !(i.spelling == "Path" && a_path())
            };
            match self.lookup_blocks(&i.spelling) {
                Some(Visible::Global(g)) => another(g),
                Some(_) => true,
                None if self.ops_at(usize::MAX).is_part(&i.spelling) => true,
                None if self.the_host_refuses(&i.spelling) => true,
                None => {
                    (self.header().imports.held_against(&i.spelling)).any(|m| another(m.global))
                }
            }
        };
        let covered = prim.names.iter().filter(covered);
        covered.map(|i| i.spelling.clone()).collect()
    }

    /// Whether the text that was read binds a variable `name` somewhere.
    pub(crate) fn has_bound(&self, name: &str) -> bool {
        self.bound.names.contains(name)
    }

    /// A path that the host lends ([`crate::session::entry::LentPath`]). A refusal is reported at `at`.
    pub(crate) fn guest_path(
        &mut self,
        (owner, name): (Option<Lent<'t>>, &str),
        (lent, fields): (Lent<'t>, Vec<String>),
        at: Span,
    ) -> SResult<()> {
        use crate::matter::scope::{Finding, HowAHostGaveAVariable::LentAs};
        let under = || Self::as_it_is_kept(name);
        match (owner, lent, name.split_once('.')) {
            (Some(_), ..) | (None, Lent::Refused(_), Some(_)) => {}
            (None, Lent::Refused(reason), None) => {
                self.names_alone.push(name.to_string());
                let (why, at) = (Hidden::ByTheHost(reason), HiddenAt::default());
                (self.hidden).hide(name.to_string(), why, at, &mut self.ops);
            }
            (None, _, Some((first, _))) => self.names_alone.push(first.to_string()),
            (None, _, None) => {
                return self.finds_cold(at, |_| Finding::LentBehindNoName { under: under() });
            }
        }
        match lent {
            Lent::Local(var) => {
                self.check_in_the_table(var, LentAs, &crate::names::shown(name), at)?
            }
            Lent::Global(g) if self.globals.looks().row(g).is_none() => {
                return self.finds_cold(at, |_| Finding::LentGlobalIsNoRow { under: under() });
            }
            Lent::Global(_) | Lent::Refused(_) => {}
        }
        let now = (lent, fields);
        match self.behind.insert((owner, name.to_string()), now.clone()) {
            Some(before) if before != now => self.finds_cold(at, |_| {
                Finding::TwoThingsLentUnderOneName { under: under() }
            }),
            _ => Ok(()),
        }
    }

    /// Whether `name` by itself is [`Lent::Refused`].
    pub(crate) fn the_host_refuses(&self, name: &str) -> bool {
        matches!(self.hidden.why(name), Some(Hidden::ByTheHost(_)))
    }

    /// A variable that the host hands, under `key`, to the plug-ins that build the term's uses of syntax ([`crate::session::entry::GuestScope::handed`]). It enters no
    /// scope. A refusal is reported at `at`.
    pub(crate) fn guest_handed(&mut self, key: &str, var: Var<'t>, at: Span) -> SResult<()> {
        self.check_in_the_table(
            var,
            crate::matter::scope::HowAHostGaveAVariable::HandedOverUnderTheKey,
            key,
            at,
        )?;
        self.handed.push((key.to_string(), var));
        Ok(())
    }

    /// Refuses a variable of a host's whose number lies past the end of the name table that came with the term. `given`, `name`: how the host gave it, and as what; `name` is printed as it comes.
    fn check_in_the_table(
        &self,
        var: Var<'t>,
        given: crate::matter::scope::HowAHostGaveAVariable,
        name: &str,
        at: Span,
    ) -> SResult<()> {
        if var.tok().0 >= self.toks.end() {
            return self.finds_cold(at, |_| {
                crate::matter::scope::Finding::VariableOfAHostPastTheNameTable {
                    name: Self::as_it_is_kept(name),
                    given,
                }
            });
        }
        Ok(())
    }

    /// The term `e` of this scope checker's tree, scoped into `group`, which is handed back with it.
    pub(crate) fn guest_term(
        &mut self,
        e: ExprId,
        group: crate::build::Group<'t>,
    ) -> (crate::build::Group<'t>, SResult<Node>) {
        let outer = self.begin_group(group);
        let n = self.scoped(|s| s.term(e));
        (self.end_group(outer), n)
    }
}
