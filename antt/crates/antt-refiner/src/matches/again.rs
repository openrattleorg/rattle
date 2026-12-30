// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The second reading of a body (s6 §6.8): in the context of the clause's statement (clauses.rs), or else where its leaf read it, and
//! then it must meet the first. Calls, `where` functions and subjects are read here; tactics' terms, inner forms and constants are the
//! first's.

use super::clauses::Whose;
use super::drive::Written as Clause;
use super::pats::pat_var;
use super::{K, X};
use crate::drive::at_a_limit;
use crate::text::UNFOLD;
use crate::unify::Compared;
use crate::wait::{Ends, Late, Mark, On, Role, Site, Speaks, Until};
use crate::{Cx, El, Goal, Named, Out, Res};
use antt_matches::state::{Label, Slot};
use antt_matches::text::PatPlace;
use antt_tree::finding::{Kind, NotYetSupported, Thing};
use antt_tree::syntax::{DeclId, DeclKind, Tm as Written, TmId};
use antt_tree::{Finding, Place};
use antt_values::data::spine;
use antt_values::hash::{Map, Set};
use antt_values::{ConId, Entry, Machine, Node, Open, Tag, Tm, Val, View};
use std::rc::Rc;

/// The work for which the values of `let`s are written out to be compared.
const SMALL: u64 = 1 << 14;

/// A numeral that no text writes, since its last digit is zero.
fn a_name(m: &mut Machine, kind: u32, number: u32) -> Tm {
    m.out().mk(Node::Big(&[number, kind, u32::MAX, 0]))
}

/// Where a variable stands in the patterns of its match, with how many matches there are around that one.
type InPatterns = (usize, PatPlace<K>);

/// What may have another value in each reading of a text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum AtAName {
    /// a variable of the text, by its number
    Name(u32),
    /// a place in the patterns, by its number in `unnamed`
    Place(u32),
}

/// The number of a place in `unnamed`, which lists those met so far.
fn number_of(unnamed: &mut Vec<InPatterns>, around: usize, place: &PatPlace<K>) -> u32 {
    let same =
        |it: &InPatterns| it.0 == around && it.1.column == place.column && it.1.path == place.path;
    let at = unnamed.iter().position(same).unwrap_or_else(|| {
        unnamed.push((around, place.clone()));
        unnamed.len() - 1
    });
    at as u32
}

#[derive(Clone, Copy)]
enum Text {
    Body(Whose),
    /// a form outside all clauses, at its goal: its subject and motives are read again
    Form(TmId, Val),
}

pub struct First {
    number: usize,
    text: Text,
    leaf: u32,
    cx: Cx,
    at: Place,
    body: Tm,
}

#[derive(Default)]
pub struct State {
    first: Vec<First>,
    made: usize,
    /// the leaves whose bodies have been read in their statements' contexts
    pub apart: Set<u32>,
    /// by leaf: the leaf around it; where the body was read, and against what
    read_in: Vec<(u32, Option<(Cx, Goal)>)>,
    /// by leaf: the levels of its match's variables, each with its column and the path from there
    stands: Map<u32, Vec<(u32, PatPlace<K>)>>,
    /// by leaf under a written motive: the constructor whose fields those columns are
    case_of: Map<u32, ConId>,
    /// by leaf of a copied clause: what stands at each place that the copies tell apart, over so many entries
    covered: Map<u32, Vec<(Tm, u32, PatPlace<K>)>>,
    /// what a call, a form or a constant became at a leaf
    became: Map<(u32, TmId), Vec<(Cx, Tm, Val)>>,
    /// the calls in types that were made beside what may differ
    choose: Set<TmId>,
    /// what a tactic has made of such a call, without the texts that are checked in place
    made_of: Map<TmId, Vec<(Cx, Tm)>>,
    /// those texts
    rests: Map<TmId, Vec<TmId>>,
    /// the forms whose subjects and motives have been read again, with their first terms
    met: Set<(TmId, Tm)>,
    /// whether the type of a group served its later names, if it did not at first
    groups: Map<(u32, TmId), Vec<(Cx, bool)>>,
    /// `where` functions as their clauses were checked: context, term, type
    lifted: Map<(u32, DeclId), Vec<(Cx, [Tm; 2])>>,
    /// what `became`, `made_of`, `groups` and `lifted` have been given, in order
    kept: Vec<(usize, Kept)>,
}

#[derive(Clone, Copy)]
enum Kept {
    Became((u32, TmId)),
    Group((u32, TmId)),
    MadeOf(TmId),
    Lifted((u32, DeclId)),
}

impl State {
    pub fn mark(&self) -> usize {
        self.made
    }

    pub fn is_empty(&self) -> bool {
        self.first.is_empty()
    }

    pub fn back_to(&mut self, mark: usize) {
        while self.first.pop_if(|it| it.number >= mark).is_some() {}
        while let Some((_, it)) = self.kept.pop_if(|it| it.0 >= mark) {
            match it {
                Kept::Became(key) => _ = self.became.get_mut(&key).map(Vec::pop),
                Kept::Group(key) => _ = self.groups.get_mut(&key).map(Vec::pop),
                Kept::MadeOf(key) => _ = self.made_of.get_mut(&key).map(Vec::pop),
                Kept::Lifted(key) => _ = self.lifted.get_mut(&key).map(Vec::pop),
            }
        }
    }

