// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What needs records or a look by conversion. It comes late, since it can change the way of a proof that the earlier means find.

use super::Cc;
use super::graph::{Id, Met, Place, Shape};
use super::means::Came;
use super::shares::{Bound, SMALL};
use crate::Tc;
use antt_tree::call::Follows;
use antt_values::globals::Extension;
use antt_values::{Binder, ConId, DIM, Kind, Map, Name, Node, Set, Tm, Val};

/// How many compositions and partial elements are held against each other.
const FORMS_OF_THE_CUBE: usize = 12;
/// The steps after which no further round of looks is begun.
const FOR_THE_ROUNDS: u64 = 250_000;
/// The steps for the calls of λs.
const FOR_LAMBDAS: u64 = 250_000;
/// The steps for one pair of applications with cubical arguments, and those after which no pair is begun.
const FOR_A_PAIR: [u64; 2] = [50_000, 100_000];
/// The steps in which to see that a type has one element.
const AT_A_GLANCE: u64 = 1_000;
/// The calls of λs that one round holds at once: there is one for each application and each λ that its function equals, so
/// their number can be the square of the graph's. Those beyond it are taken in the next round.
const CALLS_AT_ONCE: usize = 1 << 16;

#[derive(Clone, Default)]
pub struct Late {
    /// it has run
    pub has_run: bool,
    /// how many terms have had a look at their types
    typed: usize,
    /// how many have been looked through for constructors of numbers, characters and texts, and those of these that equal no literal yet
    sorted: usize,
    to_fold: Vec<(Id, ConId, Extension)>,
    /// pairs that were compared, with the steps that their look was given, and λs with the arguments at which they were called
    compared: Map<[Id; 2], u64>,
    called: Set<[Id; 2]>,
    /// the terms and unions that there were when the calls of λs last came to nothing
    in_vain: Option<(usize, u32)>,
}

