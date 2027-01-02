// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A function's report and rows, once the core and the kernel have answered (`refining.rs`).

use super::*;

impl Default for Pending {
    fn default() -> Pending {
        Pending {
            kind: crate::report::DeclKind::Definition,
            signature: crate::report::Signature::Rejected,
            counters: DeclCounters::default(),
        }
    }
}

/// Whether this build audits the calls that it shows, wherever a normal form is computed to be shown ([`audit_shown_calls`]): one with debug
/// assertions, as for `crate::evacuate`'s audit. (A constant, and no `cfg` on the code: it compiles in every build, and a build without the audit drops it.)
pub(crate) const SHOWN_CALLS_ARE_AUDITED: bool = cfg!(debug_assertions);

/// How many calls [`audit_shown_calls`] has held against their eliminators, and how many it came to and could not hold. (Of the whole process.)
pub(crate) static SHOWN_CALLS_AUDITED: [std::sync::atomic::AtomicUsize; 2] =
    [const { std::sync::atomic::AtomicUsize::new(0) }; 2];

/// The most bytes of a computed form that is told beside a short quote ([`crate::elab::NfSide::told_beside`]).
pub(super) const MOST_TOLD_BESIDE: usize = 1024;

/// An entry of [`crate::elab::Shared::assumed`]: the kernel id, then the declaring module's kernel prefix and the
/// declared name.
pub(super) type AssumedEntry = (u32, (Option<String>, String));

/// A member of a `mutual` function block as the block's admission reads it: name token, type,
/// clauses, arena.
pub(super) type MemberSpec<'g> = (
    TokIx,
    crate::ast::TmRef,
    &'g [crate::scope::Clause],
    &'g crate::ast::Ast,
);

/// (name token, type, clauses, arena) for each member of a `mutual` block of functions.
pub(super) fn member_specs<'g>(members: &[&'g Scoped]) -> Vec<MemberSpec<'g>> {
    members
        .iter()
        .map(|m| match &m.kind {
            ScopedKind::Function { name, ty, clauses } => (*name, *ty, clauses.as_slice(), &m.ast),
            _ => unreachable!("all members are definitions"),
        })
        .collect()
}

impl<'g> Owners<'g> {
    pub(super) fn of(specs: &[MemberSpec<'g>], tk: Toks<'_>) -> Owners<'g> {
        let arenas = |(_, _, clauses, ast): &MemberSpec<'g>| {
            let (mut arenas, mut todo): (Vec<_>, Vec<&'g [crate::scope::Clause]>) =
                (vec![*ast], vec![*clauses]);
            while let Some(clauses) = todo.pop() {
                for g in clauses.iter().flat_map(|c| &c.where_) {
                    arenas.push(&g.ast);
                    if let ScopedKind::Function { clauses, .. } = &g.kind {
                        todo.push(clauses);
                    }
                }
            }
            arenas
        };
        Owners {
            names: specs.iter().map(|(name, ..)| tk.span(*name)).collect(),
            arenas: specs.iter().map(arenas).collect(),
            at_tickets: Default::default(),
        }
    }

    /// The member that has the arena of the number `tree`: what was made with that arena in hand is the member's
    /// ([`crate::elab::shows::meta::MadeIn`]). For what says no arena of the block, the member that the place `at` lies in.
    pub(super) fn of_what_was_made_in(&self, tree: u32, at: Span) -> usize {
        let has = |arenas: &Vec<&crate::ast::Ast>| arenas.iter().any(|a| a.tree() == tree);
        (self.arenas.iter().position(has)).unwrap_or_else(|| self.at(at))
    }

    /// The member whose the error `e` is: by the arena that it was raised in, where it says one.
    pub(super) fn of_the_error(&self, e: &ElabError) -> usize {
        match e.made_in() {
            Some(tree) => self.of_what_was_made_in(tree, e.span),
            None => self.at(e.span),
        }
    }

    /// `all`, by the member that each one's place lies in.
    pub(super) fn dealt<X>(&self, all: Vec<X>, at: impl Fn(&X) -> Span) -> Vec<Vec<X>> {
        let mut dealt: Vec<Vec<X>> = self.names.iter().map(|_| Vec::new()).collect();
        for x in all {
            dealt[self.at(at(&x))].push(x);
        }
        dealt
    }

