// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Lemmas at atoms: instances by triggers (Detlefs, Nelson and Saxe), with their premises.
//!
//! A round goes through the atoms, the goal's first, and through those that instances bring. An instance whose premises are plain to see is taken at once.
//! The others wait until no atom is left, and are then tried from the last found on: its facts are the likeliest to serve those found earlier.

use super::Call;
use super::means::Ended;
use super::proof::{Node, Pf};
use super::read::{Atom, Stated};
use super::rules::{Applied, Given, Lemma, PARTS, Pattern, Unfit, statements};
use super::solve::{From, Gives, How, Hyp};
use super::write::Ex;
use crate::matcher::HeldBack;
use antt_values::{Cx, Map, Name, Set, Tag, Val, View};
use std::collections::VecDeque;
use std::rc::Rc;

/// The bounds of one round: instances, steps to a larger atom, statements of premises.
pub const TAKEN: usize = 64;
pub const GROWN: usize = 8;
pub const TRIED: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Round {
    /// the lemmas at the atoms that fit them
    Plain,
    /// the implications that have no variable, at each atom that their result names
    Implications,
    /// the instances that the bound on premises left out, or that name their atom only under an operation
    LeftOut,
}

/// The late readings, each with whether a match has asked for it.
#[derive(Default)]
pub struct Late {
    /// implications at each atom, and a second fit by η
    pub each_atom: HeldBack,
    /// at the calls that a fired clause has left
    pub fired: HeldBack,
    /// at the other writings of an atom
    pub writings: HeldBack,
}

pub struct Ask<'x> {
    pub round: Round,
    /// all that serve in this round, in order, rules too
    pub lemmas: &'x [Rc<Lemma>],
    /// what is at hand, without instances
    pub hyps: &'x [Hyp],
    /// the terms at hand, which may be premises
    pub givens: &'x [Given],
    /// those that the last attempt has read, the goal's first
    pub atoms: &'x [Atom],
    /// for the attempts at premises
    pub how: How,
    /// the count of steps at which it gives up
    pub until: u64,
}

/// What the rounds at one statement have brought.
#[derive(Default)]
pub struct Taken {
    pub hyps: Vec<Hyp>,
    /// the premises that were not proved, as types
    pub wanted: Vec<Val>,
    /// a lemma fitted an atom
    pub fitted: bool,
    /// a bound was met, or the steps were spent
    pub cut: bool,
    /// [`Round::LeftOut`] has something to try
    pub left_out: bool,
    /// the lemmas, by [`Lemma::number`], of which nothing showed the levels
    pub no_levels: Vec<u32>,
    /// nothing was found for an argument in `⦃ ⦄`
    pub no_instance: bool,
    /// each lemma with what its instances say
    met: Set<(u32, Vec<Said>)>,
    used: Set<u32>,
    waiting: Vec<Waiting>,
    from: Map<Atom, Origin>,
    /// the atoms that instances have let in
    brought: Vec<Atom>,
    /// The statements that were not proved, each with what may change that.
    failed: Map<Val, Failed>,
    /// of each fact in `hyps`, its atoms
    atoms: Vec<Vec<Atom>>,
}

/// How an atom came.
#[derive(Clone, Copy, Default)]
struct Origin {
    grown: usize,
    /// the lemma that brought it, if that had fitted by η
    by_eta: Option<u32>,
    /// the lemma in whose result it stands, while the premises are not proved: that lemma is not taken there
    held_by: Option<u32>,
}

struct Waiting {
    it: Rc<Instance>,
    from: Origin,
    size: u32,
    /// the premise that was not proved
    wants: Option<Val>,
}

struct Failed {
    /// how many hypotheses and facts there were
    had: [usize; 2],
    /// the atoms that have to do with it; `None`: not known
    group: Option<Set<Atom>>,
}

