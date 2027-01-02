// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The choice of a lemma's keys: the calls at which it is taken. A call *shows* the variables that stand in it.

use super::Search;
use super::keys::{Key, Lemma, With};
use super::says::{Predicate, Says, St};
use super::terms::{Code, Head, N};
use crate::int::Int;
use crate::omega::kit::K;
use crate::roles::TurnRole;
use antt_values::cube::FIELDS;
use antt_values::data::any_node;
use antt_values::{BitSet, Map, Node, Set, Tag, Val};

/// A call under more connectives than this is not found.
const CONNECTIVES: u32 = 16;

/// A lemma while its keys are chosen.
struct Choice<'l> {
    it: &'l Lemma,
    /// for each term, the arguments that stand in it, and what bars it
    shown: Map<N, (BitSet, Bar)>,
    /// the variables that a key has to show
    wanted: BitSet,
    /// the terms that the end states, and those that the premises state
    end: Vec<N>,
    premises: Vec<N>,
    /// its text hands a function a λ that names its variable
    writes_a_lambda: bool,
}

/// How often an unread value in a lemma is read further.
const STRETCHES: u32 = 25;

/// What keeps a call from being a key, the weakest first.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Bar {
    None,
    ALambda,
    /// a value that stands far down
    Far,
    Unread,
}

fn within(a: &BitSet, b: &BitSet) -> bool {
    a.less(b).is_empty()
}

/// The variables that a key has to show: a type variable is told by the type of a variable that has it.
fn wanted(it: &Lemma) -> BitSet {
    let mut all = BitSet::from_iter(it.variables());
    for k in it.variables().filter(|&k| it.args[k].a_type) {
        if (it.variables()).any(|j| !it.args[j].a_type && it.args[j].names.has(k)) {
            all.remove(k);
        }
    }
    all
}

/// The variables in `⦃ ⦄`.
fn marked(it: &Lemma) -> BitSet {
    BitSet::from_iter(it.variables().filter(|&k| it.args[k].in_brackets))
}

pub fn key(stage: u8, calls: &[N]) -> Key {
    let calls = calls.to_vec();
    Key {
        stage,
        calls,
        ..Key::default()
    }
}