    /// [`Self::dealt`]. A note on the block's run as a whole stands at the first member's name, and goes to the member `lead`.
    pub(super) fn notes_dealt(&self, notes: Vec<Note>, lead: usize) -> Vec<Vec<Note>> {
        self.dealt(notes, |n| match n.at == self.names[0] {
            true => self.names[lead],
            false => n.at,
        })
    }

    /// The member that the place `at` lies in. For what holds a place and nothing else: a goal, a note, an error that says no arena. In a text that is the last member
    /// whose name begins at or before the place. A ticket lies in nothing: it is the member whose name stands there, else the first that has a node there, else as the tickets' numbers go. (So
    /// where a host puts two members at one ticket, what is reported there is listed with the first. Whether the block is admitted does not go by this. Of a block that is
    /// refused, which member reads as rejected does.)
    pub(super) fn at(&self, at: Span) -> usize {
        let in_the_text = || self.names.iter().rposition(|name| name.start <= at.start);
        let is_a_ticket = |at: &Span| matches!(at.placed(), crate::span::Placed::Ticket(_));
        let at_tickets = || {
            // (the names first: what stands at a member's name is that member's, whoever else has a node there)
            let mut first: Map<Span, usize> = Map::default();
            for (member, name) in self
                .names
                .iter()
                .enumerate()
                .filter(|(_, at)| is_a_ticket(at))
            {
                first.entry(*name).or_insert(member);
            }
            for (member, arenas) in self.arenas.iter().enumerate() {
                let nodes = (arenas.iter())
                    .flat_map(|a| (0..a.len()).map(|k| a.span(crate::ast::TmRef(k as u32))));
                for place in nodes.filter(is_a_ticket) {
                    first.entry(place).or_insert(member);
                }
            }
            first
        };
        let found = match is_a_ticket(&at) {
            true => {
                (self.at_tickets.get_or_init(at_tickets).get(&at).copied()).or_else(in_the_text)
            }
            false => in_the_text(),
        };
        found.unwrap_or(0)
    }
}

impl Elaborating {
    pub(super) fn help_and_commit(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        mut outcome: Box<FunctionOutcome>,
        helped: Option<&Scoped>,
        enter: &mut Enter<'_>,
    ) {
        if let Some(group) = helped {
            let of = (&outcome.report, &mut *scope);
            let help = self.try_what_was_asked_for(tk, group, of);
            if let Some(help) = &help {
                let words = crate::report::unfolding_help_text(help);
                let at = outcome.report.span;
                (outcome.report).note(Note::new(at, NoteKind::UnfoldingHelp, words));
                // (The declaration was refused no more: a hint of a refusal that advises all that the runs added bears on it, and may lead it. So for each of the
                // declaration's refusals: the run got past them all. Not for one that leads with the line itself, which is shorter.)
                use crate::report::HelpOutcome::{Admitted, HolesLeft};
                let led = lead_with_the_line(help, &mut outcome.report.errors);
                if let Admitted | HolesLeft = &help.outcome {
                    let added: Vec<&str> = (help.added.iter())
                        .map(|asked| asked.definition.as_str())
                        .collect();
                    for refusal in outcome.report.errors.iter_mut().skip(usize::from(led)) {
                        refusal.message.adding(
                            || {
                                let unfolded = help.added.iter().map(found::asked_for).collect();
                                Some(crate::matter::Added::ATrialBoreTheHintOut { unfolded })
                            },
                            |message| message.a_trial_bore_the_hint_out(&added),
                        );
                    }
                    for refusal in &mut outcome.report.errors {
                        let why = crate::matter::WhyDropped::ATrialPassed;
                        refusal.message.adding(
                            || Some(crate::matter::Added::HintsOnUnfoldingDropped { why }),
                            crate::message::Message::drop_the_hint_on_native_operations,
                        );
                    }
                }
                // (The note says what to do about a native operation: the refusal's own hint would say it a second time. The note speaks for the first refusal.)
                if let (true, Some(first)) = (
                    help.waits_on_native_operations_alone(),
                    outcome.report.errors.first_mut(),
                ) {
                    let why = crate::matter::WhyDropped::TheNoteSaysWhatToDo;
                    first.message.adding(
                        || Some(crate::matter::Added::HintsOnUnfoldingDropped { why }),
                        crate::message::Message::drop_the_hints_on_unfolding,
                    );
                }
                // (nothing of the run is kept, so its error stands nowhere: a gate that goes by the mark hears it here)
                if let crate::report::HelpOutcome::NotKnown(why) = &help.outcome
                    && why.starts_with(crate::report::HELP_MET_A_BUG)
                {
                    let note = crate::report::internal_note(format_args!(
                        "antt ran this declaration again with what it asked for unfolded, and in that run {why}"
                    ));
                    (outcome.report).note(Note::new(at, NoteKind::Internal, note));
                }
            }
            outcome.report.unfolding_help = help;
            self.stand_in_if_refused(tk, group, &mut outcome);
        }
        self.commit_function(scope, *outcome, enter);
    }

