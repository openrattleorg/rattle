// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The large term of a call in a clause becomes a definition, so that the check of the clause compares arguments (s4 §4.13).

use crate::{Called, Cx, El, Named, Res};
use antt_tree::made::Role;
use antt_tree::syntax::TmId;
use antt_values::{At, Entry, Map, Name, Node, Open, Tm, Val};
use std::ops::Range;

/// From so many nodes on.
const LARGE: u64 = if cfg!(antt_all_shared) { 4 } else { 128 };

/// A recursive call in the text of a tactic's call: the values among which it stands (`DEAD`: it is gone), its term, its type, and whether it is in a form.
pub type Served = (Val, Tm, Val, bool);

impl El<'_, '_> {
    /// The text beneath is the body of a clause that is checked; `hypotheses`: the levels that the check does not have.
    pub fn in_a_checked_clause(&mut self, cx: Cx, mut hypotheses: Vec<u32>) -> Cx {
        if self.tree.calls() == 0 {
            return cx;
        }
        if let Some(outer) = self.standing(cx).clause.checked_sub(1) {
            hypotheses.extend(&self.tasks.clauses[outer as usize]);
        }
        self.tasks.clauses.push(hypotheses);
        let clause = self.tasks.clauses.len() as u32;
        self.with_standing(cx, |it| it.clause = clause)
    }

    /// The check of the clause does not read the text beneath.
    pub fn outside_the_clause(&mut self, cx: Cx) -> Cx {
        match self.standing(cx).clause {
            0 => cx,
            _ => self.with_standing(cx, |it| it.clause = 0),
        }
    }

    /// The context of a call's text. Inside an entry it is part of that entry's text, and no entry itself.
    pub(super) fn inside_a_call(&mut self, cx: Cx) -> Cx {
        let mut here = self.standing(cx);
        if here.outermost != 0 && here.entry == 0 {
            return cx;
        }
        if here.entry != 0 {
            self.tasks.entries.push((here.entry, false, 0, 0));
            here.entry = self.tasks.entries.len() as u32;
        }
        if here.outermost == 0 {
            here.outermost = cx.depth() + 1;
        }
        self.with_standing(cx, |it| *it = here)
    }

    /// The arguments of a recursive call under no binder of an outermost call's text stay outside the definition.
    pub fn outside_a_name(&mut self, cx: Cx) -> Cx {
        match self.standing(cx).outermost == cx.depth() + 1 {
            true => self.with_standing(cx, |it| it.outermost = 0),
            false => cx,
        }
    }

    pub fn in_an_entry(&self, cx: Cx) -> bool {
        self.standing(cx).entry != 0
    }

    pub fn in_a_row(&self, cx: Cx) -> bool {
        self.standing(cx).lists != 0
    }

    pub fn a_call_is_served(&mut self, cx: Cx, out: Tm, ty: Val) {
        if self.standing(cx).outermost != 0 {
            let leaf = self.serving(cx).map_or(cx, |it| it.leaf);
            let in_a_form = self.ambient(leaf).unfolded != self.ambient(cx).unfolded;
            (self.tasks.served).push((cx.k.env.list, out, ty, in_a_form))
        }
    }

    /// Of these, those that stand here, each once and with nothing open in it.
    pub(super) fn served_at(
        &mut self,
        cx: Cx,
        these: impl Iterator<Item = usize>,
    ) -> Vec<(Tm, Val)> {
        let mut all = Vec::<(Tm, Val)>::new();
        for k in these {
            let Some(&(among, call, ty, _)) = self.tasks.served.get(k) else {
                break;
            };
            if among == cx.k.env.list && self.m.open_in(ty) == Open::Nothing {
                let call = self.m.zonk(cx.k, call);
                let new = !self.m.terms.hole(call) && all.iter().all(|it| it.0 != call);
                all.extend(new.then_some((call, ty)));
            }
        }
        all
    }

