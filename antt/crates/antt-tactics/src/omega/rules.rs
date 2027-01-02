// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The list's functions: rules, which turn a statement of another form, and lemmas at an atom.

use super::Call;
use super::proof::{Node, Pf};
use super::read::Stated;
use super::solve::Gives;
use crate::list::Function;
use crate::matcher::{Binds, Costly, Key, LooksUp, Var, Vars};
use crate::roles::{self, TurnRole};
use crate::tc::RIGID;
use antt_values::{Cx, Level, Machine, Map, Ren, Tag, Tm, Val, View};
use std::cell::Cell;
use std::rc::Rc;

/// How many parts of a type are looked at: it may compute to arguments or pairs without end.
pub const PARTS: usize = 1_024;

/// A function that is read, with what it serves as.
pub struct Lemma {
    /// in the order in which the call has read them
    pub number: u32,
    pub function: Function,
    pub role: TurnRole<Pattern>,
    pub at_atoms: bool,
    /// under how many variables its term stands
    depth: u32,
    args: Vec<Arg>,
    /// the arguments that the rest of the type names as it is written: a match may note these
    vars: Vec<Var>,
    in_brackets: Vec<Key>,
    /// the atoms of each statement in its result
    pub(super) atoms: Vec<Vec<Val>>,
    /// those at which it is taken first
    pub(super) triggers: Vec<Pattern>,
    /// It is `P → Q`, and `Q` is not read unless a rule turns it.
    pub(super) to_be_turned: bool,
}

struct Arg {
    var: Var,
    value: Val,
    pi: Val,
    named: bool,
    in_brackets: bool,
    /// whether nothing depends on it, once that has been asked
    premise: Cell<Option<bool>>,
}

#[derive(Clone, Copy)]
pub struct Pattern {
    pub value: Val,
    /// it names no variable and no level of its lemma
    pub closed: bool,
    head: Option<Head>,
}

/// What the head form of each instance is made by.
type Head = (u8, u32);

/// A term with its value and type.
#[derive(Clone, Copy)]
pub struct Given {
    pub proof: Pf,
    pub value: Val,
    pub ty: Val,
}

/// A lemma at what a match has found.
pub struct Applied {
    head: (Pf, Val),
    /// each argument; of a premise, a variable that stands in for its proof
    args: Vec<(Option<Pf>, Val)>,
    /// their types
    pub premises: Vec<Val>,
    /// those that stand in `⦃ ⦄`, and were looked up in vain
    pub looked_for: Vec<Val>,
    /// what is left of the type
    pub ty: Val,
    pub by_eta: bool,
}

pub enum Unfit {
    No,
    /// a level was not found
    Levels,
    /// nothing was found for an argument in `⦃ ⦄`
    Instance,
}

#[derive(Default)]
pub struct Known {
    lemmas: u32,
    reach: antt_values::Reach,
    heads: Map<Val, Option<Head>>,
    at_levels: Map<(u32, Vec<Level>), Option<(Tm, Val)>>,
    /// by rule, type, context and whether calls that have fired are read
    turned: Map<(u32, Val, Val, bool), Option<Rc<Applied>>>,
}

impl Lemma {
    fn vars(&self) -> Vars<'_> {
        Vars::new(&self.vars, &self.function.levels, true)
    }

    pub fn has_levels(&self) -> bool {
        !self.function.levels.is_empty()
    }

    /// No argument has to be shown.
    pub fn has_no_variable(&self) -> bool {
        (self.args.iter()).all(|it| !it.named || it.in_brackets || it.premise.get() == Some(true))
    }

    pub fn has_a_premise(&self) -> bool {
        let premise = |it: &Arg| !it.in_brackets && (!it.named || it.premise.get() == Some(true));
        self.args.iter().any(premise)
    }

    /// With the depth at which it stands.
    pub fn term(&self) -> (Tm, u32) {
        (self.function.term, self.depth)
    }

    pub fn arguments(&self) -> usize {
        self.args.len()
    }
}