impl Cc<'_, '_, '_> {
    /// A look that may be broken off, which is not told.
    fn look<T>(&mut self, steps: u64, work: impl FnOnce(&mut Tc) -> T) -> Option<T> {
        let marks = self.tc.marks();
        let seen = self.tc.a_later_step(steps, work);
        self.tc.put_back(marks);
        seen
    }

    /// Joins the two if they convert within these steps. A pair is asked again only with more steps than before.
    fn joins_if_they_convert(&mut self, [a, b]: [Id; 2], steps: u64) -> bool {
        let asked = self.s.late.compared.get(&[a, b]).copied();
        if self.s.classes.same(a, b) || asked.is_some_and(|it| it >= steps) {
            return false;
        }
        self.s.late.compared.insert([a, b], steps);
        let one = self.convert([a, b], steps);
        if one {
            self.computes(a, b);
        }
        one
    }

    /// Whether the two are seen to convert within these steps.
    pub fn convert(&mut self, both: [Id; 2], steps: u64) -> bool {
        let ([s, t], [u, v]) = (both.map(|it| self.ty(it)), both.map(|it| self.val(it)));
        let depth = self.cx.depth as usize;
        let convert = |tc: &mut Tc| tc.m.conv_ty(depth, s, t) && tc.m.conv(depth, s, u, v);
        s != Val::DEAD && t != Val::DEAD && self.look(steps, convert) == Some(true)
    }

    /// The looks, with cheap computing after each gain. Whether the sides are joined.
    pub fn late(&mut self) -> bool {
        let told = (self.shares.clone(), self.s.laws.broken_off);
        self.shares.gets_back(Bound::StepsOfLaws);
        self.s.late.has_run = true;
        if !std::mem::replace(&mut self.s.laws.of_records, true) {
            self.laws_look_again();
        }
        let looks: [fn(&mut Self); 6] = [
            Self::writes_records_out,
            Self::folds_literals,
            Self::reads_all_fields,
            Self::joins_only_elements,
            |cc| _ = cc.joins_if_they_convert(cc.goal.sides, SMALL),
            Self::compares_forms_of_the_cube,
        ];
        let (mut unions, began) = (self.s.classes.unions, self.tc.steps());
        while !(self.close() || looks.iter().any(|look| (look(self), self.close()).1)) {
            if unions == self.s.classes.unions || self.tc.steps() - began > FOR_THE_ROUNDS {
                break;
            }
            self.shares.anew(true);
            self.shares.ran_out = false;
            if self.computes_all() {
                break;
            }
            unions = self.s.classes.unions;
        }
        (self.shares, self.s.laws.broken_off) = told;
        self.joined()
    }

    /// The same, with its proof. If that is ill typed nothing is left behind, so that other means may find another.
    pub fn tries_late(&mut self) -> Result<(), Came> {
        let before = self.s.clone();
        match self.tries(Self::late) {
            Err(Came::Apart) => self.s = before,
            came => came?,
        }
        self.s.late.has_run = true;
        Ok(())
    }

    /// A term of a record type whose class has each of its projections in sight is the record of these.
    fn writes_records_out(&mut self) {
        let (mut subjects, mut labels) = (Vec::new(), Map::<Id, Vec<Name>>::default());
        let s = &self.s;
        for n in s.graph.ids() {
            let Shape::Proj(label) = s.graph[n].shape else {
                continue;
            };
            let (of, record) = (s.graph.parts(n)[0], |it: &Id| {
                matches!(s.graph[*it].shape, Shape::Rec(_))
            });
            if !s.classes.built(of).iter().any(record) {
                let all = labels.entry(s.classes.root(of)).or_default();
                subjects.extend(all.is_empty().then_some(of));
                all.push(label);
            }
        }
        for of in subjects {
            let ty = self.ty(of);
            let ty = if ty == Val::DEAD {
                ty
            } else {
                self.tc.m.force(ty)
            };
            let Some((_, _, own)) = self.tc.m.record_fields(ty) else {
                continue;
            };
            let (all, seen) = (
                self.tc.m.terms.labels(own),
                &labels[&self.s.classes.root(of)],
            );
            let declared = crate::fields::declared_record(self.tc.m, ty);
            let private = declared.and_then(|r| crate::fields::private_field(self.tc, r));
            let v = self.val(of);
            let shows = |k: usize| {
                seen.contains(&all[k]) || {
                    let field = self.tc.m.field_type(ty, v, k);
                    self.only_element(field).is_some()
                }
            };
            if private.is_none() && (0..all.len()).all(shows) {
                let subject = self.s.graph[of].term;
                let fields =
                    Vec::from_iter(all.iter().map(|&l| self.tc.mk(Node::Proj(subject, l))));
                let t = self.tc.mk(Node::Rec(own, &fields));
                self.take(t, Place::At(ty), Met::Written);
            }
        }
    }

    /// A constructor of numbers, characters or texts over what equals literals is a literal.
    #[expect(
        clippy::disallowed_methods,
        reason = "bindings are in the key of the session"
    )]
    pub fn folds_literals(&mut self) {
        let bound = [Extension::Nat, Extension::Char, Extension::String];
        let bound = bound.map(|x| (x, self.tc.m.literal_sort(x)));
        let (s, m) = (&mut self.s, &*self.tc.m);
        let from = std::mem::replace(&mut s.late.sorted, s.graph.order.len());
        let of_a_bound_sort = |&n: &Id| match s.graph[n].shape {
            Shape::Con(c) => {
                (bound.iter().find(|it| it.1 == Some(m.con_ref(c).data))).map(|it| (n, c, it.0))
            }
            _ => None,
        };
        (s.late.to_fold).extend(s.graph.order[from..].iter().filter_map(of_a_bound_sort));
        // (parts come first, so a tower folds in one pass)
        let (mut all, mut known) = (std::mem::take(&mut s.late.to_fold), Map::default());
        self.tc.spend(all.len() as u64 / 8);
        all.retain(|&(n, c, x)| {
            let s = &self.s;
            let mut literal = |n: Id| {
                let mut all = s.classes.built(n).iter().copied();
                *(known.entry(s.classes.root(n)))
                    .or_insert_with(|| all.find(|&it| s.graph.is_literal(it)))
            };
            if literal(n).is_some() {
                return false;
            }
            let parts = s.graph.parts(n).iter().map(|&it| literal(it));
            let whole = parts.collect::<Option<Vec<_>>>().and_then(|parts| {
                self.on_share(Bound::ConstructorsPutIn, |cc| cc.folded(n, (c, x), &parts))?
            });
            known.insert(self.s.classes.root(n), whole);
            whole.is_none()
        });
        self.s.late.to_fold = all;
    }

    /// The literal that the constructor makes of these, if they are of the types that its application `n` asks for.
    fn folded(&mut self, n: Id, (c, x): (ConId, Extension), parts: &[Id]) -> Option<Id> {
        for (k, &it) in parts.iter().enumerate() {
            let (asked, has) = (self.type_of_part(n, k), self.ty(it));
            (self.tc.m.conv_ty(self.cx.depth as usize, asked, has)).then_some(())?;
        }
        let values = Vec::from_iter(parts.iter().map(|&it| self.val(it)));
        let (v, ty) = (self.tc.m.con_value(c, &values), self.ty(n));
        let v = self.tc.m.literal(x, v)?;
        let whole = self.read(v, ty);
        if self.s.laws.peeled.insert(whole) {
            self.comes_to(whole, Shape::Con(c), parts);
        }
        Some(whole)
    }

    fn reads_all_fields(&mut self) {
        for n in self.s.graph.ids() {
            if let Shape::Proj(_) = self.s.graph[n].shape {
                self.reads_the_field(n, false);
            }
        }
    }

    /// Each term of a record type that has one element is that element.
    fn joins_only_elements(&mut self) {
        let upto = self.s.graph.order.len();
        let mut known = Map::default();
        for k in std::mem::replace(&mut self.s.late.typed, upto)..upto {
            let n = self.s.graph.order[k];
            let it = &self.s.graph[n];
            let neutral = matches!(it.shape, Shape::App | Shape::Proj(_))
                || matches!(self.tc.m.node(it.term), Node::Var(_) | Node::Def(..));
            if !(it.whole && neutral) {
                continue;
            }
            let ty = self.ty(n);
            let element = *known.entry(ty).or_insert_with(|| self.only_element(ty));
            if let Some(t) = element {
                let it = self.take(t, Place::At(ty), Met::Normal);
                self.computes(n, it);
            }
        }
    }

    /// Of a record type that has one element, which the author could write: that element.
    fn only_element(&mut self, ty: Val) -> Option<Tm> {
        let may = ty.waits() || matches!(self.tc.m.kind_of(ty), Some(Kind::Record | Kind::RecTy));
        let depth = may.then_some(self.cx.depth)?;
        self.look(AT_A_GLANCE, |tc| {
            let ty = tc.m.force(ty);
            tc.m.record_fields(ty)?;
            let declared = crate::fields::declared_record(tc.m, ty);
            let private = declared.and_then(|r| crate::fields::private_field(tc, r));
            tc.m.only_element(depth, ty).filter(|_| private.is_none())
        })?
    }

    fn compares_forms_of_the_cube(&mut self) {
        let of_the_cube = |n: &Id| {
            use Node::*;
            let it = self.tc.m.node(self.s.graph[*n].term);
            matches!(
                it,
                HCom(..) | Coe(_) | FCoe(_) | TCoe(..) | Sys(_) | Lam(Binder::Proof(_), _)
            )
        };
        let all = self.s.graph.order.iter().copied().filter(of_the_cube);
        let all = Vec::from_iter(all.take(FORMS_OF_THE_CUBE));
        for (k, &b) in all.iter().enumerate() {
            for &a in &all[..k] {
                self.joins_if_they_convert([a, b], SMALL);
            }
        }
    }

    /// A call of what equals a λ computes.
    pub fn by_lambdas(&mut self) -> Result<(), Came> {
        let now = Some((self.s.graph.len(), self.s.classes.unions));
        if self.s.late.in_vain == now || self.calls_of_lambdas(1).is_empty() {
            return Ok(());
        }
        self.tries_aside(FOR_LAMBDAS.min(self.tc.room() / 2), |cc| {
            while cc.calls_lambdas() {
                cc.shares.anew(true);
                cc.shares.ran_out = false;
                if cc.close() || cc.computes_all() || cc.late() {
                    return true;
                }
            }
            cc.shares.anew(false);
            cc.computes_all() || cc.late()
        })?;
        self.s.late.in_vain = now;
        Ok(())
    }

    /// Each application whose function equals a λ, by that and its argument, if it is new.
    /// At most `most` of them, so that the memory they take goes by the graph.
    fn calls_of_lambdas(&self, most: usize) -> Vec<[Id; 2]> {
        let (s, mut lambdas) = (&self.s, Map::<Id, Vec<Id>>::default());
        for n in s.graph.ids() {
            if let Node::Lam(Binder::Term, _) = self.tc.m.node(s.graph[n].term)
                && s.graph[n].shape == Shape::Whole
            {
                lambdas.entry(s.classes.root(n)).or_default().push(n);
            }
        }
        let calls = s
            .graph
            .order
            .iter()
            .filter(|&&n| s.graph[n].shape == Shape::App);
        let each = |&n: &Id| {
            let &[f, x] = s.graph.parts(n) else {
                unreachable!("an application")
            };
            let all = lambdas.get(&s.classes.root(f)).into_iter().flatten();
            all.map(move |&it| [it, x])
                .filter(|it| !s.late.called.contains(it))
        };
        calls.flat_map(each).take(most).collect()
    }

    /// Whether there was such a call. It ends where the sides are joined.
    fn calls_lambdas(&mut self) -> bool {
        let all = self.calls_of_lambdas(CALLS_AT_ONCE);
        self.tc.spend(self.s.graph.len() as u64 / 8);
        // (with more than one round holds, each further round first passes over those that were taken)
        if all.len() == CALLS_AT_ONCE {
            self.tc.spend(self.s.late.called.len() as u64 / 8);
        }
        for &[f, x] in &all {
            let new = self.s.late.called.insert([f, x]);
            let Some(of) = self.type_of(f).filter(|_| new) else {
                continue;
            };
            let [of, function, argument] = [of, f, x].map(|it| self.s.graph[it].term);
            let function = self.tc.mk(Node::The(of, function));
            let call = self.tc.app(function, &[argument]);
            let Ok(ty) = self.tc.infer(self.cx, call) else {
                continue;
            };
            let [function, argument] = [f, x].map(|it| self.val(it));
            let v = self.tc.m.app(function, argument);
            let form = self.read(v, ty);
            self.comes_to(form, Shape::App, &[f, x]);
            if self.close() {
                break;
            }
        }
        !all.is_empty()
    }

    /// Lines and tubes are read as they are written, so two calls of one function may differ in spelling alone.
    pub fn last_try(&mut self) -> Result<(), Came> {
        let pairs = self.calls_with_cubical_arguments();
        if pairs.is_empty()
            || self.tc.leaves_out_a_try()
            || self.tc.follows().any(Follows::A_READING)
        {
            return Ok(());
        }
        self.tries_aside(self.tc.for_a_step(u64::MAX), |cc| {
            let (from, mut gained) = (cc.tc.steps(), false);
            for pair in cc.calls_with_cubical_arguments() {
                if cc.tc.steps() - from > FOR_A_PAIR[1] {
                    break;
                }
                gained |= cc.joins_if_they_convert(pair, FOR_A_PAIR[0]);
                if cc.close() {
                    return true;
                }
            }
            gained && cc.late()
        })
    }

    /// Pairs of calls of which one has such an argument, among the terms to which classes and parts lead from the goal's sides; the goal's own first.
    fn calls_with_cubical_arguments(&self) -> Vec<[Id; 2]> {
        let (s, terms) = (&self.s, self.tc.m.terms);
        let (mut todo, mut seen) = (self.goal.sides.to_vec(), Set::default());
        let (mut near, mut cubical, mut applied) = (Vec::new(), Set::default(), Set::default());
        while let Some(class) = todo.pop() {
            let new = seen.insert(s.classes.root(class));
            for n in s.classes.members(class).filter(|_| new) {
                todo.extend(s.graph.parts(n));
                if terms.flags(s.graph[n].term) & DIM != 0 {
                    cubical.insert(s.classes.root(n));
                }
                if s.graph[n].shape == Shape::App {
                    applied.insert(s.graph.parts(n)[0]);
                }
                near.extend((s.graph[n].shape == Shape::App || s.graph.is_built(n)).then_some(n));
            }
        }
        near.retain(|n| s.graph[*n].whole || !applied.contains(n));
        near.sort();
        let (mut calls, mut pairs) = (Map::<_, [Vec<Id>; 2]>::default(), Vec::new());
        for n in near {
            let function =
                |it: &Id| (s.graph[*it].shape == Shape::App).then(|| s.graph.parts(*it)[0]);
            let spine = Vec::from_iter(std::iter::successors(Some(n), function));
            let (&head, spine) = spine.split_last().expect("a head");
            // (a constructor's application or a record value counts as a call at its fields)
            let (of, fields) = match s.graph[n].shape {
                Shape::App => (Ok((head, spine.len())), &[][..]),
                shape => (Err(shape.words(s.graph[n].term)), s.graph.parts(n)),
            };
            let arguments = spine.iter().map(|&it| s.graph.parts(it)[1]);
            let mut arguments = arguments.chain(fields.iter().copied());
            let own = arguments.any(|it| cubical.contains(&s.classes.root(it)));
            let others = calls.entry(of).or_default();
            for those in &others[usize::from(!own)..] {
                let first = those.iter().take(FORMS_OF_THE_CUBE);
                pairs.extend(
                    first
                        .filter(|&&it| !s.classes.same(it, n))
                        .map(|&it| [it, n]),
                );
            }
            others[usize::from(own)].push(n);
        }
        pairs.sort();
        pairs
    }
}