    fn keeps(&mut self, it: Kept) {
        self.kept.push((self.made, it));
        self.made += 1;
    }

    fn note(&mut self, text: Text, (leaf, cx): (u32, Cx), at: Place, body: Tm) {
        let number = self.made;
        self.first.push(First {
            number,
            text,
            leaf,
            cx,
            at,
            body,
        });
        self.made += 1;
    }
}

impl El<'_, '_> {
    pub fn a_new_leaf(&mut self, cx: Cx) -> Cx {
        let around = self.ambient(cx).leaf;
        (self.matches.again.read_in).push((around, None));
        let leaf = self.matches.again.read_in.len() as u32;
        self.with_ambient(cx, |it| it.leaf = leaf)
    }

    pub fn reads_the_body(&mut self, cx: Cx, goal: Goal) {
        let leaf = self.ambient(cx).leaf;
        self.matches.again.read_in[leaf as usize - 1].1 = Some((cx, goal));
    }

    pub fn where_it_was_read(&self, leaf: Cx) -> Option<(Cx, Goal)> {
        self.matches.again.read_in[self.ambient(leaf).leaf as usize - 1].1
    }

    /// `body`: as it goes into the term.
    pub fn note_the_reading(&mut self, cx: Cx, clause: Clause, body: Tm) {
        let (leaf, at) = (self.ambient(cx).leaf, clause.at);
        if let Some(whose) = clause
            .whose
            .filter(|_| !self.sketch && !self.reads_blanks(cx))
        {
            self.matches
                .again
                .note(Text::Body(whose), (leaf, cx), at, body);
        }
    }

    pub fn became_at_a_leaf(&mut self, cx: Cx, e: TmId, tm: Tm, ty: Val) {
        let (here, state) = (self.ambient(cx), &mut self.matches.again);
        // (a signature stands also beside a body with holes)
        let unchecked = self.sketch && !here.declared_type;
        if let (leaf, false) = (here.leaf, unchecked || here.second) {
            state
                .became
                .entry((leaf, e))
                .or_default()
                .push((cx, tm, ty));
            state.keeps(Kept::Became((leaf, e)));
            let in_a_body = leaf > 0 && state.read_in[leaf as usize - 1].1.is_some();
            if !in_a_body
                && !self.sketch
                && matches!(
                    self.tree[e],
                    Written::Elim {
                        subject: Some(_),
                        ..
                    }
                )
            {
                state.note(Text::Form(e, ty), (leaf, cx), self.tree.at(e), tm);
            }
        }
    }

    /// A call in a type gives one term, by the names of the text, each time it is read, unless each reading went by a
    /// closed goal alone (s4 §4.13).
    pub fn calls_in_types_agree(&mut self) -> Res {
        let (tree, state) = (self.tree, &mut self.matches.again);
        let mut work = state.choose.sorted();
        while let Some(e) = work.pop() {
            for &rest in state.rests.get(&e).into_iter().flatten() {
                tree.walk(rest, |t| {
                    let call = matches!(tree[t], Written::Call(_));
                    work.extend((call && state.choose.insert(t)).then_some(t));
                    !call
                });
            }
        }
        let (chosen, mut whole) = (
            std::mem::take(&mut state.choose),
            Map::<_, Vec<_>>::default(),
        );
        for (&(_, e), all) in state
            .became
            .sorted()
            .into_iter()
            .filter(|_| !chosen.is_empty())
        {
            (whole.entry(e).or_default()).extend(all.iter().map(|it| (it.0, it.1)));
        }
        for e in chosen.sorted() {
            let made = self.matches.again.made_of.get(&e).or(whole.get(&e));
            let Some(all) = made.filter(|it| it.len() > 1).cloned() else {
                continue;
            };
            let lists = all.iter().map(|it| it.0.k.env.list);
            let shared = lists.reduce(|a, b| self.m.common(a, b));
            let shared = shared.map_or(0, |it| self.m.count(it));
            let mut unnamed = Vec::new();
            let differ = (0..3).all(|how| {
                let mut by_names = |&it| self.by_names(it, shared, how, &mut unnamed, None);
                let all = Vec::from_iter(all.iter().map(&mut by_names));
                all.windows(2).any(|it| it[0].is_none() || it[0] != it[1])
            });
            let differ = differ && self.calls_a_tactic(e) && !self.come_of_one_term(&all, shared);
            if let (Written::Call(call), true) = (self.tree[e], differ) {
                let tactic = Thing::Item(self.tree[call].tactic);
                return Err(
                    NotYetSupported::CallInATypeGivesTwoTerms { tactic }.at(self.tree.at(e))
                );
            }
        }
        Ok(())
    }