struct Instance {
    lemma: u32,
    applied: Applied,
    /// the atoms of its result and of its premises, each with whether it stands under an operation
    says: Vec<(Atom, bool)>,
    asks: Vec<Atom>,
    /// it says only that an atom equals itself
    idle: bool,
    /// the statements in its result; whether all of them hold, since it has no sum in it
    said: (Vec<Said>, bool),
}

#[derive(Default)]
pub struct Known {
    pub late: Late,
    pub no_levels: Vec<u32>,
    pub no_instance: bool,
    /// a match was left out or broken off, since the steps for it are spent
    pub(super) unpaid: bool,
    pub(super) rules: super::rules::Known,
    /// by lemma, trigger, place, context and whether calls that have fired are read
    fits: Map<(u32, Val, Val, Val, bool), Option<Rc<Instance>>>,
    /// the statements of premises, by context
    proved: Map<(Val, Val), Pf>,
    all_triggers: Map<u32, Rc<[Pattern]>>,
    sizes: Map<Val, u32>,
}

impl Known {
    pub(super) fn missed(&mut self, of: &Lemma, why: Option<&Unfit>) {
        match why {
            Some(Unfit::Levels) if !self.no_levels.contains(&of.number) => {
                self.no_levels.push(of.number)
            }
            Some(Unfit::Instance) => self.no_instance = true,
            _ => {}
        }
    }
}

/// What is left to a round.
struct Left {
    instances: usize,
    statements: usize,
    atoms: VecDeque<Atom>,
    seen: Set<Atom>,
    /// the hypotheses and then the facts taken
    facts: Vec<Hyp>,
    said: Set<Said>,
    /// the atoms of what rules have turned the premises in hand into
    turned: Vec<Atom>,
    /// premises that are no statements, and that nothing gives
    lacking: Vec<Val>,
    /// no attempt is made at a premise
    at_sight: bool,
}

/// A statement over the atoms.
type Said = (std::mem::Discriminant<Stated>, [Ex; 2]);

