// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Functions: signature, skeleton, body, items (s4 §4.9).

use crate::block::Shared;
use crate::face::Carried;
use crate::items::Body;
use crate::lam::binder_at;
use crate::skeleton::Implicit;
use crate::text::{HOLE, Holds, ITSELF};
use crate::wait::{Ends, Mark, On};
use crate::{Called, Cx, El, Goal, Out, Res, Sort};
use antt_tree::Item;
use antt_tree::finding::parts::BinderSort;
use antt_tree::finding::{
    ExpectedFunctionType, ExpectedType, LevelOrigin, Mark as Marked, Meets, Meta, Scope, Thing,
    TypeMismatch, Unsolved,
};
use antt_tree::made::{
    Ask, ChoiceKind, ChoiceMarks, ChoiceWitness, Dead, Declared, Made, NoteKind, Phase, Role,
    Signature,
};
use antt_tree::rows::{self, How, Kernel};
use antt_tree::syntax::{
    ArgLabel, ArgPat, Binder as Written, BinderKind, Clause, DeclId, DeclKind, List, Named, Origin,
    Pat, Tm as Text, TmId, Var,
};
use antt_tree::{Finding, Place};
use antt_values::{FIRST_BLANK, Levels, Name, Node, Tag, Tm, Val, View};

#[derive(Default)]
pub struct State {
    pub holds: Holds,
    /// the whole name of the group's first declaration
    pub first: String,
    /// what the group's `unfolding` lines assume
    pub line: Vec<antt_values::SymId>,
    /// of functions, past the blocks' parameters
    skeletons: Vec<(DeclId, u32)>,
    /// the indices of terms in faces against those of their positions, which the kernel compares
    pub landings: Vec<(Cx, [Val; 2], Place)>,
    /// the data type or record stands, though what is derived from it was refused
    pub stands: bool,
    /// each member of the block has its own tree
    pub apart: bool,
    /// of a record's fields
    fields: Vec<(Var, u32)>,
    /// the types of the functions whose bodies are read; whether all are statements, once that is asked
    pub typed: Vec<(Cx, Val)>,
    pub proves: Option<bool>,
    /// Earliest direct choice-sensitivity trigger in the current signature or body (C116 Layer 3a).
    pub type_choice: Option<ChoiceWitness>,
    pub body_choice: Option<ChoiceWitness>,
    /// Maps generated abbreviation twin wire IDs used during this declaration back to their owning `Item`.
    pub twin_owners: antt_values::hash::Map<u32, Item>,
}

/// The places of a declared telescope, as they are written.
#[derive(Clone, Default)]
pub struct Places {
    pub implicit: Vec<Option<Implicit>>,
    /// where each is bound
    pub at: Vec<Place>,
}

/// A signature that has been read, closed over the blocks' parameters.
pub struct Stated {
    pub d: DeclId,
    pub ty: Tm,
    pub places: Places,
    pub determined: Vec<Option<How>>,
}

pub fn binder_sort(sort: Sort) -> Option<BinderSort> {
    match sort {
        Sort::Interval => Some(BinderSort::Interval),
        Sort::Cof => Some(BinderSort::Cofibrations),
        Sort::Proof => Some(BinderSort::Proofs),
        Sort::Kan(_) | Sort::Pre => None,
    }
}

impl El<'_, '_> {
    /// Before anything of the group is read.
    pub fn begin_group(&mut self) {
        let root = self.tree.root();
        self.decls.holds = Holds::of(self.tree);
        self.decls.first = self.whole_name(root);
        let elim = |t| matches!(self.tree[TmId::new(t)], Text::Elim { .. });
        if self.tree.calls() > 0 || (0..self.tree.tms()).any(elim) {
            self.m.hand_ages_on();
        }
        self.sketch &= self.group_holds(HOLE);
        self.leaves = !self.sketch;
        self.m.names_atoms = self.wording || self.sketch;
    }

    /// As it is declared, without its module.
    pub fn own_name(&self, d: DeclId) -> String {
        use antt_tree::names::Made::Generated;
        let name = self.tree.name(self.tree[d].name.name);
        match self.tree[d].origin {
            Origin::Generated if Generated.above(name).is_none() => Generated.below(name),
            _ => name.into(),
        }
    }

    pub fn whole_name(&self, d: DeclId) -> String {
        let prefix = &self.looks.around().prefix;
        match self.tree[d].origin {
            Origin::Generated => [prefix, &*self.own_name(d)].concat(),
            _ => [prefix, self.tree.name(self.tree[d].name.name)].concat(),
        }
    }

    /// The declaration whose level parameters are in scope: of a block, the first member.
    pub fn has_the_levels(&self, cx: Cx) -> DeclId {
        let d = self.ambient(cx).decl;
        match self.tree[d].kind {
            DeclKind::Mutual(members) => self.tree[members][0],
            _ => d,
        }
    }

    /// The group's level parameters, standing for themselves.
    pub fn own_levels(&mut self) -> Levels {
        let n = self.level_names().len() as u32;
        self.m.out().identity(n)
    }

    /// Of a function of the group, past the blocks' parameters.
    pub fn skeleton_of(&self, d: DeclId) -> u32 {
        let found = self.decls.skeletons.iter().find(|it| it.0 == d);
        found.map_or(0, |it| it.1)
    }

    /// Of a variable that stands for an earlier field of the record that is declared.
    pub fn skeleton_of_var(&self, x: Var) -> u32 {
        let found = self.decls.fields.iter().find(|it| it.0 == x);
        found.map_or(0, |it| it.1)
    }

    pub fn are_of_a_signature(&self, ahead: u32) -> bool {
        let holds = |from: u32| (from..from + self.places(from).count() as u32).contains(&ahead);
        self.decls.skeletons.iter().any(|it| holds(it.1))
    }