    /// The term with a number for each variable that all readings give it: as it stands (0), with the values of `let`s for their names
    /// (1), or with names for such values (2). A variable that the text does not name goes by its place (`unnamed`: those met so far).
    /// `stands`: is given what each name and each place has here, in the same numbers; then a place is one in the matched value, also
    /// under a written motive.
    fn by_names(
        &mut self,
        (cx, tm): (Cx, Tm),
        shared: u32,
        how: u8,
        unnamed: &mut Vec<InPatterns>,
        stands: Option<&mut Map<AtAName, Tm>>,
    ) -> Option<Tm> {
        let names = Vec::from_iter(self.names_of(cx).map(|it| (it.0, it.1.entry(self.m.terms))));
        let read = (self.ambient(cx).leaf as usize).checked_sub(1);
        let read = read.and_then(|k| self.matches.again.read_in[k].1);
        let (body, vars) = (read.map_or(0, |it| it.0.depth()), self.tree.vars() as u32);
        let name = |l| match names.iter().find(|it| it.1 == Some(l)) {
            _ if l < shared => Some(l),
            Some(&(Some(x), _)) => Some(shared + pat_var(x).0),
            _ => Some(shared + vars + l.checked_sub(body)?),
        };
        let (tm, terms) = (self.m.zonk(cx.k, tm), self.m.terms);
        let functions = Vec::from_iter(self.functions_around(cx).iter().map(|it| it.1));
        let tm = self.one_side(tm, cx.depth(), &functions, true);
        // (a `where` function is one name, less what each copy passes to it)
        let helpers = self
            .helpers()
            .iter()
            .map(|it| (spine(terms, it.1.tm), it.1.decl));
        let helpers = Vec::from_iter(helpers.filter(|it| terms.def(it.0.0).is_some()));
        let tm = self.with_names_of(tm, &helpers);
        let bare = if how == 0 {
            tm
        } else {
            self.bare_if_small(cx, tm)
        };
        let plain = |m: &mut Machine, l| Some(m.out().var(name(l)?));
        let places = match self.m.moved_off(bare, cx.depth(), &plain) {
            Some(it) if how < 2 && stands.is_none() => return Some(it),
            Some(_) if stands.is_none() => Vec::new(),
            _ => self.places_of_the_unnamed(cx, unnamed, stands.is_some()),
        };
        let put = |m: &mut Machine, l| match name(l) {
            Some(x) => Some(m.out().var(x)),
            None => {
                let place = places.iter().find(|it| it.0 == l)?.1;
                Some(a_name(m, 3, place))
            }
        };
        if let Some(stands) = stands {
            let mut all = Vec::new();
            for (x, named, _) in Vec::from_iter(self.names_of(cx)) {
                let Some(x) = x else { continue };
                let value = match named {
                    Named::Level(l) => self.m.out().var(cx.index(l)),
                    Named::Term { tm, depth, .. } => self.m.shift(tm, cx.depth() - depth),
                    _ => continue,
                };
                all.push((AtAName::Name(pat_var(x).0), value));
            }
            for &(l, place) in &places {
                all.push((AtAName::Place(place), self.m.out().var(cx.index(l))));
            }
            for (value, depth, place) in self.places_of_the_covered(cx, unnamed) {
                let value = self.m.shift(value, cx.depth() - depth);
                all.push((AtAName::Place(place), value));
            }
            for (at, value) in all {
                let value = self.bare_if_small(cx, value);
                let value = self.m.moved_off(value, cx.depth(), &put);
                stands.extend(value.map(|it| (at, it)));
            }
        }
        if how < 2 {
            return self.m.moved_off(bare, cx.depth(), &put);
        }
        let mut lets = Vec::new();
        let is_let = |&l: &u32| self.m.entry_at(cx.k, l) == Entry::Let;
        for l in Vec::from_iter((shared..cx.depth()).filter(is_let)) {
            let x = self.m.out().var(cx.index(l));
            lets.push((self.bare_if_small(cx, x), x));
        }
        for (x, named, _) in Vec::from_iter(self.names_of(cx)) {
            if let (Some(x), Named::Term { tm, depth, .. }) = (x, named) {
                let tm = self.m.shift(tm, cx.depth() - depth);
                let name = a_name(self.m, 0, pat_var(x).0);
                lets.push((self.bare_if_small(cx, tm), name));
            }
        }
        let named = self.m.rewrite(bare, &mut |m, t, under| {
            let is = |m: &mut Machine, it: &(Tm, Tm)| m.shift(it.0, under) == t;
            let x = lets.iter().rev().find(|it| is(m, it))?.1;
            Some(m.shift(x, under))
        });
        self.m.moved_off(named, cx.depth(), &put)
    }