impl Call<'_, '_, '_> {
    /// One round, which adds to `taken`. Whether it has brought a fact.
    pub fn instances(&mut self, cx: Cx, ask: &Ask, taken: &mut Taken) -> bool {
        self.enters(cx);
        let (had, was_cut) = (taken.hyps.len(), self.tc.matcher.cut_short.get());
        let mut left = Left {
            instances: TAKEN,
            statements: TRIED,
            atoms: VecDeque::new(),
            seen: Set::default(),
            facts: [ask.hyps, &taken.hyps].concat(),
            said: Set::default(),
            turned: Vec::new(),
            lacking: Vec::new(),
            at_sight: false,
        };
        for it in &left.facts {
            if let Gives::Fact(it, _) = it.gives {
                left.said.extend(self.said(cx, it));
            }
        }
        let new = |it: &&Atom| !self.writings(**it).is_empty() && left.seen.insert(**it);
        left.atoms = (ask.atoms.iter().chain(&taken.brought).filter(new).copied()).collect();
        let serves = |it: &&Rc<Lemma>| {
            let implication = || it.has_no_variable() && (it.has_a_premise() || it.has_levels());
            it.at_atoms && (ask.round != Round::Implications || implication())
        };
        // (a hypothesis may be listed too)
        let mut terms = Set::default();
        let once = |it: &&Rc<Lemma>| terms.insert(it.term());
        let lemmas = ask.lemmas.iter().filter(serves).filter(once);
        let lemmas = Vec::from_iter(lemmas.map(|it| {
            let all = ask.round == Round::Implications || self.lemmas.late.each_atom.on;
            (&**it, self.triggers_for(cx, it, all))
        }));
        for (lemma, _) in lemmas.iter().filter(|it| it.0.triggers.is_empty()) {
            if let Some(it) = self.instance(cx, ask, lemma, (Val::NONE, Val::NONE)) {
                self.meet(cx, ask, (taken, &mut left), it, None);
            }
        }
        loop {
            while let Some(atom) = left.atoms.pop_front() {
                self.at_an_atom(cx, ask, &lemmas, (taken, &mut left), atom);
            }
            if !self.try_the_premises(cx, ask, taken, &mut left) {
                break;
            }
        }
        let mut seen = Set::default();
        let wanted = (taken.waiting.iter().filter_map(|it| it.wants)).chain(left.lacking);
        taken.wanted = wanted.filter(|&it| seen.insert(it)).collect();
        taken.cut |= self.tc.matcher.cut_short.get() != was_cut
            || std::mem::take(&mut self.lemmas.unpaid)
            || self.tc.steps() > ask.until;
        if ask.round == Round::Plain && !self.lemmas.late.each_atom.wanted.get() {
            self.look_for_later_triggers(cx, &lemmas, &left.seen);
        }
        let idle = |it: &&Rc<Lemma>| it.has_levels() && it.has_no_variable();
        let idle = ask.lemmas.iter().filter(idle).map(|it| it.number);
        taken.no_levels = (self.lemmas.no_levels.iter().copied().chain(idle))
            .filter(|it| !taken.used.contains(it))
            .collect();
        taken.no_instance = self.lemmas.no_instance;
        taken.hyps.len() > had
    }

    fn triggers_for(&mut self, cx: Cx, of: &Lemma, all: bool) -> Rc<[Pattern]> {
        if !(all && of.has_no_variable()) {
            return of.triggers[..].into();
        }
        if !self.lemmas.all_triggers.contains_key(&of.number) {
            let all = self.triggers(cx, of, true);
            self.lemmas.all_triggers.insert(of.number, all.into());
        }
        self.lemmas.all_triggers[&of.number].clone()
    }

    /// Asks for implications at each atom, if one has a trigger that has not served and may fit.
    fn look_for_later_triggers(
        &mut self,
        cx: Cx,
        lemmas: &[(&Lemma, Rc<[Pattern]>)],
        atoms: &Set<Atom>,
    ) {
        for (lemma, first) in lemmas {
            let all = self.triggers_for(cx, lemma, true);
            for later in all.iter().filter(|_| all.len() > first.len()) {
                let fits = |&atom: &Atom| self.may_trigger(cx, later, atom, 0);
                if first.iter().all(|it| it.value != later.value) && atoms.sorted().iter().any(fits)
                {
                    self.lemmas.late.each_atom.asked();
                    return;
                }
            }
        }
    }

    /// A trigger that names no variable and no level of its lemma fits its own atom alone.
    fn may_trigger(&mut self, cx: Cx, trigger: &Pattern, atom: Atom, writing: usize) -> bool {
        match trigger.closed {
            true => writing == 0 && self.atom(cx, trigger.value) == atom,
            false => (self.writings(atom).get(writing).copied())
                .is_some_and(|it| self.may_fit(trigger, it)),
        }
    }

    fn at_an_atom(
        &mut self,
        cx: Cx,
        ask: &Ask,
        lemmas: &[(&Lemma, Rc<[Pattern]>)],
        (taken, left): (&mut Taken, &mut Left),
        atom: Atom,
    ) {
        let (mut writing, mut idle) = (0, false);
        while writing < self.writings(atom).len() && (writing == 0 || idle) {
            let place = self.writings(atom)[writing];
            for (lemma, triggers) in lemmas {
                for trigger in triggers.iter() {
                    if self.tc.steps() > ask.until {
                        taken.cut = true;
                        return left.atoms.clear();
                    }
                    self.tc.m.tick();
                    if !self.may_trigger(cx, trigger, atom, writing) {
                        continue;
                    }
                    let pattern = if trigger.closed {
                        Val::NONE
                    } else {
                        trigger.value
                    };
                    let Some(it) = self.instance(cx, ask, lemma, (pattern, place)) else {
                        continue;
                    };
                    match it.idle {
                        true => idle |= self.lemmas.late.writings.asked(),
                        false => self.meet(cx, ask, (taken, left), it, Some((atom, place))),
                    }
                }
            }
            writing += 1;
        }
    }

    /// The lemma where the pattern fits the place.
    fn instance(
        &mut self,
        cx: Cx,
        ask: &Ask,
        lemma: &Lemma,
        (pattern, place): (Val, Val),
    ) -> Option<Rc<Instance>> {
        let place = if pattern == Val::NONE { pattern } else { place };
        let fired = self.lemmas.late.fired.on;
        let key = (lemma.number, pattern, place, cx.env.list, fired);
        if let Some(known) = self.lemmas.fits.get(&key) {
            return known.clone();
        }
        let find = |call: &mut Self| {
            let refused = call.tc.clocks_refused();
            let all = (lemma, lemma.arguments());
            let applied = call.applied(cx, all, (pattern, place), Some(ask.givens));
            call.lemmas.missed(lemma, applied.as_ref().err());
            // (more terms may come to hand; and what a clock cut short may fit once the clocks count anew)
            let lasts = !matches!(applied, Err(Unfit::Instance));
            let it = (applied.ok()).and_then(|it| call.looked_at(cx, ask, lemma, it));
            (it, lasts && call.tc.clocks_refused() == refused)
        };
        // (one match may take all that is left of a share)
        let (it, lasts) = match ask.until {
            u64::MAX => find(self),
            until => {
                let steps = until.saturating_sub(self.tc.steps()) + 1;
                let found = crate::tc::within(self, |it| it.tc, steps, find);
                self.lemmas.unpaid |= found.is_none();
                found.unwrap_or_default()
            }
        };
        if lasts {
            self.lemmas.fits.insert(key, it.clone());
        }
        it
    }

    fn looked_at(
        &mut self,
        cx: Cx,
        ask: &Ask,
        lemma: &Lemma,
        mut applied: Applied,
    ) -> Option<Rc<Instance>> {
        applied.ty = self.of_the_context(cx, applied.ty)?;
        let mut result = (self.applied_value(&applied, None), applied.ty);
        if lemma.to_be_turned {
            let (proof, (value, ty)) = (self.own().1, result);
            let (_, turned) = self.turned_forward(cx, ask.lemmas, 0, Given { proof, value, ty })?;
            result = (turned.value, turned.ty);
        }
        let mut stated = self.statements_in(cx, result);
        stated.retain(|&it| !self.names_a_proof(it));
        (!stated.is_empty()).then_some(())?;
        let says = self.atoms_of(cx, &stated);
        let asks = applied.premises.iter();
        let asks = asks.flat_map(|&it| self.atoms_asked(cx, it)).collect();
        let said = Vec::from_iter(stated.iter().filter_map(|&it| self.said(cx, it)));
        let all = said.len() == stated.len() && self.is_read(cx, applied.ty, false, &mut { PARTS });
        Some(Rc::new(Instance {
            lemma: lemma.number,
            idle: matches!((&stated[..], &says[..]), ([it @ Stated::Eq(..)], [a, b])
                if a == b && self.at_sight(cx, *it).is_some()),
            said: (said, all),
            applied,
            says,
            asks,
        }))
    }

    fn said(&mut self, cx: Cx, it: Stated) -> Option<Said> {
        use Stated::*;
        let (Le(a, b) | Eq(a, b) | NotLe(a, b) | NotEq(a, b)) = it else {
            return None;
        };
        let both = [a, b].map(|it| self.number(cx, it, false));
        Some((std::mem::discriminant(&it), both))
    }

    /// It names a variable that stands in for a proof.
    fn names_a_proof(&mut self, it: Stated) -> bool {
        use Stated::*;
        matches!(it, Le(a, b) | Eq(a, b) | NotLe(a, b) | NotEq(a, b)
            if self.tc.names_a_rigid(a) || self.tc.names_a_rigid(b))
    }

    fn atoms_asked(&mut self, cx: Cx, premise: Val) -> Vec<Atom> {
        let value = self.tc.rigid(premise).1;
        let mut stated = self.statements_in(cx, (value, premise));
        stated.retain(|&it| !self.names_a_proof(it));
        Vec::from_iter(self.atoms_of(cx, &stated).iter().map(|it| it.0))
    }

    fn atoms_of(&mut self, cx: Cx, stated: &[Stated]) -> Vec<(Atom, bool)> {
        let mut all = Vec::new();
        for &it in stated {
            let atoms = self.atoms_written(it);
            all.extend(atoms.into_iter().map(|it| (self.atom(cx, it.0), it.1)));
        }
        all
    }

    /// The instance is dropped, taken, or put among those that wait.
    fn meet(
        &mut self,
        cx: Cx,
        ask: &Ask,
        (taken, left): (&mut Taken, &mut Left),
        it: Rc<Instance>,
        at: Option<(Atom, Val)>,
    ) {
        let mut from = at.and_then(|it| taken.from.get(&it.0).copied());
        if from.is_some_and(|from| from.held_by == Some(it.lemma)) {
            return;
        }
        if let Some((atom, _)) = at {
            if !it.says.contains(&(atom, false)) {
                let under = it.says.contains(&(atom, true));
                taken.left_out |= under;
                if !(under && ask.round == Round::LeftOut) {
                    return;
                }
            }
            let again = it.applied.by_eta && from.is_some_and(|from| from.by_eta == Some(it.lemma));
            if again && !self.lemmas.late.each_atom.asked() {
                return;
            }
        }
        taken.fitted = true;
        let key = (it.lemma, it.said.0.clone());
        let repeats = it.said.1 && it.said.0.iter().all(|it| left.said.contains(it));
        if repeats || taken.met.contains(&key) {
            return;
        }
        let mut premises = it.applied.premises.iter().copied();
        let looked_for = &it.applied.looked_for;
        if let Some(it) = premises.find(|&it| !self.may_be_had(cx, ask, it, &mut { PARTS })) {
            return match looked_for.contains(&it) {
                true => self.lemmas.no_instance = true,
                false => left.lacking.push(it),
            };
        }
        if left.instances == 0 {
            taken.cut = true;
            return;
        }
        left.instances -= 1;
        taken.met.insert(key);
        from.get_or_insert_default().by_eta = it.applied.by_eta.then_some(it.lemma);
        let it = Waiting {
            from: from.unwrap_or_default(),
            size: at.map_or(u32::MAX, |it| self.size(it.1)),
            wants: None,
            it,
        };
        left.at_sight = true;
        let proofs = self.premises(cx, ask, (taken, left), &it.it);
        left.at_sight = false;
        if let Ok(proofs) = proofs {
            return self.take(cx, ask, (taken, left), it, &proofs);
        }
        self.brings(taken, left, &it, true);
        taken.waiting.push(it);
    }

    /// The atoms of its result, of its premises and of what rules have turned those into may trigger, if they have not grown too often.
    /// What other lemmas say of the atoms of a result may prove its premise; its own lemma is `held` back there until then.
    fn brings(&mut self, taken: &mut Taken, left: &mut Left, by: &Waiting, held: bool) {
        let turned = std::mem::take(&mut left.turned);
        let asks = by.it.asks.iter().chain(&turned).map(|&it| (it, false));
        for (atom, held) in by.it.says.iter().map(|it| (it.0, held)).chain(asks) {
            if let Some(from) = taken.from.get_mut(&atom).filter(|_| !held)
                && from.held_by.take().is_some()
            {
                left.seen.remove(&atom);
            }
            let written = self.writings(atom).first().copied();
            let Some(written) = written.filter(|_| !left.seen.contains(&atom)) else {
                continue;
            };
            let larger = self.size(written) > by.size;
            let (grown, held_by) = (
                by.from.grown + usize::from(larger),
                held.then_some(by.it.lemma),
            );
            if grown > GROWN {
                taken.cut = true;
            } else {
                let from = Origin {
                    grown,
                    held_by,
                    ..by.from
                };
                taken.from.entry(atom).or_insert(from);
                left.seen.insert(atom);
                left.atoms.push_back(atom);
                taken.brought.push(atom);
            }
        }
    }

    /// Its nodes as it stands, counted as in a tree.
    fn size(&mut self, v: Val) -> u32 {
        let v = self.tc.m.open(v);
        if v.tag() <= Tag::Lit || v.tag() == Tag::Var {
            return 1;
        } else if let Some(&known) = self.lemmas.sizes.get(&v) {
            return known;
        }
        self.tc.m.deeper();
        let m = &*self.tc.m;
        let text = match m.is_closure(v) {
            true => m.terms.weight(m.text_in(v)).into(),
            false => 1,
        };
        let parts = m.parts(v).from(m.has_lenv(v).into());
        let size = (parts.iter()).fold(text, |sum: u32, it| sum.saturating_add(self.size(it)));
        self.lemmas.sizes.insert(v, size);
        size
    }

    fn take(
        &mut self,
        cx: Cx,
        ask: &Ask,
        (taken, left): (&mut Taken, &mut Left),
        it: Waiting,
        proofs: &[Pf],
    ) {
        let made = self.with_proofs(&it.it.applied, proofs, None);
        for gives in self.gives(cx, ask.lemmas, made).unwrap_or_default() {
            let stated = statements(std::slice::from_ref(&gives));
            if stated.iter().any(|&it| self.names_a_proof(it)) {
                continue;
            } else if let Gives::Fact(it, _) = gives
                && self.said(cx, it).is_some_and(|it| !left.said.insert(it))
            {
                continue;
            }
            let atoms = self.atoms_of(cx, &stated);
            taken.atoms.push(atoms.iter().map(|it| it.0).collect());
            let from = From::Instance;
            taken.hyps.push(Hyp { gives, from });
            left.facts.extend(taken.hyps.last().cloned());
        }
        taken.used.insert(it.it.lemma);
        self.brings(taken, left, &it, false);
    }

    /// Up to the first instance whose premises are proved. Whether there is one, or a new atom.
    fn try_the_premises(&mut self, cx: Cx, ask: &Ask, taken: &mut Taken, left: &mut Left) -> bool {
        let mut order = Vec::from_iter(0..taken.waiting.len());
        if ask.round != Round::LeftOut {
            order.reverse();
        }
        for k in order {
            let mut it = taken.waiting.remove(k);
            match self.premises(cx, ask, (taken, left), &it.it) {
                Ok(proofs) => {
                    self.take(cx, ask, (taken, left), it, &proofs);
                    return true;
                }
                Err(premise) => it.wants = Some(premise),
            }
            self.brings(taken, left, &it, true);
            taken.waiting.insert(k, it);
        }
        !left.atoms.is_empty()
    }

    /// `Err`: the first that is not proved.
    fn premises(
        &mut self,
        cx: Cx,
        ask: &Ask,
        (taken, left): (&mut Taken, &mut Left),
        it: &Instance,
    ) -> Result<Vec<Pf>, Val> {
        let all = it.applied.premises.iter();
        all.map(|&it| (self.premise(cx, ask, (taken, left), it, &mut { PARTS })).ok_or(it))
            .collect()
    }

    fn premise(
        &mut self,
        cx: Cx,
        ask: &Ask,
        (taken, left): (&mut Taken, &mut Left),
        ty: Val,
        parts: &mut usize,
    ) -> Option<Pf> {
        self.tc.m.deeper();
        *parts = parts.checked_sub(1)?;
        if let Some(&known) = self.lemmas.proved.get(&(cx.env.list, ty)) {
            return Some(known);
        } else if let Some(stated) = self.statement(cx, ty) {
            let proof = self.proved(cx, ask, (taken, left), (stated, ty))?;
            let proof = self.shared(ty, proof);
            self.lemmas.proved.insert((cx.env.list, ty), proof);
            return Some(proof);
        } else if let Some(given) = self.at_hand(cx, ask.givens, ty) {
            return Some(given.proof);
        } else if let Some((rule, premise)) = self.turned_backward(cx, ask.lemmas, ty) {
            let atoms = self.atoms_asked(cx, premise);
            left.turned.extend(atoms);
            let proof = self.premise(cx, ask, (taken, left), premise, parts)?;
            return Some(self.pf(Node::App(rule, vec![proof])));
        }
        let mut fields = Vec::new();
        for (label, field) in self.fields_to_give(cx, ty)? {
            fields.push((label, self.premise(cx, ask, (taken, left), field, parts)?));
        }
        Some(self.pf(Node::Rec(fields)))
    }

    /// Of a record that can be written where the call stands, if no field's type depends on another field.
    fn fields_to_give(&mut self, cx: Cx, ty: Val) -> Option<Vec<(Name, Val)>> {
        let ty = self.tc.m.force(ty);
        let labels = self.tc.m.record_fields(ty)?.2;
        if let View::Record(r, ..) = self.tc.m.view(ty)
            && crate::fields::private_field(self.tc, r).is_some()
        {
            return None;
        }
        let record = self.tc.rigid(ty).1;
        let labels = self.tc.m.terms.labels(labels).iter().enumerate();
        let field = |(k, &label)| {
            let field = self.tc.m.field_type(ty, record, k);
            Some((label, self.of_the_context(cx, field)?))
        };
        labels.map(field).collect()
    }

    /// Whether it is of a form in which a premise can be had.
    fn may_be_had(&mut self, cx: Cx, ask: &Ask, ty: Val, parts: &mut usize) -> bool {
        self.tc.m.deeper();
        *parts = parts.saturating_sub(1);
        self.statement(cx, ty).is_some()
            || self.at_hand(cx, ask.givens, ty).is_some()
            || self.turned_backward(cx, ask.lemmas, ty).is_some()
            || (self.fields_to_give(cx, ty)).is_some_and(|all| {
                (all.iter()).all(|it| *parts > 0 && self.may_be_had(cx, ask, it.1, parts))
            })
    }

    /// By the facts so far. It is not tried again before a fact has come that has to do with it.
    fn proved(
        &mut self,
        cx: Cx,
        ask: &Ask,
        (taken, left): (&mut Taken, &mut Left),
        (stated, ty): (Stated, Val),
    ) -> Option<Pf> {
        if let done @ Some(_) = self.at_sight(cx, stated) {
            return done;
        } else if left.at_sight {
            return None;
        }
        if let Some(Failed { had, group }) = taken.failed.get(&ty)
            && had[0] == ask.hyps.len()
        {
            let bears = |atoms: &Vec<Atom>| {
                let of_the_group = |it| group.as_ref().is_none_or(|all| all.contains(it));
                atoms.is_empty() || atoms.iter().any(of_the_group)
            };
            taken.atoms[had[1]..].iter().any(bears).then_some(())?;
        }
        if left.statements == 0 || self.tc.steps() > ask.until {
            (taken.cut, taken.left_out) = (true, taken.left_out || left.statements == 0);
            return None;
        }
        left.statements -= 1;
        let sums = |it: &Hyp| matches!(it.gives, Gives::Sum(_));
        let how = How {
            sums: ask.how.sums || taken.hyps.iter().any(sums),
            ..ask.how
        };
        let group = match self.tried(cx, (stated, ty), &left.facts, how) {
            Err(proof) => return Some(proof),
            Ok((Ended::Fails(values), _)) => Some(values.iter().map(|it| it.0).collect()),
            Ok((Ended::Stopped(_), _)) => None,
        };
        let had = [ask.hyps.len(), taken.hyps.len()];
        taken.failed.insert(ty, Failed { had, group });
        None
    }
}