    pub fn field_has_skeleton(&mut self, x: Var, places: &Places) {
        let skeleton = self.skeleton(&places.implicit);
        self.decls
            .fields
            .extend((skeleton != 0).then_some((x, skeleton)));
    }

    pub fn add_places(&mut self, binders: List<Written>, to: &mut Places) {
        for b in &self.tree[binders] {
            let instance = b.kind == BinderKind::Instance;
            let hidden = instance || b.kind == BinderKind::Implicit;
            if b.vars.is_empty() {
                to.implicit.push(None);
                to.at.push(self.tree.at(b.ty));
            }
            for &x in &self.tree[b.vars] {
                let name = self.name(self.tree[x].name);
                to.implicit
                    .push(hidden.then_some(Implicit { name, instance }));
                to.at.push(self.tree[x].at);
            }
        }
    }

    /// The places of the leading Πs of a type.
    pub fn add_leading_places(&mut self, mut ty: TmId, to: &mut Places) {
        while let Text::Pi(binders, cod) = self.tree[ty] {
            self.add_places(binders, to);
            ty = cod;
        }
    }

    pub fn declared(
        &self,
        place: Place,
        kernel: Kernel,
        places: &Places,
        determined: &[Option<How>],
    ) -> Declared {
        let each = |it: &Option<Implicit>| {
            let (name, instance) = (self.m.text_of(it.as_ref()?.name), it.as_ref()?.instance);
            Some(rows::Implicit { name, instance })
        };
        Declared {
            place,
            kernel,
            telescope: places.implicit.iter().map(each).collect(),
            determined: determined.to_vec(),
            choice: ChoiceMarks::default(),
        }
    }

    /// Record the earliest direct choice-sensitivity trigger for the current declaration section (C116 Layer 3a).
    pub fn note_choice_sensitivity(&mut self, cx: Cx, kind: ChoiceKind, place: Place) {
        let in_type = self.ambient(cx).declared_type && !self.ambient(cx).in_where;
        let slot = if in_type {
            &mut self.decls.type_choice
        } else {
            &mut self.decls.body_choice
        };
        if slot.is_none() {
            *slot = Some(ChoiceWitness {
                kind,
                place,
                through: None,
                from_body: !in_type,
            });
        }
    }

    pub(crate) fn snapshot_opened(&self) -> antt_values::hash::Map<u32, u64> {
        self.m.times_opened().collect()
    }

    pub(crate) fn diff_opened(&self, before: &antt_values::hash::Map<u32, u64>) -> Vec<u32> {
        let mut out = Vec::new();
        for (id, count) in self.m.times_opened() {
            if count > before.get(&id).copied().unwrap_or(0) {
                out.push(id);
            }
        }
        out
    }

    fn collect_term_items(&self, root: Tm, out: &mut Vec<Kernel>) {
        let mut seen = antt_values::hash::Set::default();
        let mut stack = vec![root];
        while let Some(t) = stack.pop() {
            if !seen.insert(t) {
                continue;
            }
            match self.m.node(t) {
                Node::Def(d, _) => out.push(Kernel::Def(self.m.outer_id(d.0).1)),
                Node::Data(d, sort, _) => out.push(Kernel::Sort(antt_tree::ids::Sort {
                    data: self.m.outer_id(d.0).1,
                    sort,
                })),
                Node::Record(r, _) => out.push(Kernel::Record(self.m.outer_id(r.0).1)),
                Node::Con(c, _) | Node::PathCon(c, _) => {
                    let c = self.m.con_ref(c);
                    out.push(Kernel::Con(antt_tree::ids::Con {
                        data: self.m.outer_id(c.data.0).1,
                        con: c.at,
                    }));
                }
                _ => {}
            }
            stack.extend_from_slice(self.m.terms.children(t));
        }
    }

    /// Resolve a kernel item to `(owning_item, marks)` without calling `row_of` (no cache read)
    /// and mapping abbreviation twins back to their owning item (CodeRabbit #9410).
    fn choice_marks_for(&self, kernel: Kernel) -> Option<(Item, ChoiceMarks)> {
        if let Some(hit) = self.looks.choice_marks_of(kernel) {
            return Some(hit);
        }
        if let Kernel::Def(id) = kernel
            && let Some(&owner) = self.decls.twin_owners.get(&id)
        {
            let marks = self.looks.choice_marks(owner);
            if marks.is_any() {
                return Some((owner, marks));
            }
        }
        None
    }

    /// Deterministic lookup of the lowest-id dependency whose `type_choice` mark is set.
    fn propagate_type_choice_from_terms(&self, roots: &[Tm]) -> Option<ChoiceWitness> {
        let mut kernels = Vec::new();
        for &root in roots {
            self.collect_term_items(root, &mut kernels);
        }
        let mut candidates: Vec<_> = kernels
            .into_iter()
            .filter_map(|kernel| self.choice_marks_for(kernel))
            .collect();
        candidates.sort_by_key(|(item, _)| *item);
        candidates.dedup_by_key(|(item, _)| *item);
        for (item, marks) in candidates {
            if let Some(mark) = marks.type_choice {
                return Some(ChoiceWitness {
                    kind: mark.kind,
                    place: mark.place,
                    through: Some(item),
                    from_body: false,
                });
            }
        }
        None
    }

    /// Deterministic lookup of the lowest-id actually-unfolded dependency whose `body_choice` mark is set (§4.14).
    fn propagate_body_choice_from_opened(&self, opened: &[u32]) -> Option<ChoiceWitness> {
        let mut candidates: Vec<_> = opened
            .iter()
            .filter_map(|&id| self.choice_marks_for(Kernel::Def(id)))
            .collect();
        candidates.sort_by_key(|(item, _)| *item);
        candidates.dedup_by_key(|(item, _)| *item);
        for (item, marks) in candidates {
            if let Some(mark) = marks.body_choice {
                return Some(ChoiceWitness {
                    kind: mark.kind,
                    place: mark.place,
                    through: Some(item),
                    from_body: true,
                });
            }
        }
        None
    }