    /// Which of the calls the term is, under so many more variables.
    pub(super) fn which_call(&mut self, calls: &[Tm], t: Tm, under: u32) -> Option<usize> {
        let form = |t| (self.m.terms.tag(t), self.m.terms.weight(t));
        let alike = Vec::from_iter((0..calls.len()).filter(|&k| form(calls[k]) == form(t)));
        alike
            .into_iter()
            .find(|&k| self.m.shift(calls[k], under) == t)
    }

    fn nodes(&mut self, t: Tm, done: &mut Map<Tm, u64>) -> u64 {
        if let Some(&known) = done.get(&t) {
            return known;
        }
        self.m.deeper();
        let own = match self.m.node(t) {
            Node::Both(served, _) => return self.nodes(served, done),
            Node::App(_, args) => args.len() as u64,
            _ => 1,
        };
        let kids = self.m.terms.children(t).iter();
        let all = kids.fold(own, |n, &c| n.saturating_add(self.nodes(c, done)));
        done.insert(t, all);
        all
    }

    /// The term under one more variable for each of `calls`, which stands where that call stood.
    pub(crate) fn over_calls(
        &mut self,
        calls: &[Tm],
        t: Tm,
        under: u32,
        done: &mut Map<(Tm, u32), Tm>,
    ) -> Tm {
        if self.m.terms.loose(t) <= under {
            return t;
        }
        if let Some(&known) = done.get(&(t, under)) {
            return known;
        }
        self.m.deeper();
        assert!(!self.m.terms.rooted(t), "no blank shares what is moved");
        let count = calls.len() as u32;
        assert!(!self.m.terms.hole(t));
        let new = match (self.which_call(calls, t, under), self.m.terms.var(t)) {
            (Some(k), _) => self.mk(Node::Var(under + count - 1 - k as u32)),
            (None, Some(x)) => self.mk(Node::Var(x + count)),
            _ => {
                let kids = self.m.terms.kids(t);
                let kids = kids.map(|(c, k)| self.over_calls(calls, c, under + k, done));
                let kids = Vec::from_iter(kids);
                self.m.out().remake(t, &kids)
            }
        };
        done.insert((t, under), new);
        new
    }

    /// The level of the variable at whose arguments a term of this depth serves a call.
    fn hypothesis_of(&self, t: Tm, depth: u32) -> Option<u32> {
        match self.m.node(t) {
            Node::Both(served, _) => {
                let head = self.m.terms.var(self.m.terms.head_of(served));
                head.map(|x| depth - 1 - x)
            }
            _ => None,
        }
    }

