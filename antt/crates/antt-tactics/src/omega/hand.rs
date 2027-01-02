// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What is at hand: the list's terms, the goal's binders, the variables in reach, and the fields of those that are records.

use super::Call;
use super::proof::{Node, Pf};
use super::read::Stated;
use super::rules::{Given, Lemma};
use super::solve::{From, Gives, Hyp, Sum};
use crate::fields::{self, Cut, Missed};
use crate::list::Function;
use antt_tree::call::For;
use antt_values::globals::Field;
use antt_values::{ConId, Cx, Entry, Map, Name, Val, View};
use std::rc::Rc;

/// The sums that are taken apart within the counts, and those that are looked at for that.
const SUMS: [u64; 2] = [16, 64];
/// The cases of one sum.
const CASES: u32 = 16;
/// How many parts of one term's type are looked at: a type may compute to pairs without end.
const PARTS: u32 = 1_024;

/// The steps in which a type may compute the binder of a case away.
const TO_COMPUTE: u64 = 500;

#[derive(Clone, Copy, PartialEq)]
pub enum Is {
    Number,
    Stated(Stated),
    Record,
    Function,
    Sum,
    Other,
}

/// A term at hand, by its place in [`Hand::items`].
pub type Id = usize;

pub struct Item {
    pub given: Given,
    pub is: Is,
    /// what `omega` itself reads in a comparison; `given` stays as it was, so that the list's rules see it too
    compared: Option<(Stated, Pf)>,
    from: From,
    /// of a field: the item that the walk began at
    root: Id,
    /// the depth of the context in which it was met
    cx: Cx,
    /// whether the forward rules were tried; the first that fitted, and what it made
    asked: bool,
    turned: Option<(usize, Rc<[Gives]>)>,
    sum: Option<Option<Rc<Sum>>>,
    lemma: Option<Option<Rc<Lemma>>>,
}

/// The fields of some items.
#[derive(Default)]
pub struct Walked {
    fields: Vec<Id>,
    pub missed: Missed,
}

#[derive(Default)]
pub struct Hand {
    pub items: Vec<Item>,
    pub listed: Vec<Id>,
    /// the goal's binders around the part in hand, the outermost first
    pub binders: Vec<Id>,
    reach: Option<Rc<[Id]>>,
    /// by the roots, and whether the walk had counts
    walks: Map<(Vec<Id>, bool), Rc<Walked>>,
    projected: Map<(Pf, Name), Pf>,
    reaches: antt_values::Reach,
}

/// What is at hand for one statement, in the order of reading.
#[derive(Clone, Default)]
pub struct Laid {
    pub items: Vec<Id>,
    /// what the walks over fields did not look into, if they met a field or a seal
    pub missed: Option<Missed>,
}