    pub(crate) fn resolve_type_choice_from_terms(
        &self,
        direct: Option<ChoiceWitness>,
        roots: &[Tm],
        opened: &[u32],
    ) -> Option<ChoiceWitness> {
        direct
            .or_else(|| self.propagate_type_choice_from_terms(roots))
            .or_else(|| self.propagate_body_choice_from_opened(opened))
    }

    /// A function's signature, in the context where it is declared.
    pub fn signature(&mut self, cx: Cx, d: DeclId) -> Res<(Out, Sort, Places)> {
        let DeclKind::Function { ty, .. } = self.tree[d].kind else {
            unreachable!("a function")
        };
        let mut places = Places::default();
        self.add_leading_places(ty, &mut places);
        let skeleton = self.skeleton(&places.implicit);
        self.decls.skeletons.retain(|it| it.0 != d);
        self.decls.skeletons.push((d, skeleton));
        let in_axiom = self.tree[d].sealing.axiom;
        let cx = self.with_ambient(cx, |it| {
            it.declared_type = true;
            it.in_axiom_statement |= in_axiom;
        });
        let (out, sort) = self.ty_declared(cx, ty)?;
        match binder_sort(sort) {
            Some(signature_is) => {
                Err(ExpectedType::SignatureIsABinderSort { signature_is }.at(self.tree.at(ty)))
            }
            None => Ok((out, sort, places)),
        }
    }

    /// The end of a text after which nothing can decide what is open in it.
    pub fn text_ends(&mut self, mark: Mark) -> Res {
        self.horizon(mark, Ends::TheWhole)?;
        self.levels_hold(mark)
    }

    /// The signature closed over the blocks' parameters, and what determines its implicit places.
    pub fn stated(&mut self, shared: &Shared, d: DeclId, ty: Tm, own: Places) -> Res<Stated> {
        let (empty, mut places) = (self.empty_cx(), shared.places.clone());
        places.implicit.extend(own.implicit);
        places.at.extend(own.at);
        let ty = self.pi_shared(shared, ty);
        let ty = self.computed_for_a_twin(ty);
        let ty = self.finished(ty);
        let determined = match self.holes_met() {
            0 => self.determined_signature(empty, d, ty, &places, shared.len())?,
            _ => Vec::new(),
        };
        Ok(Stated {
            d,
            ty,
            places,
            determined,
        })
    }

    pub fn row(&self, it: &Stated, kernel: Kernel) -> Declared {
        self.declared(self.tree[it.d].name.at, kernel, &it.places, &it.determined)
    }

    /// A function, or those of the `mutual` block `group`: one task, one symbol (s4 §4.9, §4.12).
    pub fn declare_functions(&mut self, group: DeclId, members: &[DeclId], made: &mut Made) -> Res {
        let (mut no_pattern, sketch) = (None, self.sketch);
        let found = self.declare(group, members, made, &mut no_pattern);
        self.sketch = sketch;
        self.reads_a_statement(None);
        no_pattern.map_or(found, Err)
    }