    /// Whether one term over the names of the text and the places in its patterns gives all readings: wherever two of them part, one
    /// name or one place has in each reading what that reading has there.
    fn come_of_one_term(&mut self, all: &[(Cx, Tm)], shared: u32) -> bool {
        let (mut readings, mut stands, mut unnamed) = (Vec::new(), Vec::new(), Vec::new());
        for &it in all {
            let mut here = Map::default();
            let Some(tm) = self.by_names(it, shared, 1, &mut unnamed, Some(&mut here)) else {
                return false;
            };
            readings.push(tm);
            stands.push(here);
        }
        let (first, others) = stands.split_first().expect("a reading");
        let everywhere = |at: &AtAName| others.iter().all(|it| it.contains_key(at));
        let each = |at: &AtAName| Vec::from_iter(stands.iter().map(|it| it[at]));
        let rows = first
            .sorted()
            .into_iter()
            .map(|it| *it.0)
            .filter(everywhere);
        let rows = Vec::from_iter(rows.map(|at| each(&at)));
        let (mut todo, mut met) = (vec![(readings, 0)], Set::default());
        while let Some((here, under)) = todo.pop() {
            self.m.deeper();
            if here.iter().all(|&it| it == here[0]) || !met.insert((here.clone(), under)) {
                continue;
            }
            self.m.meter.walk((rows.len() * here.len()) as u64);
            let mut stands_here = |row: &Vec<Tm>| {
                let mut both = row.iter().zip(&here);
                both.all(|(&value, &it)| self.m.shift(value, under) == it)
            };
            if rows.iter().any(&mut stands_here) {
                continue;
            }
            let terms = self.m.terms;
            let kids = Vec::from_iter(here.iter().map(|&it| Vec::from_iter(terms.kids(it))));
            let alike = |k: usize| {
                let binds = |k: usize| kids[k].iter().map(|it| it.1);
                terms.same_former(here[0], here[k]) && binds(0).eq(binds(k))
            };
            if !(1..here.len()).all(alike) {
                return false;
            }
            for (k, &(_, more)) in kids[0].iter().enumerate() {
                todo.push((kids.iter().map(|it| it[k].0).collect(), under + more));
            }
        }
        true
    }

    /// The variables of the matches around, each with the number in `unnamed` of its place in their patterns. `in_the_value`: under a
    /// written motive that is a place in the matched value, and not the field's column.
    fn places_of_the_unnamed(
        &self,
        cx: Cx,
        unnamed: &mut Vec<InPatterns>,
        in_the_value: bool,
    ) -> Vec<(u32, u32)> {
        let (state, mut places) = (&self.matches.again, Vec::new());
        for (around, leaf) in self.leaves_around(cx).into_iter().enumerate() {
            let case_of = state.case_of.get(&leaf).filter(|_| in_the_value);
            for (l, place) in state.stands.get(&leaf).into_iter().flatten() {
                let place = case_of.map_or_else(|| place.clone(), |&c| place.beneath(c));
                places.push((*l, number_of(unnamed, around, &place)));
            }
        }
        places
    }

    /// What the copies around have at the places that tell them apart, over so many entries, each with its place's number in `unnamed`.
    fn places_of_the_covered(&self, cx: Cx, unnamed: &mut Vec<InPatterns>) -> Vec<(Tm, u32, u32)> {
        let mut places = Vec::new();
        for (around, leaf) in self.leaves_around(cx).into_iter().enumerate() {
            for (tm, depth, place) in self.matches.again.covered.get(&leaf).into_iter().flatten() {
                places.push((*tm, *depth, number_of(unnamed, around, place)));
            }
        }
        places
    }

    /// The leaves around, from the outermost.
    fn leaves_around(&self, cx: Cx) -> Vec<u32> {
        let state = &self.matches.again;
        let out = |&leaf: &u32| Some(state.read_in[leaf.checked_sub(1)? as usize].0);
        let leaves = std::iter::successors(Some(self.ambient(cx).leaf), out);
        let mut leaves = Vec::from_iter(leaves.take_while(|&it| it > 0));
        leaves.reverse();
        leaves
    }

    /// Notes where the variables of a match stand in its patterns at this leaf. `case_of`: under a written motive, the constructor whose
    /// fields the columns are.
    pub fn note_the_places(
        &mut self,
        cx: Cx,
        label: &Label<K>,
        case_of: Option<ConId>,
        level: impl Fn(&Self, X) -> u32,
    ) {
        let mut stands = Vec::new();
        let columns = label.columns.iter().enumerate();
        let mut todo = Vec::<(PatPlace<K>, Slot)>::from_iter(
            columns.map(|(k, &slot)| (PatPlace::column(k), slot)),
        );
        while let Some((place, slot)) = todo.pop() {
            let row = label.row(slot);
            if let Some(x) = row.own {
                stands.push((level(self, x), place.clone()));
            }
            todo.extend(
                row.parts
                    .steps()
                    .map(|(step, part)| (place.then(step), part)),
            );
        }
        let leaf = self.ambient(cx).leaf;
        self.matches.again.stands.insert(leaf, stands);
        self.matches
            .again
            .case_of
            .extend(case_of.map(|c| (leaf, c)));
    }

    /// Notes what this copy of a clause has at the places that tell it from the others, over `depth` entries.
    pub fn note_the_covered(&mut self, cx: Cx, depth: u32, all: Vec<(Tm, PatPlace<K>)>) {
        let leaf = self.ambient(cx).leaf;
        let all = all.into_iter().map(|(tm, place)| (tm, depth, place));
        self.matches.again.covered.insert(leaf, all.collect());
    }

    fn bare_if_small(&mut self, cx: Cx, t: Tm) -> Tm {
        (self.m.within(SMALL, |m| m.without_lets(cx.k, t))).unwrap_or(t)
    }

