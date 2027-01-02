// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The parts of a goal. All are looked at before any is solved.

use super::kit::K;
use super::means::Refusal;
use super::proof::{Node, Pf};
use super::read::Stated;
use super::solve::{Came, From, Gives, How, Hyp};
use super::{Call, SHARE, told};
use crate::Res;
use crate::fields;
use antt_values::{Binder, ConId, Cx, Labels, Name, Sort, Tm, Val, View};

/// Past so many parts a goal has [`SHARE`] steps.
pub const PARTS: u32 = 64;

/// A step of the way from a proof of the goal to a part.
#[derive(Clone, Copy)]
pub enum Step {
    Field(Name),
    /// the context under the binder
    Under(Cx),
}

/// Where the part in hand lies.
#[derive(Default)]
pub struct Place {
    pub way: Vec<Step>,
    /// of the variables that were bound since the call's context
    pub names: Vec<Name>,
    /// the variables that stand for proofs of earlier fields: each context, with the way to the field
    pub stand_ins: Vec<(Cx, Vec<Step>)>,
    /// The part, and what a rule has turned it into. A statement that is proved for it is told as the part.
    pub part: Option<(Cx, Val)>,
    pub turned: Option<Val>,
    /// its number among the statements, and how many there are
    pub statement: [usize; 2],
    /// the data type of the sum in which it lies: one of another type is not read there
    sum: Option<u32>,
    /// how many parts were met, and the steps at the first
    parts: (u32, u64),
}

/// A part with its type, by its place among the plans.
type Id = usize;

#[derive(Clone)]
enum Plan {
    Stated(Stated),
    /// the rule, and its premise
    Turned(Pf, Id),
    /// Each field; none from the first that names an earlier one.
    Record(Labels, Vec<Id>),
    Function(Name, Cx, Id),
    Sum(std::rc::Rc<Sides>),
}

struct Sides {
    /// Those that are decided, then one of another kind: the link that leads to it, and the part.
    all: Vec<(usize, Id)>,
    /// Each a constructor, and the link around it; 0 is the goal.
    links: Vec<(ConId, usize)>,
    decided: usize,
    dropped: bool,
}

#[derive(Default)]
pub struct Plans(Vec<(Val, Plan)>);

impl Place {
    /// All but the stacks, and their heights.
    pub fn mark(&self) -> (Place, [usize; 3]) {
        let heights = [self.way.len(), self.names.len(), self.stand_ins.len()];
        let (way, names, stand_ins) = Default::default();
        (
            Place {
                way,
                names,
                stand_ins,
                ..*self
            },
            heights,
        )
    }

    pub fn back_to(&mut self, (was, [way, names, stand_ins]): (Place, [usize; 3])) {
        self.way.truncate(way);
        self.names.truncate(names);
        self.stand_ins.truncate(stand_ins);
        (self.part, self.turned, self.statement) = (was.part, was.turned, was.statement);
    }
}