impl Search<'_, '_, '_> {
    /// The arguments that the type names, of a lemma whose holes begin at `first`.
    pub(super) fn holes_of(&mut self, ty: Val, first: u32) -> BitSet {
        if !self.tc.names_a_rigid(ty) {
            return BitSet::default();
        }
        let ty = self.read(ty, Val::NONE);
        self.shown_in(ty, first, &mut Map::default()).0
    }

    fn shown_in(&mut self, n: N, first: u32, known: &mut Map<N, (BitSet, Bar)>) -> (BitSet, Bar) {
        let (mut todo, mut left) = (vec![n], STRETCHES);
        while let Some(&n) = todo.last() {
            let far = matches!(self.head(n), Head::Unread(_)) && left > 0;
            let further = far.then(|| self.read_on(n)).filter(|&it| it != n);
            let parts = Vec::from_iter(self.kids(n).iter().copied().chain(further));
            let open = |it: &&N| self.node(**it).holes && !known.contains_key(it);
            let before = todo.len();
            todo.extend(parts.iter().filter(open));
            if todo.len() > before {
                continue;
            }
            todo.pop();
            left -= u32::from(far);
            let mut all = (BitSet::default(), Bar::None);
            match self.head(n) {
                Head::Hole(l) if l >= first => all.0.add((l - first) as usize),
                Head::Unread(_) if further.is_some() => all.1 = Bar::Far,
                Head::Unread(_) => all.1 = Bar::Unread,
                Head::Code(Code::Lam, _)
                    if self.fields(n).iter().any(|&it| self.node(it).holes) =>
                {
                    all.1 = Bar::ALambda
                }
                _ => {}
            }
            for its in parts.iter().filter_map(|it| known.get(it)) {
                all = (all.0.or(&its.0), if its.1 > all.1 { its.1 } else { all.1 });
            }
            known.insert(n, all);
            self.toil(1);
        }
        known[&n].clone()
    }

    /// The terms that the statement compares or applies, as written.
    fn terms_stated(&mut self, it: St, deep: u32, into: &mut Vec<N>) {
        let (mut todo, mut seen) = (vec![(it, deep)], Set::default());
        while let Some((it, deep)) = todo.pop() {
            if deep > CONNECTIVES || !seen.insert(it) {
                continue;
            }
            self.owes(1);
            let apart = match self.says(it) {
                Says::Implies(..) | Says::Sum => true,
                Says::Each => self.predicate(it) != Some(Predicate::OfFunctions),
                _ => false,
            };
            match self.says(it) {
                _ if apart => todo.extend(self.inner(it).iter().rev().map(|&p| (p, deep + 1))),
                Says::Le(a, b) | Says::Eq(a, b) => into.extend([a, b]),
                Says::Empty | Says::Cube | Says::ForAll => {}
                _ => {
                    // (a type that is a match is known by what it waits on and by the parts of its cases, unless it is applied to a variable)
                    let ty = self.type_term(it);
                    let (head, args) = self.spine(ty);
                    let waits = matches!(self.head(head), Head::Elim(_))
                        && !args.iter().any(|&x| self.node(x).holes);
                    let on = waits.then(|| self.kid(head, 0));
                    let bare = |it| matches!(self.head(it), Head::Hole(_) | Head::Var(..));
                    let on = on.filter(|&it| !bare(it));
                    into.push(on.unwrap_or(ty));
                    if on.is_some() {
                        into.extend(self.kids(self.kid(head, 1)));
                    }
                }
            }
        }
    }

    /// Whether it is a call; and the parts in which further calls are sought.
    pub(super) fn as_a_call(&self, n: N) -> (bool, Vec<N>) {
        self.probe();
        match self.head(n) {
            Head::App => {
                let (f, mut args) = self.spine(n);
                let fixed = !matches!(self.head(f), Head::Hole(_));
                args.splice(..0, self.as_a_call(f).1);
                (fixed, args)
            }
            Head::Op(_) => (self.summands(n).is_none(), self.kids(n).to_vec()),
            Head::Elim(_) => (
                true,
                [&[self.kid(n, 0)], self.kids(self.kid(n, 1))].concat(),
            ),
            Head::Data(d, ..) => (d != self.kit.le.0, self.kids(n).to_vec()),
            Head::Record(..) | Head::Const(..) => (true, self.kids(n).to_vec()),
            Head::Suc | Head::Proj(_) => (false, self.kids(n).to_vec()),
            Head::Con(_) | Head::Rec(_) => (false, self.fields(n).to_vec()),
            Head::Path => (false, self.kids(n)[1..].to_vec()),
            _ => (false, Vec::new()),
        }
    }

    /// The calls in these terms that `takes` accepts, in the order of the text: the outermost, or with `inner` the innermost.
    fn calls_in(
        &mut self,
        all: &[N],
        inner: bool,
        takes: &mut dyn FnMut(&mut Self, N) -> bool,
    ) -> Vec<N> {
        let mut todo = Vec::from_iter(all.iter().rev().map(|&n| (n, None)));
        let mut seen = Set::default();
        let (mut found, mut met) = (Vec::new(), 0);
        while let Some((n, left)) = todo.pop() {
            self.toil(1);
            if let Some(before) = left {
                found.extend((met == before).then_some(n));
                met += 1;
                continue;
            } else if !self.node(n).holes {
                continue;
            } else if !seen.insert(n) {
                met += usize::from(found.contains(&n));
                continue;
            }
            let (call, parts) = self.as_a_call(n);
            match (call && takes(self, n), inner) {
                (true, false) => found.push(n),
                (taken, _) => {
                    todo.extend(taken.then_some((n, Some(met))));
                    todo.extend(parts.into_iter().rev().map(|it| (it, None)));
                }
            }
        }
        found
    }

    pub(super) fn keys_of(&mut self, it: &Lemma) -> Vec<Key> {
        let wanted = wanted(it);
        let (mut end, mut premises) = (Vec::new(), Vec::new());
        self.terms_stated(it.end, 0, &mut end);
        // (a predicate whose fields state no term is known by its name)
        if end.is_empty() && self.predicate(it.end).is_some() {
            end.push(self.type_term(it.end));
        }
        for p in it.premises() {
            self.terms_stated(p, 0, &mut premises);
        }
        let (ty, terms) = (self.force(it.ty), self.tc.m.terms);
        let hands = |it: Node| match it {
            Node::App(f, args) if !matches!(terms.node(f), Node::Elim(..)) => (args.iter())
                .any(|&x| matches!(terms.node(x), Node::Lam(_, t) if terms.mentions(t, 0, 1))),
            _ => false,
        };
        let writes_a_lambda = ty.tag() == Tag::Pi
            && any_node(terms, self.tc.m.text_in(ty), &mut Set::default(), hands);
        let mut c = Choice {
            it,
            shown: Map::default(),
            wanted: wanted.clone(),
            end,
            premises,
            writes_a_lambda,
        };
        if it.variables().next().is_none() {
            return self.keys_for_levels(&mut c);
        }
        if it.inside {
            c.end = self.inside_the_end(it.end);
            return self.early_keys(&mut c);
        }
        let mut keys = self.early_keys(&mut c);
        let (end, last) = (c.end.clone(), self.last_keys(&mut c, &keys));
        // (calls that have computed away are keys as they are written)
        if keys.is_empty() && it.listed {
            let written = (end.iter()).filter_map(|&n| self.writings(n).first().copied());
            (c.end, c.wanted) = (written.collect(), wanted);
            let with = With::WiderFits;
            let more = match c.end.is_empty() {
                true => Vec::new(),
                false => self.early_keys(&mut c),
            };
            keys.extend(more.into_iter().map(|it| Key { with, ..it }));
        }
        keys.extend(last);
        // (a match whose cases name a variable is known by these too)
        if self.says(it.end) == Says::Opaque {
            let ty = self.type_term(it.end);
            let head = self.spine(ty).0;
            if matches!(self.head(head), Head::Elim(_))
                && self.node(self.kid(head, 1)).holes
                && within(&c.wanted.clone(), &self.shows(&mut c, ty).0)
                && keys.iter().all(|it| it.calls != [ty])
            {
                keys.push(key(2, &[ty]));
            }
        }
        // (where both sides are in sight, congruence joins them)
        if keys.iter().any(|it| it.calls.len() > 1) && self.is_a_congruence(it) {
            keys.retain(|it| it.calls.len() < 2);
        }
        keys
    }

    /// Its end is an equation whose sides differ only where premises equate them.
    fn is_a_congruence(&mut self, it: &Lemma) -> bool {
        let Says::Eq(a, b) = self.says(it.end) else {
            return false;
        };
        let (mut todo, mut met) = (vec![(a, b)], Set::default());
        for p in it.premises() {
            if let Says::Eq(a, b) = self.says(p) {
                met.extend([(a, b), (b, a)]);
            }
        }
        while let Some((a, b)) = todo.pop().filter(|_| !met.is_empty()) {
            self.toil(1);
            if a == b || !met.insert((a, b)) {
                continue;
            }
            let plain = |s: &mut Self, k| s.kid(a, k) == s.kid(b, k) || !s.is_leaned_on(a, k);
            let parts = self.kids(a).len();
            if self.head(a) != self.head(b)
                || parts != self.kids(b).len()
                || !(0..parts).all(|k| plain(self, k))
            {
                return false;
            }
            todo.extend(self.side_by_side(a, b));
        }
        !met.is_empty()
    }

    fn early_keys(&mut self, c: &mut Choice) -> Vec<Key> {
        let (it, stated) = (c.it, [&c.end[..], &c.premises].concat());
        let mut keys = Vec::new();
        if !it.listed {
            keys = self.innermost(c, &stated, 1);
            let repeats = keys.iter().filter(|it| self.repeats_a_number(it.calls[0]));
            let more = Vec::from_iter(repeats.map(|it| Key {
                by_values: true,
                ..key(3, &it.calls)
            }));
            keys.extend(more);
            if !keys.is_empty() {
                let first = self.calls_in(&c.end.clone(), false, &mut |_, _| true);
                keys.extend(self.looked_up(c, first.first()));
                keys.extend(self.as_a_known_value(c));
            }
        }
        if keys.is_empty() {
            let barred = |s: &mut Self, c: &mut Choice| {
                stated.iter().any(|&n| s.shows(c, n).1 == Bar::ALambda)
            };
            let bar = match it.listed && barred(self, c) {
                true => Bar::ALambda,
                false => Bar::Far,
            };
            keys = self.by_the_rules(c, &stated, bar);
            if bar == Bar::ALambda {
                let later = self.by_the_rules(c, &stated, Bar::Far).into_iter();
                let new =
                    Vec::from_iter(later.filter(|it| keys.iter().all(|had| had.calls != it.calls)));
                keys.extend(new.into_iter().map(|it| Key {
                    stage: it.stage.max(2),
                    ..it
                }));
            }
        }
        // (else a key need not show the variables in `⦃ ⦄`)
        if keys.is_empty() && c.wanted.meets(&marked(it)) {
            let whole = c.wanted.clone();
            c.wanted = whole.less(&marked(it));
            keys = self.by_the_rules(c, &stated, Bar::Far);
            c.wanted = whole;
        }
        if !it.listed {
            keys.extend(self.cut_short(&keys));
        }
        // (those of a listed lemma come last: they fit so much that they would use up the count of instances before the
        // other keys had their turn)
        keys.extend(self.near_numbers(&keys, if it.listed { 6 } else { 5 }));
        if keys.iter().all(|it| it.is.is_empty()) {
            let all = self.calls_in(&stated, false, &mut |s, n| s.shows(c, n).1 < Bar::Far);
            let late = self.by_values(c, &all).into_iter();
            keys.extend(
                late.filter(|it| !it.is.is_empty())
                    .map(|it| Key { stage: 5, ..it }),
            );
        }
        if stated.iter().any(|&n| self.shows(c, n).1 == Bar::Far) {
            let far = self.by_the_rules(c, &stated, Bar::Unread).into_iter();
            let with = With::WiderFits;
            let far = far.filter(|it| keys.iter().all(|had| had.calls != it.calls));
            let far = Vec::from_iter(far.map(|it| Key { with, ..it }));
            keys.extend(far);
        }
        keys
    }

    /// The keys of stages 3, 5 and 6, for late means.
    fn last_keys(&mut self, c: &mut Choice, had: &[Key]) -> Vec<Key> {
        let (mut keys, it, wanted) = (Vec::new(), c.it, c.wanted.clone());
        let settled = self.settled(c, None).0;
        let left = wanted.less(&BitSet::from_iter(settled.iter().map(|it| it.0 as usize)));
        if had.is_empty() || left.is_empty() {
            let values = c
                .premises
                .iter()
                .filter(|&&n| matches!(self.head(n), Head::Con(_)) && self.node(n).holes);
            let values = Vec::from_iter(values.copied());
            let calls = match left.is_empty() {
                true => Some(Vec::new()),
                false => self.covering(c, &values, &left),
            };
            keys.extend(calls.map(|calls| Key {
                settled,
                ..key(5, &calls)
            }));
            let whole = Vec::from_iter(it.premises().filter(|&p| self.says(p) == Says::ForAll));
            let whole = Vec::from_iter(whole.into_iter().map(|p| self.type_term(p)));
            keys.extend(
                whole
                    .into_iter()
                    .find(|&n| within(&wanted, &self.shows(c, n).0))
                    .map(|n| key(3, &[n])),
            );
        }
        if it.listed {
            let unmarked = it.args.iter().filter(|it| !it.in_brackets);
            let whole = |&p: &St| matches!(self.says(p), Says::Opaque | Says::Record);
            let stuck = Vec::from_iter(unmarked.filter_map(|it| it.premise).filter(whole));
            let mut stuck = Vec::from_iter(stuck.into_iter().map(|p| self.type_term(p)));
            stuck.retain(|&n| self.as_a_call(n).0);
            keys.extend(self.covering(c, &stuck, &wanted).map(|it| key(5, &it)));
        }
        if it.listed || it.args.iter().any(|it| it.in_brackets) {
            let end = c.end.clone();
            c.wanted = wanted.less(&marked(it));
            keys.extend(self.innermost(c, &end, 6));
            let first = self
                .calls_in(&end, false, &mut |s, n| s.shows(c, n).1 < Bar::Far)
                .first()
                .copied();
            if let Some(first) = first.filter(|&n| had.iter().all(|it| it.calls != [n])) {
                let settled = self.settled(c, Some(first)).0;
                let told = self
                    .shows(c, first)
                    .0
                    .or(&BitSet::from_iter(settled.iter().map(|it| it.0 as usize)));
                keys.extend(within(&c.wanted, &told).then(|| Key {
                    settled,
                    ..key(6, &[first])
                }));
            }
        }
        keys.retain(|it| had.iter().all(|had| had.calls != it.calls));
        keys
    }

    /// The variables that the term shows, and its bar. A term that names a field of the lemma's end is barred.
    fn shows(&mut self, c: &mut Choice, n: N) -> (BitSet, Bar) {
        let (shown, bar) = match self.node(n).holes {
            true => self.shown_in(n, c.it.first, &mut c.shown),
            false => (BitSet::default(), Bar::None),
        };
        let foreign = shown.last().is_some_and(|k| k >= c.it.args.len());
        let unfolded = bar == Bar::ALambda && !c.writes_a_lambda;
        let bar = if unfolded { Bar::None } else { bar };
        (shown, if foreign { Bar::Unread } else { bar })
    }

    /// The terms in the fields of a dependent record, or in what a truncation holds.
    fn inside_the_end(&mut self, end: St) -> Vec<N> {
        let held = self.truncates(end).map(|it| self.stated(it.0));
        let (it, mut all) = (held.unwrap_or(end), Vec::new());
        match self.says(it) {
            Says::Record => {
                let head = self.former(it);
                for field in self.each_entry(head, FIELDS) {
                    let field = self.stated(field);
                    self.terms_stated(field, 1, &mut all);
                }
            }
            _ => self.terms_stated(it, 1, &mut all),
        }
        all
    }

    /// For a lemma with levels and no variable: each constant that stands at levels of the lemma's own.
    fn keys_for_levels(&mut self, c: &mut Choice) -> Vec<Key> {
        let all = self.over_holes(&[&c.end[..], &c.premises].concat());
        let named = |&n: &N| matches!(self.head(n), Head::Const(..)) && self.node(n).holes;
        Vec::from_iter(all.into_iter().filter(named).map(|it| key(1, &[it])))
    }

    /// Each innermost call that shows all that is wanted, the last first.
    fn innermost(&mut self, c: &mut Choice, among: &[N], stage: u8) -> Vec<Key> {
        let all = &mut |s: &mut Self, n| {
            let (shown, bar) = s.shows(c, n);
            bar < Bar::Far && !shown.is_empty() && within(&c.wanted, &shown)
        };
        let calls = self.calls_in(among, true, all);
        Vec::from_iter(calls.iter().rev().map(|&it| key(stage, &[it])))
    }

    /// The keys of a listed lemma, or of one with no other key, passing over calls that are barred by `bar` or more.
    fn by_the_rules(&mut self, c: &mut Choice, stated: &[N], bar: Bar) -> Vec<Key> {
        let (it, of_the_end) = (c.it, c.end.clone());
        let calls = |s: &mut Self, c: &mut Choice, among: &[N]| {
            s.calls_in(among, false, &mut |s, n| {
                let its = s.shows(c, n);
                its.1 < bar && !its.0.is_empty()
            })
        };
        let (end, all) = (calls(self, c, &of_the_end), calls(self, c, stated));
        let unmarked = c.wanted.less(&marked(it));
        let shows = |n: &&N| within(&unmarked, &self.shows(c, **n).0);
        let first = end.first().or_else(|| all.iter().find(shows));
        let mut keys = self.looked_up(c, first);
        let showing = |s: &mut Self, c: &mut Choice, among: &[N], wanted: &BitSet| {
            (among.iter().copied()).find(|&n| within(wanted, &s.shows(c, n).0))
        };
        let wanted = c.wanted.clone();
        if let Some(main) = showing(self, c, &end, &wanted) {
            keys.insert(0, key(1, &[main]));
            keys.extend(self.read_after_a_write(c, main));
            keys.extend(self.repeats_a_number(main).then(|| Key {
                by_values: true,
                ..key(3, &[main])
            }));
            return keys;
        } else if (self.equated(it)).is_some_and(|two| within(&wanted, &BitSet::from_iter(two)))
            || it.role.forward_denied().is_some()
        {
            return keys;
        }
        let (settled, from_below) = match end.first() {
            Some(&first) => self.settled(c, Some(first)),
            None => Default::default(),
        };
        let left = wanted.less(&BitSet::from_iter(settled.iter().map(|it| it.0 as usize)));
        let deeper = end.first().and_then(|&first| {
            let (top, tall) = (self.top(first), self.node(first).height);
            let mut deeper = all[end.len()..].to_vec();
            deeper.retain(|&n| self.top(n) == top && self.node(n).height > tall);
            showing(self, c, &deeper, &left)
        });
        let first = showing(self, c, &end[..end.len().min(1)], &left);
        let one = deeper.or(first).or_else(|| showing(self, c, &all, &left));
        let several = match one.is_some() {
            true => None,
            false => self.covering(c, &all, &left),
        };
        if let Some(calls) = one.map(|it| vec![it]).or(several) {
            let fixed = one.and_then(|one| self.fixed_by(it, one));
            keys.extend(fixed.map(|_| key(2, &calls)));
            let settled = settled.clone();
            keys.insert(
                0,
                Key {
                    settled,
                    known_equal: fixed,
                    ..key(1, &calls)
                },
            );
            if from_below {
                let at_the_greatest = Key {
                    at_the_greatest: true,
                    stage: 2,
                    ..keys[0].clone()
                };
                keys.push(at_the_greatest);
            }
        }
        let two = (end.len() == 2)
            .then(|| self.covering(c, &end, &wanted))
            .flatten();
        let unsettled = || (!settled.is_empty()).then(|| self.covering(c, &all, &wanted))?;
        let late = two
            .or_else(unsettled)
            .filter(|it| keys.iter().all(|had| had.calls != *it));
        keys.extend(late.map(|it| key(2, &it)));
        let (none, by_values) = (keys.is_empty(), self.by_values(c, &all));
        keys.extend(by_values.into_iter().map(|it| Key {
            stage: if none { it.stage } else { 5 },
            ..it
        }));
        keys.extend(none.then(|| self.at_an_edge(c, &all)).flatten());
        keys.extend(none.then(|| self.by_applied_variables(c, &all)).flatten());
        keys
    }

    /// Leaves arguments in `⦃ ⦄` to the look-up: the innermost calls in `first` that show all others.
    fn looked_up(&mut self, c: &mut Choice, first: Option<&N>) -> Vec<Key> {
        let marked = marked(c.it);
        let some = (c.it.args.iter()).any(|it| it.in_brackets && it.premise.is_none());
        let (Some(&first), true) = (first, some) else {
            return Vec::new();
        };
        let whole = std::mem::take(&mut c.wanted);
        c.wanted = whole.less(&marked);
        let mut keys = self.innermost(c, &[first], 1);
        keys.retain(|it| it.calls[0] != first || !within(&whole, &c.shown[&first].0));
        c.wanted = whole;
        keys
    }

    /// Classifies a lemma into its turning role (shared with `omega`): forward denial rule, which a non-number equation at its end
    /// makes a backward one too, backward non-number equation rule, or key/atom lemma. Computed once when the lemma is read.
    pub(super) fn role_of(&mut self, it: &Lemma) -> TurnRole<St, (N, N)> {
        let target = self.ends_in_an_equation(it);
        match (self.denial_premise(it), target) {
            (Some(pattern), target) => TurnRole::Forward {
                pattern,
                denied: true,
                target,
            },
            (None, Some(target)) => TurnRole::Backward(target),
            (None, None) => TurnRole::AtAtoms,
        }
    }

    /// For an end `x ≡ y` or `c ≡ x` that is not of numbers, with `c` a variable of the context: its sides.
    fn ends_in_an_equation(&mut self, it: &Lemma) -> Option<(N, N)> {
        let Says::Eq(a, b) = self.says(it.end) else {
            return None;
        };
        let hole = |n| self.place(it, n).is_some();
        let bare = |n| hole(n) || matches!(self.head(n), Head::Var(..));
        (bare(a) && bare(b) && (hole(a) || hole(b)) && !self.is_a_number(a)).then_some((a, b))
    }

    /// For a backward equation rule `x ≡ y` between two variables of the lemma: their places.
    fn equated(&self, it: &Lemma) -> Option<[usize; 2]> {
        let &(a, b) = it.role.backward()?;
        Some([self.place(it, a)?, self.place(it, b)?])
    }

    /// A premise `¬ P` (i.e. `P → ⊥`) whose negated statement `P` shows every non-type variable of the lemma.
    /// Such rules (e.g. `parts_of_ne`, `parts_of_not-≤`) fire on denials in context (`asked_by_denials`), not on cross-products of
    /// calls in their conclusion.
    fn denial_premise(&mut self, it: &Lemma) -> Option<St> {
        let wanted = wanted(it);
        if wanted.is_empty() {
            return None;
        }
        for p in it.premises() {
            let Says::Implies(negated, empty) = self.says(p) else {
                continue;
            };
            if self.says(empty) != Says::Empty {
                continue;
            }
            let shown = match self.says(negated) {
                Says::Eq(a, b) => {
                    let (Some(a), Some(b)) = (self.place(it, a), self.place(it, b)) else {
                        continue;
                    };
                    if self.is_a_number(it.args[a].hole) {
                        continue;
                    }
                    BitSet::from_iter([a, b])
                }
                Says::Opaque | Says::Record => {
                    let ty = self.type_term(negated);
                    self.shown_in(ty, it.first, &mut Map::default()).0
                }
                _ => continue,
            };
            if within(&wanted, &shown) {
                return Some(negated);
            }
        }
        None
    }

    /// The place of a bare variable among the lemma's arguments.
    pub(super) fn place(&self, it: &Lemma, n: N) -> Option<usize> {
        match self.head(n) {
            Head::Hole(l) => l
                .checked_sub(it.first)
                .map(|k| k as usize)
                .filter(|&k| k < it.args.len()),
            _ => None,
        }
    }

    /// What premises tell of the variables that the first call does not show, and whether one is told by a bound from below.
    /// With no call: what equations tell, in fields of premises too, but for large numerals.
    fn settled(&mut self, c: &mut Choice, first: Option<N>) -> (Vec<(u32, N)>, bool) {
        let types = BitSet::from_iter(c.it.variables().filter(|&k| c.it.args[k].a_type));
        let shown = first.map(|it| self.shows(c, it).0).unwrap_or_default();
        let (mut known, mut all, mut from_below) = (shown.or(&types), Vec::new(), false);
        let mut premises = Vec::from_iter(c.it.premises());
        for p in c.it.premises().filter(|_| first.is_none()) {
            if self.says(p) == Says::Each {
                premises.extend(self.parts(p).iter());
            }
        }
        let large = |s: &Self, n| s.numeral(n).is_some_and(|it| *it > Int::from(16));
        loop {
            let mut found = None;
            for &p in &premises {
                let (sides, order) = match self.says(p) {
                    // (values of a constructor with one field tell by that)
                    Says::Eq(a, b)
                        if let (&[x], &[y], Head::Con(_)) =
                            (self.fields(a), self.fields(b), self.head(a))
                            && self.head(a) == self.head(b) =>
                    {
                        ([(x, y), (y, x)], false)
                    }
                    Says::Eq(a, b) if first.is_some() || !(large(self, a) || large(self, b)) => {
                        ([(a, b), (b, a)], false)
                    }
                    Says::Le(a, b) if first.is_some() => ([(b, a), (a, b)], true),
                    _ => continue,
                };
                for (below, (x, by)) in [true, false].into_iter().zip(sides) {
                    let x = self.place(c.it, x).filter(|&x| !known.has(x));
                    if let Some(x) = x.filter(|_| within(&self.shows(c, by).0, &known))
                        && found.is_none_or(|(_, _, was, _)| was && !order)
                    {
                        found = Some((x, by, order, below));
                    }
                }
            }
            let Some((x, by, order, below)) = found else {
                return (all, from_below);
            };
            known.add(x);
            all.push((x as u32, by));
            from_below |= order && below;
        }
    }

    /// The calls that are the first to show some wanted variable, if together they show all.
    fn covering(&mut self, c: &mut Choice, all: &[N], wanted: &BitSet) -> Option<Vec<N>> {
        let (mut left, mut calls) = (wanted.clone(), Vec::new());
        for &n in all {
            let shown = self.shows(c, n).0;
            let leads = calls.is_empty() && !matches!(self.head(n), Head::Op(_));
            let plain = (shown.iter()).all(|k| self.is_an_enumeration(c.it.args[k].ty));
            if shown.meets(&left) && (leads || !plain) {
                left = left.less(&shown);
                calls.push(n);
            }
        }
        (left.is_empty() && !calls.is_empty()).then_some(calls)
    }

    fn is_an_enumeration(&mut self, ty: Val) -> bool {
        let head = self.force(ty);
        let bare = |it: &antt_values::globals::Con| it.fields.is_empty() && it.dims == 0;
        (self.data_of(head)).is_some_and(|it| it.0.cons.iter().all(bare))
    }

    /// For a premise `norm x ≡ x` whose call is the key: the variable.
    fn fixed_by(&mut self, it: &Lemma, call: N) -> Option<N> {
        it.premises().find_map(|p| match self.says(p) {
            Says::Eq(a, x) | Says::Eq(x, a)
                if a == call && self.place(it, x).is_some() && self.spine(a).1.contains(&x) =>
            {
                Some(x)
            }
            _ => None,
        })
    }

    /// For `get (set l i v) j ≡ get l j`: the inner call together with the right side.
    fn read_after_a_write(&mut self, c: &mut Choice, main: N) -> Option<Key> {
        let Says::Eq(a, b) = self.says(c.it.end) else {
            return None;
        };
        let (f, g) = (self.spine(a).0, self.spine(b).0);
        (a == main && matches!(self.head(f), Head::Elim(_)) && self.top(f) == self.top(g))
            .then_some(())?;
        let inner = self.kid(f, 0);
        let both = self.shows(c, inner).0.or(&self.shows(c, b).0);
        (self.as_a_call(inner).0 && within(&c.wanted, &both)).then(|| key(2, &[inner, b]))
    }

    /// `h x x`, `h (g x) x`, or `h (x + 1) (g x)`, with `x` a number.
    fn repeats_a_number(&mut self, call: N) -> bool {
        let (mut todo, mut met) = (vec![call], Set::default());
        while let Some(n) = todo.pop() {
            let new = met.insert(n);
            match self.head(n) {
                Head::Hole(_) if !new && self.is_a_number(n) => return true,
                Head::Op(_)
                    if n != call
                        && !matches!(self.operation(n), Some(K::Add | K::Sub | K::Pred)) => {}
                _ if new && self.node(n).holes => todo.extend(self.as_a_call(n).1),
                _ => {}
            }
        }
        false
    }

    /// For keys whose last arguments name no variable: the calls short of them.
    fn cut_short(&self, keys: &[Key]) -> Vec<Key> {
        let short = |mut n: N| {
            while self.head(n) == Head::App && !self.node(self.kid(n, 1)).holes {
                n = self.kid(n, 0);
            }
            n
        };
        let early = keys.iter().filter(|it| it.stage == 1);
        let all = early.map(|it| (it, Vec::from_iter(it.calls.iter().map(|&n| short(n)))));
        let shorter = all.filter(|it| it.0.calls != it.1);
        Vec::from_iter(shorter.map(|(it, calls)| Key {
            calls,
            stage: 4,
            ..it.clone()
        }))
    }

    /// For keys with a closed number argument or a repeated number variable: the same keys, fitting where the values agree.
    fn near_numbers(&mut self, keys: &[Key], stage: u8) -> Vec<Key> {
        let mut all = Vec::new();
        for it in keys.iter().filter(|it| it.stage == 1) {
            let args = Vec::from_iter(it.calls.iter().flat_map(|&n| self.as_a_call(n).1));
            let closed_num = args
                .into_iter()
                .any(|x| !self.node(x).holes && self.is_a_number(x));
            let repeats = it.calls.len() == 1 && self.repeats_a_number(it.calls[0]);
            let already = keys
                .iter()
                .any(|k| k.by_values && k.calls == it.calls && k.is == it.is);
            if (closed_num || repeats) && !already {
                all.push(Key {
                    by_values: true,
                    stage,
                    ..it.clone()
                });
            }
        }
        all
    }

    /// For an end `f … d ≡ x` in which `d` and `x` are variables of one type, no numbers, and nothing else names `d`: their places.
    fn any_default(&mut self, it: &Lemma) -> Option<(usize, usize)> {
        let Says::Eq(call, x) = self.says(it.end) else {
            return None;
        };
        (self.head(call) == Head::App).then_some(())?;
        let (d, x) = (self.place(it, self.kid(call, 1))?, self.place(it, x)?);
        let [of_d, of_x] = [d, x].map(|k| self.read(it.args[k].ty, Val::NONE));
        let named = |s: &mut Self, p| s.holes_of(s.ty(p), it.first).has(d);
        let idle = !it.premises().any(|p| named(self, p));
        (d != x && of_d == of_x && idle && !self.is_a_number(it.args[d].hole)).then_some((d, x))
    }

    /// From premises `o ≡ some v`: the value, if no call names a variable; else calls that show the rest, where `o` is known to be
    /// such a value.
    fn by_values(&mut self, c: &mut Choice, all: &[N]) -> Vec<Key> {
        let (mut keys, mut late, mut left) = (Vec::new(), key(3, &[]), c.wanted.clone());
        let mut sides = Vec::new();
        for p in c.it.premises() {
            let Says::Eq(a, b) = self.says(p) else {
                continue;
            };
            for (side, value) in [(a, b), (b, a)] {
                let shown = self.shows(c, value).0;
                let built = |n| matches!(self.head(n), Head::Con(_));
                if !built(value) || built(side) || shown.is_empty() {
                    continue;
                } else if all.is_empty() && within(&c.wanted, &shown) {
                    keys.push(key(1, &[value]));
                    keys.extend(self.as_a_known_value(c).filter(|it| it.is[0].0 == side));
                } else if shown.meets(&left) {
                    left = left.less(&shown);
                    late.is.push((side, value));
                    sides.extend(self.as_a_call(side).0.then_some(side));
                }
            }
        }
        // (the calls that are to have the values go first; later they are made from what the others show)
        let own = match left.is_empty() {
            true => Some(Vec::new()),
            false => self.covering(c, &[&sides[..], all].concat(), &left),
        };
        let others = self
            .covering(c, all, &left)
            .filter(|it| Some(it) != own.as_ref());
        // (where the end holds at any default, the value itself serves as one; that brings the call into sight)
        if let Some((default, value)) = self.any_default(c.it)
            && late.is.iter().any(|it| self.shows(c, it.1).0.has(value))
            && let Some(calls) = self.covering(c, &sides, &left.less(&BitSet::from_iter([default])))
        {
            keys.push(Key {
                is: late.is.clone(),
                by_values: true,
                settled: vec![(default as u32, c.it.args[value].hole)],
                ..key(4, &calls)
            });
        }
        for (stage, calls) in [(3, own), (5, others)] {
            let (is, by_values) = (late.is.clone(), true);
            let calls = calls.filter(|_| !is.is_empty());
            keys.extend(calls.map(|it| Key {
                is,
                by_values,
                ..key(stage, &it)
            }));
        }
        keys
    }

    /// From a premise `o ≡ some v` in which `o` names no variable: late, `o` comes into sight for its value.
    fn as_a_known_value(&mut self, c: &mut Choice) -> Option<Key> {
        c.it.premises().find_map(|p| {
            let Says::Eq(side, value) = self.says(p) else {
                return None;
            };
            let fits = matches!(self.head(value), Head::Con(_)) && !self.node(side).holes;
            (fits && within(&c.wanted.clone(), &self.shows(c, value).0)).then(|| Key {
                is: vec![(side, value)],
                by_values: true,
                ..key(6, &[])
            })
        })
    }

    /// A late key: premises that apply a variable show the rest, once calls have told that variable.
    fn by_applied_variables(&mut self, c: &mut Choice, all: &[N]) -> Option<Key> {
        let (mut then, mut left, mut heads) = (Vec::new(), c.wanted.clone(), BitSet::default());
        for n in c.premises.clone() {
            let head = self.place(c.it, self.spine(n).0);
            if let Some(k) = head.filter(|&k| c.it.args[k].a_type && self.head(n) == Head::App) {
                left = left.less(&self.shows(c, n).0);
                heads.add(k);
                then.push(n);
            }
        }
        let calls = self.covering(c, all, &left.or(&heads))?;
        (!then.is_empty()).then(|| Key {
            then,
            by_values: true,
            ..key(5, &calls)
        })
    }

    /// Where several calls leave a variable unshown: it is put at the edge of a bound from above, or at another variable of its type.
    fn at_an_edge(&mut self, c: &mut Choice, all: &[N]) -> Option<Key> {
        let (it, mut settled, mut shown) = (c.it, Vec::new(), BitSet::default());
        for &n in all {
            let its = self.shows(c, n).0;
            // (a call over enumerations alone does not count)
            if !its.iter().all(|k| self.is_an_enumeration(it.args[k].ty)) {
                shown = shown.or(&its);
            }
        }
        for k in c.wanted.less(&shown).iter() {
            let x = it.args[k].hole;
            let edge = it.premises().find_map(|p| match self.says(p) {
                Says::Le(a, b) if within(&self.shows(c, b).0, &shown) => self.at_the_edge(a, x, b),
                _ => None,
            });
            let closed = it.args[k].names.is_empty() && !self.is_a_number(x);
            let mut ty = |j: usize| self.read(it.args[j].ty, Val::NONE);
            let alike = (shown.iter()).find(|&j| closed && ty(j) == ty(k));
            settled.push((k as u32, edge.or(alike.map(|j| it.args[j].hole))?));
        }
        let calls = self.covering(c, all, &c.wanted.and(&shown))?;
        (calls.len() > 1).then(|| Key {
            settled,
            ..key(2, &calls)
        })
    }
}