    fn with_names_of(&mut self, t: Tm, helpers: &[((Tm, Vec<Tm>), DeclId)]) -> Tm {
        fn named(m: &mut Machine, t: Tm, helpers: &[((Tm, Vec<Tm>), DeclId)]) -> Tm {
            m.meter.probe();
            m.rewrite(t, &mut |m, t, _| {
                let (head, args) = spine(m.terms, t);
                let ((_, passed), g) = helpers.iter().find(|it| it.0.0 == head)?;
                let rest = args.get(passed.len()..)?.iter();
                let rest = Vec::from_iter(rest.map(|&a| named(m, a, helpers)));
                let name = a_name(m, 1, g.ix() as u32);
                Some(m.out().app(name, &rest))
            })
        }
        named(self.m, t, helpers)
    }

    /// All of a constructor's signature counts.
    pub fn is_in_a_type(&self, cx: Cx) -> bool {
        let kind = self.tree[self.ambient(cx).decl].kind;
        self.now.in_a_type || matches!(kind, DeclKind::Data { .. })
    }

    pub fn note_a_choice(&mut self, cx: Cx, e: TmId, goal: Val, chooses: bool) {
        let tree = self.tree;
        let form = |t| matches!(tree[t], Written::Sibling(_) | Written::Elim { .. });
        let in_a_body = !self.ambient(cx).declared_type || self.ambient(cx).in_where;
        let live = |&l: &u32| self.m.entry_at(cx.k, l) != Entry::Dead;
        let recurs = self.has_calls(cx) && self.recursion_around(cx).iter().all(live);
        let apart = self.ambient(cx).split || recurs;
        let held = |el: &mut Self| {
            chooses && apart && el.ends_in_data(cx, goal)
                || el.is_beside_a_form(cx)
                || in_a_body && el.group_holds(UNFOLD)
                || el.find_text(e, form).is_some()
                || !el.nothing_open() && el.sees_what_is_open(cx, goal)
        };
        if self.is_in_a_type(cx) && !self.in_an_entry(cx) && held(self) {
            self.matches.again.choose.insert(e);
        }
    }

    /// It ends in a universe or in plain data.
    fn ends_in_data(&mut self, cx: Cx, goal: Val) -> bool {
        let (mut k, mut goal) = (cx.k, self.m.former(goal));
        while goal.tag() == Tag::Pi {
            let (dom, x);
            dom = self.m.pi_dom(goal);
            (k, x) = self.m.assume(k, dom);
            goal = self.m.pi_cod(goal, x);
            goal = self.m.former(goal);
        }
        goal.as_universe().is_some() || crate::is_plainly_data(self.m, k, goal)
    }

    fn sees_what_is_open(&mut self, cx: Cx, goal: Val) -> bool {
        let entry = |l| [self.m.type_at(cx.k, l), self.m.value_at(cx.k, l)];
        let all = Vec::from_iter((0..cx.depth()).flat_map(entry).chain([goal]));
        all.into_iter().any(|v| self.m.open_in(v) != Open::Nothing)
    }

    /// `entries`: the terms of its lists that hold no call, each of which counts as a name.
    pub fn a_tactic_has_made(&mut self, cx: Cx, e: TmId, tm: Tm, entries: &[Tm], rests: Vec<TmId>) {
        let functions = Vec::from_iter(self.functions_around(cx).iter().map(|it| it.1));
        let mut plain = |t| {
            let t = self.m.zonk(cx.k, t);
            let t = self.one_side(t, cx.depth(), &functions, false);
            [t, self.bare_if_small(cx, t)]
        };
        let (entries, tm) = (
            Vec::from_iter(entries.iter().map(|&t| plain(t))),
            plain(tm)[0],
        );
        let tm = self.m.rewrite(tm, &mut |m, t, under| {
            let is = |it: &[Tm; 2]| it.iter().any(|&it| m.shift(it, under) == t);
            let k = entries.iter().position(is)?;
            Some(a_name(m, 2, k as u32))
        });
        let state = &mut self.matches.again;
        state.made_of.entry(e).or_default().push((cx, tm));
        state.rests.insert(e, rests);
        state.keeps(Kept::MadeOf(e));
    }

    pub fn note_the_lift(&mut self, cx: Cx, g: DeclId, it: [Tm; 2]) {
        let key = (self.ambient(cx).leaf, g);
        (self.matches.again.lifted.entry(key).or_default()).push((cx, it));
        self.matches.again.keeps(Kept::Lifted(key));
    }

    /// In a second reading: what the text became in the first, the last time it was read here.
    pub fn as_first_read(&mut self, cx: Cx, e: TmId) -> Res<Option<(Out, Val)>> {
        if !self.ambient(cx).second {
            return Ok(None);
        }
        let there = self.statement_around(cx);
        let all = self.matches.again.became.get(&(self.ambient(cx).leaf, e));
        let all = Vec::from_iter(all.into_iter().flatten().copied());
        match self
            .read_here(cx, all.iter().map(|it| it.0))
            .map(|k| all[k])
        {
            Some((was, tm, ty)) => match there {
                None => {
                    let ty = self.quote(was, ty);
                    Ok(Some((Out::term(tm), self.eval(cx, ty))))
                }
                Some((there, ..)) => {
                    let ty = self.quote(was, ty);
                    let [tm, ty] = [tm, ty].map(|t| self.carried_over(there, t, was));
                    let fault = |what| Finding::internal(self.tree.at(e), what);
                    let (tm, ty) = (tm.map_err(fault)?, ty.map_err(fault)?);
                    Ok(Some((Out::term(tm), self.eval(cx, ty))))
                }
            },
            None => Err(Finding::internal(
                self.tree.at(e),
                "the second reading of this clause met text that the first did not",
            )),
        }
    }