    /// `no_pattern`: the refusal of a definition that heads a pattern. It comes first, and the signature is read all the same.
    fn declare(
        &mut self,
        group: DeclId,
        members: &[DeclId],
        made: &mut Made,
        no_pattern: &mut Option<Finding>,
    ) -> Res {
        let (sealing, mark, alone) = (self.tree[group].sealing, self.mark(), group == members[0]);
        self.may_be_a_pattern(group, !alone)?;
        // (signatures with no hole may stand, so they are read as finished text)
        let (tree, sketch) = (self.tree, self.sketch);
        let params = tree[tree.blocks].iter().flat_map(|it| &tree[it.params]);
        let types = members.iter().filter_map(|&d| match tree[d].kind {
            DeclKind::Function { ty, .. } => Some(ty),
            _ => None,
        });
        let texts = Vec::from_iter(params.map(|it| it.ty).chain(types));
        self.sketch &= texts.iter().any(|&t| self.has_a_hole(t));
        self.reads_a_statement(Some(&texts));
        self.lifts.for_a_twin = alone && self.may_have_a_twin(group);
        self.lifts.states = self.lifts.for_a_twin;
        self.decls.type_choice = None;
        self.decls.body_choice = None;
        self.decls.twin_owners.clear();
        let opened_before_shared = self.snapshot_opened();
        let shared = self.shared()?;
        let shared_type_choice = self.decls.type_choice.take();
        let opened_in_shared = self.diff_opened(&opened_before_shared);
        if sealing.unfoldable && !sealing.opaque && sealing.unfolding.is_empty() {
            let (definition, at) = (Thing::Decl(group), self.tree[group].name.at);
            return Err(match alone {
                true => Scope::MarkedUnfoldableAndUnfoldsAlready { definition }.at(at),
                false => Scope::MutualBlockMarkedUnfoldableAndUnfoldsAlready.at(at),
            });
        }
        let guard = self.guard(sealing.unfolding)?;
        self.decls.line = guard.clone();
        *no_pattern = self.write_out_the_patterns().err();
        let (own_text, mut read, mut member_choices) = (self.mark(), Vec::new(), Vec::new());
        let shared_levels = own_text.levels;
        for &d in members {
            self.same_levels(shared.cx, d, members[0])?;
            self.decls.type_choice = shared_type_choice.clone();
            let opened_before_sig = self.snapshot_opened();
            read.push(self.signature(shared.cx, d)?);
            let mut opened_in_sig = opened_in_shared.clone();
            opened_in_sig.extend(self.diff_opened(&opened_before_sig));
            member_choices.push((self.decls.type_choice.take(), opened_in_sig));
            if !alone {
                self.horizon(mark, Ends::ForLater)?;
            }
        }
        let opened_before_tail = self.snapshot_opened();
        self.text_ends(mark)?;
        self.sketch = sketch;
        self.reads_a_statement(None);
        let (open, holes) = (self.unsolved(mark), self.holes_met() > 0);
        let plain = !sealing.opaque && sealing.unfolding.is_empty() && !sealing.axiom;
        let settled = (shared.binders.iter()).all(|it| self.m.first_in_term(it.1).is_none());
        let by_the_body = alone && plain && settled && !holes && !self.group_holds(ITSELF);
        let own = |it: &Unsolved| matches!(it.open, Meta::Level(k) if k >= shared_levels && !self.is_at_a_blocks_level(k));
        // (nor may a constructor's have become another blank)
        let own = open.iter().all(own)
            && (open.is_empty()
                || !(shared_levels..self.mark().levels).any(|k| {
                    let l = self.m.level_param(FIRST_BLANK + k);
                    let l = self.m.solved_level(l);
                    self.m.terms.has_blank(l) && self.is_stated_at_a_blocks_level(k)
                }));
        let left_a_level = !open.is_empty();
        // (the universe of a hole is owed by no one, but a signature that names it is not determined)
        let mut named = Vec::new();
        for it in read.iter().filter(|_| holes) {
            let sig = self.m.zonk(shared.cx.k, it.0.tm);
            self.all_open(sig, &mut named);
        }
        let determined = open.is_empty() && !named.iter().any(|it| matches!(it, On::Level(_)));
        if !(determined || by_the_body && own) {
            (made.signature, made.unsolved) = (Signature::HasHoles, open);
            return Ok(());
        }
        let as_written = read[0].1 == Sort::Pre;
        let stated = |(&d, (sig, _, own)): (_, (Out, _, _))| self.stated(&shared, d, sig.tm, own);
        let mut all = members
            .iter()
            .zip(read)
            .map(stated)
            .collect::<Res<Vec<_>>>()?;
        made.rows = Vec::from_iter(all.iter().map(|it| self.row(it, Kernel::Unadmitted)));
        let bodiless = sealing.axiom || self.mode.ask == Ask::Statement;
        made.signature = match holes || left_a_level {
            true => Signature::HasHoles,
            false => Signature::Admitted,
        };
        if holes && (bodiless || !alone) || no_pattern.is_some() {
            return Ok(());
        }
        if let (true, DeclKind::Function { ty, .. }) = (sealing.axiom, self.tree[group].kind)
            && (shared.sortless.is_some() || as_written)
        {
            let axiom = Thing::Decl(group);
            let found = ExpectedType::TypeOfAnAxiomIsAPretype { axiom, as_written };
            return Err(found.at(self.tree.at(ty)));
        }
        if made.signature == Signature::Admitted {
            self.ask_dropped()?;
            self.check_forms()?;
        }
        // Include any bodies opened after `signature()` (by `text_ends`, `stated`, `ask_dropped`, or `check_forms`).
        let opened_in_sig_tail = self.diff_opened(&opened_before_tail);
        for (_, opened_in_sig) in member_choices.iter_mut() {
            opened_in_sig.extend_from_slice(&opened_in_sig_tail);
        }
        // Resolve Layer 3a type_choice marks (direct + referenced signature marks + actually unfolded body marks).
        for ((it, row), (direct, opened_in_sig)) in all
            .iter()
            .zip(made.rows.iter_mut())
            .zip(member_choices.iter())
        {
            row.choice.type_choice =
                self.resolve_type_choice_from_terms(direct.clone(), &[it.ty], opened_in_sig);
        }
        if sealing.axiom {
            if !self.mode.signature_recovery {
                for (it, row) in all.iter().zip(made.rows.iter()) {
                    if let Some(witness) = &row.choice.type_choice {
                        let dep = witness.through.map_or(Thing::Decl(it.d), Thing::Item);
                        let cause = match &witness.kind {
                            ChoiceKind::Tactic(_) => antt_tree::finding::parts::ChoiceCause::Tactic,
                            ChoiceKind::HeuristicCutoff(_) => {
                                antt_tree::finding::parts::ChoiceCause::HeuristicCutoff
                            }
                            ChoiceKind::UnfoldIn => {
                                antt_tree::finding::parts::ChoiceCause::UnfoldIn
                            }
                            ChoiceKind::InstanceLookup => {
                                antt_tree::finding::parts::ChoiceCause::InstanceLookup
                            }
                        };
                        let found = Scope::ChoiceSensitiveAxiomCone {
                            axiom: Thing::Decl(it.d),
                            dep,
                            cause,
                            from_body: witness.from_body,
                        };
                        made.signature = Signature::Rejected;
                        return Err(found.at(self.tree[it.d].name.at));
                    }
                }
            }
            let put = self.by_signatures(Role::Declared, &all, made);
            return put.inspect_err(|_| made.signature = Signature::Rejected);
        }
        self.lifts.for_a_twin &= !self.sketch && self.body_may_be_short(group);
        self.lifts.states = false;
        let top = self.empty_cx();
        let top = self.unfolding(top, &guard);
        let (stands, cx) = (self.looks.mark(), self.under_guard(&shared, top, all[0].ty));
        let (mut bodies, owed) = (vec![None; all.len()], self.owed_so_far());
        self.decls.body_choice = None;
        let opened_before_body = self.snapshot_opened();
        self.phase(Phase::Terms);
        if !bodiless {
            self.m.hold_these_first();
            let own = |it: &Stated| (it.d, self.eval(cx, self.beneath(it.ty, shared.len()).1));
            let typed = Vec::from_iter(all.iter().map(own));
            self.decls.typed = Vec::from_iter(typed.iter().map(|it| (cx, it.1)));
            let read = match alone {
                true => {
                    vec![self.unread(|el| el.body(cx, group, typed[0].1, &el.decls.first.clone()))?]
                }
                false => self.unread(|el| el.clauses_together(cx, &typed))?,
            };
            self.text_ends(mark)?;
            self.a_clause_was_left_open()?;
            made.unsolved = self.unsolved_in_a_body(mark, own_text);
            if self.guessing && !sealing.pattern {
                return Ok(());
            }
            self.phase(Phase::Zonking);
            all.iter_mut().for_each(|it| it.ty = self.finished(it.ty));
            // (what fills a hole may decide or move a level that the signature leaves to the body)
            let moves = self.m.terms.hole(all[0].ty) || left_a_level && self.tree.calls() > 0;
            if left_a_level && made.unsolved.is_empty() && !(moves && self.holes_met() > 0) {
                if self.holes_met() > 0 {
                    self.check_forms()?;
                }
                made.signature = Signature::Admitted;
            }
            if self.holes_met() > 0 || !made.unsolved.is_empty() || self.decls.apart {
                if let (true, DeclKind::Function { ty, .. }) = (
                    left_a_level && moves && self.holes_met() > 0,
                    self.tree[group].kind,
                ) {
                    self.note(self.tree.at(ty), NoteKind::SignatureNotAdmitted, Vec::new());
                    self.forget_the_clauses();
                }
                let stand = made.unsolved.is_empty() && !moves;
                made.lifted = Some(stands);
                if self.mode.allow_holes && !holes && stand {
                    self.ask_the_first_dropped(owed)?;
                    let put = self.by_signatures(Role::Assumed, &all, made);
                    put.inspect_err(|_| made.signature = Signature::Rejected)?;
                }
                return Ok(());
            }
            for ((body, read), it) in bodies.iter_mut().zip(read).zip(&all) {
                let closed = self.lam_shared(&shared, read);
                self.lift_solutions(closed)?;
                let closed = self.computed_for_a_twin(closed);
                let closed = self.m.zonk(top.k, closed);
                let closed = self.with_types_named(&guard, closed, self.tree[it.d].name.at)?;
                self.note_closed_type(closed, it.ty, cx.k.held());
                *body = Some(closed);
            }
        }
        self.ask_dropped()?;
        if let (true, Some(body)) = (alone, bodies[0]) {
            made.uses = self.uses(&shared, all[0].ty, body);
        }
        // (the kernel's room is not added to ours)
        let quiet = !(self.wording || self.sketch || self.mode.hovers || sealing.pattern);
        if quiet
            && self.no_clause_is_noted()
            && self.nothing_is_read_again()
            && self.nothing_is_told()
        {
            self.m.forget_values();
        }
        let shown = (!sealing.opaque || sealing.unfoldable) && !self.has_a_hole_on_its_line(group);
        let private = all.iter().filter(|it| self.tree[it.d].private);
        let private = Vec::from_iter(private.map(|it| it.ty));
        for (it, body) in all.iter().zip(&bodies) {
            let its_type = self.shows_nothing_hidden(it.d, (&[it.ty], &[]), None);
            its_type.inspect_err(|_| made.signature = Signature::Rejected)?;
            if let Some(body) = body.filter(|_| shown) {
                let line = (&guard[..], sealing.unfoldable, it.ty);
                self.shows_nothing_hidden(it.d, (&[body], &private), Some(line))?;
            }
        }
        let symbol = self.own_symbol(group, members, &guard)?;
        let (mut kernels, mut stand_for) = (Vec::new(), Vec::new());
        for (it, body) in all.iter().zip(bodies.iter().copied()) {
            let (kernel, stands_for) = match body {
                Some(body) if !sealing.opaque && guard.is_empty() => {
                    self.put_plain(it, body, made.uses.as_deref())?
                }
                _ => self.put_sealed(it, body, &guard, symbol)?,
            };
            kernels.push(kernel);
            let ty = self.beneath(it.ty, shared.len()).1;
            stand_for.push((it.d, [self.at_shared(&shared, stands_for), ty]));
        }
        if let (true, Kernel::Def(f) | Kernel::Sealed(f)) = (sealing.pattern, kernels[0]) {
            self.is_a_pattern(&all[0], shared.len(), f)?;
        }
        if !bodiless {
            self.in_phase(Phase::Confirmation, |el| el.check_clauses(cx, &stand_for))?;
        }
        self.check_forms()?;
        let opened_in_body = self.diff_opened(&opened_before_body);
        let direct_body_choice = self.decls.body_choice.take();
        for ((row, body), kernel) in made.rows.iter_mut().zip(&bodies).zip(kernels) {
            row.kernel = kernel;
            if !bodiless {
                row.choice.body_choice = direct_body_choice
                    .clone()
                    .or_else(|| body.and_then(|b| self.propagate_type_choice_from_terms(&[b])))
                    .or_else(|| self.propagate_body_choice_from_opened(&opened_in_body));
            }
        }
        Ok(())
    }