    /// Under `--allow-holes`, a text's definition whose signature is a type and which was refused for its author's error, or left with an unsolved blank, is admitted by the signature alone.
    /// The signature is elaborated again by itself, so that nothing which the refused body solved is in it.
    #[inline(never)]
    fn stand_in_if_refused(&mut self, tk: Toks<'_>, group: &Scoped, outcome: &mut FunctionOutcome) {
        let r = &outcome.report;
        let ScopedKind::Function { .. } = &group.kind else {
            return;
        };
        if !self.refused_bodies_stand()
            || group.sealing.axiom
            || group.sealing.bundle
            || (r.status != Status::Rejected && r.obligations.is_empty())
            || r.signature != crate::report::Signature::Admitted
            || r.blame() != Blame::User
            || (r.errors.iter()).any(|e| e.at_a_limit() || e.blames_antt())
        {
            return;
        }
        let stands = self.signature_by_the_core(tk, group);
        self.stands_in(stands, outcome);
    }

    fn stands_in(&mut self, stands: FunctionOutcome, outcome: &mut FunctionOutcome) {
        if stands.report.status == Status::Axiom {
            (outcome.kernel, outcome.assumed) = (stands.kernel, stands.assumed);
            (outcome.skeleton, outcome.determined) = (stands.skeleton, stands.determined);
            outcome.choice = stands.choice;
            outcome.report.auxiliary = stands.report.auxiliary;
            outcome.report.assumed = true;
            let whole = format!("{}{}", self.kernel_prefix, outcome.report.name);
            self.table.refused_bodies_mut().insert(whole);
        }
    }

    /// Write into the session what the admission of a function declaration (one outside a `mutual`
    /// block) left ([`FunctionOutcome`]): the one place where such a function's report, hover
    /// information, row and `assumed` entry are written.
    fn commit_function(
        &mut self,
        scope: &mut GlobalTable,
        outcome: FunctionOutcome,
        enter: &mut Enter<'_>,
    ) {
        let FunctionOutcome {
            name,
            report,
            mut info,
            mut filled,
            kernel,
            skeleton,
            determined,
            assumed,
            choice,
        } = outcome;
        self.info.append(&mut info);
        self.filled.append(&mut filled);
        if let Some((d, entry)) = assumed {
            #[expect(
                clippy::disallowed_fields,
                reason = "it writes the group's own entry, as the group is admitted"
            )]
            self.table.assumed.insert(d, entry);
            if report.status == Status::Axiom {
                #[expect(
                    clippy::disallowed_fields,
                    reason = "it writes the group's own entry, as the group is admitted"
                )]
                self.table.axioms.insert(d);
            }
        }
        self.decls.push(report);
        let g = enter(
            scope,
            &mut self.table,
            name,
            GlobalKind::Def,
            kernel,
            skeleton,
            determined,
        );
        if choice.is_any() && kernel != KernelRef::Unadmitted {
            #[expect(
                clippy::disallowed_fields,
                reason = "it writes the group's own entry, as the group is admitted"
            )]
            self.table.choice_marks.insert(g, (kernel, choice));
        }
    }
}