    /// Of the contexts in which a text was first read, the last that stands where `cx` does.
    fn read_here(&mut self, cx: Cx, all: impl Iterator<Item = Cx>) -> Option<usize> {
        let branches = |cx| self.assumed(cx).map(|it| it.branch);
        let there = self.statement_around(cx);
        let [from, to] = there.map_or([0; 2], |it| it.2);
        let since = there.map_or(0, |it| self.ambient(self.stated_in(it.0)).again);
        let here = |&(_, was): &(usize, Cx)| {
            was.depth() + to == cx.depth() + from
                && branches(was).eq(branches(cx))
                && self.copies(was, since).eq(self.copies(cx, since))
                && match there {
                    Some((there, ..)) => self.bound_alike(there, cx, was),
                    None => self.named_alike(cx, was),
                }
        };
        let mut all = Vec::from_iter(all.enumerate().filter(here));
        let level = |el: &mut Self, l: u32| match there {
            Some((_, _, [from, to])) if l >= from => Some(l - from + to),
            Some((there, _, [_, to])) => el.image_of_a_variable(there, l).map(|i| to - 1 - i),
            None => Some(l),
        };
        if all.len() > 1 {
            all.retain(|it| self.under_like_faces(cx, it.1, &level));
        }
        all.last().map(|it| it.0)
    }

    /// `level`: where a dimension of `was` is in `cx`.
    pub fn under_like_faces(
        &mut self,
        cx: Cx,
        was: Cx,
        level: &dyn Fn(&mut Self, u32) -> Option<u32>,
    ) -> bool {
        let all = Vec::from_iter(self.assumed(cx).zip(self.assumed(was)));
        all.into_iter().all(|(now, first)| {
            let mut face = Val::TOP;
            for (y, to) in self.m.entries(first.clause) {
                let to = match self.m.view(to) {
                    View::Dim(l) => level(self, l).map(Val::dim),
                    _ => Some(to),
                };
                let (Some(y), Some(to)) = (level(self, y), to) else {
                    return true;
                };
                let atom = match to {
                    Val::TOP => Val::cof_var(y),
                    _ => self.m.cof_eq(Val::dim(y), to),
                };
                face = self.m.cof_and(face, atom);
            }
            let count = |it| self.m.entries(it).count();
            count(now.clause) == count(first.clause) && self.m.subst(face, now.clause) == Val::TOP
        })
    }

    /// Whether the type of a group's first names serves the later ones: in a second reading as in the first.
    pub fn serves_the_group(&mut self, cx: Cx, e: TmId, closed: bool) -> bool {
        let here = self.ambient(cx);
        if !here.second {
            let all = &mut self.matches.again.groups;
            if !closed || all.contains_key(&(here.leaf, e)) {
                all.entry((here.leaf, e)).or_default().push((cx, closed));
                self.matches.again.keeps(Kept::Group((here.leaf, e)));
            }
            return closed;
        }
        let all = self.matches.again.groups.get(&(here.leaf, e));
        let all = Vec::from_iter(all.into_iter().flatten().copied());
        (self.read_here(cx, all.iter().map(|it| it.0))).is_none_or(|k| all[k].1)
    }

    /// The form as it was compiled, at its subject and motives as they are read now.
    pub fn form_again(&mut self, cx: Cx, e: TmId) -> Res<Option<(Out, Val)>> {
        let (
            Some((out, ty)),
            Written::Elim {
                subject, motives, ..
            },
        ) = (self.as_first_read(cx, e)?, self.tree[e])
        else {
            return Ok(None);
        };
        self.matches.again.met.insert((e, out.tm));
        let out = Out::term(self.m.zonk(cx.k, out.tm));
        let Some(subject) = subject.map(|t| self.synth(cx, t, true)).transpose()? else {
            return Ok(Some((out, ty)));
        };
        let go = move |el: &mut El, _| {
            let (it, of) = el.out_of_its_subtypes(cx, e, subject)?;
            let out = Out::term(el.m.zonk(cx.k, out.tm));
            if let (Node::Let(ty, _, body), true) = (el.m.node(out.tm), motives.is_empty()) {
                let name = el.m.terms.binder(out.tm);
                return Ok(Out::term(el.m.out().let_in(name, ty, it.tm, body)));
            }
            // (it has come to no eliminator, in text that goes into no term)
            if motives.is_empty() || !matches!(el.m.node(out.tm), Node::App(..)) {
                return Ok(out);
            }
            let (all, _, at) = el.motives(cx, e, (it, of), Some(ty))?;
            let (head, mut args) = antt_values::data::spine(el.m.terms, out.tm);
            let own = el.m.part(of, 1).as_nat().expect("a sort") as usize;
            let first = el.m.params(of).len() + if all.len() == 1 { own } else { 0 };
            for (arg, (motive, ty)) in args[first..].iter_mut().zip(all) {
                let other = |_: &mut El, _| {
                    Finding::internal(at, "this motive was elaborated to two different terms")
                };
                let both = [motive.val, el.eval(cx, *arg)];
                el.same(Site::new(cx, at, Late::Types), Some(ty), both, false, other)?;
                *arg = motive.tm;
            }
            *args.last_mut().expect("the subject") = it.tm;
            Ok(Out::term(el.m.out().app(head, &args)))
        };
        let out = self.wait(
            cx,
            ty,
            self.tree.at(e),
            Until::Head(subject.1),
            Speaks::AsThingsStand,
            go,
        )?;
        Ok(Some((out, ty)))
    }