    /// What a name on the line opens is not known while it has a hole.
    pub fn has_a_hole_on_its_line(&self, d: DeclId) -> bool {
        let holed = |it: &Named| match self.looks.row(it.item).kernel {
            Kernel::Def(id) => self.looks.stands_by_its_signature(id),
            _ => false,
        };
        self.tree[self.tree[d].sealing.unfolding].iter().any(holed)
    }

    /// `unfolding K = (f, g)`: the symbol alone (s4 §4.14).
    pub fn bundle(&mut self, d: DeclId, made: &mut Made) -> Res {
        let (guard, at) = (
            self.guard(self.tree[d].sealing.unfolding)?,
            self.tree[d].name.at,
        );
        let bound = self.conjunction(&guard);
        if !self.has_a_hole_on_its_line(d) {
            self.shows_nothing_hidden(d, (&[], &[]), Some((&guard, true, bound)))?;
        }
        let it = self.put_symbol(&self.whole_name(d), bound, at)?;
        let kernel = Kernel::Symbol(self.m.outer_id(it.0).1);
        made.rows = vec![self.declared(at, kernel, &Places::default(), &[])];
        made.signature = Signature::Admitted;
        Ok(())
    }

    /// `is_at_a_blocks_level`, of a constructor that states its type.
    pub fn is_stated_at_a_blocks_level(&self, k: u32) -> bool {
        let origin = self.level_origin(FIRST_BLANK + k).1;
        matches!(origin, LevelOrigin::StatedByCon { .. }) && self.is_at_a_blocks_level(k)
    }

