// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What is said of any call of a tactic.

use super::error::ElabError;
use super::{Cx, Elab, KernelRef};
use crate::ast::{GlobalId, Tm, TmRef};
use crate::elab::shows::kcx::*;
use crate::elab::what_the_set_stands_for;
use crate::report::Note;
use crate::span::Span;
use crate::tactic::{Shape, Tactic};
use antt_terms::syntax::{DefId, TmId};
use std::collections::BTreeMap;
use std::rc::Rc;

/// A call of a tactic as the AST has it ([`Tm::Tactic`]), and the whole call's place.
#[derive(Clone, Copy)]
pub(super) struct Written<'c> {
    pub tactic: GlobalId,
    pub shape: u32,
    pub name_at: Span,
    pub args: &'c [TmRef],
    pub options: &'c [(u32, u64)],
    pub at: Span,
}

/// The notes on entries that a call did not use. A call may serve several cases ([`super::Run`]), and one case may use what another does not.
#[derive(Default)]
pub(super) struct Idle {
    /// of the call in hand and the calls in its text
    pub(super) now: Vec<Note>,
    /// by the call's arena and node, then by the copy and the branch
    #[expect(clippy::type_complexity)]
    pub(super) by_case: BTreeMap<(u32, u32), BTreeMap<(u32, u64), Vec<Note>>>,
    by_making: Vec<Vec<Note>>,
}

impl Idle {
    /// What has been noted since is of that making of a call.
    pub(super) fn told_in(&mut self, making: usize) {
        self.by_making
            .resize(self.by_making.len().max(making + 1), Vec::new());
        self.by_making[making].append(&mut self.now);
    }

    pub(super) fn of_the_makings(&mut self, calls: impl Iterator<Item = Option<u32>>) {
        if self.by_making.iter().all(Vec::is_empty) {
            return;
        }
        for (k, call) in calls.enumerate().filter_map(|(k, call)| Some((k, call?))) {
            let told = self
                .by_making
                .get_mut(k)
                .map(std::mem::take)
                .unwrap_or_default();
            self.by_case
                .entry((0, call))
                .or_default()
                .insert((0, k as u64), told);
        }
    }

    /// Adds a remark to each such note that not every case of its call has given.
    pub(super) fn tell_what_holds_in_some_cases_only(self, notes: &mut Vec<Note>) {
        const REMARK: &str = ". The call serves several cases, and this note is about only some of them: another may need the entry";
        for cases in self.by_case.into_values().filter(|cases| cases.len() > 1) {
            for mut note in std::mem::take(notes) {
                let told = cases.values().filter(|told| told.contains(&note)).count();
                if told > 0 && told < cases.len() {
                    // (the task of an outer call may have added it already)
                    let words = note.words();
                    let words = words.trim_end_matches(REMARK).trim_end_matches('.');
                    note = Note::new(note.at, note.kind, format!("{words}{REMARK}"));
                }
                match note.kind == crate::report::NoteKind::TacticIdleEntry {
                    true => note.joins(notes),
                    false => notes.push(note),
                }
            }
        }
    }
}

impl<'a> Elab<'a> {
    /// The tactic behind the row `tactic`, its name there, and the shape numbered `shape`. (The session has checked that the row is
    /// a tactic's and has the shape, whoever built the call.)
    pub(super) fn tactic_of(
        &self,
        tactic: GlobalId,
        shape: u32,
    ) -> (std::sync::Arc<dyn Tactic>, Rc<str>, &'static Shape) {
        let row = self.seen.row(tactic);
        let KernelRef::Tactic(number) = row.kernel else {
            unreachable!("the session refuses a call of what is no tactic")
        };
        let code = self.seen.tactic(number);
        let shape = &code.shapes()[shape as usize];
        (code, Rc::from(row.name.as_str()), shape)
    }

