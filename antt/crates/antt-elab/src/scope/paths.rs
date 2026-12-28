// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What a dotted name refers to, and the refusal of one that refers to nothing.

use super::*;

impl<'a, 't> Scoper<'a, 't> {
    /// The refusal of the dotted `name` where the nearest binding of its first name has no members, and so hides what stands further out:
    /// what that binding is, and how what it hides is written.
    /// `None` where the nearest binding has members, is a module or is ambiguous, where there is none, and for a path behind `package.`.
    pub(super) fn under_a_nearer_name(&self, name: Dotted<'_>) -> Option<crate::message::Message> {
        let nearer = self.nearest_has_no_members(name)?;
        let text = name.names;
        let (first, _) = text.split_once('.')?;
        let (shown, first) = (crate::names::shown(&text), crate::names::shown(&first));
        let mut why = crate::message::Message::from(format!(
            "`{shown}`: `{first}` is {nearer} here, and has no members"
        ));
        if let Some(written) = self.written_past_what_hides_it(text) {
            why.advise(format!("what `{first}` hides {written}"));
        }
        Some(why)
    }

    /// [`Self::not_had`], and how the field is written if a `*` brings one under the first name. If the loader was not asked for the module, that is said instead.
    #[cold]
    #[inline(never)]
    fn not_had_for_a_term(
        &self,
        module: &str,
        rest: &str,
        name: Dotted<'_>,
    ) -> crate::message::Message {
        let a_field = |it: &(_, _)| !name.rooted && self.came_by_a_star(it.0);
        let field = name.names.split_once('.').filter(a_field);
        let held = self.held(module);
        if held.is_none() && field.is_some_and(|it| Unmarked::of(it.0).characters() == module) {
            let module = crate::names::written(&self.mounts.written(module)).to_string();
            return format!(
                "`{name}`: the module `{module}` was not loaded, because this file stops further down"
            )
            .into();
        }
        let (mut why, told) = (
            self.not_had(module, rest, name),
            matches!(held, Some(Err(_))),
        );
        if let Some((first, rest)) = field.filter(|_| told && !self.pattern_mode) {
            let [first, rest] = [first, rest].map(|it| crate::names::shown(&it).to_string());
            why.advise_perhaps(format!("for the field, write `({first}).{rest}`"));
        }
        why
    }

    /// The dotted name `text` at `span` of a term, where the nearest binding of its first name has no members; `nearer` says in words what that
    /// binding is ([`Self::nearest_has_no_members`]). It is the projections from it, `r.f.g` as `((r).f).g`. The first name
    /// is read as it is by itself. Each label is a token made over its own place in the text.
    ///
    /// Where the name would be a path if the binding were not there, that is noted, with how the path is written: told if the group is
    /// refused, since whoever wrote `prog.Mem.P` under a variable `prog` may have meant the library.
    pub(super) fn projections(&mut self, text: &str, span: Span, nearer: &str) -> SResult<Node> {
        let mut segments = crate::token::segments(self.src, span);
        let first = segments.next().expect("a name has a segment");
        self.refuse_for_the_host(Dotted::plain(text), span)?;
        if let Some(lent) = self.lent_as(text).filter(|it| it.read > 1) {
            let (means, reached, fields) = (lent.means, lent.reached, lent.fields.to_vec());
            let read = segments.by_ref().take(lent.read - 1).map(|it| it.span);
            let read: Vec<Span> = std::iter::once(first.span).chain(read).collect();
            let [at, whole] = [reached, read.len()].map(|names| first.span.join(read[names - 1]));
            let mut head = match means {
                Lent::Global(g) => {
                    let (to, kind) = (self.globals.for_the_editor(g), self.global_res_kind(g));
                    self.record(at, to, kind);
                    self.refuse_a_bundle(g, at)?;
                    match self.globals.get(g).kind {
                        GlobalKind::Con { .. } => {
                            (self.group_mut()).constructor_written(vec![g], true, at)
                        }
                        _ => self.group_mut().global(g, at),
                    }
                }
                Lent::Local(var) => self.group_mut().local(var, at),
                Lent::Refused(_) => unreachable!("refused above"),
            };
            for field in fields {
                let field = crate::names::NameRef::of_name_tok(self.guest_token(&field, whole)?);
                head = self.group_mut().proj(head, field, whole);
            }
            return Ok(self.projected(head, segments, span));
        }
        let Some(Named::Term(head)) =
            self.named_spelled(&first.text, first.span, first.span, usize::MAX)?
        else {
            let first = crate::names::shown(&first.text);
            let mut why = crate::message::Message::from(format!(
                "`{}`: `{first}` is {nearer} here, and has no members",
                crate::names::shown(&text),
            ));
            if let Some(written) = self.written_past_what_hides_it(text) {
                why.advise(format!("what `{first}` hides {written}"));
            }
            return self.err(span, why);
        };
        let hidden = self.leaving_no_mark(|s| s.written_past_what_hides_it(text));
        let shown = crate::names::shown(&first.text);
        // (or the line that brought the first name went past a module of its spelling, which has the next)
        let beside = || {
            let next = text
                .split('.')
                .nth(1)
                .filter(|_| self.mentioned.is_some())?;
            let name = &*first.text;
            if self.lookup_local(name).is_some() || self.lookup_blocks(name).is_some() {
                return None;
            }
            let a_row = (self.passed_by.iter()).find(|(it, module, _)| {
                it == name
                    && (self.asked)
                        .for_what_only_a_refusal_tells(|| self.asked.has_a_row(module, next))
            });
            let a_child = || self.children_passed_by.iter().find(|(it, _)| it == name);
            let path = (a_row.map(|(_, _, path)| path)).or_else(|| Some(&a_child()?.1))?;
            let line = self.on_a_line(path);
            Some(format!("For the module `{shown}`, add `use {line}`"))
        };
        let further = hidden.map(|path| format!("What `{shown}` hides {path}"));
        let further = further.or_else(beside);
        let of_an_item = further.is_none() && self.lookup_local(&first.text).is_none();
        let further = further.or_else(|| self.noted_with_a_dash(text, of_an_item.then_some(1)?));
        if let Some(further) = further {
            let said = format!(
                "`{}` is read as a projection from `{shown}`, which is {nearer} here. {further}",
                crate::names::shown(&text),
            );
            if !self.patterns_read.iter().any(|p| p.said == said) {
                self.patterns_read.push(PatternRead {
                    at: span,
                    said,
                    there_only: false,
                    always: false,
                    of_a_constant: None,
                    constructor: None,
                });
            }
        }
        Ok(self.projected(head, segments, span))
    }