    /// The level blank stands for a parameter that its head has from the blocks around.
    fn is_at_a_blocks_level(&self, k: u32) -> bool {
        let (LevelOrigin::Argument {
            head: Thing::Item(g),
            param,
        }
        | LevelOrigin::StatedByCon {
            of: Thing::Item(g),
            param,
            ..
        }) = self.level_origin(FIRST_BLANK + k).1
        else {
            return false;
        };
        let row = self.looks.row(g);
        let shared = row
            .shared_with(&self.looks.around().blocks)
            .unwrap_or_default()
            .0;
        let named =
            |name: &String| matches!(param, Thing::Bare(it) if self.m.text_of(Name(it.0)) == *name);
        row.level_names.iter().take(shared as usize).any(named)
    }

    pub fn same_levels(&mut self, cx: Cx, d: DeclId, first: DeclId) -> Res {
        let (tree, at) = (self.tree, self.tree[d].name.at);
        let mut bounds = |d: DeclId| {
            let cx = self.with_ambient(cx, |it| it.decl = d);
            let each = |&(k, l)| Ok((k, self.level(cx, l, at)?));
            tree[tree[d].bounds]
                .iter()
                .map(each)
                .collect::<Res<Vec<(u32, _)>>>()
        };
        let same = d == first || bounds(d)? == bounds(first)?;
        let names = |d: DeclId| {
            self.tree[self.tree[d].levels]
                .iter()
                .map(|l| Thing::Text(l.name))
        };
        if same && names(d).eq(names(first)) {
            return Ok(());
        }
        let (declared, levels, first, first_levels) = (
            Thing::Decl(d),
            names(d).collect(),
            Thing::Decl(first),
            names(first).collect(),
        );
        let found = match self.tree[d].kind {
            DeclKind::Data { .. } => TypeMismatch::MutualDataDifferInLevelParameters {
                declared,
                levels,
                first,
                first_levels,
            },
            _ => TypeMismatch::MutualFunctionsDifferInLevelParameters {
                declared,
                levels,
                first,
                first_levels,
            },
        };
        Err(found.at(self.tree[d].name.at))
    }

    pub fn by_signatures(&mut self, role: Role, all: &[Stated], made: &mut Made) -> Res {
        self.read.by_signatures = true;
        for it in all {
            self.shows_nothing_hidden(it.d, (&[it.ty], &[]), None)?;
        }
        for (it, row) in all.iter().zip(&mut made.rows) {
            let whole = self.whole_name(it.d);
            row.kernel = Kernel::Def(self.put_own(role, &whole, it.ty, Body::Axiom, row.place)?.0);
        }
        Ok(())
    }

    /// Under the group's level parameters.
    pub fn put_own(
        &mut self,
        role: Role,
        whole: &str,
        ty: Tm,
        body: Body,
        at: Place,
    ) -> Res<(u32, Tm)> {
        let (wire, d) = self.put_def(role, whole, ty, body, at)?;
        let levels = self.own_levels();
        Ok((wire, self.m.reference(Node::Def(d, levels))))
    }

    /// Whether the function is read without the compiler of matches (s4 §4.9).
    pub fn is_direct(&self, d: DeclId) -> bool {
        let DeclKind::Function { clauses, .. } = self.tree[d].kind else {
            unreachable!("a function")
        };
        let &[clause] = &self.tree[clauses] else {
            return false;
        };
        let pats = &self.tree[clause.pats.unwrap_or_default()];
        let name = |p: &ArgPat| match *p {
            ArgPat::Explicit(p) | ArgPat::Named(_, p) => Some(self.tree[p]),
            ArgPat::PassedOver { .. } => None,
        };
        let absurd = match self.tree[clause.body] {
            Text::Elim {
                subject: Some(y),
                motives,
                cases,
            } if motives.is_empty() && cases.is_empty() => {
                let own = |p| matches!((name(p), self.tree[y]), (Some(Pat::Var(x)), Text::Var(y)) if x == y);
                pats.iter().any(own) && !self.built_as_a_dimension(y)
            }
            _ => false,
        };
        pats.iter()
            .all(|p| matches!(name(p), Some(Pat::Var(_) | Pat::Blank)))
            && !absurd
            && !self.calls_a_member(clause.body, pats.is_empty())
    }

    /// `applied`: no argument is in sight that a bare name could leave out.
    fn calls_a_member(&self, e: TmId, applied: bool) -> bool {
        let member = |t| matches!(self.tree[t], Text::Sibling(_));
        let call = |t| match self.tree[t] {
            Text::App(head, _) | Text::Section(head, _) => member(head),
            Text::Elim { subject, .. } => subject.is_none() && self.names_a_member(t),
            _ => false,
        };
        self.names_a_member(e) && (!applied || self.find_text(e, call).is_some())
    }