    pub(super) fn call_as_written(&self, call: TmRef) -> Option<Written<'a>> {
        let Tm::Tactic {
            tactic,
            shape,
            name_at,
            args,
            options,
            ..
        } = self.ast.get(call)
        else {
            return None;
        };
        Some(Written {
            tactic: *tactic,
            shape: *shape,
            name_at: *name_at,
            args,
            options,
            at: self.span(call),
        })
    }

    /// The error of a call whose tactic, the one called `name`, has refused with `refusal`. It is that refusal, told whose call it was if the tactic's own code found it (an inner call's
    /// finding has been told already), with what a set stands for if it stands at a set's name, and with the variables that it shows and the text cannot name.
    #[cold]
    #[inline(never)]
    fn refused_by_its_tactic(
        &mut self,
        cx: &Cx,
        st: &mut Reader<'_, '_>,
        call: &Written<'_>,
        (name, wanting): (&str, Vec<DefId>),
        (mut refusal, unnamed, printed): (
            ElabError,
            super::Few<super::NotInScope>,
            super::Few<super::Printed>,
        ),
    ) -> ElabError {
        // (what the elaborator or an inner call found is printed in a context of its own, and tells of its own variables)
        let its_own = matches!(
            refusal.message.matter(),
            Some(crate::matter::Matter::ByATactic(by)) if by.tactic().is_none()
        );
        refusal.in_the_call_of(|| self.named_bare(name, None));
        let mut refusal = self.with_what_its_set_stands_for(cx, call, refusal);
        // (not where a tactic looks for a place in a term, which goes by how the term is written)
        use crate::matter::Class;
        let found_no_proof = matches!(
            refusal.kind,
            super::ElabErrorKind::NoProofFound | super::ElabErrorKind::TacticRefused
        ) && matches!(
            refusal.message.matter(),
            Some(crate::matter::Matter::ByATactic(by))
                if matches!(by.class(), Class::NothingFound | Class::BoundMet | Class::CallIllFormed)
        );
        // (`rw` looks for no place in this type, so a long one may be shown computed)
        let code = refusal.message.matter().map(|it| it.code());
        if its_own && code == Some("rw-argument-is-not-settled") {
            self.compute_long_terms_later(cx, st, &printed, &refusal);
        }
        if its_own && found_no_proof {
            let by = refusal.message.matter().and_then(|it| it.by_a_tactic());
            let searched = by.is_some_and(|by| by.class() != Class::CallIllFormed);
            self.compute_long_terms_later(cx, st, &printed, &refusal);
            self.compute_parts_later(cx, st, &printed, refusal.span);
            let mut entries = (call.args.iter()).flat_map(|list| self.entries_written(*list));
            let in_part = |it| self.leave_fields_open.contains(&(self.ast.tree(), it));
            if let Some(it) = entries.find(|it| searched && in_part(it.1)) {
                let entry = self.quoted_as_kept(&self.source_of(it.1));
                let added = crate::matter::Added::AnEntryLeavesFieldsOpen { entry };
                (refusal.message).adding(|| Some(added.clone()), |message| added.apply(message));
            }
        }
        if its_own && !unnamed.is_empty() {
            self.say_what_the_text_cannot_name(cx, &unnamed, &mut refusal);
        }
        if its_own && refusal.blames_the_text() {
            self.say_what_a_form_waits_for(cx, &mut refusal);
        }
        if its_own && refusal.blames_the_text() && self.seen.something_stands_by_its_signature() {
            self.say_what_the_call_could_not_compute(cx, wanting, &mut refusal);
        }
        refusal
    }

    /// `refusal`, a run's. If its place is that of a set's name in a list of the call, it is about a member, whose name stands in no
    /// text: so it says besides what the set stands for.
    pub(super) fn with_what_its_set_stands_for(
        &self,
        cx: &Cx,
        call: &Written<'_>,
        mut refusal: ElabError,
    ) -> ElabError {
        const SHOWN: usize = 6;
        let entries = call.args.iter().flat_map(|arg| match self.ast.get(*arg) {
            Tm::Tuple(items) => items.clone(),
            _ => vec![*arg],
        });
        for entry in entries {
            // (A host may give a call and all that stands in it one place. That place does not say that the refusal is about a member, and then nothing is added: in a text a
            // refusal at the call has no remark either.)
            if let Tm::Brought { by, members } = self.ast.get(entry)
                && self.span(*by) == refusal.span
                && ![call.at, call.name_at].contains(&refusal.span)
            {
                let names: Vec<String> = (members
                    .iter()
                    .take(SHOWN)
                    .map(|m| self.as_a_call_writes(cx, *m)))
                .collect();
                let (set, and_more) = (self.source_of(*by), members.len() > SHOWN);
                refusal.message.adding(
                    || {
                        Some(crate::matter::Added::WhatTheSetStandsFor {
                            set: self.quoted_as_kept(&set),
                            members: names.iter().map(|m| self.quoted_as_kept(m)).collect(),
                            and_more,
                        })
                    },
                    |message| {
                        message.append(what_the_set_stands_for(
                            &set,
                            names.iter().map(String::as_str),
                            and_more,
                        ))
                    },
                );
                break;
            }
        }
        refusal
    }

    /// The entries of a list, in order: whether it stands under the mark `←`, what stands after the mark, and the whole entry.
    /// Where a set's name is written its members stand ([`Tm::Brought`]), each with that name.
    pub(super) fn entries_written(&self, list: TmRef) -> Vec<(bool, TmRef, TmRef, Option<TmRef>)> {
        let items = match self.ast.get(list) {
            Tm::Tuple(items) => items.clone(),
            _ => vec![list],
        };
        let marked = |item: TmRef, by| match self.ast.get(item) {
            Tm::Back(e) => (true, *e, item, by),
            _ => (false, item, item, by),
        };
        let mut entries = Vec::with_capacity(items.len());
        for item in items {
            match self.ast.get(item) {
                Tm::Brought { by, members } => {
                    entries.extend(members.iter().map(|m| marked(*m, Some(*by))));
                }
                _ => entries.push(marked(item, None)),
            }
        }
        entries
    }

    /// Whether the text around `cx` binds an explicit argument as `_`. At a label a name may be refused, as at a field that takes implicit arguments; an instance argument is seen.
    #[cold]
    pub(super) fn binds_a_blank(&self, cx: &Cx) -> bool {
        const LOOKED_AT: usize = 8;
        let explicit = |at: Span| {
            let before = self.src.get(..at.start as usize);
            before.is_some_and(|it| !it.trim_end().ends_with(['=', '{', '⦃']))
        };
        let mut blanks = cx.bound_as_blanks(self.terms(), LOOKED_AT).into_iter();
        blanks.any(|(l, at)| {
            !matches!(at.placed(), crate::span::Placed::Ticket(_))
                && cx.made_for(self, l).is_none()
                && !super::matches_sem::a_records_pattern_is_at(self, at)
                && explicit(at)
        })
    }

    /// The refusal of a call whose tactic has refused, with what is said of any call.
    #[cold]
    pub(super) fn told_of_a_call(
        &mut self,
        cx: &Cx,
        st: &mut Reader<'_, '_>,
        (call, wanting): (&Written<'_>, Vec<DefId>),
        refused: (
            ElabError,
            super::Few<super::NotInScope>,
            super::Few<super::Printed>,
        ),
    ) -> ElabError {
        let (code, name, shape) = self.tactic_of(call.tactic, call.shape);
        let mut refusal = self.refused_by_its_tactic(cx, st, call, (&name, wanting), refused);
        if refusal.is_a_tactics_plain_no() && cx.k.lvl().0 > 0 {
            let alone = |s: &Shape| s.places.first() == Some(&crate::tactic::ONLY);
            let matter = refusal.message.matter();
            let by = matter.and_then(|it| it.by_a_tactic());
            let at_a_bound = by.is_some_and(|by| by.class() == crate::matter::Class::BoundMet);
            if alone(shape) && !at_a_bound {
                refusal.message.prepend(crate::message::words(
                    "under `only` the hypotheses are just those that the goal binds: ",
                ));
                refusal = refusal.advise_perhaps(
                    "list the hypothesis that the call needs, or take `only` out".to_string(),
                );
            } else if !alone(shape)
                && at_a_bound
                // (not `search`'s depth, nor the size of the goal)
                && refusal.kind == crate::elab::shows::error::ElabErrorKind::TacticRefused
                && matter.is_some_and(|it| !it.code().ends_with("-goal-has-too-many-parts"))
                && code.shapes().iter().any(alone)
            {
                refusal = refusal.advise_perhaps(format!("name the hypotheses that the call needs after `only`, `{name} only (…)`: it then reads no others"));
            }
        }
        refusal
    }

    /// Tells what a call with lists alone has chosen at a goal that is plainly data.
    #[inline(never)]
    pub(super) fn tells_of_data(
        &mut self,
        cx: &Cx,
        st: &mut Reader<'_, '_>,
        (name, at): (&str, Span),
        (chosen, goal): (TmId, Val),
    ) {
        use crate::report::{CHOSE_DATA_NOTE, Note, NoteKind};
        // (as a tree the term may be of any size, and a print walks the tree)
        let chosen = self.metas.zonk_to_show(self.terms(), st, chosen);
        let small = super::termmap::size_at_most(self.terms(), chosen, 500);
        let chosen = small.map_or(String::new(), |_| {
            let _begun = self.printing_beginnings(2 * crate::tactic::A_BEGINNING);
            // (what the text writes is put here already)
            let chosen = (self.as_shown_in(cx, st, chosen), &Default::default());
            let shown = (self.show_tm_with_texts(cx, st, chosen, Some(&goal), [].into()))
                .expect("no text is listed, so none is lost");
            format!(" `{}`,", shown.clipped(200).in_a_note())
        });
        let text = format!(
            "`{name}`{CHOSE_DATA_NOTE},{chosen} where another term would mean something else. Write the term yourself; or, if you meant a function named `{name}`, bring it in by a `use` line"
        );
        self.note_once(Note::new(at, NoteKind::TacticChoseData, text));
    }
}