impl Call<'_, '_, '_> {
    /// The function is a term of `cx`; `at_hand`: the list does not name it. `None`: it is neither.
    pub fn lemma(&mut self, cx: Cx, function: Function, at_hand: bool) -> Option<Rc<Lemma>> {
        let (mut args, mut result) = (Vec::new(), function.ty);
        while self.statement(cx, result).is_none()
            && let Some((dom, pi)) = self.tc.term_pi(result)
        {
            (args.len() < PARTS).then_some(())?;
            let (l, x) = self.tc.rigid(dom);
            let named = self.tc.mentions_its_variable(pi);
            args.push(Arg {
                var: Var {
                    key: Key::Rigid(l),
                    own: 0,
                    ty: dom,
                },
                value: x,
                pi,
                named,
                in_brackets: function.in_brackets.get(args.len()) == Some(&true),
                premise: Cell::new((!named).then_some(true)),
            });
            result = self.tc.m.pi_cod(pi, x);
        }
        let of = |keeps: fn(&Arg) -> bool| args.iter().filter(move |it| keeps(it)).map(|it| it.var);
        self.lemmas.rules.lemmas += 1;
        let mut it = Lemma {
            number: self.lemmas.rules.lemmas - 1,
            depth: cx.depth,
            vars: of(|it| it.named).collect(),
            in_brackets: of(|it| it.in_brackets).map(|it| it.key).collect(),
            function,
            role: TurnRole::AtAtoms,
            at_atoms: false,
            atoms: Vec::new(),
            triggers: Vec::new(),
            to_be_turned: false,
            args,
        };
        let (own, value) = self.tc.rigid(result);
        let stated = match self.is_read(cx, result, true, &mut { PARTS }) {
            true => self.statements_in(cx, (value, result)),
            false => Vec::new(),
        };
        if let Some((proof, last)) = it.args.last().map(|it| (it.value, it.var.ty)) {
            let read = self.is_read(cx, last, false, &mut { PARTS })
                && !self.statements_in(cx, (proof, last)).is_empty();
            if !read && !at_hand && self.is_read(cx, result, false, &mut { PARTS }) {
                if let Some((pattern, denied)) = self.unread(cx, &it, last, true) {
                    it.role = TurnRole::Forward {
                        pattern,
                        denied,
                        target: None,
                    };
                }
            } else if read
                && self.statement(cx, result).is_none()
                && (!at_hand || roles::may_be_proved_at_hand(self.tc, result))
                && let Some((pattern, _)) = self.unread(cx, &it, result, false)
            {
                it.role = TurnRole::Backward(pattern);
            }
            let form = self.tc.m.force(result);
            it.to_be_turned = matches!(&it.args[..], [it] if !it.named)
                && stated.is_empty()
                && (read || at_hand)
                && !matches!(self.tc.m.view(form), View::RecTy(..));
        }
        if !it.role.is_forward() || !it.in_brackets.is_empty() {
            // (the premises come last)
            let plain = it.args.iter().filter(|it| !it.in_brackets);
            let mut later = plain.skip_while(|it| it.named);
            let stated = match later.all(|it| self.is_a_premise(cx, it)) {
                true => stated,
                false => Vec::new(),
            };
            for one in &stated {
                let atoms = self.atoms_written(*one);
                let reach = &mut self.lemmas.rules.reach;
                let of_the_arguments = |it: &Val| self.tc.m.reach(*it, reach) <= own;
                let atoms = atoms.into_iter().map(|it| it.0).filter(of_the_arguments);
                it.atoms.push(atoms.collect());
            }
            it.triggers = self.triggers(cx, &it, false);
            let at_once = !stated.is_empty() && it.has_no_variable() && !it.has_levels();
            it.at_atoms = !it.triggers.is_empty() || at_once || it.to_be_turned;
        }
        (it.role.is_turning() || it.at_atoms).then(|| it.into())
    }

    /// The statements among the parts of the type, in records and in the sides of sums.
    pub(super) fn statements_in(&mut self, cx: Cx, it: (Val, Val)) -> Vec<Stated> {
        let (mut all, mut todo, mut left) = (Vec::new(), vec![it], PARTS);
        while let Some((value, ty)) = todo.pop().filter(|_| left > 0) {
            left -= 1;
            if let Some(it) = self.statement(cx, ty) {
                all.push(it);
                continue;
            }
            let ty = self.tc.m.force(ty);
            if let Some(sides) = self.sides(ty) {
                todo.extend(sides.map(|it| (self.tc.rigid(it.1).1, it.1)).iter().rev());
            } else if let Some((.., labels)) = self.tc.m.record_fields(ty) {
                let m = &mut *self.tc.m;
                let labels = m.terms.labels(labels).iter().enumerate().rev();
                todo.extend(labels.map(|(k, &f)| (m.proj(value, f), m.field_type(ty, value, k))));
            }
        }
        all
    }

    /// A statement, or a structural record of such; or of `sums` too.
    pub(super) fn is_read(&mut self, cx: Cx, ty: Val, sums: bool, left: &mut usize) -> bool {
        self.tc.m.deeper();
        if self.statement(cx, ty).is_some() {
            return true;
        }
        let ty = self.tc.m.force(ty);
        let View::RecTy(_, fields) = self.tc.m.view(ty) else {
            return sums && self.sides(ty).is_some();
        };
        let record = self.tc.rigid(ty).1;
        (0..fields.len()).all(|k| {
            *left = left.saturating_sub(1);
            let field = self.tc.m.field_type(ty, record, k);
            *left > 0 && self.is_read(cx, field, sums, left)
        })
    }

    /// The side as a rule's pattern (with whether it stood under `¬`): nothing depends on the last argument, and the side shows the others.
    fn unread(&mut self, cx: Cx, of: &Lemma, side: Val, premise: bool) -> Option<(Pattern, bool)> {
        let denied = premise
            .then(|| roles::denied(self.tc, &self.kit, side))
            .flatten();
        let value = denied.unwrap_or(side);
        let form = self.tc.m.force(value);
        if matches!(self.tc.m.view(form), View::Pi(..) | View::RecTy(..)) {
            return None;
        }
        let (last, others) = of.args.split_last()?;
        let shown = self.shown_by(cx, of, value);
        let is_shown = |it: &Arg| it.in_brackets || shown.contains(&it.var.key);
        (others.iter().all(is_shown) && self.is_a_premise(cx, last)).then(|| {
            (
                Pattern {
                    value,
                    closed: false,
                    head: self.head(value),
                },
                denied.is_some(),
            )
        })
    }

    fn is_a_premise(&mut self, cx: Cx, it: &Arg) -> bool {
        let known = it
            .premise
            .get()
            .unwrap_or_else(|| roles::is_premise_like(self.tc, cx, &self.kit, it.var.ty, it.pi));
        it.premise.set(Some(known));
        known
    }

    /// The variables that a match of the part with itself notes.
    fn shown_by(&mut self, cx: Cx, of: &Lemma, part: Val) -> Vec<Key> {
        if of.vars.is_empty() || !self.tc.names_a_rigid(part) {
            return Vec::new();
        }
        let (vars, pattern) = (of.vars(), (part, Val::NONE));
        let Some(noted) = self.tc.candidate(cx, vars, pattern, (part, None)) else {
            return Vec::new();
        };
        let mut shown = Vec::from_iter(noted.terms.iter().map(|it| it.0));
        if shown.len() < of.vars.len() {
            // (What is noted under a binder has to have a term, and a form of the cube fits itself unread. So the place is written
            // at variables of a context.)
            let (mut under, mut put) = (cx, Vec::new());
            for arg in &of.args {
                let (ty, at) = (self.tc.m.replaced(arg.var.ty, &put), arg.value);
                let (further, x) = self.tc.m.assume(under, ty);
                under = further;
                put.push((at, x));
            }
            let place = self.tc.m.replaced(part, &put);
            let noted = self.fitted(under, of, part, place).unwrap_or(noted);
            // (a function that is only applied there is not found)
            let itself = |it: &(Key, Val)| {
                let v = self.tc.m.force(it.1);
                (v.tag() != Tag::Lam).then_some(it.0)
            };
            shown.extend(noted.terms.iter().filter_map(itself));
        }
        shown
    }

    /// Of each statement in the result, the first atom that shows every variable, and the first that shows those in `⦃ ⦄` too; or `all` such atoms.
    pub(super) fn triggers(&mut self, cx: Cx, of: &Lemma, all: bool) -> Vec<Pattern> {
        let mut found = Vec::<Pattern>::new();
        for atoms in &of.atoms {
            let mut has_one = false;
            for &value in atoms {
                let folded = self.tc.fold(value);
                if matches!(self.tc.m.view(folded), View::Var(RIGID..)) {
                    continue;
                }
                let shown = self.shown_by(cx, of, value);
                let lacks = |it: &&Arg| it.named && !shown.contains(&it.var.key);
                let mut lacking = of.args.iter().filter(lacks);
                let whole = (lacking.clone()).all(|it| self.is_a_premise(cx, it));
                let enough = lacking.all(|it| it.in_brackets || self.is_a_premise(cx, it));
                if (whole || enough && (all || !has_one))
                    && found.iter().all(|it| it.value != value)
                {
                    found.push(Pattern {
                        value,
                        closed: !of.has_levels() && !self.tc.names_a_rigid(value),
                        head: self.head(value),
                    });
                }
                has_one |= enough;
                if whole && !all {
                    break;
                }
            }
        }
        found
    }

    /// `None`: an instance may have any.
    fn head(&mut self, v: Val) -> Option<Head> {
        if let Some(&known) = self.lemmas.rules.heads.get(&v) {
            return known;
        }
        let it = self.head_anew(v);
        self.lemmas.rules.heads.insert(v, it);
        it
    }

    fn head_anew(&mut self, v: Val) -> Option<Head> {
        let v = self.tc.m.force(v);
        let head = self.tc.head_of(v);
        match self.tc.m.view(head) {
            View::Var(l @ ..RIGID) => Some((0, l)),
            View::Rigid(d, ..) => Some((1, d.0)),
            View::Data(d, ..) => Some((2, d.0)),
            View::Record(r, ..) => Some((3, r.0)),
            View::Pi(..) => Some((4, 0)),
            View::RecTy(..) => Some((5, 0)),
            View::Ext(1, ..) => {
                let family = self.tc.ends(v)?.2;
                let family = self.tc.m.force(family);
                let View::Data(d, ..) = self.tc.m.view(family) else {
                    return None;
                };
                Some((6, d.0))
            }
            _ => None,
        }
    }

    pub(super) fn may_fit(&mut self, pattern: &Pattern, place: Val) -> bool {
        pattern.head.is_none() || self.head(place).is_none_or(|it| Some(it) == pattern.head)
    }

    /// The lemma at its first `upto` arguments, where the pattern fits the place. At an atom there are `givens`: what is not found may then be a premise, or,
    /// in `⦃ ⦄`, one of these.
    pub(super) fn applied(
        &mut self,
        cx: Cx,
        (of, upto): (&Lemma, usize),
        (pattern, place): (Val, Val),
        givens: Option<&[Given]>,
    ) -> Result<Applied, Unfit> {
        let noted = match pattern {
            Val::NONE => Binds::default(),
            _ => self.fitted(cx, of, pattern, place).ok_or(Unfit::No)?,
        };
        let (term, mut ty) = self.at_its_levels(cx, of, &noted)?;
        let mut it = Applied {
            head: (self.pf(Node::Tm(term, of.depth)), Val::NONE),
            args: Vec::new(),
            premises: Vec::new(),
            looked_for: Vec::new(),
            ty,
            by_eta: noted.shown_by_eta,
        };
        for (arg, k) in of.args[..upto].iter().zip(1..) {
            let (dom, pi) = self.tc.term_pi(ty).ok_or(Unfit::No)?;
            let dom = self.of_the_context(cx, dom).ok_or(Unfit::No)?;
            let found = match noted.of(arg.var.key) {
                Some(v) => {
                    let v = self.of_the_context(cx, v).ok_or(Unfit::No)?;
                    self.tc.held(cx, v, dom).then_some(()).ok_or(Unfit::No)?;
                    (Some(self.argument(cx, v, dom).ok_or(Unfit::No)?), v)
                }
                None if arg.in_brackets
                    && let Some(v) = self.tc.look_up(cx, dom) =>
                {
                    (Some(self.argument(cx, v, dom).ok_or(Unfit::No)?), v)
                }
                // (premises come last: before a variable, one in brackets has to be at hand)
                None if givens.is_some()
                    && (of.args[k..].iter()).all(|it| noted.of(it.var.key).is_none())
                    && self.is_a_premise(cx, arg) =>
                {
                    it.premises.push(dom);
                    it.looked_for.extend(arg.in_brackets.then_some(dom));
                    (None, self.tc.rigid(dom).1)
                }
                None if arg.in_brackets => {
                    let given = givens.and_then(|all| self.at_hand(cx, all, dom));
                    let given = given.ok_or(Unfit::Instance)?;
                    (Some(given.proof), given.value)
                }
                None => return Err(Unfit::No),
            };
            ty = self.tc.m.pi_cod(pi, found.1);
            it.args.push(found);
        }
        let env = self.tc.m.outer(cx, of.depth).env;
        (it.ty, it.head.1) = (ty, self.tc.m.later_in(env, term));
        Ok(it)
    }

    fn fitted(&mut self, cx: Cx, of: &Lemma, pattern: Val, place: Val) -> Option<Binds> {
        let reads = LooksUp {
            in_brackets: &of.in_brackets,
            fired: Some(&self.lemmas.late.fired),
            ..LooksUp::default()
        };
        let (tc, vars) = (&mut *self.tc, of.vars());
        let mut noted = reads.candidate(tc, cx, vars, (pattern, Val::NONE), (place, None))?;
        let open = noted.terms.len() < of.vars.len() || !noted.has_each_of(vars.levels);
        if noted.unread && open {
            match tc.is_still_paid(Costly::UnderBinders) {
                true => _ = tc.read_a_place_on(cx, vars, (pattern, place), &mut noted)?,
                false => self.lemmas.unpaid = true,
            }
        }
        Some(noted)
    }

    fn at_its_levels(&mut self, cx: Cx, of: &Lemma, noted: &Binds) -> Result<(Tm, Val), Unfit> {
        let Function {
            term, ty, levels, ..
        } = &of.function;
        if levels.is_empty() {
            return Ok((*term, *ty));
        }
        let found = noted.levels_at_last(self.tc, cx, *ty, levels, &[]);
        let at = |p: &u32| found.iter().find(|it| it.0 == *p).map(|it| it.1);
        let key = levels.iter().map(at).collect::<Option<Vec<_>>>();
        let key = (of.number, key.ok_or(Unfit::Levels)?);
        if !self.lemmas.rules.at_levels.contains_key(&key) {
            let (term, home) = (
                self.tc.with_levels(*term, &found),
                self.tc.m.outer(cx, of.depth),
            );
            let it = self.tc.type_of_lemma(home, term).map(|ty| (term, ty));
            self.lemmas.rules.at_levels.insert(key.clone(), it);
        }
        self.lemmas.rules.at_levels[&key].ok_or(Unfit::No)
    }

    /// The value in a form that names no variable which stands in for a proof. A type may compute with a proof on which it does not depend.
    pub(super) fn of_the_context(&mut self, cx: Cx, v: Val) -> Option<Val> {
        if !self.tc.names_a_rigid(v) {
            return Some(v);
        }
        let t = (self.tc.reading(cx, v)).or_else(|| self.tc.normal(cx, v, Val::NONE, false))?;
        Some(self.tc.m.eval_in(cx.env, t))
    }

    /// What does not tell its type is read at it.
    fn argument(&mut self, cx: Cx, v: Val, ty: Val) -> Option<Pf> {
        let folded = self.tc.fold(v);
        if folded.neutral() || Machine::is_literal(folded) {
            return Some(self.pf(Node::Val(v)));
        }
        let t = self.tc.m.read_at(&Ren::own(cx), v, ty, cx.depth).ok()?;
        Some(self.pf(Node::Tm(t, cx.depth)))
    }

    /// The first term whose type converts with this one.
    pub(super) fn at_hand(&mut self, cx: Cx, givens: &[Given], ty: Val) -> Option<Given> {
        let head = self.head(ty);
        let mut all = givens.iter().copied();
        all.find(|it| {
            self.tc.m.tick();
            it.ty == ty
                || (head.is_none() || self.head(it.ty).is_none_or(|it| Some(it) == head))
                    && self.tc.m.conv_ty(cx.depth as usize, it.ty, ty)
        })
    }

    /// The lemma with these proofs for its premises, and then these further arguments.
    pub(super) fn with_proofs(
        &mut self,
        it: &Applied,
        proofs: &[Pf],
        more: Option<Given>,
    ) -> Given {
        let mut proofs = proofs.iter().copied();
        let args = (it.args.iter()).map(|it| it.0.or_else(|| proofs.next()).expect("a proof"));
        let args = Vec::from_iter(args.chain(more.map(|it| it.proof)));
        Given {
            proof: match args.is_empty() {
                true => it.head.0,
                false => self.pf(Node::App(it.head.0, args)),
            },
            value: self.applied_value(it, more),
            ty: it.ty,
        }
    }

    pub(super) fn applied_value(&mut self, it: &Applied, more: Option<Given>) -> Val {
        let values = (it.args.iter().map(|it| it.1)).chain(more.map(|it| it.value));
        self.tc.m.apps(it.head.1, values)
    }

    /// The rule at all but its last argument, if its unread side converts with the type then.
    fn turned(&mut self, cx: Cx, rule: &Lemma, ty: Val) -> Option<Rc<Applied>> {
        let (pattern, forward, denied) = match rule.role {
            TurnRole::Forward {
                pattern, denied, ..
            } => (pattern, true, denied),
            TurnRole::Backward(pattern) => (pattern, false, false),
            TurnRole::AtAtoms => return None,
        };
        let key = (rule.number, ty, cx.env.list, self.lemmas.late.fired.on);
        if let Some(known) = self.lemmas.rules.turned.get(&key) {
            return known.clone();
        }
        let find = |call: &mut Self| {
            let place = match denied {
                true => roles::denied(call.tc, &call.kit, ty)?,
                false => ty,
            };
            call.may_fit(&pattern, place).then_some(())?;
            let upto = (rule, rule.args.len() - 1);
            let it = call.applied(cx, upto, (pattern.value, place), None);
            call.lemmas.missed(rule, it.as_ref().err());
            let it = it.ok()?;
            let (dom, pi) = call.tc.term_pi(it.ty)?;
            let side = match forward {
                true => dom,
                false => {
                    let x = call.tc.rigid(dom).1;
                    call.tc.m.pi_cod(pi, x)
                }
            };
            (call.tc.m.conv_ty(cx.depth as usize, side, ty)).then(|| it.into())
        };
        // (search has a share for its list, and one match may take all of it)
        let found = match self.later.lemmas {
            u64::MAX => find(self),
            left => {
                let from = self.tc.steps();
                let found = crate::tc::within(self, |it| it.tc, left + 1, find);
                self.later.lemmas = left.saturating_sub(self.tc.steps() - from);
                self.lemmas.unpaid |= found.is_none();
                found.flatten()
            }
        };
        self.lemmas.rules.turned.insert(key, found.clone());
        found
    }

    /// What the forward rules from number `from` on make of it: the first that fits, with its number.
    pub fn turned_forward(
        &mut self,
        cx: Cx,
        rules: &[Rc<Lemma>],
        from: usize,
        it: Given,
    ) -> Option<(usize, Given)> {
        let mut rules = (rules.iter().enumerate().skip(from)).filter(|it| it.1.role.is_forward());
        rules.find_map(|(k, rule)| {
            let rule = self.turned(cx, rule, it.ty)?;
            let mut made = self.with_proofs(&rule, &[], Some(it));
            let pi = self.tc.m.force(rule.ty);
            let ty = self.tc.m.pi_cod(pi, it.value);
            made.ty = self.of_the_context(cx, ty)?;
            Some((k, made))
        })
    }

    /// The first backward rule that fits the goal: the rule at all but its last argument, and that argument's type.
    pub fn turned_backward(&mut self, cx: Cx, rules: &[Rc<Lemma>], goal: Val) -> Option<(Pf, Val)> {
        rules
            .iter()
            .filter(|it| it.role.is_backward())
            .find_map(|rule| {
                let rule = self.turned(cx, rule, goal)?;
                let premise = self.tc.term_pi(rule.ty)?.0;
                let premise = self.of_the_context(cx, premise)?;
                Some((self.with_proofs(&rule, &[], None).proof, premise))
            })
    }
}

/// Those in the sides of sums too, in order.
pub fn statements(gives: &[Gives]) -> Vec<Stated> {
    let (mut all, mut todo) = (Vec::new(), Vec::from_iter(gives.iter().rev()));
    while let Some(it) = todo.pop() {
        match it {
            Gives::Fact(it, _) => all.push(*it),
            Gives::Sum(it) => todo.extend(it.sides.iter().flat_map(|it| &it.1).rev()),
        }
    }
    all
}