    /// The term of the call `e`, or its name. `served`: the recursive calls in its text.
    pub(super) fn named_if_large(
        &mut self,
        cx: Cx,
        e: TmId,
        ty: Val,
        tm: Tm,
        served: [Range<usize>; 2],
    ) -> Res<Tm> {
        let (ambient, here, n) = (self.ambient(cx), self.standing(cx), cx.depth());
        let apart = here.outermost != 0 || ambient.declared_type || ambient.assumed != 0;
        if here.clause == 0 || apart || self.sketch || self.is_in_a_type(cx) {
            return Ok(tm);
        }
        let (whole, goal) = (self.m.zonk(cx.k, tm), self.quote(cx, ty));
        let open = [whole, goal].map(|t| self.m.open_in_term(t));
        let mut counted = Map::default();
        if open != [Open::Nothing; 2] || self.nodes(whole, &mut counted) < LARGE {
            return Ok(tm);
        }
        let mut apart = self.tasks.clauses[here.clause as usize - 1].clone();
        let written = |it: (Option<_>, Named, _)| match it {
            (Some(_), Named::Level(l), _) => Some(l),
            _ => None,
        };
        let written = Vec::from_iter(self.names_of(cx).filter_map(written));
        apart.retain(|l| !written.contains(l));
        let names = |el: &Self, t, depth: u32, all: &[u32]| {
            (all.iter()).any(|&l| l < depth && el.m.terms.mentions(t, depth - 1 - l, depth - l))
        };
        if names(self, goal, n, &apart) {
            return Ok(tm);
        }
        let (mut arguments, mut values) = (Vec::new(), Vec::new());
        for l in apart.iter().min().map_or(n, |&l| l)..n {
            if self.m.entry_at(cx.k, l) == Entry::Let {
                let (outer, value) = (self.m.outer(cx.k, l), self.m.value_at(cx.k, l));
                let value = self.m.quote(outer, value);
                if names(self, value, l, &apart) || names(self, value, l, &arguments) {
                    arguments.push(l);
                    values.push((l, self.hypothesis_of(value, l)));
                }
            }
        }
        let (mut inner, mut calls, mut types) = (cx, Vec::new(), Vec::new());
        let result = self.m.name("result");
        let mut served = self.served_at(cx, served.into_iter().flatten());
        if !served.is_empty() {
            let all = Vec::from_iter(served.iter().map(|it| it.0));
            let over = self.over_calls(&all, whole, 0, &mut Map::default());
            let mut places = (0..all.len() as u32).rev();
            let terms = self.m.terms;
            served.retain(|_| {
                places
                    .next()
                    .is_some_and(|x| terms.mentions(over, x, x + 1))
            });
        }
        for (call, ty) in served {
            calls.push(call);
            values.push((inner.depth(), self.hypothesis_of(call, n)));
            types.push(self.quote(cx, ty));
            inner = self.bind(inner, Called::Hint(result), ty).0;
        }
        let count = calls.len() as u32;
        let body = match count {
            0 => whole,
            _ => self.over_calls(&calls, whole, 0, &mut Map::default()),
        };
        let (goal, at) = (self.weaken(goal, cx, inner), self.tree.at(e));
        let symbols = self.symbols(cx);
        let computed = self.infers_by_value(cx) && self.group_holds(crate::text::UNFOLD);
        let Ok(c) = self.closing_with(
            inner,
            &symbols,
            &[goal, body],
            (false, computed),
            &|l| arguments.contains(&l),
            &[],
        ) else {
            return Ok(tm);
        };
        // (unless each is another hypothesis, the term may need the value of what has become an argument)
        let values = Vec::from_iter(values.into_iter().filter(|it| c.keeps(it.0)).map(|it| it.1));
        let again = |(k, it): (usize, &Option<u32>)| it.is_none() || values[..k].contains(it);
        let needs = apart.iter().any(|&l| c.keeps(l)) || values.iter().enumerate().any(again);
        if c.args.len() == symbols.len() || needs {
            return Ok(tm);
        }
        let free = self
            .free_in(body)
            .into_iter()
            .map(|x| self.mk(Node::Var(x)));
        let (free, head) = (Vec::from_iter(free), self.mk(Node::Star));
        let spine = self.m.out().app(head, &free);
        let around = [self.over(&c, goal, false), self.over(&c, spine, true)];
        let [ty, binders] = around.map(|t| self.nodes(t, &mut counted));
        if self.nodes(body, &mut counted) < LARGE.max(ty.saturating_add(binders)) {
            return Ok(tm);
        }
        let name = self.name_of_a_call();
        let call = self.put_closed(&c, Role::Call, &name, at)?;
        let all = Vec::from_iter(calls.into_iter().zip(types).map(<[Tm; 2]>::from));
        Ok(self.under_lets(cx, result, &all, true, call))
    }

    /// `body` under a `let` for each of these terms with their types. They stand in `cx`, and so does the body unless it is `inside`.
    pub(super) fn under_lets(
        &mut self,
        cx: Cx,
        x: Name,
        all: &[[Tm; 2]],
        inside: bool,
        body: Tm,
    ) -> Tm {
        let (mut inner, mut lets) = (cx.k, Vec::new());
        for both in all {
            lets.push(both.map(|tm| self.m.weaken(At { tm, cx: cx.k }, inner)));
            let ty = self.later(cx, both[1]);
            inner = self.m.assume(inner, ty).0;
        }
        let (tm, cx) = (body, if inside { inner } else { cx.k });
        let body = self.m.weaken(At { tm, cx }, inner);
        (lets.into_iter().rev()).fold(body, |t, [tm, ty]| self.m.out().let_in(x, ty, tm, t))
    }
}
