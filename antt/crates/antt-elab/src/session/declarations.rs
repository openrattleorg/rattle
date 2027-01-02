// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The reports and rows of `open` lines, records, data types and `mutual` blocks.

use super::*;

impl Elaborating {
    /// After `group` has been admitted, if it is an `open` that was not refused and whose fields are not known yet: it came from a record, or it defines its value.
    /// The definition, if the kernel has it, or else the value is typed for them. That reads what the group's own elaboration has read, and leaves no report; a limit that it meets counts as felt.
    pub(super) fn find_the_fields_opened(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        (group, entered): (&Scoped, &[(TokIx, GlobalId)]),
        declared: &Declared,
        reports_before: usize,
    ) {
        if names_opened(group).is_empty()
            || self.fields_opened.is_some()
            || (self.decls[reports_before..].iter()).any(|d| d.status.is_rejected())
        {
            return;
        }
        // (a front end has said which record it is)
        if let ScopedKind::Open {
            record: Some(record),
            names,
            ..
        } = &group.kind
            && names.iter().all(|n| n.under.is_empty())
        {
            #[expect(
                clippy::disallowed_methods,
                reason = "the group's record has a read of each of these rows"
            )]
            let after_it = || scope.from(*record);
            let field = |n: &crate::scope::OpenedName| {
                let found = after_it().find(|(_, e)| {
                    matches!(e.kind, GlobalKind::Field { record: of, .. } if of == *record)
                        && e.name == tk.text(n.field)
                });
                crate::scope::FieldOpened {
                    fixity: None,
                    row: found.map(|it| it.0),
                    labels: Vec::new(),
                }
            };
            self.fields_opened = Some(names.iter().map(field).collect());
            return;
        }
        let mut asked = group.clone();
        if let ScopedKind::Open {
            openee, defines, ..
        } = &mut asked.kind
            && let (Some(_), [(_, defined)]) = (defines.take(), entered)
            && self.table.whether_it_waits_or_not(*defined).kernel != KernelRef::Unadmitted
        {
            let defined = crate::ast::Head::global(*defined);
            asked.ast.replace(*openee, crate::ast::Tm::Head(defined));
        }
        let before = (self.decls.len(), self.info.len(), self.filled.len());
        _ = self.admit_group(tk, scope, &asked, declared);
        let errors = self.decls.drain(before.0..).flat_map(|d| d.errors);
        let limits: Vec<Limit> = errors.filter_map(|e| e.limit).collect();
        limits.into_iter().for_each(|limit| self.feels(limit));
        self.info.truncate(before.1);
        self.filled.truncate(before.2);
        self.open_refused = false;
    }

    /// Where the group at hand stands, for what is said when the kernel refuses it after its elaboration. What only a task of an
    /// elaborator's knows is left out: the symbols of the body, and the bodies that the task has read. So no stuck eliminator is shown as a call.
    pub(super) fn place_here(&self) -> crate::elab::Place {
        self.stands_here.clone()
    }

    /// `answered`, with any refusal printed for the group at hand ([`crate::elab::Teller::tell`]).
    pub(super) fn told_here<T>(
        &self,
        answered: Result<T, antt_terms::Error>,
    ) -> Result<T, Refusal> {
        self.told_here_of(answered, crate::elab::Lent::default())
    }

    /// [`Self::told_here`] of the call that hands a data declaration over. `lent`: [`crate::elab::Teller::lent`].
    pub(super) fn told_here_of<T>(
        &self,
        answered: Result<T, antt_terms::Error>,
        lent: crate::elab::Lent<'_>,
    ) -> Result<T, Refusal> {
        answered.map_err(|refused| {
            let teller = crate::elab::Teller {
                table: &self.table,
                rec: &self.recorder,
                place: &self.place_here(),
                lent,
            };
            teller.tell(&self.globals, refused)
        })
    }

    /// Reports the block and enters its members.
    pub(super) fn finish_function_group(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        e: ElaboratedFunctionGroup<'_>,
        enter: &mut Enter<'_>,
    ) {
        let ElaboratedFunctionGroup {
            specs,
            failed,
            figs,
            mut built,
            admitted: by_the_core,
            choices,
        } = e;
        let owners = Owners::of(&specs, tk);
        // (A refusal of the kernel's that stands in a limit's place was put there after the task, which had named the first member for the limit.)
        let failed = match &built.result {
            Err(e) if e.cut_short.is_some() => owners.of_the_error(e),
            _ => failed,
        };
        let enter_all_unadmitted =
            |this: &mut Self, scope: &mut GlobalTable, enter: &mut Enter<'_>| {
                for (name, ..) in &specs {
                    enter(
                        scope,
                        &mut this.table,
                        *name,
                        GlobalKind::Def,
                        KernelRef::Unadmitted,
                        Vec::new(),
                        Vec::new(),
                    );
                }
            };
        let waiting = std::mem::take(&mut built.waiting);
        let block = (&specs[..], &owners, &waiting[..]);
        match built.result {
            Err(e) => {
                let told = (built.goals, built.notes, Vec::new());
                self.reject_a_block(&figs, tk, block, (failed, e), told);
                enter_all_unadmitted(self, scope, enter);
            }
            Ok(outs) if !built.goals.is_empty() || !built.unsolved.is_empty() => {
                // each goal and obligation is reported on the member it lies in; members with none share the status
                let mut goals_by = owners.dealt(std::mem::take(&mut built.goals), |g| g.span);
                let mut unsolved_by = owners.dealt(std::mem::take(&mut built.unsolved), |u| u.span);
                let first_open = (goals_by.iter().zip(&unsolved_by))
                    .position(|(goals, unsolved)| !goals.is_empty() || !unsolved.is_empty());
                let notes = std::mem::take(&mut built.notes);
                let mut notes_by = owners.notes_dealt(notes, first_open.expect("one of them is"));
                // (a member with neither shares the block's verdict: holes if any member has
                // one, else unsolved — as `has_holes` decides it for one declaration)
                let block_status = if goals_by.iter().all(Vec::is_empty) {
                    Status::Unsolved
                } else {
                    Status::HasHoles
                };
                // under `--allow-holes`, a block with holes and no undetermined implicit:
                // EVERY member is admitted by its own signature with no body (the signatures
                // settled before any body was touched), the holed ones and their siblings alike
                // (`outs` holds one entry per member exactly when every SIGNATURE stood on its
                // own — a hole or an open placeholder in one leaves it empty — which is also the
                // condition for admitting by signature)
                let assume = self.allow_holes
                    && block_status == Status::HasHoles
                    && unsolved_by.iter().all(Vec::is_empty)
                    && outs.len() == specs.len();
                let mut figs = figs;
                let holed: Vec<bool> = goals_by.iter().map(|g| !g.is_empty()).collect();
                let open: Vec<bool> = unsolved_by.iter().map(|u| !u.is_empty()).collect();
                // (the first member of which `which` is true, as a message states a name)
                let first = |which: &[bool]| {
                    (specs.iter().zip(which))
                        .find_map(|((n, ..), w)| w.then(|| crate::names::shown(tk.text(*n))))
                };
                let mut outs = outs.into_iter();
                let mut choices = choices.into_iter();
                for (j, (name, ..)) in specs.iter().enumerate() {
                    let out = outs.next();
                    let mut choice = choices.next().unwrap_or_default();
                    // Only the signatures stand when bodies have holes; discard body marks.
                    choice.body_choice = None;
                    let (gs, us) = (
                        std::mem::take(&mut goals_by[j]),
                        std::mem::take(&mut unsolved_by[j]),
                    );
                    let assumed = match (&out, assume) {
                        (Some(_), true) => {
                            let whose = (Some(self.kernel_prefix.clone()), tk.text(*name).into());
                            let (assumed, entry) = match by_the_core[j] {
                                it @ KernelRef::Def(d) => {
                                    (refining::standing(it), Some((d.0, whose)))
                                }
                                it => (refining::standing(it), None),
                            };
                            if let Some((d, entry)) = entry {
                                #[expect(
                                    clippy::disallowed_fields,
                                    reason = "it writes the group's own entry, as the group is admitted"
                                )]
                                self.table.assumed.insert(d, entry);
                            }
                            Some(assumed)
                        }
                        _ => None,
                    };
                    let mine = std::mem::take(&mut notes_by[j]);
                    let mine = with_what_is_shown(mine, &waiting, (&gs, &us, None));
                    let kref = if gs.is_empty() && us.is_empty() {
                        let mut rep = figs.sibling_report(
                            tk.text(*name).to_string(),
                            tk.span(*name),
                            block_status,
                        );
                        rep.note_each(mine);
                        let kref = rep.take_assumed(assumed);
                        // (a member with nothing open shares the block's fate: say where the hole
                        // is, and where what was not determined is)
                        let why = match (first(&holed), first(&open)) {
                            (Some(h), None) => Some(format!("the hole is in `{h}`")),
                            (None, Some(u)) => Some(format!("what was not determined is in `{u}`")),
                            (Some(h), Some(u)) => Some(format!(
                                "the hole is in `{h}`, and what was not determined is in `{u}`"
                            )),
                            (None, None) => None,
                        };
                        if let Some(why) = why {
                            rep.note(Note::new(
                                tk.span(*name),
                                NoteKind::WithItsBlock,
                                if rep.assumed {
                                    format!(
                                        "admitted by its signature with its `mutual` block: {why}"
                                    )
                                } else {
                                    format!("not admitted, with its `mutual` block: {why}")
                                },
                            ));
                        }
                        self.decls.push(rep.settled());
                        kref
                    } else {
                        let kref = self.has_holes(&figs, tk, *name, gs, us, mine, assumed);
                        figs = figs.of_a_sibling();
                        kref
                    };
                    let (skeleton, determined) =
                        out.map_or((Vec::new(), Vec::new()), |o| (o.skeleton, o.determined));
                    let g = enter(
                        scope,
                        &mut self.table,
                        *name,
                        GlobalKind::Def,
                        kref,
                        skeleton,
                        determined,
                    );
                    if choice.is_any() && kref != KernelRef::Unadmitted {
                        #[expect(
                            clippy::disallowed_fields,
                            reason = "it writes the group's own entry, as the group is admitted"
                        )]
                        self.table.choice_marks.insert(g, (kref, choice));
                    }
                }
            }
            Ok(outs) => {
                let mut notes_by = owners.notes_dealt(built.notes, 0);
                let mut reports = Vec::new();
                for (k, (name, ..)) in specs.iter().enumerate().rev() {
                    let figs = if k == 0 {
                        figs.clone()
                    } else {
                        figs.of_a_sibling()
                    };
                    let text = tk.text(*name).to_string();
                    let below = format!("{}.", self.cx().kernel_name(&text));
                    let mut rep = figs.report(text, tk.span(*name), Status::Admitted);
                    let its = |a: &mut AuxReport| k == 0 || a.name.starts_with(&below);
                    rep.auxiliary = built.auxiliary.extract_if(.., its).collect();
                    let mine = std::mem::take(&mut notes_by[k]);
                    rep.note_each(with_what_is_shown(mine, &waiting, (&[], &[], None)));
                    reports.push(rep.settled());
                }
                let mut choices = choices.into_iter();
                for (((name, ..), out), kref) in specs.iter().zip(outs).zip(by_the_core) {
                    let (table, kind) = (&mut self.table, GlobalKind::Def);
                    let g = enter(
                        scope,
                        table,
                        *name,
                        kind,
                        kref,
                        out.skeleton,
                        out.determined,
                    );
                    let choice = choices.next().unwrap_or_default();
                    if choice.is_any() && kref != KernelRef::Unadmitted {
                        #[expect(
                            clippy::disallowed_fields,
                            reason = "it writes the group's own entry, as the group is admitted"
                        )]
                        self.table.choice_marks.insert(g, (kref, choice));
                    }
                }
                self.decls.extend(reports.into_iter().rev());
            }
        }
    }

    /// Record a `mutual` block that is refused by `e`, in its member `failed`.
    fn reject_a_block(
        &mut self,
        figs: &Figures,
        tk: Toks<'_>,
        (specs, owners, waiting): (&[MemberSpec<'_>], &Owners<'_>, &[crate::report::Waits]),
        (failed, e): (usize, ElabError),
        (goals, notes, auxiliary): (Vec<Goal>, Vec<Note>, Vec<AuxReport>),
    ) {
        // (a goal on a refused member blames the author, and on a skipped one it does not: [`DeclReport::blame`])
        let skipped = e.kind == ElabErrorKind::DependsOnUnadmitted;
        let goals = owners.dealt(goals, |g| match skipped {
            true => owners.names[failed],
            false => g.span,
        });
        let mut told: Vec<_> = (goals.into_iter().zip(owners.notes_dealt(notes, failed))).collect();
        let (goals, notes) = std::mem::take(&mut told[failed]);
        let notes = with_what_is_shown(notes, waiting, (&goals, &[], Some(&e)));
        let mut rep = figs.rejected(tk, specs[failed].0, e, goals, notes);
        rep.auxiliary = auxiliary;
        self.decls.push(rep);
        let others = specs.iter().zip(told).enumerate();
        for (_, ((name, ..), (goals, notes))) in others.filter(|(j, _)| *j != failed) {
            let at = tk.span(*name);
            let mut rep = figs.sibling_report(tk.text(*name).to_string(), at, Status::Rejected);
            rep.note(Note::new(
                at,
                NoteKind::WithItsBlock,
                format!(
                    "refused with its `mutual` block: see `{}`",
                    crate::names::shown(&tk.text(specs[failed].0))
                ),
            ));
            rep.note_each(with_what_is_shown(notes, waiting, (&goals, &[], None)));
            rep.goals = goals;
            self.decls.push(rep.settled());
        }
    }

    /// Record a rejected declaration, with whatever goals were found before the error.
    pub(super) fn reject(
        &mut self,
        figs: &Figures,
        tk: Toks<'_>,
        tok: TokIx,
        e: ElabError,
        goals: Vec<Goal>,
        notes: Vec<Note>,
    ) {
        self.decls.push(figs.rejected(tk, tok, e, goals, notes));
    }
}