    /// The body of a function at its type. `whole`: the name under which its `where` functions are lifted.
    pub fn body(&mut self, cx: Cx, d: DeclId, ty: Val, whole: &str) -> Res<Tm> {
        let outer = std::mem::replace(&mut self.lifts.path, whole.into());
        let found = match self.tree[d].kind {
            DeclKind::Function { clauses, .. } if self.is_direct(d) => {
                let (clause, ahead) = (self.tree[clauses][0], self.skeleton_of(d));
                let goal = Goal {
                    ahead,
                    ..Goal::part(ty)
                };
                let found = self.peel(cx, d, clause, clause.pats.unwrap_or_default(), goal);
                self.told.stands_at = None;
                found.map(|it| it.tm)
            }
            DeclKind::Function { clauses, .. } => {
                let all = self.tree[clauses].iter().map(|it| it.at);
                self.told.stands_at = all.reduce(crate::told::up_to);
                self.clauses(cx, d, ty)
            }
            _ => unreachable!("a function"),
        };
        self.lifts.path = outer;
        found
    }

    /// Each pattern takes a binder of the goal (s4 §4.9).
    fn peel(
        &mut self,
        mut cx: Cx,
        d: DeclId,
        clause: Clause,
        mut pats: List<ArgPat>,
        mut goal: Goal,
    ) -> Res<Out> {
        self.m.meter.probe();
        // (what is left of the type stays a text as long as it shows the next binder)
        let (mut bound, mut rest, mut unfolded) = (Vec::new(), None, false);
        let body = loop {
            let shows = |&(_, t): &(antt_values::Scope, Tm)| matches!(self.m.node(t), Node::Pi(a, _) if !matches!(self.m.node(a), Node::PrfSort(_)));
            let shown = rest.filter(shows).filter(|_| !pats.is_empty());
            if let (None, Some((at, t))) = (shown, rest) {
                goal.ty = self.m.eval_in(at, t);
            }
            let Some(&pat) = self.tree[pats].first() else {
                let cx = self.where_block(cx, clause.wheres)?;
                goal.ty = self.goal_by_the_names(cx, goal.ty);
                break self.check(cx, clause.body, goal)?.tm;
            };
            if let ArgPat::Explicit(p) | ArgPat::Named(_, p) = pat {
                self.told.stands_at = Some(self.tree.pat_at(p));
            }
            let stated = goal.ty;
            goal.ty = if shown.is_some() {
                Val::NONE
            } else {
                unfolded |= self.m.open(goal.ty).tag() != Tag::Pi;
                self.m.former(goal.ty)
            };
            if let Some(phi) = self.partial(goal.ty) {
                if self.branches(phi).is_empty() {
                    self.block_out_of_reach(cx, phi, clause.wheres);
                    let how = Dead::Patterns {
                        block: !clause.wheres.is_empty(),
                    };
                    self.binders_passed_over(cx, phi, [clause.body; 2], how, [].into_iter());
                }
                let rest = &mut |el: &mut El, cx, goal| el.peel(cx, d, clause, pats, goal);
                break self
                    .enter_by(cx, clause.body, goal, rest)?
                    .expect("a partial type")
                    .tm;
            }
            if let (View::Ext(n, ..), ArgPat::Explicit(_)) = (self.m.view(goal.ty), pat) {
                let names = self.dimensions_named(cx, pats, n, goal.ty)?;
                for (level, &pat) in (cx.depth()..).zip(&self.tree[pats][..n as usize]) {
                    if let (ArgPat::Explicit(p), true) = (pat, self.tells())
                        && let Pat::Blank = self.tree[p]
                    {
                        cx = self.mark_cx(cx, Marked::PassedOver(level, self.tree.pat_at(p)));
                    }
                }
                let rest = &mut |el: &mut El, cx, goal| {
                    el.peel(cx, d, clause, pats.skip(n as usize), goal)
                };
                let meets = (Meets::ClausesBody, self.tree.at(clause.body), u32::MAX);
                break self.of_cube(cx, goal, &names, meets, rest)?.tm;
            }
            let place = self.place(goal.ahead).0;
            let taken = match pat {
                ArgPat::Named(label, p) => {
                    (self.place_named(d, clause, pats, label, goal.ahead)? == 0).then_some(p)
                }
                ArgPat::Explicit(p) => place.is_none().then_some(p),
                ArgPat::PassedOver { .. } => unreachable!("beneath a constructor"),
            };
            let (at, pi) = match shown {
                Some(it) => it,
                None if goal.ty.tag() == Tag::Pi => {
                    (self.m.scope_of(goal.ty), self.m.text_in(goal.ty))
                }
                None => return Err(self.nothing_to_bind(cx, pat, [stated, goal.ty])),
            };
            let Node::Pi(dom, cod) = self.m.node(pi) else {
                unreachable!("a Π")
            };
            let called = match taken.map(|p| self.tree[p]) {
                Some(Pat::Var(x)) => Called::Var(x),
                _ => Called::Hint(self.m.terms.binder(pi)),
            };
            let dom = self.m.eval_in(at, dom);
            if let Called::Var(x) = called {
                self.a_pattern_binds(x, dom, [true, false]);
            }
            if !unfolded {
                cx = self.before_the_argument(cx, self.m.terms.binder(pi));
            }
            let (mut inner, x) = self.bind(cx, called, dom);
            if let Some(p) = taken.filter(|&p| matches!(self.tree[p], Pat::Blank)) {
                let blank = antt_tree::made::Hovered::Token(self.tree.pat_at(p));
                self.hover_name(inner, blank, dom);
                if self.tells() {
                    let passed = Marked::PassedOver(cx.depth(), self.tree.pat_at(p));
                    inner = self.mark_cx(inner, passed);
                }
            }
            let unnamed = place.is_some_and(|it| it.instance) && matches!(called, Called::Hint(_));
            cx = if unnamed {
                self.a_candidate(inner, cx.depth())
            } else {
                inner
            };
            bound.push((self.binder_name(called), dom));
            rest = Some((self.m.push_on(at, x), cod));
            (goal.faces, goal.ahead) = (
                self.carry(goal.faces, Carried::At(x)),
                self.place(goal.ahead).1,
            );
            pats = pats.skip(usize::from(taken.is_some()));
        };
        let lam = |body, &(x, dom): &(Name, Val)| self.m.out().lam(x, binder_at(dom), body);
        Ok(Out::term(bound.iter().rev().fold(body, lam)))
    }