impl Call<'_, '_, '_> {
    /// One pass over the whole goal.
    pub fn pass(&mut self) -> Res<Tm> {
        let parts = (0, self.tc.steps());
        self.place = Place {
            parts,
            ..Place::default()
        };
        self.hand.binders.clear();
        self.plans.0.clear();
        let plan = self.look(self.cx, self.goal, true)?;
        self.place.statement = [0, self.place.statement[1]];
        self.solved(self.cx, plan)
    }

    fn a_part(&mut self) -> Res {
        // (what lies deep holds much of the stack, and its way is long to tell)
        self.toil((self.place.way.len() + self.place.names.len()) as u64 / 64);
        let (parts, from) = &mut self.place.parts;
        *parts += 1;
        match *parts > PARTS && self.tc.steps() - *from > SHARE {
            true => Err(told::too_many_parts(self.tc)),
            false => Ok(()),
        }
    }

    /// `work` under one more variable, which is at hand.
    fn under<T>(&mut self, inner: Cx, name: Name, work: impl FnOnce(&mut Self) -> T) -> T {
        self.place.names.push(name);
        let it = self.innermost(inner);
        self.hand.binders.push(it);
        let done = work(self);
        self.place.names.pop();
        self.hand.binders.pop();
        done
    }

    fn along<T>(&mut self, step: Step, work: impl FnOnce(&mut Self) -> T) -> T {
        self.place.way.push(step);
        let done = work(self);
        self.place.way.pop();
        done
    }

    /// `whole`: no rule has made it, so rules may turn it, and it may be of any kind.
    fn look(&mut self, cx: Cx, ty: Val, whole: bool) -> Res<Id> {
        self.tc.m.deeper();
        self.a_part()?;
        let plan = if let Some(it) = self.statement(cx, ty) {
            self.place.statement[1] += usize::from(whole);
            Plan::Stated(it)
        } else if let Some((rule, premise)) = self.backward(cx, ty, whole) {
            // (a listed rule that ends in a comparison goes before the built-in reading of one)
            self.place.statement[1] += 1;
            Plan::Turned(rule, self.look(cx, premise, false)?)
        } else if let Some((rule, premise)) = self.turn_compare_backward(cx, ty) {
            self.place.statement[1] += usize::from(whole);
            Plan::Turned(rule, self.look(cx, premise, false)?)
        } else {
            let head = self.tc.m.force(ty);
            match self.tc.m.view(head) {
                View::RecTy(..) => self.fields(cx, (ty, head), whole)?,
                View::Record(..) => {
                    let plan = self.fields(cx, (ty, head), whole);
                    // (a function may end in the record, of which a field is not read)
                    self.a_function_may_turn |= whole && plan.is_err();
                    plan?
                }
                View::Pi(..) if whole && let Some((dom, pi)) = self.tc.term_pi(head) => {
                    let name = self.tc.m.terms.binder(self.tc.m.text_in(pi));
                    let (inner, x) = self.tc.m.assume(cx, dom);
                    let cod = self.tc.m.pi_cod(pi, x);
                    let look =
                        |it: &mut Self| it.under(inner, name, |it| it.look(inner, cod, true));
                    Plan::Function(name, inner, self.along(Step::Under(inner), look)?)
                }
                View::Data(..) if whole && !self.for_search => self.sides_of(cx, ty, head)?,
                _ => return Err(self.not_read(cx, ty)),
            }
        };
        self.plans.0.push((ty, plan));
        Ok(self.plans.0.len() - 1)
    }

    fn backward(&mut self, cx: Cx, ty: Val, whole: bool) -> Option<(Pf, Val)> {
        whole.then_some(())?;
        let mut rules = self.listed_lemmas().to_vec();
        if self.later.turns {
            // (a function that the goal binds turns no part of it)
            let binders = std::mem::take(&mut self.hand.binders);
            let mut laid = self.laid_out(true);
            self.add_fields(cx, true, &mut laid);
            self.hand.binders = binders;
            rules.extend(self.functions(&laid.items));
            self.large = laid.missed.and_then(|it| Some((cx, *it.large.first()?)));
        }
        rules.iter().any(|it| it.role.is_backward()).then_some(())?;
        self.turned_backward(cx, &rules, ty)
    }

    /// A field that names an earlier one is looked at with variables for the proofs.
    fn fields(&mut self, cx: Cx, (ty, head): (Val, Val), whole: bool) -> Res<Plan> {
        let declared = fields::declared_record(self.tc.m, head);
        if declared.is_some_and(|r| fields::private_field(self.tc, r).is_some()) {
            return Err(self.not_read(cx, ty));
        }
        let (at, types, labels) = self.tc.m.record_fields(head).expect("a record");
        let (names, had) = (self.tc.m.terms.labels(labels), self.place.stand_ins.len());
        let (mut plans, mut earlier, mut under, mut free) = (Vec::new(), Vec::new(), cx, true);
        let named = named_later(self, types);
        let mut each = |call: &mut Self| {
            for (k, (&field, &label)) in types.iter().zip(names).enumerate() {
                free &= !call.tc.m.terms.mentions(field, 0, k as u32);
                let field = call.tc.m.eval_with(at, &earlier, field);
                let plan = call.along(Step::Field(label), |it| it.look(under, field, whole))?;
                plans.extend(free.then_some(plan));
                earlier.push(Val::DEAD);
                if named[k] {
                    (under, earlier[k]) = call.tc.m.assume(under, field);
                    let name = format!("proof{}", call.place.stand_ins.len());
                    let way = [&call.place.way[..], &[Step::Field(label)]].concat();
                    call.place.names.push(call.tc.m.name(&name));
                    call.place.stand_ins.push((under, way));
                    free = false;
                }
            }
            Ok(())
        };
        let done: Res = each(self);
        let names = self.place.names.len() - (self.place.stand_ins.len() - had);
        self.place.names.truncate(names);
        self.place.stand_ins.truncate(had);
        done.map(|()| Plan::Record(labels, plans))
    }

    /// Nested sums of one data type are one list of sides.
    fn sides_of(&mut self, cx: Cx, ty: Val, head: Val) -> Res<Plan> {
        let (zero, sort) = (self.tc.m.level_nat(0), self.tc.m.sort_of(cx.depth, head));
        let (data, around) = (self.tc.m.aux(head), self.place.sum);
        if self.sides(head).is_none()
            || sort != Sort::Kan(zero)
            || around.is_some_and(|it| it != data)
        {
            return Err(self.not_read(cx, ty));
        }
        let (mut all, mut others, mut dropped) = (Vec::new(), Vec::new(), false);
        let (mut todo, mut links) = (vec![(0, head)], vec![(self.kit.suc, 0)]);
        while let Some((way, side)) = todo.pop() {
            self.tc.m.deeper();
            self.a_part()?;
            let form = self.tc.m.force(side);
            let alike = matches!(self.tc.m.view(form), View::Data(d, ..) if d.0 == data);
            if alike {
                for (c, it) in self.sides(form).expect("a sum").into_iter().rev() {
                    todo.push((links.len(), it));
                    links.push((c, way));
                }
                continue;
            }
            let count = self.place.statement[1];
            self.place.sum = Some(data);
            let looked = self.look(cx, side, true);
            self.place.sum = around;
            match looked {
                Ok(it) if self.is_decided(it) => all.push((way, it)),
                Ok(it) => others.push((way, it)),
                Err(no) if no.code == told::NOT_READ => {
                    (dropped, self.place.statement[1]) = (true, count)
                }
                Err(no) => return Err(no),
            }
        }
        if others.len() > 1 || all.is_empty() && others.is_empty() {
            return Err(self.not_read(cx, ty));
        }
        let decided = all.len();
        all.extend(others);
        Ok(Plan::Sum(
            Sides {
                all,
                links,
                decided,
                dropped,
            }
            .into(),
        ))
    }

    /// A statement, or a structural record of such in which no field names another.
    fn is_decided(&mut self, it: Id) -> bool {
        self.tc.m.deeper();
        match self.plans.0[it].clone() {
            (_, Plan::Stated(_)) => true,
            (_, Plan::Turned(rule, inner)) if self.proofs.is_compare_backward(rule) => {
                self.is_decided(inner)
            }
            (ty, Plan::Record(labels, fields)) => {
                let head = self.tc.m.force(ty);
                matches!(self.tc.m.view(head), View::RecTy(..))
                    && fields.len() == self.tc.m.terms.labels(labels).len()
                    && fields.iter().all(|&it| self.is_decided(it))
            }
            _ => false,
        }
    }

    fn solved(&mut self, cx: Cx, it: Id) -> Res<Tm> {
        self.tc.m.deeper();
        self.a_part()?;
        let (ty, plan) = self.plans.0[it].clone();
        let told_as_it = !matches!(plan, Plan::Record(..) | Plan::Function(..));
        if told_as_it && self.place.part.is_none() {
            (self.place.part, self.place.turned) = (Some((cx, ty)), None);
            self.place.statement[0] += 1;
            let done = self.by_plan(cx, ty, plan);
            self.place.part = None;
            return done;
        }
        self.by_plan(cx, ty, plan)
    }

    fn by_plan(&mut self, cx: Cx, ty: Val, plan: Plan) -> Res<Tm> {
        match plan {
            Plan::Stated(says) => self.stated(cx, says, ty),
            Plan::Turned(rule, premise) => {
                self.place.turned = Some(self.plans.0[premise].0);
                let (proof, rule) = (self.solved(cx, premise)?, self.written(cx, rule));
                Ok(self.tc.app(rule, &[proof]))
            }
            Plan::Function(name, planned, body) => {
                let solve = |it: &mut Self| it.under(planned, name, |it| it.solved(planned, body));
                let body = match self.place.part {
                    None => self.along(Step::Under(planned), solve)?,
                    Some(_) => solve(self)?,
                };
                Ok(self.tc.m.out().lam(name, Binder::Term, body))
            }
            Plan::Record(labels, plans) => self.record(cx, ty, labels, &plans),
            Plan::Sum(sides) => {
                let (mut leaves, before) = (Vec::new(), self.place.statement[0] - 1);
                (sides.all[..sides.decided].iter()).for_each(|it| self.leaves(it.1, &mut leaves));
                self.place.statement[0] = before + leaves.len();
                let done = self.side(cx, ty, &sides, 0);
                match done {
                    Err(no) if sides.dropped && no.looked() => {
                        self.later.dropped_a_side = true;
                        Err(self.not_read(cx, ty))
                    }
                    done => done,
                }
            }
        }
    }

    fn look_again(&mut self, cx: Cx, ty: Val) -> Res<Id> {
        let count = self.place.statement[1];
        let again = self.look(
            cx,
            ty,
            self.place.turned.is_none() || self.place.part.is_none(),
        );
        self.place.statement[1] = count;
        again
    }

    fn record(&mut self, cx: Cx, ty: Val, labels: Labels, plans: &[Id]) -> Res<Tm> {
        let head = self.tc.m.force(ty);
        let (at, types, _) = self.tc.m.record_fields(head).expect("a record");
        let (mut terms, mut earlier) = (Vec::new(), Vec::new());
        let named = named_later(self, types);
        for (k, &label) in self.tc.m.terms.labels(labels).iter().enumerate() {
            let solve = |call: &mut Self| {
                let plan = match plans.get(k) {
                    Some(&it) => it,
                    None => {
                        let field = call.tc.m.eval_with(at, &earlier, types[k]);
                        call.look_again(cx, field)?
                    }
                };
                Ok((call.solved(cx, plan)?, call.plans.0[plan].0))
            };
            let done: Res<(Tm, Val)> = match self.place.part {
                None => self.along(Step::Field(label), solve),
                Some(_) => solve(self),
            };
            let (proof, field) = done?;
            terms.push(proof);
            earlier.push(Val::DEAD);
            // (only what has been checked is computed with)
            if named[k] {
                (self.tc.check(cx, proof, field))
                    .map_err(|_| told::ill_typed(self.tc, cx, proof, field))?;
                earlier[k] = self.tc.m.later_in(cx.env, proof);
            }
        }
        Ok(self.tc.mk(antt_values::Node::Rec(labels, &terms)))
    }

    /// If a lemma's premise was left unproved, what the goal denies may prove it.
    fn stated(&mut self, cx: Cx, says: Stated, ty: Val) -> Res<Tm> {
        let key = (cx.env.list, ty);
        if let Some(&known) = self.proved.get(&key) {
            return Ok(known);
        }
        let first = match self.by_all_means(cx, says, ty) {
            Ok(proof) => Ok(self.written(cx, proof)),
            Err(no) => self.by_what_it_denies(cx, says, ty, &no).ok_or(no),
        };
        let proof = first.map_err(|no| self.refusal(cx, ty, *no))?;
        self.proved.insert(key, proof);
        Ok(proof)
    }

    fn by_what_it_denies(&mut self, cx: Cx, says: Stated, ty: Val, no: &Refusal) -> Option<Tm> {
        (matches!(says, Stated::NotLe(..) | Stated::NotEq(..)) && no.wants_a_premise())
            .then_some(())?;
        let (dom, _) = self.tc.term_pi(ty)?;
        let absurd = self.kit.absurd;
        let proof = self.case(cx, dom, |call, cx, _| {
            let proof = call.by_all_means(cx, Stated::Absurd, absurd);
            Ok(call.written(cx, proof.map_err(|_| crate::No::declined(""))?))
        });
        proof.ok()
    }

    /// `λ h. body`, where `h` has this type and is at hand.
    fn case(
        &mut self,
        cx: Cx,
        ty: Val,
        body: impl FnOnce(&mut Self, Cx, Pf) -> Res<Tm>,
    ) -> Res<Tm> {
        let (inner, name) = (self.tc.m.assume(cx, ty).0, self.tc.m.name("h"));
        let body = self.under(inner, name, |call| {
            let it = call.hand.items[*call.hand.binders.last().expect("bound")]
                .given
                .proof;
            body(call, inner, it)
        })?;
        Ok(self.tc.m.out().lam(name, Binder::Term, body))
    }

    /// The goal from side `k` on. The last is proved under what the failing of the others has left.
    fn side(&mut self, cx: Cx, goal: Val, sides: &Sides, k: usize) -> Res<Tm> {
        if k + 1 < sides.all.len() {
            let mut leaves = Vec::new();
            self.leaves(sides.all[k].1, &mut leaves);
            return self.decide(cx, goal, (sides, k), &leaves, &mut Vec::new());
        }
        // (it is looked at again, under the binders of the cases; one of another kind is told by its own parts)
        let ((way, plan), part, turned) = (sides.all[k], self.place.part, self.place.turned);
        self.place.part.take_if(|_| k == sides.decided);
        let again = self.look_again(cx, self.plans.0[plan].0);
        let done = again.and_then(|it| self.solved(cx, it));
        (self.place.part, self.place.turned) = (part, turned);
        Ok(self.injected(sides, way, done?))
    }

    fn injected(&mut self, sides: &Sides, mut link: usize, mut proof: Tm) -> Tm {
        while link != 0 {
            let c;
            (c, link) = sides.links[link];
            proof = self.tc.mk(antt_values::Node::Con(c, &[proof]));
            self.tc.m.deeper();
        }
        proof
    }

    fn leaves(&mut self, it: Id, all: &mut Vec<(Stated, Val)>) {
        self.tc.m.deeper();
        match self.plans.0[it].clone() {
            (ty, Plan::Stated(says)) => all.push((says, ty)),
            (_, Plan::Turned(_, inner)) => self.leaves(inner, all),
            (_, Plan::Record(_, fields)) => fields.iter().for_each(|&it| self.leaves(it, all)),
            _ => unreachable!("it is decided"),
        }
    }

    fn built(&mut self, it: Id, proofs: &mut std::slice::Iter<Pf>) -> Pf {
        self.tc.m.deeper();
        match self.plans.0[it].1.clone() {
            Plan::Record(labels, fields) => {
                let labels = self.tc.m.terms.labels(labels).iter().zip(fields);
                let fields = labels
                    .map(|(&label, it)| (label, self.built(it, proofs)))
                    .collect();
                self.pf(Node::Rec(fields))
            }
            Plan::Turned(rule, inner) => {
                let p = self.built(inner, proofs);
                self.pf(Node::App(rule, vec![p]))
            }
            _ => *proofs.next().expect("a proof for each statement"),
        }
    }

    /// The statements of side `k` that are left are decided in turn; `got` proves those before.
    fn decide(
        &mut self,
        cx: Cx,
        goal: Val,
        (sides, k): (&Sides, usize),
        left: &[(Stated, Val)],
        got: &mut Vec<Pf>,
    ) -> Res<Tm> {
        self.tc.m.deeper();
        self.a_part()?;
        let Some((&(says, ty), rest)) = left.split_first() else {
            let proof = self.built(sides.all[k].1, &mut got.iter());
            let proof = self.written(cx, proof);
            return Ok(self.injected(sides, sides.all[k].0, proof));
        };
        let mut yes = |call: &mut Self, cx, proof| {
            got.push(proof);
            let done = call.decide(cx, goal, (sides, k), rest, got);
            got.pop();
            done
        };
        let no = |call: &mut Self, cx| call.side(cx, goal, sides, k + 1);
        match says {
            Stated::Absurd => no(self, cx),
            Stated::Le(a, b) => self.either(cx, goal, [a, b], yes, |call, cx, _| no(call, cx)),
            Stated::NotLe(a, b) => self.either(
                cx,
                goal,
                [a, b],
                |call, cx, _| no(call, cx),
                |call, cx, h| {
                    let less = Stated::Le(call.next(b), a);
                    let proof = call.out_of_one(cx, (says, ty), (less, h))?;
                    yes(call, cx, proof)
                },
            ),
            Stated::Eq(a, b) => {
                let apart = self.denial(cx, ty);
                self.equal_or_apart(cx, goal, [a, b, apart], yes, |call, cx, _| no(call, cx))
            }
            Stated::NotEq(a, b) => {
                self.equal_or_apart(cx, goal, [a, b, ty], |call, cx, _| no(call, cx), yes)
            }
        }
    }

    fn next(&mut self, n: Val) -> Val {
        self.tc.m.con_value(self.kit.suc, &[n])
    }

    fn order(&mut self, a: Val, b: Val) -> Val {
        let le = self.tc.m.closed(antt_values::Lenv::NONE, self.kit.le.1);
        self.tc.m.apps(le, [a, b])
    }

    fn arrow(&mut self, cx: Cx, from: Val, to: Val) -> Tm {
        let [from, to] = [from, to].map(|it| self.tc.m.quote(cx, it));
        let to = self.tc.m.shift(to, 1);
        self.tc.m.out().pi(Name(0), from, to)
    }

    fn denial(&mut self, cx: Cx, ty: Val) -> Val {
        let it = self.arrow(cx, ty, self.kit.absurd);
        self.tc.m.eval_in(cx.env, it)
    }

    /// What follows from one fact by its form.
    fn out_of_one(&mut self, cx: Cx, it: (Stated, Val), (fact, proof): (Stated, Pf)) -> Res<Pf> {
        let (gives, from) = (Gives::Fact(fact, proof), From::AtHand);
        let how = How {
            past_the_counts: true,
            // (a successor may have computed a division by 0)
            sums: true,
            ..How::default()
        };
        match self.attempt(cx, it.0, &[Hyp { gives, from }], how) {
            Came::Proof(it) => Ok(it),
            _ => Err(told::too_many_parts(self.tc)),
        }
    }

    /// By `a ≤ b` or `b < a`.
    fn either(
        &mut self,
        cx: Cx,
        goal: Val,
        [a, b]: [Val; 2],
        up_to: impl FnOnce(&mut Self, Cx, Pf) -> Res<Tm>,
        above: impl FnOnce(&mut Self, Cx, Pf) -> Res<Tm>,
    ) -> Res<Tm> {
        let next = self.next(b);
        let (le, gt) = (self.order(a, b), self.order(next, a));
        let (above, up_to) = (self.case(cx, gt, above)?, self.case(cx, le, up_to)?);
        let [a, b, goal] = [a, b, goal].map(|it| self.pf(Node::Val(it)));
        let [up_to, above] = [up_to, above].map(|it| self.pf(Node::Tm(it, cx.depth)));
        let it = self.by(K::LeCases, &[a, b, goal, up_to, above]);
        Ok(self.written(cx, it))
    }

    /// By `a ≡ b` or its denial, whose type is given. The case of the denial is written once, and serves on both sides of `b`.
    fn equal_or_apart(
        &mut self,
        cx: Cx,
        goal: Val,
        [a, b, denial]: [Val; 3],
        equal: impl FnOnce(&mut Self, Cx, Pf) -> Res<Tm>,
        apart: impl FnOnce(&mut Self, Cx, Pf) -> Res<Tm>,
    ) -> Res<Tm> {
        let (apart, ty) = (self.case(cx, denial, apart)?, self.arrow(cx, denial, goal));
        let (of, name) = (self.tc.m.eval_in(cx.env, ty), self.tc.m.name("k"));
        let inner = self.tc.m.assume(cx, of).0;
        let var = self.tc.m.out().var(0);
        let shared = self.pf(Node::Tm(var, inner.depth));
        let below = |[x, y]: [Val; 2]| {
            move |call: &mut Self, cx, h| {
                let less = Stated::Le(call.next(x), y);
                let denied = call.out_of_one(cx, (Stated::NotEq(a, b), denial), (less, h))?;
                let it = call.pf(Node::App(shared, vec![denied]));
                Ok(call.written(cx, it))
            }
        };
        let up_to = |call: &mut Self, cx, p| {
            let both = |call: &mut Self, cx, q| {
                let [a, b] = [a, b].map(|it| call.pf(Node::Val(it)));
                let proof = call.by(K::BothWays, &[a, b, p, q]);
                equal(call, cx, proof)
            };
            call.either(cx, goal, [b, a], both, below([a, b]))
        };
        self.place.names.push(name);
        let body = self.either(inner, goal, [a, b], up_to, below([b, a]));
        self.place.names.pop();
        Ok(self.tc.m.out().let_in(name, ty, apart, body?))
    }
}

/// Of each field, whether the type of a later one names it.
fn named_later(call: &mut Call, types: &[Tm]) -> Vec<bool> {
    let mut named = vec![false; types.len()];
    for (&ty, k) in types.iter().zip(0..) {
        call.toil(u64::from(k) / 64);
        if call.tc.m.terms.mentions(ty, 0, k) {
            let earlier = call.tc.m.terms.all_free(ty).into_iter().filter(|&x| x < k);
            earlier.for_each(|x| named[(k - 1 - x) as usize] = true);
        }
    }
    named
}