    pub fn where_again(&mut self, cx: Cx, g: DeclId) -> Option<(Out, Val)> {
        let here = Some(self.ambient(cx)).filter(|it| it.second)?;
        let state = &self.matches.again;
        let out = |&leaf: &u32| Some(state.read_in[leaf.checked_sub(1)? as usize].0);
        let mut leaves = std::iter::successors(Some(here.leaf), out);
        let branches = |cx| Vec::from_iter(self.assumed(cx).map(|it| it.branch));
        let around = branches(cx);
        let its = |leaf| {
            state
                .lifted
                .get(&(leaf, g))?
                .iter()
                .rfind(|it| around.ends_with(&branches(it.0)))
        };
        let (leaf, &(was, mut both)) = leaves.find_map(|leaf| Some((leaf, its(leaf)?)))?;
        let mut from = was;
        if let Some((there, ..)) = self.statement_around(cx).filter(|_| leaf == here.leaf) {
            let [tm, ty] = both.map(|t| self.carried_over(there, t, was));
            (both, from) = ([tm.ok()?, ty.ok()?], self.stated_in(there));
        }
        let [tm, ty] = both.map(|t| self.weaken(t, from, cx));
        let val = self.later(cx, tm);
        Some((Out { tm, val }, self.eval(cx, ty)))
    }

    pub fn serve_again(&mut self, cx: Cx, e: TmId, tm: Tm, ty: Val, checked: bool) -> Res<Out> {
        self.m.meter.probe();
        if let Some((_, true, _)) = self.statement_around(cx) {
            return Ok(Out::term(tm));
        }
        let on = match self.m.node(self.spine(tm).0) {
            Node::Blank(id) if self.is_open(id) => On::Blank(id),
            _ => {
                let tm = self.m.zonk(cx.k, tm);
                match self
                    .try_to_serve(cx, e, tm, (!checked).then_some(ty))
                    .map_err(Finding::from)?
                {
                    Ok(served) if self.is_written_so(served, tm) => return Ok(Out::term(served)),
                    Ok(_) => {
                        return Err(Finding::internal(
                            self.tree.at(e),
                            "the second reading of this recursive call gave another term",
                        ));
                    }
                    Err(on) => on,
                }
            }
        };
        let go = move |el: &mut El, _| el.serve_again(cx, e, tm, ty, checked);
        self.wait(
            cx,
            ty,
            self.tree.at(e),
            Until::Solved(on),
            Speaks::Never,
            go,
        )
    }

    /// Whether `served` carries the call as it is written, applied to the variables of the λs for the arguments that it leaves out.
    fn is_written_so(&mut self, mut served: Tm, call: Tm) -> bool {
        let mut short = 0;
        let mut written = loop {
            served = match self.m.node(served) {
                Node::The(_, inner) => inner,
                Node::Lam(_, inner) | Node::ExtLam(inner) => (inner, short += 1).0,
                Node::Both(_, written) => break written,
                _ => return false,
            };
        };
        let mut next = 0;
        while next < short {
            let (f, last) = match self.m.node(written) {
                Node::App(f, [front @ .., last]) => {
                    (self.m.out().app(f, front), std::slice::from_ref(last))
                }
                Node::ExtApp(f, dims) => (f, dims),
                _ => return false,
            };
            if !last
                .iter()
                .rev()
                .zip(next..)
                .all(|(&x, k)| self.m.terms.var(x) == Some(k))
            {
                return false;
            }
            (written, next) = (f, next + last.len() as u32);
        }
        written == self.m.shift(call, short)
    }

    /// Nothing waits: what a comparison has said of the term holds whatever fills the blanks that are left.
    pub fn is_settled(&mut self, zonked: Tm, since: Mark) -> bool {
        let mut open = Vec::new();
        self.all_open(zonked, &mut open);
        let waits = |on: &On| matches!(*on, On::Blank(b) if self.role(b) != Role::Free);
        !open.iter().any(waits) && self.still_waiting(since).is_empty()
    }

    /// Whether `first` is `again` but at the open levels of `again` and at its blanks that stand for no check.
    fn fills(&mut self, first: Tm, again: Tm, seen: &mut Set<(Tm, Tm)>) -> bool {
        let terms = self.m.terms;
        if first == again || !terms.hole(again) || !seen.insert((first, again)) {
            return first == again || terms.hole(again);
        }
        self.m.deeper();
        if let Node::Moved(closed, []) = self.m.node(again) {
            return self.fills(first, closed, seen);
        }
        let (a, b) = (terms.children(first), terms.children(again));
        let at_levels = match (
            self.m.node(first),
            terms.levels_at(first),
            terms.levels_at(again),
        ) {
            (Node::Type(_), ..) => matches!(self.m.node(again), Node::Type(_)),
            (_, Some(levels), Some(_)) => self.m.at_levels(again, levels) == first,
            _ => false,
        };
        at_levels
            || matches!(self.m.node(again), Node::Blank(id) if self.role(id) == Role::Free)
            || a.len() == b.len()
                && !a.is_empty()
                && terms.alike_but_children(first, again)
                && a.iter().zip(b).all(|(&a, &b)| self.fills(a, b, seen))
    }