    fn block_out_of_reach(&mut self, cx: Cx, phi: Val, members: List<DeclId>) {
        self.m.meter.probe();
        for &g in &self.tree[members] {
            if let DeclKind::Function { ty, clauses } = self.tree[g].kind {
                self.holes_out_of_reach(cx, phi, ty);
                for clause in &self.tree[clauses] {
                    self.block_out_of_reach(cx, phi, clause.wheres);
                    self.holes_out_of_reach(cx, phi, clause.body);
                }
            } else if let DeclKind::Open { value, .. } = self.tree[g].kind {
                self.holes_out_of_reach(cx, phi, value);
            }
        }
    }

    /// For which of the run of implicit places ahead `{x}` is, the first of `pats`.
    pub fn place_named(
        &mut self,
        d: DeclId,
        clause: Clause,
        pats: List<ArgPat>,
        label: ArgLabel,
        ahead: u32,
    ) -> Res<usize> {
        let name = self.name(label.label.name);
        let DeclKind::Function { ty, .. } = self.tree[d].kind else {
            unreachable!("a function")
        };
        // (a `[φ]` does not end the run)
        let from = ahead.saturating_sub(self.skeleton_of(d)) as usize;
        let kinds = self.written_binders(ty).into_iter().skip(from);
        let run = (self.places(ahead).zip(kinds)).take_while(|it| it.1.0 != BinderKind::Explicit);
        let run = Vec::from_iter(run.map(|it| it.0));
        if let Some(k) = run.iter().position(|&it| {
            it == Some(Implicit {
                name,
                instance: label.instance,
            })
        }) {
            return Ok(k);
        }
        let run = Vec::from_iter(run.into_iter().flatten());
        let thing = |it: &Implicit| match it.instance {
            true => Thing::Instance(crate::told::sym(it.name)),
            false => Thing::Implicit(crate::told::sym(it.name)),
        };
        let (written, of, all) = (
            Thing::Label(label.label.name, label.instance),
            Thing::Decl(d),
            &self.tree[clause.pats.unwrap_or_default()],
        );
        let earlier = &all[..all.len() - pats.len()];
        let again =
            |p: &&ArgPat| matches!(p, ArgPat::Named(it, _) if it.label.name == label.label.name);
        let (binders, mut reached) = (self.written_binders(ty), 0);
        for p in earlier {
            let takes = |&(kind, x): &(BinderKind, Option<Var>)| match p {
                ArgPat::Named(it, _) => {
                    kind != BinderKind::Explicit
                        && x.is_some_and(|x| self.tree[x].name == it.label.name)
                }
                _ => kind == BinderKind::Explicit,
            };
            reached += binders.iter().skip(reached).position(takes).unwrap_or(0) + 1;
        }
        let implicit = |b: &&(BinderKind, Option<Var>)| b.0 != BinderKind::Explicit;
        let next = reached + binders.iter().skip(reached).take_while(implicit).count();
        let so_named = |b: &&(_, Option<Var>)| {
            implicit(b) && b.1.is_some_and(|x| self.tree[x].name == label.label.name)
        };
        let takers = binders.iter().take(next).filter(so_named).count();
        let found = if let Some(other) = run.iter().find(|it| it.name == name) {
            TypeMismatch::InOtherBrackets {
                binder: thing(other),
                binds: true,
            }
        } else if takers > 0 && earlier.iter().filter(again).count() == takers {
            TypeMismatch::ImplicitNamedAgain {
                implicit: written,
                of,
                before_the_next_explicit: next < binders.len(),
            }
        } else {
            let (nth, here) = (next as u32 + 1, run.iter().map(thing).collect());
            TypeMismatch::PatternNamesNoImplicit {
                written,
                of,
                nth,
                here,
            }
        };
        Err(found.at(label.label.at))
    }

    fn nothing_to_bind(&mut self, cx: Cx, pat: ArgPat, [stated, ty]: [Val; 2]) -> Finding {
        let (ArgPat::Explicit(p) | ArgPat::Named(_, p)) = pat else {
            unreachable!("beneath a constructor")
        };
        let pattern = match self.tree[p] {
            Pat::Var(x) => Some(Thing::Var(x)),
            _ => None,
        };
        let found = ExpectedFunctionType::PatternAtNoFunctionType {
            pattern,
            expected: self.show(cx, stated),
        };
        found.at(self.tree.pat_at(p)).waiting_on(self.waits_on(ty))
    }

    /// The names that the patterns give the dimensions of an extension type.
    fn dimensions_named(
        &mut self,
        cx: Cx,
        pats: List<ArgPat>,
        arity: u32,
        ty: Val,
    ) -> Res<Vec<Called>> {
        let mut names = Vec::new();
        for &pat in self.tree[pats].iter().take(arity as usize) {
            names.push(match pat {
                ArgPat::Explicit(p) => match self.tree[p] {
                    Pat::Var(x) => Called::Var(x),
                    _ => Called::Hint(Name(0)),
                },
                ArgPat::Named(label, _) => {
                    let written = Thing::Label(label.label.name, label.instance);
                    return Err(
                        TypeMismatch::DimensionBoundByAnImplicitPattern { arity, written }
                            .at(label.label.at),
                    );
                }
                ArgPat::PassedOver { .. } => unreachable!("beneath a constructor"),
            });
        }
        match self.tree[pats][0] {
            ArgPat::Explicit(first) if pats.len() < arity as usize => {
                let found = ExpectedFunctionType::ClauseBindsTooFewDimensions {
                    writes: pats.len() as u32,
                    arity,
                    expected: self.show(cx, ty),
                };
                Err(found.at(self.tree.pat_at(first)))
            }
            _ => Ok(names),
        }
    }
}