    /// [`Self::with_a_dash`] for a note on a projection, of `text` as far as the name behind its dot number `dot`, counted from one.
    fn noted_with_a_dash(&mut self, text: &str, dot: usize) -> Option<String> {
        let end = text
            .match_indices('.')
            .nth(dot)
            .map_or(text.len(), |it| it.0);
        let advice = self.leaving_no_mark(|s| s.with_a_dash(&text[..end]))?;
        let advice = crate::message::antt_syntax::parts(advice.as_slice());
        Some(advice.replacen("did", "Did", 1))
    }

    /// How far `text` is read by the paths that a host lends ([`Self::guest_path`]): one name, if nothing is lent behind the first. Nothing stands behind a path that ends in a field.
    pub(crate) fn lent_as(&self, text: &str) -> Option<LentAs<'_, 't>> {
        if self.behind.is_empty() {
            return None;
        }
        let names: Vec<&str> = text.split('.').collect();
        let first = names[0];
        let refused = |it: Lent<'t>| matches!(it, Lent::Refused(_));
        let bound = self.lookup_blocks(first).is_some();
        // (the longest path from the name number `from` on that is lent behind `owner`, and where it ends)
        let behind = |owner: Option<Lent<'t>>, from: usize| {
            let lent = |n| {
                let (means, fields) = self.behind.get(&(owner, names[from..n].join(".")))?;
                (owner.is_some() || !bound || refused(*means)).then_some((*means, &fields[..], n))
            };
            (from + 1..=names.len()).rev().find_map(lent)
        };
        let (mut means, mut fields, mut read) = match (self.lookup_local(first), behind(None, 0)) {
            (Some((_, local)), _) => (Lent::Local(local.var), &[][..], 1),
            (None, Some(alone)) => alone,
            (None, None) => match self.lookup_frames(first)? {
                Visible::Global(g) => (Lent::Global(g), &[][..], 1),
                _ => return None,
            },
        };
        let (mut reached, mut a_member) = (read, None);
        while let Some(next) =
            behind(Some(means), read).filter(|_| fields.is_empty() && !refused(means))
        {
            if matches!(means, Lent::Global(g) if self.has_member(g, names[read])) {
                a_member.get_or_insert(read);
            }
            if next.0 != means {
                reached = next.2;
            }
            (means, fields, read) = next;
        }
        Some(LentAs {
            read,
            means,
            fields,
            reached,
            a_member,
        })
    }

    /// Refuses `name` if it begins with a path that is [`Lent::Refused`].
    pub(super) fn refuse_for_the_host(&self, name: Dotted<'_>, span: Span) -> SResult<()> {
        let lent = self.lent_as(name.names).filter(|_| !name.rooted);
        let Some((Lent::Refused(reason), read)) = lent.map(|it| (it.means, it.read)) else {
            return Ok(());
        };
        self.finds_cold(span, |s| {
            let path = Vec::from_iter(name.names.split('.').take(read)).join(".");
            let mut what = Box::new(s.unbound(&path));
            what.name = Self::name_spelling(&path);
            what.why = crate::matter::scope::Unbound::RefusedByTheHost { reason };
            crate::matter::scope::Finding::NotInScope { what }
        })
    }

    /// `of` with the projections `segments`, the rest of the dotted name at `span`.
    fn projected(
        &mut self,
        mut of: crate::build::Node,
        segments: impl Iterator<Item = crate::token::Segment<'a>>,
        span: Span,
    ) -> Node {
        for label in segments {
            let whole = Span::new(span.start as usize, label.span.end as usize);
            let tok = TokIx(self.toks.end());
            // (the token that the lexer makes of `.f` behind a bracket, dot and all, so that `r.f` and `(r).f` are one tree)
            let dotted = Span::new(label.span.start as usize - 1, label.span.end as usize);
            let mut one = crate::token::one_name(self.src, dotted, self.lines());
            let place = match label.kind {
                TokKind::Numeral(k) => Some(k),
                _ => atoms::as_a_place(&label.text),
            };
            one.toks[0].kind = place.map_or(TokKind::ProjName, TokKind::ProjNum);
            self.toks.grow(one);
            of = match place {
                Some(k) => self.group_mut().proj_n_written(of, k, tok, whole),
                // (a reserved word behind a dot is the label that it spells; the lexer refuses a numeral that is too large)
                None => {
                    let field = crate::names::NameRef::of_name_tok(tok);
                    self.group_mut().proj(of, field, whole)
                }
            };
        }
        of
    }

    /// What is found of the dotted `name`, in a term or on a line that wants a thing of one kind, if it is all a module's path: from a library's name, from a child of this module or from a
    /// module's qualifier on, through whatever rows.
    /// That is the tree's word ([`Self::by_the_tree`]): the file need not have that module, nor the module before the last name. So it would be untrue, or no help, to say that no
    /// module is found by what stands before the last name, or that the module there has no such name.
    ///
    /// `None`:
    /// - it is no such path;
    /// - the file may not name a module on the way: why not is told;
    /// - the walk led to no module, and its first name is a variable or a name in scope, as for [`Self::of_a_whole_path`];
    /// - it begins with `Prim` and is not `Prim.Axiom`, `Prim.Derive` or `Prim.Cof`: of those paths more is said ([`Self::of_prim`]).
    ///
    /// `led_to`: where the walk down the name has led, if it has led to a module: that module's whole name, and what is left of the name.
    pub(super) fn a_name_that_is_all_a_modules_path(
        &self,
        name: Dotted<'_>,
        led_to: Option<(&str, &str)>,
    ) -> Option<crate::matter::scope::Finding> {
        use crate::matter::scope::Finding;
        self.mentioned.as_ref()?;
        let names = name.names;
        let (first, rest) = names.split_once('.')?;
        let means_something_else =
            || self.lookup_local(first).is_some() || self.lookup_frames(first).is_some();
        let no_path = !name.rooted && led_to.is_none() && means_something_else();
        let below_prim = first == crate::session::PRIM_MODULE_NAME
            && !["Axiom", "Derive", "Cof"].contains(&rest);
        if below_prim || no_path {
            return None;
        }
        // (Where the walk has led to a module, by whatever names, a qualifier or a row among them, the name stands for what is left of it below that module. Else it begins at a child of
        // this module, or at the roots.)
        let (mut at, left) = match led_to {
            Some((module, left)) => (module.to_string(), Unmarked::of(left).to_string()),
            None => match self.own_child_named(first).filter(|_| !name.rooted) {
                Some(child) => (child, rest.to_string()),
                None => (first.to_string(), rest.to_string()),
            },
        };
        // (that each name is a child which the file may name is the tree's word: nothing is fetched for it)
        for next in left.split('.') {
            match self.by_the_tree(&at, next, true) {
                ByTheTree::AChild => at = format!("{at}.{next}"),
                _ => return None,
            }
        }
        Some(Finding::NameIsAModule {
            written: Self::dotted_name(name),
            module: Box::new(self.module_by_its_name(&at)),
        })
    }

    /// The refusal of `name`, which is written behind `package` and is read as no path here: why not. Where something that is
    /// itself named `package` is at hand, a module that `use lib.package` brought, say, the refusal also says how that is written.
    pub(super) fn no_path_behind_package(&self, name: Dotted<'_>) -> crate::message::Message {
        let why = self.why_no_path_behind_package(name);
        // (one full stop stands before the next sentence)
        let stop = match crate::message::antt_syntax::parts(why.found()).ends_with('.') {
            true => "",
            false => ".",
        };
        let (mut why, stop) = match self.a_name_that_is_all_a_modules_path(name, None) {
            Some(a_module) => (crate::message::Message::of(a_module), "."),
            None => (why, stop),
        };
        let spelled = format!("{}.{}", crate::token::Rw::Package.spelling(), name.names);
        let so_named = Dotted::plain(&spelled);
        let at_hand = (self.asked).for_what_only_a_refusal_tells(|| {
            !matches!(self.path_begins(so_named), Begins::Nothing)
                || self.nearest_has_no_members(so_named).is_some()
        });
        if at_hand {
            why.append(format!(
                "{stop} What is named `package` here is written escaped: `{so_named}`"
            ));
        }
        why
    }

    /// The name `q`, under which a file has a module, as a text writes it, between backticks. (Out of line: its callers stand on a text's nest.)
    #[cold]
    #[inline(never)]
    pub(super) fn module_between_ticks(q: &Unmarked<'_>) -> String {
        format!("`{}`", crate::names::written(q.characters()))
    }

    fn why_no_path_behind_package(&self, name: Dotted<'_>) -> crate::message::Message {
        let Some((behind, last)) = name.names.rsplit_once('.') else {
            return format!(
                "`{name}`: behind `package.` stands the whole path of a module, and then a name of it: `package.lib.M.x`"
            )
            .into();
        };
        match self.mentioned {
            None => format!(
                "`{name}`: no module is found by the path `{behind}`: behind `package.` this text names only the modules that its import lines name",
                behind = crate::names::written(behind)
            )
            .into(),
            // (the loader's own reason, where it looked for the module and could not fetch it, or one on the way to it)
            Some(_) => match self.not_had_on_the_way(behind, last, true) {
                Some(not_had) => Self::barred(name, not_had),
                None => format!(
                    "`{name}`: no module is found by the path `{behind}`. Behind `package.` stands the whole path of a module: it begins with the name of this file's library, of a library that it declares as a dependency, or with `Prim`, and goes down by `mod` lines",
                    behind = crate::names::written(behind)
                )
                .into(),
            },
        }
    }

    /// Refuses the dotted `name` if its first name is being declared: that name has no members yet, and hides any module, library or import of its spelling.
    /// So too if it is [`Self::covered_below`], or the host refuses it (with no advice).
    /// The refusal says how the hidden path is written. A name behind `package`, or whose first name is a local variable or a child of this module that nothing hides, passes.
    /// `line`: `None` in a term. Otherwise the definitions that an `unfolding` line belongs to, which are not yet pending; empty after `unfold`.
    /// Call it after [`Self::path_begins`] on `name`. In a term the caller notes the reading; otherwise this does, only before refusing: by that note the loader fetches the module that the advice names.
    pub(super) fn refuse_behind_a_name_that_is_being_declared(
        &mut self,
        name: Dotted<'_>,
        span: Span,
        line: Option<&[TokIx]>,
    ) -> SResult<()> {
        let text = name.names;
        let first = text.split('.').next().unwrap_or(text);
        if self.lookup_local(first).is_some() || name.rooted {
            return Ok(());
        }
        // (before a dot a child comes first, also inside the definition of its spelling; a `where` function hides it, and so does an `open` line)
        let lifted = (self.lookup_pending(first)).is_some_and(|p| p.kind == ResKind::Lifted);
        let covered = self.covered_before_a_dot(text);
        let child = self.own_child_named(first).is_some() && !self.frames.a_table_has(first);
        if child && !lifted && covered.is_none() {
            return Ok(());
        }
        match (self.block_named(first)).filter(|_| !lifted && covered.is_none()) {
            Some((k, beside)) if self.is_below(k).is_some() => {
                let (_, member) = text.split_once('.').unwrap_or_default();
                if !beside.is_some_and(|it| self.has_member(it, member)) {
                    let line = self.line_below(k, span)?;
                    return self.finds_cold(span, |s| {
                        let a_value = match s.lookup_frames(first) {
                            Some(Visible::Global(g)) => s.globals.get(g).kind == GlobalKind::Def,
                            _ => false,
                        };
                        crate::matter::scope::Finding::PathBeginsAtABlockBelow {
                            written: Self::name_spelling(text),
                            block: Self::name_spelling(first).into(),
                            line,
                            project: a_value.then(|| Self::name_spelling(member).into()),
                        }
                    });
                }
            }
            // (a type may be declared beside it)
            Some((_, beside))
                if self.is_declared_beside_its_block(first)
                    && !beside.is_some_and(|it| self.has_member(it, &text[first.len() + 1..])) =>
            {
                return Ok(());
            }
            _ => {}
        }
        let declared = self.lookup_pending(first).is_some()
            || line.is_some_and(|below| below.iter().any(|b| first == self.text(*b)));
        if !declared && self.hidden.why(first).is_none() && covered.is_none() {
            return Ok(());
        }
        if line.is_some() {
            self.asked.was_the_reading_of(name, span);
        }
        let below = covered.filter(|_| !declared);
        let refused = self.refuse_hidden_as((first, text, span), false, below);
        let refused = refused.and_then(|()| {
            let why = format!(
                "`{text}`: `{first}` is being declared here, so `{first}.` names nothing here",
                text = crate::names::shown(&text),
                first = crate::names::shown(&first)
            );
            self.not_meant(first, span, why.into())
        });
        refused.map_err(|mut e| {
            let written = self.written_past_what_hides_it(text);
            if let Some(written) = written.filter(|_| !self.the_host_refuses(first)) {
                e.message.advise(format!(
                    "what `{}` hides {written}",
                    crate::names::shown(&first)
                ));
            }
            e
        })
    }

    /// If the path of which `begins` tells comes to a value and names are left: those names, `x.y` of `M.d.x.y`. Such a value is a definition. A constructor and a
    /// member have no fields: names behind those are refused as a path's.
    fn names_behind_a_value<'x>(&self, begins: &Begins<'x>) -> Option<&'x str> {
        let (Begins::Modules(_, rest, _) | Begins::Own(rest)) = begins else {
            return None;
        };
        let (item, labels) = rest.split_once('.')?;
        let value = match begins {
            Begins::Modules(table, _, _) if self.has_a_block(Some(table), item) => return None,
            Begins::Modules(table, _, _) => match self.asked.named(table, item)[..] {
                [row] if !self.asked.is_namespace(table, row) => row.global,
                _ => return None,
            },
            _ if self.has_a_block(None, item) => return None,
            _ => match self.frames.of_the_module(item)? {
                (_, Visible::Global(g)) if !self.globals.looks().is_namespace(*g) => *g,
                _ => return None,
            },
        };
        (self.globals.get(value).kind == GlobalKind::Def).then_some(labels)
    }

    /// A dotted name as an item of a sequence. A function of its own, never inlined: it recurses into
    /// nothing, and its messages' temporaries must not be in `seq_item`'s frame.
    #[inline(never)]
    pub(super) fn item_qname(&mut self, t: TokIx, span: Span) -> SResult<Named> {
        Ok({
            let name = self.dotted(t);
            let text = name.names;
            self.refuse_for_the_host(name, span)?;
            if !name.rooted
                && !self.pattern_mode
                && let Some(LentAs {
                    read: 2..,
                    a_member,
                    ..
                }) = self.lent_as(text)
            {
                if let Some((end, _)) = a_member.and_then(|n| text.match_indices('.').nth(n - 1)) {
                    return self.finds_cold(span, |_| {
                        crate::matter::scope::Finding::LentNameIsAMemberToo {
                            written: Self::dotted_name(name),
                            owner: Self::dotted_name(Dotted::plain(&text[..end])),
                        }
                    });
                }
                return Ok(Named::Term(self.projections(text, span, "")?));
            }
            let begins = self.path_read(name, span)?;
            if let Begins::Modules(table, rest, beside) = &begins
                && self.begins_an_operator((name, span), (table, rest), *beside)?
            {
                return Ok(Named::Part);
            }
            // (In a term a path ends at its first value, and the names behind that are projections: `M.d.x` is `(M.d).x`.)
            if !self.pattern_mode
                && let Some(labels) = self.names_behind_a_value(&begins)
            {
                let names = &text[..text.len() - labels.len() - 1];
                let mut segments = crate::token::segments(self.src, span).peekable();
                let last = segments.nth(names.matches('.').count() + usize::from(name.rooted));
                let end = last.expect("so many were read").span.end;
                let at = Span::new(span.start as usize, end as usize);
                let path = Dotted { names, ..name };
                // (A term that a front end hands over goes down no `mod` line, and no walk goes from a row to a mount at the top. To read the field there would
                // give the text a second meaning.)
                if let Begins::Modules(table, rest, _) = &begins
                    && let (Some((item, _)), Some((way, _))) =
                        (rest.split_once('.'), rest.rsplit_once('.'))
                    && (self.asked.is_beside_a_child(table, item)
                        || self.a_mount_lies_on(&format!("{}.{way}", table.module)))
                {
                    return self.finds_cold(span, |s| {
                        crate::matter::scope::Finding::PathGoesToAChildThatIsNotInReach {
                            written: Self::dotted_name(name),
                            definition: Self::dotted_name(path),
                            labels: Box::new(Self::dotted_name(Dotted::plain(labels))),
                            module: Box::new(s.module_had(table)),
                        }
                    });
                }
                let begins = self.path_read(path, at)?;
                if let Named::Term(value) = self.what_a_path_names(begins, path, at)? {
                    let mut said = format!(
                        "`{name}` is read as a projection from `{path}`, which is no module and has no members"
                    );
                    let dot = (!name.rooted).then(|| names.matches('.').count() + 1);
                    if let Some(dashed) = dot.and_then(|dot| self.noted_with_a_dash(text, dot)) {
                        said = format!("{said}. {dashed}");
                    }
                    let label = segments.peek().expect("names are left").span;
                    self.patterns_read.push(PatternRead {
                        at: at.join(label),
                        said,
                        there_only: true,
                        always: false,
                        of_a_constant: None,
                        constructor: None,
                    });
                    return Ok(Named::Term(self.projected(value, segments, span)));
                }
            }
            (self.what_a_path_names(begins, name, span)).map_err(|mut refusal| {
                if let Some(advice) = self.with_a_dash(text).filter(|_| !name.rooted) {
                    refusal.message.advise_perhaps(advice);
                }
                refusal
            })?
        })
    }

    /// What the dotted `name` at `span` of a term or a pattern begins with. (Above a declaration of the spelling a module's qualifier is meant. From the declaration's first line on the name
    /// hides it, as whatever a block binds does: [`Self::path_begins`].)
    fn path_read<'x>(&mut self, name: Dotted<'x>, span: Span) -> SResult<Begins<'x>> {
        let begins = self.path_begins(name);
        self.asked.was_the_reading_of(name, span);
        self.what_the_walk_met_covered_stands_at(span);
        self.refuse_behind_a_name_that_is_being_declared(name, span, None)?;
        Ok(begins)
    }

    /// What the dotted `name` at `span` means, which begins as `begins` says.
    fn what_a_path_names(
        &mut self,
        begins: Begins<'a>,
        name: Dotted<'a>,
        span: Span,
    ) -> SResult<Named> {
        Ok({
            let text = name.names;
            // what the name begins with says who reads the rest: `Q.f` and `Q.R.f` behind modules; `R.f`, a record's projection function; `Y.d`,
            // a data type's derived definition or its constructor
            if let Begins::Type(r, m, f) = begins
                && !f.contains('.')
            {
                let of = (r, false, self.frames.passes(m, r));
                let member = self.dotted_member(of, m, f, span, name);
                // (a pattern takes a constructor alone)
                let fits = |s: &Self, row: &Import| {
                    !s.pattern_mode
                        || matches!(s.globals.get(row.global).kind, GlobalKind::Con { .. })
                };
                Named::Term(member.map_err(|mut refusal| {
                    if let Some(way) =
                        self.the_way_to_a_module_of_that_name_which_has(r, m, f, &fits)
                    {
                        refusal.message.advise(way);
                    }
                    refusal
                })?)
            } else if let Begins::Modules(exports, rest, _) = begins {
                self.module_member(&exports, rest, span, name)?
            } else if let Begins::NotHad(module, rest) = begins {
                return self.err(span, self.not_had_for_a_term(&module, rest, name));
            } else if let Begins::Own(rest) = begins {
                self.own_member(rest, span, name)?
            } else {
                // no path is read here: why not, in words
                if name.rooted {
                    return self.err(span, self.no_path_behind_package(name));
                }
                let (m, _) = text.rsplit_once('.').expect("a qualified name has a dot");
                let first = m.split('.').next().unwrap_or(m);
                // (The nearest binding of the first name has no members, and hides what stands further out. In a term
                // the rest are projections from it. In a pattern none can stand.)
                if let Some(nearer) = self.nearest_has_no_members(name)
                    && !self.pattern_mode
                {
                    return Ok(Named::Term(self.projections(text, span, nearer)?));
                }
                if let Some(why) = self.under_a_nearer_name(name) {
                    return self.err(span, why);
                }
                let begins_so = Unmarked::of(first);
                if self.frames.qualifier(first).is_some() && self.has_members_here(first) {
                    return self.finds_cold(span, |_| {
                        crate::matter::scope::Finding::OwnItemHidesAModule {
                            written: Self::dotted_name(name),
                            own: Self::name_spelling(first),
                            module: Box::new(Self::name_spelling(begins_so.characters())),
                        }
                    });
                }
                if let Some(why) = self
                    .names_may_be_lent
                    .clone()
                    .filter(|_| !self.pattern_mode)
                {
                    return Ok(Named::Term(grp!(self).refused(why)));
                }
                // (as it is written: it may be no qualified name at all, `λ.n`)
                {
                    let text = span.text(self.src);
                    if let Some(a_module) =
                        self.a_name_that_is_all_a_modules_path(Dotted::plain(text), None)
                    {
                        return self.finds(span, a_module);
                    }
                    let (m, f) = text.rsplit_once('.').unwrap_or((text, ""));
                    use crate::matter::scope::FurtherOfADottedName as Further;
                    if !self.pattern_mode && (first == "_" || first.starts_with('?')) {
                        return self.nothing_before_the_dot(span, Further::AHoleOrABlank);
                    }
                    if let Some(path) = self.of_a_whole_path(m, f) {
                        use crate::matter::scope::WholePath;
                        let begins_nowhere = match &path {
                            WholePath::AModuleBarsIt { bars } => {
                                matches!(bars.why, WhyNot::NoSuchBeginning { .. })
                            }
                            other => !matches!(other, WholePath::OfTheModuleAtHand { .. }),
                        };
                        if begins_nowhere && let Some(further) = self.after_an_operator(text) {
                            return self.nothing_before_the_dot(span, further);
                        }
                        if begins_nowhere && let Some(known) = self.of_a_row_so_named(m, f) {
                            return self.nothing_before_the_dot(span, known);
                        }
                        if begins_nowhere
                            && let Some((at, refusal)) =
                                self.of_a_value_that_is_not_in_scope(name, span)
                        {
                            return self.err(at, refusal);
                        }
                        let path = Box::new(path);
                        return self
                            .nothing_before_the_dot(span, Further::MayBeAWholePath { path });
                    }
                    // (the whole path of a module that a `use` line names, behind a record or a data type of the file's own that is
                    // spelled like its library)
                    let first = text.split('.').next().unwrap_or(text);
                    let named = |cut: usize| {
                        let e = self.taken_from.get(&Unmarked::of(&text[..cut]))?;
                        Some((e.module.clone(), &text[cut + 1..]))
                    };
                    if self.has_members_here(first)
                        && let Some((module, rest)) =
                            text.rmatch_indices('.').find_map(|(cut, _)| named(cut))
                    {
                        return self.a_declaration_hides_the_library(span, first, &module, rest);
                    }
                    let ends_so = self.of_a_module_that_ends_so(m, f);
                    if let Some(known) = ends_so.or_else(|| self.of_a_row_so_named(m, f)) {
                        return self.nothing_before_the_dot(span, known);
                    }
                    // (`λx.x`, read as a qualified name)
                    let an_opener =
                        crate::habits::way_of_an_opener(m).is_some() && !self.is_the_files_own(m);
                    if an_opener {
                        let further = Further::AnOpenerOfAnotherLanguage;
                        return self.nothing_before_the_dot(span, further);
                    }
                    if let Some(further) = self.after_an_operator(text) {
                        return self.nothing_before_the_dot(span, further);
                    }
                    if let Some((at, refusal)) = self.of_a_value_that_is_not_in_scope(name, span) {
                        return self.err(at, refusal);
                    }
                    if let Some((field, rest)) = text.split_once('.')
                        && !self.pattern_mode
                        && self.came_by_a_star(name.names.split('.').next().unwrap_or(field))
                    {
                        let [field, rest] = [field, rest].map(Self::as_it_is_kept);
                        let further = Further::AFieldOfAStar { field, rest };
                        return self.nothing_before_the_dot(span, further);
                    }
                    return self.nothing_before_the_dot(span, Further::PerhapsABindersDot);
                }
            }
        })
    }

    /// For the refusal of `m.f`, where `m` is the item `item`, which the header or the prelude brings, and `f` is no member of it that can be named. If a `use`
    /// line of the file names a module whose last name is `m`, which has `f` as this file sees it: how that `f` is written. So too if the leaf that brought an item as `m` passed by
    /// a module of that spelling in the item's table ([`Self::passed_by`]). An item and a module may share a
    /// spelling, and behind it what is no member is looked for in the module: so the line to add, if the module can be brought under
    /// that name. But a member covers the module's name, also a field that this file may not name: there the path behind `package.`, if a line names the module, and else nothing.
    /// `fits`: whether the place where `m.f` stands can take such a row of the module's. If not, the line would not mend the name, and is not told.
    #[cold]
    #[inline(never)]
    pub(super) fn the_way_to_a_module_of_that_name_which_has(
        &self,
        item: GlobalId,
        m: &str,
        f: &str,
        fits: &dyn Fn(&Self, &Import) -> bool,
    ) -> Option<crate::message::Parts> {
        if m.contains('.') || self.lookup_blocks(m).is_some() || self.mentioned.is_none() {
            return None;
        }
        (self.asked).for_what_only_a_refusal_tells(|| {
            let has_it = |e: &ModuleExports| {
                let rows = self.asked.named(e, f);
                !rows.is_empty() && rows.iter().all(|row| fits(self, row))
            };
            let as_a_module = Unmarked::of(m);
            // (the module, and the path that leads to it where that is not its whole name)
            let named = (self.taken_from.in_words())
                .map(|(path, e)| (e, Some(path).filter(|path| *path != e.module)))
                .find(|(e, _)| Unmarked::of(&e.module).last() == as_a_module && has_it(e));
            let passed_by = || {
                (self.passed_by.iter())
                    .find(|(name, e, _)| name == m && has_it(e))
                    .map(|(_, e, path)| (e, Some(path.as_str())))
            };
            let (has_it, through_a_row) = named.or_else(passed_by)?;
            let q = has_it.module.as_str();
            let mounted = self.mounts.written(q);
            let (written, shown) = (crate::names::written(&mounted), crate::names::shown(&f));
            // (behind a row the module's own path may be closed to this file)
            let of_the_module = match through_a_row {
                Some(_) => format!("for the `{shown}` of the module of that name, "),
                None => format!("for the `{shown}` of the module `{written}`, "),
            };
            if self.has_member(item, f) {
                // (The path through the row would be read as the member again, and the module's own path may be closed to this file.)
                return (through_a_row.is_none())
                    .then(|| format!("{of_the_module}write `package.{written}.{shown}`").into());
            }
            let may_add = self.frames.qualifier_of(q).is_none()
                && self.frames.qualifier(as_a_module.characters()).is_none()
                && (self.row_spelled_for(RowFor::ModuleBrought(&as_a_module), Some(q))).is_none();
            may_add.then(|| {
                let line = crate::message::Import::module(q);
                crate::m![
                    format!("{of_the_module}add `"),
                    match through_a_row {
                        Some(path) => line.by_the_path(path),
                        None => line,
                    },
                    match self.frames.means(m).is_some_and(|it| it.at > FILE) {
                        true => "` in the block that brings the type",
                        false => "`",
                    }
                ]
            })
        })
    }

    /// The refusal of the dotted name at `span`: it begins with the whole path of `module`, which a `use` line names, and goes on with `rest`; but `first`, its first name, is a record or a data
    /// type of the file's own here.
    #[cold]
    #[inline(never)]
    fn a_declaration_hides_the_library<T>(
        &self,
        span: Span,
        first: &str,
        module: &str,
        rest: &str,
    ) -> SResult<T> {
        use crate::matter::scope::{Finding, HidesALibrary, PastWhatHidesIt};
        let text = span.text(self.src);
        // (a name under which a line has brought the module in, if that is not hidden too)
        let seen = |q: &str| !self.has_members_here(q);
        let brought_as = (self.frames.qualifiers().into_iter())
            .find(|(q, e)| e.module == module && !q.contains('.') && seen(q))
            .map(|(q, _)| q);
        let what = Box::new(HidesALibrary {
            name: Self::as_it_is_kept(text),
            first: Self::as_it_is_kept(first),
            module: self.module_by_its_name(module),
            rest: Self::as_it_is_kept(rest),
            write: match brought_as {
                Some(q) => PastWhatHidesIt::ByTheNameOfTheModule {
                    name: Self::name_spelling(q),
                },
                None => PastWhatHidesIt::AddALine {
                    add: Box::new(crate::message::Import::module(module).renamed("X")),
                },
            },
        });
        self.finds(span, Finding::DeclarationHidesALibrary { what })
    }

    /// In a term the dotted `name` may project from a value. If nothing binds its first name, and antt knows why or has a guess, that name is refused as it would be alone.
    /// No guess is made at a name with a capital, which is a module's or a type's as a rule, nor is anything said of a library's. Not in a term that a host hands over: the host knows
    /// what it lends behind a name.
    #[cold]
    #[inline(never)]
    fn of_a_value_that_is_not_in_scope(
        &self,
        name: Dotted<'_>,
        span: Span,
    ) -> Option<(Span, crate::message::Message)> {
        let first = name.names.split('.').next()?;
        let bound = self.lookup_local(first).is_some()
            || self.lookup_pending(first).is_some()
            || self.lookup_frames(first).is_some();
        let modules = (self.taken_from.in_words().map(|(_, table)| &*table.module))
            .chain(self.module_name.as_deref());
        let a_library = modules
            .into_iter()
            .any(|m| m.split('.').next() == Some(first));
        let untold = self.refusals_are_untold();
        if self.pattern_mode || bound || a_library || self.mentioned.is_none() || untold {
            return None;
        }
        let at = crate::token::segments(self.src, span).next()?.span;
        let what = Box::new(self.unbound_at(first, self.locals.len(), at));
        let nothing = matches!(what.why, crate::matter::scope::Unbound::NothingMoreIsKnown);
        let known = !nothing || (what.guess.is_some() && !first.starts_with(char::is_uppercase));
        let finding = crate::matter::scope::Finding::NotInScope { what };
        known.then(|| (at, crate::message::Message::of(finding)))
    }

    /// What is said of the dotted name `text` in a term, if its first name is the last part of an operator in scope.
    #[cold]
    fn after_an_operator(&self, text: &str) -> Option<crate::matter::scope::FurtherOfADottedName> {
        use fixity::Operators;
        let (part, rest) = text.split_once('.').filter(|_| !self.pattern_mode)?;
        let here = self.ops_at(self.locals.len());
        let ends = |op| here.name(op).rsplit(atoms::HOLE).next() == Some(part);
        here.with_part(part).into_iter().any(ends).then(|| {
            crate::matter::scope::FurtherOfADottedName::EndsAnOperator {
                part: Self::as_it_is_kept(part),
                rest: Self::as_it_is_kept(rest),
            }
        })
    }

    /// The refusal of the dotted name at `span`, before whose last dot nothing that has members is in scope, with what else is known of it.
    #[cold]
    #[inline(never)]
    fn nothing_before_the_dot<T>(
        &self,
        span: Span,
        further: crate::matter::scope::FurtherOfADottedName,
    ) -> SResult<T> {
        // (as it is written: it may be no qualified name at all, `λ.n`)
        let text = span.text(self.src);
        let (m, f) = text.rsplit_once('.').unwrap_or((text, ""));
        let what = Box::new(crate::matter::scope::NothingBeforeTheDot {
            name: Self::as_it_is_kept(text),
            before: Self::as_it_is_kept(m),
            last: Self::as_it_is_kept(f),
            further,
        });
        let finding = crate::matter::scope::Finding::NothingBeforeTheDotIsInScope { what };
        self.finds(span, finding)
    }

    /// For `m.f` where nothing is named `m`: if `m` is the last segment of a module that a `use` line names, and that has `f` as this file sees it, one way to write the item, which the
    /// module's table of exports holds. The whole path needs no new line; a built-in module's is not read. What stands further down the file is not known
    /// here, so the line to add is told with its condition.
    #[cold]
    #[inline(never)]
    fn of_a_module_that_ends_so(
        &self,
        m: &str,
        f: &str,
    ) -> Option<crate::matter::scope::FurtherOfADottedName> {
        use crate::matter::scope::{FurtherOfADottedName, ThroughTheModule};
        let (_, named_so) = self.taken_from.in_words().find(|(path, e)| {
            *path == e.module
                && Unmarked::of(path).last() == Unmarked::of(m)
                && self.asked.has_a_row(e, f)
        })?;
        let q = named_so.module.as_str();
        let free = |name: &str| {
            self.lookup_local(name).is_none()
                && self.lookup_pending(name).is_none()
                && self.lookup_frames(name).is_none()
                && self.frames.qualifier(name).is_none()
        };
        let library = q.split('.').next().unwrap_or(q);
        let may_add = self.frames.qualifier_of(q).is_none()
            && free(m)
            && self.row_spelled(m, Some(q)).is_none();
        let write = match self.name_for_the_module(q) {
            Some(name) => ThroughTheModule::BroughtInAs { name },
            None if library != "Prim" && free(library) && !self.own_scope().covers(library) => {
                ThroughTheModule::ByItsWholePath
            }
            None if may_add => ThroughTheModule::AddALine {
                add: Box::new(crate::message::Import::module(q)),
            },
            None => return None,
        };
        Some(FurtherOfADottedName::LastNameOfAModule {
            module: self.module_by_its_name(q),
            write,
        })
    }

    /// For `m.f` where nothing is named `m`: a module that a `use` line names has a row for `m`'s first name, from which rows lead to a module that has `f`. The line to add, or the name under which a line has brought it in.
    #[cold]
    #[inline(never)]
    fn of_a_row_so_named(
        &self,
        m: &str,
        f: &str,
    ) -> Option<crate::matter::scope::FurtherOfADottedName> {
        use crate::matter::scope::{FurtherOfADottedName, ThroughTheModule};
        let mut names = m.split('.');
        let first = Unmarked::of(names.next()?);
        let (path, through, row) = self.taken_from.in_words().find_map(|(path, e)| {
            let row = self.asked.module_named(e, &first)?;
            let below = |at, name| self.asked.module_named(at, &Unmarked::of(name));
            let last = (names.clone()).try_fold(row, |at, name| below(&at.table, name))?;
            (self.asked.has_a_row(&last.table, f)).then_some((path, e, row))
        })?;
        let (module, path) = (&row.table.module, format!("{path}.{}", row.spelling));
        if let Some(name) = self.name_for_the_module(module) {
            names.next().is_none().then_some(())?;
            return Some(FurtherOfADottedName::LastNameOfAModule {
                module: self.module_by_its_name(module),
                write: ThroughTheModule::BroughtInAs { name },
            });
        }
        let may_add = self.frames.qualifier_of(module).is_none()
            && !(self.whole.declares().into_iter()).any(|it| self.text(it) == first.characters())
            && (self.row_spelled_for(RowFor::ModuleBrought(&row.spelling), Some(module))).is_none();
        may_add.then(|| FurtherOfADottedName::AModuleOfANamedModule {
            through: self.module_by_its_name(&through.module),
            add: Box::new(crate::message::Import::module(module).by_the_path(&path)),
        })
    }

    /// The one name under which a line has brought the module `module` in, if nothing nearer hides it here.
    fn name_for_the_module(&self, module: &str) -> Option<crate::matter::NamedItem> {
        let (name, _) = (self
            .frames
            .qualifiers()
            .into_iter()
            .map(|it| (Unmarked::of(it.0), it.1)))
        .find(|(n, e)| {
            e.module == module
                && n.is_one_name()
                && self.lookup_local(n.characters()).is_none()
                && self.lookup_blocks(n.characters()).is_none()
        })?;
        Some(Self::name_spelling(name.characters()))
    }

    /// The module that stands in the way of the dotted name `m.f`, and why the file cannot have it. Going up from `m`, the first module that the file has
    /// ([`Self::held`]) decides: an `Err` is the answer, and an `Ok` means that the way was open as far as there, so `None`, whatever is wrong higher up. So
    /// `lib.A.Hid.Deep.t` is told of `lib.A.Hid`, whose `mod` line is not `pub`. Before `m`, all of `m.f` counts if it is an `Err`, `m` has two names or more and `f` is a name:
    /// behind a module with children and no text, the loader takes what is no child for a module ([`crate::session::tree`]). `rooted`: the name is written behind `package`.
    pub(super) fn not_had_on_the_way(
        &self,
        m: &str,
        f: &str,
        rooted: bool,
    ) -> Option<crate::message::NotHad> {
        let cannot_be_had = |module: String, why| crate::message::NotHad {
            mounts: self.mounts.clone(),
            module,
            why,
            said: crate::message::SaidOfAModule::CannotBeHad,
        };
        let m = Unmarked::of(m);
        let m = m.characters();
        // (The loader knows what lies below a child of this module by the child's whole name. Not behind `package`, where nothing of the file's own scope counts.)
        let (first, rest) = m.split_once('.').unwrap_or((m, ""));
        let m = match self.own_child_named(first).filter(|_| !rooted) {
            Some(child) if rest.is_empty() => child,
            Some(child) => format!("{child}.{rest}"),
            None => (self.mounts.whole(m)).map_or(m.to_string(), |(whole, _)| whole),
        };
        let whole = format!("{m}.{}", Unmarked::of(f));
        if m.contains('.')
            && f != "_"
            && let Some(Err(why)) = self.held(&whole)
        {
            return Some(cannot_be_had(whole, why.clone()));
        }
        let (module, held) = std::iter::successors(Some(&*m), |at| Some(at.rsplit_once('.')?.0))
            .find_map(|module| Some((module, self.held(module)?)))?;
        Some(cannot_be_had(module.to_string(), held.err()?.clone()))
    }

    /// The advice for `m.f` where `m` may be meant for the whole path of a module that is not to be had, or is that of the file's own module. (In a file's text the whole path of another module
    /// is read: [`Self::module_path`].) antt prints an item by such a path where no `use` line of the file brings it. `None` if `f` is empty, or if `m`'s first
    /// segment is a local or a name in scope; and if `m` has one segment, unless that one name is a module's whose check stopped, on the way to which a limit was met, or whose part cannot be used.
    #[cold]
    #[inline(never)]
    pub(super) fn of_a_whole_path(
        &self,
        m: &str,
        f: &str,
    ) -> Option<crate::matter::scope::WholePath> {
        use crate::matter::scope::WholePath;
        let first = m.split('.').next().unwrap_or(m);
        // (not one that was looked for and not found: most such names are meant for no module, and have hints of their own)
        let one_name_of_a_module_that_stopped = || {
            let stopped =
                |why: &WhyNot| matches!(why, WhyNot::Stopped { .. } | WhyNot::AtALimit { .. });
            let is_told = |why| stopped(why) || self.plugins.lack(m);
            self.mentioned.is_some() && matches!(self.held(m), Some(Err(why)) if is_told(why))
        };
        // (`h.symm.trans` with a local `h` is no path)
        if f.is_empty()
            || !(m.contains('.') || one_name_of_a_module_that_stopped())
            || self.lookup_local(first).is_some()
            || self.lookup_frames(first).is_some()
        {
            return None;
        }
        // (The own module of a term that a front end hands over: such a term names only the modules that its import lines name. In a file's text the own
        // path is read: [`Self::own_member`].)
        if self.module_name.as_deref() == Some(m) && self.lookup_blocks(f).is_some() {
            // (the front end has given the name to another item, so there is nothing to advise)
            if let Some(Visible::Global(g)) = self.lookup_blocks(f)
                && !self.is_declared_here_as(f, g)
            {
                return None;
            }
            let hidden = self.lookup_local(f).is_some()
                || matches!(
                    self.lookup_blocks(f),
                    Some(Visible::Where(_) | Visible::Opened(_))
                );
            return Some(WholePath::OfTheModuleAtHand {
                item: Self::as_it_is_kept(f),
                hidden,
            });
        }
        if self.mentioned.is_some() {
            // (the loader found the path in the text, and could not fetch a module on the way, or this file may not name it)
            return Some(match self.not_had_on_the_way(m, f, false) {
                Some(bars) => WholePath::AModuleBarsIt {
                    bars: Box::new(bars),
                },
                None => WholePath::OfNoModule {
                    path: Self::as_it_is_kept(m),
                },
            });
        }
        // A text that a front end hands over ([`Scoper::with_mentioned`]): a line has to name the module.
        // (a line that brings a name that already means something here is refused)
        let taken = |name: &str| {
            self.lookup_local(name).is_some()
                || self.lookup_pending(name).is_some()
                || self.lookup_frames(name).is_some()
                || self.frames.qualifier(name).is_some()
        };
        // (Given as data, as a front end gives its lines, that line is read whether `m` is a module or a data type or record in one. In a text a type stands in braces.)
        let last = m.rsplit('.').next().unwrap_or(m);
        // (the line writes the path as the text does, marks and all)
        let line =
            crate::message::Import::module(Unmarked::of(m).characters()).by_the_path_as_written(m);
        let last_name_is_taken = taken(last);
        Some(WholePath::WantsALine {
            path: Self::as_it_is_kept(m),
            item: Self::as_it_is_kept(f),
            add: Box::new(match last_name_is_taken {
                true => line.renamed("X"),
                false => line,
            }),
            // (what is taken is told as the text writes it; what is to be written, as it reads back)
            last_name: match last_name_is_taken {
                true => Self::as_it_is_kept(last),
                false => Self::name_spelling(last),
            },
            last_name_is_taken,
            first_name_is_the_last: last == first,
        })
    }

    /// A name nothing binds as written: a section of a usable operator, a pattern variable, or an
    /// error. A function of its own, never inlined, as [`Self::item_qname`] is.
    #[inline(never)]
    pub(super) fn item_unbound(&mut self, t: TokIx, start: usize, span: Span) -> SResult<SeqItem> {
        let text = self.text(t);
        let sections = self.ops_at(start).sections_of(text);
        if sections.len() > 1 {
            let names: Vec<String> = sections
                .iter()
                .map(|(i, _)| format!("`{}`", crate::names::shown(&self.ops.name(*i))))
                .collect();
            return self.err(span, format!("`{text}` is a section of more than one operator in scope ({}); write it as a λ", names.join(", ")));
        }
        Ok(if let Some((op, kept)) = sections.into_iter().next() {
            for part in atoms::atoms(text) {
                self.uses_the_operators_with_the_part(part);
            }
            SeqItem::Section { op, kept, span }
        } else if self.pattern_mode {
            self.bind_tok(t, LocalKind::Term)?;
            SeqItem::Operand(self.node(span, Tm::PatVar(t)))
        } else if let Some(why) = self.names_may_be_lent.clone() {
            let unknown = grp!(self).refused(why);
            self.operand(unknown, span)
        } else if let Some((_, why)) = (self.a_word_left_behind.clone()).filter(|it| it.0 == span) {
            return self.err(span, why);
        } else {
            return self.err(span, self.not_in_scope_at(text, start, span));
        })
    }
}