impl Figures {
    /// Add what kernel tasks of the declaration took.
    pub(super) fn add_kernel(&mut self, took: Took) {
        self.steps.kernel = self.steps.kernel.saturating_add(took.steps);
        self.steps.largest_task.kernel = self.steps.largest_task.kernel.max(took.largest);
        self.steps.toil.kernel = self.steps.toil.kernel.max(took.toil);
        self.memory.and_the_kernels(&took);
    }

    /// The report of a rejected declaration, with whatever goals were found before the error.
    pub(super) fn rejected(
        &self,
        tk: Toks<'_>,
        tok: TokIx,
        e: ElabError,
        goals: Vec<Goal>,
        notes: Vec<Note>,
    ) -> DeclReport {
        self.rejected_unsettled(tk, tok, e, goals, notes).settled()
    }

    /// [`Figures::rejected`], for a caller that has more to put in before `settled`.
    fn rejected_unsettled(
        &self,
        tk: Toks<'_>,
        tok: TokIx,
        e: ElabError,
        goals: Vec<Goal>,
        notes: Vec<Note>,
    ) -> DeclReport {
        let mut rep = self.report(tk.text(tok).to_string(), tk.span(tok), Status::Rejected);
        rep.goals = goals;
        rep.errors = e.with_the_others();
        rep.note_each(notes);
        rep
    }

    /// The report of a declaration with holes or undetermined implicits, and what its row refers
    /// to: the definition admitted by its signature (`assumed`), if there is one.
    pub(super) fn with_holes(
        &self,
        tk: Toks<'_>,
        tok: TokIx,
        goals: Vec<Goal>,
        unsolved: Vec<crate::elab::meta::Unsolved>,
        notes: Vec<Note>,
        assumed: Option<Assumed>,
    ) -> (DeclReport, KernelRef) {
        let status = if goals.is_empty() && !unsolved.is_empty() {
            Status::Unsolved
        } else {
            Status::HasHoles
        };
        let mut rep = self.report(tk.text(tok).to_string(), tk.span(tok), status);
        rep.goals = goals;
        rep.obligations = unsolved;
        rep.note_each(notes);
        let kref = rep.take_assumed(assumed);
        (rep.settled(), kref)
    }

    /// The report of a sibling in a `mutual` block: the group's status under its own name
    /// (another member reports the steps and the errors).
    pub(super) fn sibling_report(&self, name: String, span: Span, status: Status) -> DeclReport {
        self.of_a_sibling().report(name, span, status).settled()
    }

    /// These figures without what the block took, which one member reports.
    pub(super) fn of_a_sibling(&self) -> Figures {
        let counters = DeclCounters::default();
        Figures {
            pending: Pending {
                counters,
                ..self.pending
            },
            ..Figures::default()
        }
    }

    /// The report of the declaration these figures are of; goals, errors and the rest for the
    /// caller to fill before `settled`. A data or record declaration is all signature: its
    /// signature state follows its status unless set already.
    pub(super) fn report(&self, name: String, span: Span, status: Status) -> DeclReport {
        use crate::report::{DeclKind, Signature};
        let signature = match (self.pending.kind, status) {
            (DeclKind::Data | DeclKind::Record | DeclKind::Set, Status::Admitted) => {
                Signature::Admitted
            }
            (
                DeclKind::Data | DeclKind::Record | DeclKind::Set,
                Status::HasHoles | Status::Unsolved,
            ) => Signature::HasHoles,
            (
                DeclKind::Data | DeclKind::Record | DeclKind::Set,
                Status::Rejected | Status::Skipped,
            ) if self.pending.signature != Signature::Admitted => Signature::Rejected,
            _ => self.pending.signature,
        };
        DeclReport {
            signature,
            steps: self.steps,
            spent: self.spent.clone(),
            // (of an admitted definition alone: a run that was refused later may have got as far as the analysis)
            block_use: (self.block_use.clone()).filter(|_| status == Status::Admitted),
            memory: self.memory,
            counters: self.pending.counters,
            ..DeclReport::new(name, self.pending.kind, span, status)
        }
    }
}