impl Call<'_, '_, '_> {
    pub fn item(&mut self, cx: Cx, given: Given, from: From, root: Option<Id>) -> Id {
        let is = self.what_is(cx, given.ty);
        let compared = match is {
            Is::Number | Is::Stated(_) => None,
            _ => self.turn_compare_forward(cx, given),
        };
        let id = self.hand.items.len();
        self.hand.items.push(Item {
            given,
            is,
            compared,
            from,
            root: root.unwrap_or(id),
            cx,
            asked: false,
            turned: None,
            sum: None,
            lemma: None,
        });
        id
    }

    fn what_is(&mut self, cx: Cx, ty: Val) -> Is {
        if ty == self.kit.numbers {
            return Is::Number;
        } else if let Some(it) = self.statement(cx, ty) {
            return Is::Stated(it);
        }
        let head = self.tc.m.force(ty);
        match self.tc.m.view(head) {
            View::Data(d, ..) if d == self.kit.nat.0 => Is::Number,
            View::Data(..) if self.sides(head).is_some() => Is::Sum,
            View::RecTy(..) | View::Record(..) => Is::Record,
            View::Pi(..) if self.tc.term_pi(head).is_some() => Is::Function,
            _ => Is::Other,
        }
    }

    /// The variable that `cx` has bound last.
    pub fn innermost(&mut self, cx: Cx) -> Id {
        let l = cx.depth - 1;
        let (value, ty) = (self.tc.m.value_at(cx, l), self.tc.m.type_at(cx, l));
        let var = self.tc.var(cx, l);
        let proof = self.pf(Node::Tm(var, cx.depth));
        self.item(cx, Given { proof, value, ty }, From::AtHand, None)
    }

    /// Nothing is built on what holds an unknown. A hole of the text is a term like another.
    pub fn is_open(&mut self, cx: Cx, both: [Val; 2]) -> bool {
        self.tc.m.open_blanks() != [0; 2]
            && both.iter().any(|&it| unknown(self.tc, cx, it).is_some())
    }

    /// The last bound first.
    fn reach(&mut self) -> Rc<[Id]> {
        if let Some(known) = &self.hand.reach {
            return known.clone();
        }
        self.tc.needs_the_hypotheses();
        let (cx, mut all) = (self.cx, Vec::new());
        for l in self.tc.reach.clone().into_iter().rev() {
            let m = &mut *self.tc.m;
            let (ty, value) = (m.type_at(cx, l), m.value_at(cx, l));
            let a_term = matches!(m.entry_at(cx, l), Entry::Var | Entry::Let);
            // (of a statement only the type counts)
            if a_term
                && ty != Val::NONE
                && !self.is_open(cx, [ty; 2])
                && (!self.is_open(cx, [value; 2]) || self.statement(cx, ty).is_some())
            {
                let var = self.tc.var(cx, l);
                let proof = self.pf(Node::Tm(var, cx.depth));
                all.push(self.item(cx, Given { proof, value, ty }, From::AtHand, None));
            }
        }
        self.hand.reach.insert(all.into()).clone()
    }

    /// Of a data type that is declared as `⊎` is: each constructor, with the type of its field.
    pub fn sides(&mut self, head: Val) -> Option<[(ConId, Val); 2]> {
        let View::Data(d, _, _, args) = self.tc.m.view(head) else {
            return None;
        };
        (args.len() == 2).then_some(())?;
        let data = self.tc.m.data(d);
        let takes = |k: u32| {
            let con = &data.cons[k as usize];
            matches!(*con.fields, [Field::Ext(t)] if self.tc.m.terms.var(t) == Some(1 - k))
                && con.dims == 0
        };
        let plain = data.params.len() == 2 && data.sorts.len() == 1 && data.cons.len() == 2;
        (plain && takes(0) && takes(1))
            .then(|| [0, 1].map(|k| (ConId(data.first_con.0 + k), args.get(k as usize))))
    }

    fn projected(&mut self, of: Pf, label: Name) -> Pf {
        if let Some(&known) = self.hand.projected.get(&(of, label)) {
            return known;
        }
        let it = self.pf(Node::Proj(of, label));
        self.hand.projected.insert((of, label), it);
        it
    }

    /// The fields of those that may be records.
    pub fn walked(&mut self, cx: Cx, roots: &[Id], counted: bool) -> Rc<Walked> {
        let may = |&it: &Id| matches!(self.hand.items[it].is, Is::Record | Is::Other);
        let key = (Vec::from_iter(roots.iter().copied().filter(may)), counted);
        if let Some(known) = self.hand.walks.get(&key) {
            return known.clone();
        }
        let given = |&it: &Id| self.hand.items[it].given;
        let values = Vec::from_iter(key.0.iter().map(given).map(|it| (it.value, it.ty)));
        let found = match counted {
            true => fields::of(self.tc, cx.depth, &values),
            false => fields::all_of(self.tc, cx.depth, &values),
        };
        let mut fields = Vec::new();
        for it in &found.fields {
            // (a listed record is read by its fields at once, as if they were listed; its term may hold a hole)
            let root = key.0[it.root];
            let listed = self.hand.listed.contains(&root);
            let written = listed && !self.for_search;
            if self.is_open(cx, [it.ty, if written { it.ty } else { it.value }]) {
                continue;
            }
            let from = self.hand.items[root].given.proof;
            let proof = (found.path(it).into_iter()).fold(from, |of, f| self.projected(of, f));
            let (value, ty) = (it.value, it.ty);
            let from = if listed { From::AtHand } else { From::Field };
            fields.push(self.item(cx, Given { proof, value, ty }, from, Some(root)));
        }
        let missed = found.missed;
        let it = Rc::new(Walked { fields, missed });
        self.hand.walks.insert(key, it.clone());
        it
    }

    fn lay(&mut self, cx: Cx, roots: &[Id], counted: bool, laid: &mut Laid) {
        let walked = self.walked(cx, roots, counted);
        laid.items.extend(&walked.fields);
        let its = &walked.missed;
        if walked.fields.is_empty() && its.seals.is_empty() && its.cut == Cut::No {
            return;
        }
        let listed =
            |v: &Val| (self.hand.listed.iter()).any(|&it| self.hand.items[it].given.value == *v);
        let all = laid.missed.get_or_insert_default();
        if its.cut != Cut::No && all.cut == Cut::No {
            (all.cut, all.not_entered) = (its.cut, its.not_entered);
        }
        (all.large).extend(its.large.iter().filter(|v| !listed(v)));
        let new = Vec::from_iter(its.seals.iter().filter(|d| !all.seals.contains(d)).copied());
        all.seals.extend(new);
    }

    /// The list's terms, with their fields; the goal's binders, the innermost first; what is in reach.
    pub fn laid_out(&mut self, counted: bool) -> Laid {
        let (listed, mut laid) = (self.hand.listed.clone(), Laid::default());
        laid.items.extend(&listed);
        self.lay(self.cx, &listed, counted, &mut laid);
        laid.items.extend(self.hand.binders.iter().rev());
        laid.items.extend(self.reach().iter());
        laid
    }

    /// The fields of the binders and of what is in reach are added: each has a walk of its own.
    pub fn add_fields(&mut self, cx: Cx, counted: bool, laid: &mut Laid) {
        let binders = Vec::from_iter(self.hand.binders.iter().rev().copied());
        self.lay(cx, &binders, counted, laid);
        let reach = self.reach();
        self.lay(self.cx, &reach, counted, laid);
    }

    /// The first forward rule is tried on each that has not been asked. Whether one fitted.
    pub fn turn(&mut self, items: &[Id]) -> bool {
        let unasked = |it: &Item| !it.asked && !matches!(it.is, Is::Number | Is::Stated(_));
        let items = Vec::from_iter(items.iter().filter(|&&it| unasked(&self.hand.items[it])));
        if items.is_empty() {
            return false;
        }
        let (rules, mut any) = (self.listed_lemmas(), false);
        for &id in items
            .into_iter()
            .filter(|_| rules.iter().any(|it| it.role.is_forward()))
        {
            let (cx, given) = (self.hand.items[id].cx, self.hand.items[id].given);
            let turned = self.turned_from(cx, &rules, 0, given);
            any |= turned.is_some();
            let it = &mut self.hand.items[id];
            (it.asked, it.turned) = (true, turned.map(|(k, gives)| (k, gives.into())));
        }
        any
    }

    fn turned_from(
        &mut self,
        cx: Cx,
        rules: &[Rc<Lemma>],
        from: usize,
        it: Given,
    ) -> Option<(usize, Vec<Gives>)> {
        let (k, made) = self.turned_forward(cx, rules, from, it)?;
        Some((k, self.gives(cx, &[], made).unwrap_or_default()))
    }

    /// What the other rules make of those that one rule has turned.
    pub fn turned_further(&mut self, items: &[Id]) -> Vec<Hyp> {
        let (rules, mut more) = (self.listed_lemmas(), Vec::new());
        for &id in items {
            let it = &self.hand.items[id];
            let (cx, given, from) = (it.cx, it.given, it.from);
            let mut last = it.turned.as_ref().map(|it| it.0);
            while let Some((k, gives)) =
                last.and_then(|k| self.turned_from(cx, &rules, k + 1, given))
            {
                more.extend(gives.into_iter().map(|gives| Hyp { gives, from }));
                last = Some(k);
            }
        }
        more
    }

    /// The facts of the items.
    pub fn facts(&self, items: &[Id]) -> Vec<Hyp> {
        let mut all = Vec::new();
        for it in items.iter().map(|&it| &self.hand.items[it]) {
            let own = match it.is {
                Is::Stated(says) => Some(Gives::Fact(says, it.given.proof)),
                _ => (it.compared).map(|(says, proof)| Gives::Fact(says, proof)),
            };
            let turned = it.turned.iter().flat_map(|it| it.1.iter().cloned());
            let facts = turned.filter(|it| matches!(it, Gives::Fact(..)));
            let from = it.from;
            all.extend(
                own.into_iter()
                    .chain(facts)
                    .map(|gives| Hyp { gives, from }),
            );
        }
        all
    }

    /// The sums among the items, and how many a count has left out.
    pub fn sums(&mut self, items: &[Id], counted: bool) -> (Vec<Hyp>, usize) {
        let [most, looks] = SUMS.map(|n| if counted { self.tc.more(n) } else { u64::MAX });
        let (mut all, mut looked, mut left_out) = (Vec::new(), 0, 0);
        for &id in items {
            let it = &self.hand.items[id];
            let turned = it.turned.iter().flat_map(|it| it.1.iter().cloned());
            let mut found = Vec::from_iter(turned.filter(|it| matches!(it, Gives::Sum(_))));
            let from = it.from;
            if it.is == Is::Sum && looked == looks {
                left_out += 1;
            } else if it.is == Is::Sum {
                looked += 1;
                found.extend(self.sum_of(id).map(Gives::Sum));
            }
            for gives in found {
                match all.len() as u64 == most {
                    true => left_out += 1,
                    false => all.push(Hyp { gives, from }),
                }
            }
        }
        (all, left_out)
    }

    pub fn sum_of(&mut self, id: Id) -> Option<Rc<Sum>> {
        if self.hand.items[id].sum.is_none() {
            let (cx, given) = (self.hand.items[id].cx, self.hand.items[id].given);
            let rules = self.listed_lemmas();
            let mut left = [PARTS, CASES - 1];
            let it = self.sum(cx, &rules, (given, None), &mut left);
            self.hand.items[id].sum = Some(it);
        }
        self.hand.items[id].sum.clone()?
    }

    /// The rules have changed: what was read with them is read again.
    pub fn asks_the_rules_again(&mut self) {
        (self.hand.items.iter_mut())
            .for_each(|it| (it.sum, it.asked, it.turned) = (None, false, None));
    }

    /// `left`: the parts to look at, and the splits to take.
    fn sum(
        &mut self,
        cx: Cx,
        rules: &[Rc<Lemma>],
        (it, case): (Given, Option<u32>),
        left: &mut [u32; 2],
    ) -> Option<Rc<Sum>> {
        let (head, had) = (self.tc.m.force(it.ty), left[1]);
        let case = case.or(Some(self.tc.next_rigid()));
        let mut side = |call: &mut Self, ty| {
            let ((name, proof), value, mut gives) = (call.own(), call.tc.rigid(ty).1, Vec::new());
            call.collect(
                cx,
                rules,
                (Given { proof, value, ty }, case),
                &mut gives,
                left,
            );
            (!gives.is_empty()).then_some((name, gives))
        };
        let [a, b] = self.sides(head)?;
        let sides = side(self, a.1).and_then(|a| Some([a, side(self, b.1)?]));
        match (sides, left[1].checked_sub(1)) {
            (Some(sides), Some(less)) => {
                left[1] = less;
                let (on, ty) = (it.proof, head);
                Some(Rc::new(Sum { on, ty, sides }))
            }
            // (one that says nothing takes no room; one that has too many cases leaves none, so that those around it are not read)
            (sides, _) => {
                left[1] = if sides.is_none() && left[1] > 0 {
                    had
                } else {
                    0
                };
                None
            }
        }
    }

    /// A statement; what the first forward rule makes of it; a record by its fields; a sum. `None`: nothing of it is read.
    pub fn gives(&mut self, cx: Cx, rules: &[Rc<Lemma>], it: Given) -> Option<Vec<Gives>> {
        let mut all = Vec::new();
        self.collect(cx, rules, (it, None), &mut all, &mut [PARTS, CASES - 1]);
        (!all.is_empty()).then_some(all)
    }

    /// `case`: the variables from this level on stand for the binders of cases.
    fn collect(
        &mut self,
        cx: Cx,
        rules: &[Rc<Lemma>],
        (it, case): (Given, Option<u32>),
        all: &mut Vec<Gives>,
        left: &mut [u32; 2],
    ) {
        let Some(less) = left[0].checked_sub(1) else {
            return;
        };
        left[0] = less;
        self.tc.m.deeper();
        let is = self.what_is(cx, it.ty);
        if let Is::Stated(says) = is {
            return all.push(Gives::Fact(says, it.proof));
        } else if is == Is::Number {
            return;
        }
        // (a record whose type names the binder of a case may have fields whose types do not)
        let names = |level| self.tc.m.reach(it.ty, &mut self.hand.reaches) > level;
        let bound = is == Is::Record && case.is_some_and(names);
        if !bound && let Some((says, proof)) = self.turn_compare_forward(cx, it) {
            all.push(Gives::Fact(says, proof));
        }
        if !bound
            && let Some((_, made)) = self.turned_forward(cx, rules, 0, it)
            && let Some(ty) = self.free_of(cx, made.ty, case)
        {
            self.collect(cx, &[], (Given { ty, ..made }, case), all, left);
        }
        if is == Is::Sum {
            all.extend(self.sum(cx, rules, (it, case), left).map(Gives::Sum));
        } else if is == Is::Record {
            let head = self.tc.m.force(it.ty);
            let (at, types, labels) = self.tc.m.record_fields(head).expect("a record");
            let declared = fields::declared_record(self.tc.m, head);
            let mut earlier = Vec::new();
            for ((&ty, &label), k) in types.iter().zip(self.tc.m.terms.labels(labels)).zip(0..) {
                let names_one = bound || self.tc.m.terms.mentions(ty, 0, k);
                let ty = self.tc.m.eval_with(at, &earlier, ty);
                let value = self.tc.m.proj(it.value, label);
                earlier.push(value);
                let hidden = declared.is_some_and(|r| self.tc.field_hidden(r, k));
                if !hidden
                    && let Some(ty) = (self.free_of(cx, ty, case.filter(|_| names_one)))
                        .or_else(|| (self.what_is(cx, ty) == Is::Record).then_some(ty))
                {
                    let proof = self.projected(it.proof, label);
                    self.collect(cx, rules, (Given { proof, value, ty }, case), all, left);
                }
            }
        }
    }

    /// The type in a form that names no binder of a case, as it is written or computed.
    fn free_of(&mut self, cx: Cx, ty: Val, case: Option<u32>) -> Option<Val> {
        if case.is_none_or(|level| self.tc.m.reach(ty, &mut self.hand.reaches) <= level) {
            return Some(ty);
        }
        let computed = |tc: &mut crate::Tc| tc.normal_within(TO_COMPUTE, cx, (ty, Val::NONE), true);
        let it = self.tc.reading(cx, ty).or_else(|| computed(self.tc))?;
        Some(self.tc.m.eval_in(cx.env, it))
    }

    /// The functions among the items that serve as lemmas or turn a goal.
    pub fn functions(&mut self, items: &[Id]) -> Vec<Rc<Lemma>> {
        let mut all = Vec::new();
        for &id in items {
            let it = &self.hand.items[id];
            if it.is == Is::Function && it.compared.is_none() && it.lemma.is_none() {
                let (cx, given) = (it.cx, it.given);
                let function = Function {
                    term: self.written(cx, given.proof),
                    ty: given.ty,
                    levels: Vec::new(),
                    in_brackets: Vec::new(),
                };
                self.hand.items[id].lemma = Some(self.lemma(cx, function, true));
            }
            all.extend(self.hand.items[id].lemma.clone().flatten());
        }
        all
    }

    /// A variable that is a number is no proof of a premise, unless the list names it.
    pub fn givens(&self, items: &[Id]) -> Vec<Given> {
        let all = &self.hand.items;
        let a_variable = |id: Id| all[id].is == Is::Number && all[id].root == id;
        let serves = |id: &&Id| !a_variable(**id) || self.hand.listed.contains(id);
        Vec::from_iter(items.iter().filter(serves).map(|&it| all[it].given))
    }

    /// A statement, or a comparison that says one.
    pub fn is_a_fact(&self, id: Id) -> bool {
        let it = &self.hand.items[id];
        matches!(it.is, Is::Stated(_)) || it.compared.is_some()
    }

    /// As a statement or a sum, or by what a rule makes of it.
    pub fn has_been_read(&self, id: Id) -> bool {
        let it = &self.hand.items[id];
        self.is_a_fact(id) || it.turned.is_some() || matches!(it.sum, Some(Some(_)))
    }

    /// Whether a listed term brings something.
    pub fn serves(&mut self, id: Id) -> bool {
        let walked = self.walked(self.cx, &self.hand.listed.clone(), true);
        let own = walked
            .fields
            .iter()
            .filter(|&&it| self.hand.items[it].root == id);
        let all = Vec::from_iter([id].into_iter().chain(own.copied()));
        self.turn(&all);
        all.iter().any(|&it| self.has_been_read(it)) || !self.sums(&all, true).0.is_empty()
    }

    /// The list names it, so it is read as the list's functions are.
    pub fn is_no_function_at_hand(&mut self, id: Id) {
        self.hand.items[id].lemma = Some(None);
    }

    /// How many of the variables in reach are no numbers and are not read; `as_lemmas`: nor as lemmas.
    pub fn unread_in_reach(&self, as_lemmas: bool) -> usize {
        let a_lemma =
            |it: &Item| (it.lemma.iter().flatten()).any(|it| it.at_atoms && !it.to_be_turned);
        let serves = |it: &Item| it.is == Is::Number || as_lemmas && a_lemma(it);
        let unread = |&&it: &&Id| !self.has_been_read(it) && !serves(&self.hand.items[it]);
        (self.hand.reach.iter().flat_map(|it| it.iter()))
            .filter(unread)
            .count()
    }
}

/// The first blank or level that is open in the value and is no hole.
pub fn unknown(tc: &mut crate::Tc, cx: Cx, v: Val) -> Option<antt_values::Opening> {
    let first = tc.first_open(cx, v)?;
    let a_hole = |tc: &crate::Tc, it| matches!(stands(tc, it), Some(For::Hole | For::OwnHole));
    if !a_hole(tc, first) {
        return Some(first);
    }
    let mut all = Vec::new();
    tc.m.every_open(v, &mut Default::default(), &mut all);
    all.into_iter().find(|&it| !a_hole(tc, it))
}

/// What a blank from outside the call stands for.
pub fn stands(tc: &crate::Tc, it: antt_values::Opening) -> Option<For> {
    Some(tc.open.get(it.ok()?.0 as usize)?.stands)
}