    /// Takes out the first readings that were made in these contexts, but for those whose body still waits.
    pub fn first_readings(&mut self, these: &dyn Fn(&Self, Cx) -> bool) -> Vec<First> {
        let state = &self.matches.again;
        let read = |it: &First| match it.text {
            Text::Body(_) => state.read_in[it.leaf as usize - 1].1.map(|it| it.0),
            Text::Form(..) => Some(it.cx),
        };
        let taken = state
            .first
            .iter()
            .map(|it| read(it).is_some_and(|cx| these(self, cx)));
        let taken = Vec::from_iter(taken);
        let mut taken = taken.into_iter();
        Vec::from_iter(
            self.matches
                .again
                .first
                .extract_if(.., |_| taken.next() == Some(true)),
        )
    }

    /// A difference is a fault. A text that cannot be read by itself is passed over, and counted.
    pub fn read_again(&mut self, all: Vec<First>) -> Res {
        // (a text that names no variable, at a goal at which it has come to a closed term)
        let mut closed = Map::default();
        for First {
            text: whose,
            leaf,
            cx,
            at,
            body,
            ..
        } in all.into_iter().rev()
        {
            let tree = self.tree;
            let (text, (cx, goal)) = match whose {
                Text::Body(_) if self.matches.again.apart.contains(&leaf) => continue,
                Text::Body(it) => {
                    let read = self.matches.again.read_in[leaf as usize - 1].1;
                    (self.text_of(it).0, read.expect("the body has been read"))
                }
                Text::Form(e, _) if self.matches.again.met.contains(&(e, body)) => continue,
                Text::Form(e, ty) => (e, (cx, Goal::part(ty))),
            };
            if closed.get(&(text, goal.ty)) == Some(&body) {
                continue;
            }
            let (trial, cx) = (
                self.begin_second_reading(),
                self.with_ambient(cx, |it| it.second = true),
            );
            let met = self.unread(|el| {
                let mark = el.mark();
                let goal = Goal {
                    want: false,
                    faces: 0,
                    ..goal
                };
                let again = if matches!(whose, Text::Body(_)) {
                    el.check(cx, text, goal)
                } else {
                    el.check_elim(cx, text, goal)
                }?
                .tm;
                el.horizon(mark, Ends::ItsOwn)?;
                while crate::unify::give_laws(el, mark, true)? {}
                let both = |el: &mut Self| {
                    // (a call has the first reading's term, made among lets that this one may leave open)
                    let again = el.m.unaudited(|m| m.zonk(cx.k, again));
                    let body = el.m.zonk(cx.k, body);
                    let functions = Vec::from_iter(el.functions_around(cx).iter().map(|it| it.1));
                    match whose {
                        Text::Body(Whose::Function(..)) => {
                            [el.one_side(again, cx.depth(), &functions, false), body]
                        }
                        _ => [again, body],
                    }
                };
                let [a, b] = both(el);
                if a == b {
                    return Ok(Compared::Held);
                }
                let differs = move |_: &mut El, _| {
                    Finding::internal(at, "the second reading of this clause gave another term")
                };
                let ([a, b], late) = (
                    [a, b].map(|t| el.later(cx, t)),
                    Late::Says(Rc::new(differs)),
                );
                let met = el.compare(Site::new(cx, at, late), Some(goal.ty), a, b, false)?;
                if let Compared::Differs(_) = met {
                    return Ok(met);
                }
                for ends in [Ends::ItsOwn, Ends::TheText] {
                    el.horizon(mark, ends)?;
                    let [again, first] = both(el);
                    let settled = el.is_settled(again, mark);
                    if settled || el.fills(first, again, &mut Set::default()) {
                        return Ok(Compared::Held);
                    }
                }
                Ok(Compared::Waits)
            });
            let whole = self.drop_trial(trial).is_nothing();
            let mut plain = self.m.terms.loose(body) == 0 && !self.m.terms.hole(body);
            tree.walk(text, |t| {
                plain &= matches!(
                    tree[t],
                    Written::Con(_)
                        | Written::Global(..)
                        | Written::App(..)
                        | Written::Numeral(_)
                        | Written::End(_)
                );
                plain
            });
            closed.extend(plain.then_some(((text, goal.ty), body)));
            match met {
                Ok(Compared::Held) if whole => {}
                Ok(Compared::Differs(_)) => {
                    let what = "the second reading of this clause gave another term";
                    return Err(Finding::internal(at, what));
                }
                Err(no) if no.kind() == Kind::Internal || no.is_declined() || at_a_limit(&no) => {
                    return Err(no);
                }
                _ => self.matches.clauses.carried.1 += 1,
            }
        }
        Ok(())
    }
}