impl Elaborating {
    /// Record a declaration that elaborated but has holes or unsolved metavariables: reported,
    /// never submitted. Under `--allow-holes` it is entered by its signature alone (`assumed`),
    /// which the report then carries. Gives the kernel object to enter the name with.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn has_holes(
        &mut self,
        figs: &Figures,
        tk: Toks<'_>,
        tok: TokIx,
        goals: Vec<Goal>,
        unsolved: Vec<crate::elab::meta::Unsolved>,
        notes: Vec<Note>,
        assumed: Option<Assumed>,
    ) -> KernelRef {
        let (rep, kref) = figs.with_holes(tk, tok, goals, unsolved, notes, assumed);
        self.decls.push(rep);
        kref
    }

    /// The `depends_on_holes` and the `depends_on_axioms` of the reports from `from` on. Those are the
    /// declarations admitted by their signature alone, for their holes (`--allow-holes`) or as axioms, that what the kernel holds for each
    /// declaration RESTS ON: that it mentions, or that something it mentions rests on, in this
    /// module or another. It is read off the kernel's own mention lists. Names are as declared;
    /// one from another module carries that module's name, and so does one that the table lacks.
    /// `since`: where the table stood before those declarations were admitted; `None` looks every report up in the whole file.
    pub(super) fn settle_depends_on_holes(
        &mut self,
        from: usize,
        since: Option<crate::elab::RowMark>,
    ) {
        settle_depends_on_holes(
            &self.table,
            &self.globals,
            self.file,
            &self.kernel_prefix,
            &mut self.rests_on,
            &mut self.decls[from..],
            since,
        );
        let refused = &mut self.table.refused_bodies_mut();
        name_the_refused(refused, &self.kernel_prefix, &mut self.decls[from..]);
    }

    /// [`ModuleReport::rests_on`] of the modules of `own`, by the kernel items that they have brought since `mark` and those that they pass on.
    pub(super) fn axioms_under_its_own(
        &mut self,
        mark: usize,
        own: &dyn Fn(&str) -> bool,
        passed_on: &[antt_terms::globals::ItemRef],
    ) -> Vec<RestedOn> {
        let session = (&self.globals, &self.table);
        (self.rests_on).of_a_module(session, &own_since(session, mark, own), passed_on)
    }
}

/// For each kernel item asked about: the definitions with no body that it rests on, by kernel id.
/// An answer never changes, and the mentions have no cycle: the kernel refuses a term that names an
/// item not prepared before its own (`antt_terms::published::Bound`), and a `mutual` block is one
/// data item, or definitions that do not name each other. On a cycle one member's answer would lack
/// what the others rest on, so [`rests_on`] panics.
pub(super) type Known = std::sync::Arc<Answers>;

/// What [`Known`] shares. Walks side by side read it with no lock; two that ask for one item at once both work it out, and the first answer stays.
#[derive(Default)]
pub(super) struct Answers {
    /// by id, for definitions, data declarations and records: the number of the answer, 0 for the empty one
    pub(super) of: [crate::sparse::Numbers; 3],
    /// the answers but for the empty one, each once and sorted: number 1 is the first
    pub(super) lists: crate::appended::Appended<std::sync::Arc<[u32]>>,
    /// the number of each of `lists`; locked only to number a list
    pub(super) numbers: std::sync::Mutex<Map<std::sync::Arc<[u32]>, u32>>,
}

/// What an elaborator of `group` reads, given what writing out its patterns made of it: the group, its [`crate::elab::shows::Elab::patterns`], and the refusal if a pattern could not be written out.
pub(super) fn as_written_out<'w>(
    group: &'w Scoped,
    made: &'w Option<Result<crate::elab::written_out::WrittenOut, ElabError>>,
) -> (
    &'w Scoped,
    std::sync::Arc<[crate::elab::written_out::StandsFor]>,
    Result<(), ElabError>,
) {
    match made {
        Some(Ok((whole, patterns))) => (whole, patterns.clone(), Ok(())),
        Some(Err(refusal)) => (group, [].into(), Err(refusal.clone())),
        None => (group, [].into(), Ok(())),
    }
}
