// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The look-up of an instance argument (s4 §4.11a).

use crate::call::{Const, Head, Leading, Prefix};
use crate::fit::{At, Call, LevelArgs, Slot};
use crate::lead::{Leads, Statement};
use crate::told::{meta, sym};
use crate::unify::{Asked, Compared};
use crate::wait::{Because, Ending, Ends, Late, Mark, On, Role, Site, Speaks, Trial, Until, When};
use crate::{Called, Cx, El, Named, Out, Res};
use antt_tree::finding::parts::{ForTheKernel, NotFilled};
use antt_tree::finding::{
    BlankOrigin, CannotInfer, DependsOnUnadmitted, ImplicitRequired, Kind as Refused, Shown, Thing,
};
use antt_tree::made::FoundAgain;
use antt_tree::names::Made;
use antt_tree::rows::Kernel;
use antt_tree::syntax::{DeclId, DeclKind, InScope, List, Passes, Tm as Text, TmId};
use antt_tree::{Finding, Item, Place};
use antt_values::conv::{Conv, Reads};
use antt_values::data::spine;
use antt_values::hash::{Map, Set};
use antt_values::hold::Held;
use antt_values::level::FIRST_BLANK;
use antt_values::{Binder, BitSet, BlankId, Entry, Lenv, Name, Node, Open, Scope, Tm, Val, View};
use std::cell::{Cell, OnceCell};
use std::collections::VecDeque;
use std::rc::Rc;

#[derive(Default)]
pub struct State {
    /// the candidate variables: the one further out, the level, and the first level above all so far, which has the mark
    /// [`TAKEN_APART`] if one of them has
    vars: Vec<(u32, u32, u32)>,
    /// by a place in `vars` that leads to a [`TAKEN_APART`]: the place of the same list without those
    for_tactics: Map<u32, u32>,
    sights: Vec<Sight>,
    /// the headers, or 0, for which the marked names have been read
    read: Vec<u32>,
    /// by the header: the class of each marked name, and the names that not all modules may write
    glanced: Map<u32, Rc<(Vec<Option<Kernel>>, Vec<TmId>)>>,
    /// by the values up to the innermost candidate, the symbols, the variables and the names in scope
    sight_of: Map<(Val, Lenv, u32, (u32, (u32, u32))), u32>,
    /// by the goal, the sight, the shape of the premise that it is, the ring whose premises are not looked up, and what its terms were found as
    answers: Map<(Val, u32, Option<u32>, Option<(u32, [bool; 2])>, Vec<Val>), Answer>,
    /// of each premise that was not followed in a run for words: where, why, and whose it is
    barred: Map<Shown, (Cx, Barred, (TmId, u32))>,
    /// a number for the marked names in scope, the symbols that hold and the values of the blocks' parameters
    names: Map<((u32, (u32, u32)), antt_values::Held, Val), u32>,
    /// by such a number, and the values at which the `where` functions among them are read
    with_helpers: Map<(u32, Val), u32>,
    /// what is open in the types of the blocks' parameters
    open: Vec<On>,
    /// of the look-up under way, and how many variables there were when it began
    sight: u32,
    depth: u32,
    /// what the goals under way speak of, once that is asked
    spoken: Vec<Option<Rc<Statement>>>,
    /// Where a print is read again: what is not filled is noted here and left blank.
    pub not_filled: Option<Vec<(Place, Thing)>>,
    reach: antt_values::Reach,
    under_way: Rc<Cell<bool>>,
}

/// It says so until it is dropped, also by a limit.
struct UnderWay(Rc<Cell<bool>>);

impl Drop for UnderWay {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

mod unread {
    use antt_tree::Tree;
    use antt_tree::syntax::{DeclId, InScope, Tm, TmId};

    pub fn marked(tree: &Tree, header: u32) -> InScope {
        let of = |all: antt_tree::syntax::Instances| match header.checked_sub(1) {
            Some(k) => tree[all.above_blocks][k as usize],
            None => all.here,
        };
        tree.instances.map(of).unwrap_or_default()
    }

    /// The group's own `where` functions among them, which its text tells.
    pub fn helpers(tree: &Tree, header: u32) -> impl Iterator<Item = (TmId, DeclId)> {
        let own = |&name: &TmId| match tree[name] {
            Tm::Where(d) => Some((name, d)),
            _ => None,
        };
        tree[marked(tree, header).names].iter().filter_map(own)
    }
}

/// The rule alone: each candidate is applied to blanks and unified in a trial, no try is spared by the goal's heads, and no answer is
/// kept beyond one look-up.
pub const PLAIN: bool = cfg!(antt_plain_way);

/// Marks the level of a candidate variable that an `elim` with no motive takes apart.
const TAKEN_APART: u32 = 1 << 31;

/// The candidates, each with [`El::keys_of_name`]'s answer once that is known; by class their places in that list, and those of no
/// class by head.
type InSight = (
    Vec<(Candidate, OnceCell<Option<Option<u32>>>)>,
    Map<Option<Kernel>, Vec<usize>>,
    OnceCell<Map<u64, Vec<usize>>>,
);

/// A variable by its level, or else a marked name.
type Candidate = Result<u32, TmId>;

/// The candidates at a place.
#[derive(Default)]
struct Sight {
    /// no variable among them holds anything open
    closed: bool,
    /// numbers for the marked names: without `where` functions, with them, and one for names that take nothing from a block
    names: [u32; 3],
    blanket: Option<Option<Thing>>,
    /// the levels of those that an `elim` around takes apart
    subjects: Vec<u32>,
    /// once a goal has been looked up here
    all: Option<Rc<InSight>>,
}

/// The goal is a premise that is not followed: of which instance, and in which ring; whether that is one of level steps, and whether
/// this step has kept what stands in `⦃ ⦄`.
type Barred = Option<(TmId, (u32, [bool; 2]))>;

/// A goal behind its binders and subtypes.
struct Entered {
    cx: Cx,
    whole: Val,
    inner: Cx,
    end: Val,
    /// a binder, by its name, or else a subtype with the depth at which it was met
    steps: Vec<Result<Name, (Val, u32)>>,
    own: Vec<Val>,
}

/// Of a goal that has been entered.
#[derive(Clone, Copy)]
struct Around {
    /// in [`State::spoken`]
    speaks: usize,
    /// where it stands, before its binders
    cx: Cx,
    whole: Val,
    in_a_subtype: bool,
    /// of the premise that it is
    shape: Option<u32>,
    /// what the other candidates give, behind the binders and for the whole, once they have been tried
    fill: Option<Option<[Val; 2]>>,
}

/// A candidate that is being tried.
struct Try {
    cx: Cx,
    around: Around,
    which: Candidate,
    prefix: Prefix,
    goal: Val,
    follows: Option<Barred>,
    /// the places of its premises so far
    places: Vec<usize>,
    /// begun before the first blank is made
    trial: Option<(Trial, Mark)>,
    /// those that have blanks, with their types
    premises: Vec<(BlankId, Val, usize)>,
    /// the places before its end that the goal is to tell
    sought: BitSet,
}

#[derive(Clone)]
enum Answer {
    Fits(Val),
    /// nothing fits; a candidate would, but for this premise, and whether that speaks of other terms than its goal
    Apart(Option<(Shown, bool)>),
    Undecided(NotFilled),
    /// of a candidate: it asks what the others give
    Later,
}

impl El<'_, '_> {
    /// The entry of this level is a candidate from here on.
    pub fn a_candidate(&mut self, cx: Cx, level: u32) -> Cx {
        let outer = self.ambient(cx).instances;
        let above = (self.above_candidates(outer)).max((level & !TAKEN_APART) + 1);
        let mark = (level | self.so_far(outer)) & TAKEN_APART;
        self.looked.vars.push((outer, level, above | mark));
        let at = self.looked.vars.len() as u32;
        self.with_ambient(cx, |it| it.instances = at)
    }

    fn above_candidates(&self, innermost: u32) -> u32 {
        self.so_far(innermost) & !TAKEN_APART
    }

    fn so_far(&self, innermost: u32) -> u32 {
        (innermost.checked_sub(1)).map_or(0, |k| self.looked.vars[k as usize].2)
    }

    fn sight(&mut self, cx: Cx) -> u32 {
        let here = self.ambient(cx);
        let local = unread::helpers(self.tree, here.header).next().is_some();
        let upto = match local {
            true => cx.depth(),
            false => (self.above_candidates(here.instances)).max(self.tree[self.tree.root()].slots),
        };
        let helpers = (here.members, here.leaf * u32::from(here.second));
        let (values, names) = (self.m.cut(cx.k.env.list, upto), (here.header, helpers));
        let (key, all) = (
            (values, cx.k.env.lv, here.instances, names),
            &mut self.looked.sights,
        );
        if PLAIN {
            self.looked.sight_of.clear();
        }
        let given = self.m.cut(values, self.tree[self.tree.root()].slots);
        let numbers = &mut self.looked.names;
        *self.looked.sight_of.entry(key).or_insert_with(|| {
            let mut number = |names, given| {
                let next = numbers.len() as u32;
                *numbers.entry((names, cx.k.held(), given)).or_insert(next)
            };
            let names = number((here.header, if local { helpers } else { (0, 0) }), given);
            all.push(Sight {
                names: [names, names, number((u32::MAX, (0, 0)), Val::NONE)],
                ..Sight::default()
            });
            all.len() as u32 - 1
        })
    }

    /// The candidates in scope, in the order in which they are taken, with their keys. Those of another class or head than `head` are left out (0: none; 1: all that have a class).
    fn in_sight(&mut self, cx: Cx, head: u64, at: Place) -> Vec<(Candidate, Option<u32>)> {
        let (all, class) = (self.all_in_sight(cx, at), self.class_of(head));
        let of = |class| all.1.get(&class).map_or(&[][..], |it| &it[..]);
        let mut near = match head {
            0 => Vec::from_iter(0..all.0.len()),
            1 => of(None).to_vec(),
            _ => {
                let by_head = all.2.get_or_init(|| {
                    let mut by_head = Map::<_, Vec<_>>::default();
                    for &k in of(None) {
                        let keys = all.0[k].1.get().copied().flatten().flatten();
                        let head = keys.map_or(0, |it| self.head_of_row(it));
                        by_head.entry(head).or_default().push(k);
                    }
                    by_head
                });
                let with = |head| by_head.get(&head).map_or(&[][..], |it| &it[..]);
                [with(0), with(head), class.map_or(&[], |_| of(class))].concat()
            }
        };
        near.sort();
        let each = |k: usize| {
            let (it, keys) = &all.0[k];
            Some((
                *it,
                (*keys.get_or_init(|| self.keys_of_name(cx, it.err()?)))?,
            ))
        };
        near.into_iter().filter_map(each).collect()
    }

    /// None: it is no candidate here.
    fn keys_of_name(&mut self, cx: Cx, name: TmId) -> Option<Option<u32>> {
        match self.tree[name] {
            Text::Global(g, passes) if self.wants_its_block(cx, g, passes) => None,
            Text::Global(g, _) | Text::FromOutside(g) => Some(self.keys_of_item(g, cx.k.held())),
            _ => Some(None),
        }
    }

    fn all_in_sight(&mut self, cx: Cx, at: Place) -> Rc<InSight> {
        let sight = self.looked.sight;
        if let Some(all) = &self.looked.sights[sight as usize].all {
            return all.clone();
        }
        let (mut all, marked, mut read_at) = (Vec::new(), self.marked(cx), None);
        for level in Vec::from_iter(self.candidate_levels(cx)) {
            all.push((
                Ok(level),
                Ok(Some(self.keys_of_type(self.m.type_at(cx.k, level)))),
            ));
        }
        for (&name, &class) in self.tree[marked.names].iter().zip(&self.glanced(cx).0) {
            let keys = match self.tree[name] {
                _ if let Some(class) = class => Err(class),
                Text::Where(d) => match self.helper_in_sight(cx, d, at) {
                    Some(it) => {
                        // (its type may change with the place)
                        if self.places(it.2).flatten().any(|it| it.instance) {
                            let first = self.helper(cx, d).filter(|_| !self.ambient(cx).second);
                            read_at =
                                read_at.max(Some(first.map_or(cx.depth(), |it| it.cx.depth())));
                        }
                        Ok(Some(self.keys_of_type(it.1)))
                    }
                    None => continue,
                },
                _ => match self.keys_of_name(cx, name) {
                    Some(keys) => Ok(keys),
                    None => continue,
                },
            };
            all.push((Err(name), keys));
        }
        for level in Vec::from_iter(self.subjects(cx)) {
            let keys = self.keys_of_type(self.m.type_at(cx.k, level));
            all.push((Ok(level), Ok(Some(keys))));
            self.looked.sights[sight as usize].subjects.push(level);
        }
        if let Some(depth) = read_at {
            let (values, looked) = (self.m.cut(cx.k.env.list, depth), &mut self.looked);
            let names = &mut looked.sights[sight as usize].names;
            names[1] = *(looked.with_helpers.entry((names[0], values))).or_insert(!sight);
        }
        let mut by_class = Map::<_, Vec<_>>::default();
        for (k, it) in all.iter().enumerate() {
            by_class.entry(it.1.err()).or_default().push(k);
        }
        let known = |keys| OnceCell::from(Some(keys));
        let all = (all.into_iter()).map(|(it, keys)| (it, keys.map_or(OnceCell::new(), known)));
        let all = Rc::new((all.collect(), by_class, OnceCell::new()));
        self.looked.sights[sight as usize].all.insert(all).clone()
    }

    /// The number of the marked names in the sight of the look-up under way.
    pub fn names_here(&self) -> u32 {
        self.looked.sights[self.looked.sight as usize].names[1]
    }

    /// The same, or one that serves more places if the name is read alike at all of them.
    pub fn names_for(&mut self, name: TmId) -> u32 {
        let which = match self.tree[name] {
            Text::Where(_) => 1,
            Text::Global(g, it) if it.steps.is_empty() && self.looks.row(g).blocks.is_empty() => 2,
            _ => 0,
        };
        self.looked.sights[self.looked.sight as usize].names[which]
    }

    /// The marked names among them.
    pub fn names_in_sight(&mut self, cx: Cx, head: u64, at: Place) -> Vec<(TmId, Option<u32>)> {
        let all = self.in_sight(cx, head, at);
        all.iter()
            .filter_map(|it| Some((it.0.err()?, it.1)))
            .collect()
    }

    /// With what tells its implicit places.
    pub fn type_of_a_candidate(&mut self, cx: Cx, name: TmId, at: Place) -> Res<(Val, u32)> {
        let prefix = self.candidate(cx, Err(name), at)?;
        Ok((self.type_here(cx, prefix)?, prefix.skeleton))
    }

    /// The first candidate whose type ends in one of its own arguments.
    fn a_blanket(&mut self, cx: Cx, at: Place) -> Res<Option<Thing>> {
        let sight = self.looked.sight;
        if let Some(known) = self.looked.sights[sight as usize].blanket {
            return Ok(known);
        }
        let mut found = None;
        // (it shows no head)
        for (it, keys) in self.in_sight(cx, u64::from(!PLAIN), at) {
            if found.is_none() && (PLAIN || keys.is_none_or(|keys| self.shows_nothing(keys))) {
                let trial = self.begin_trial();
                let ty = (self.candidate(cx, it, at)).and_then(|prefix| self.type_here(cx, prefix));
                let ends = ty.map(|ty| self.ends_in_an_argument(ty));
                let waits = !self.drop_trial(trial).is_nothing();
                found = (ends? || waits)
                    .then(|| it.map_or_else(|name| self.thing_named(name), Thing::Position));
            }
        }
        Ok(*self.looked.sights[sight as usize].blanket.insert(found))
    }

    /// A marked `where` function whose block stands around the text, and which stands above it.
    fn helper_in_sight(&mut self, cx: Cx, d: DeclId, at: Place) -> Option<(Out, Val, u32)> {
        let read = match self.ambient(cx).there {
            0 => cx,
            _ => self.where_it_was_read(cx)?.0,
        };
        self.helper(read, d)?;
        self.where_head(cx, d, at).ok()
    }

    /// A candidate's type, at what a use of its name passes here.
    /// A parameter that it may have read at another type is taken at that type.
    fn type_here(&mut self, cx: Cx, prefix: Prefix) -> Res<Val> {
        let (mut ty, leading) = match prefix.head {
            Head::Term(_, ty) => return Ok(ty),
            Head::Const(_, ty, levels, leading) => {
                let lv = Lenv::new(levels.all, cx.k.held());
                (self.m.closed(lv, ty), leading)
            }
        };
        for k in 0..self.how_many(Some(leading)) {
            let pi = self.m.former(ty);
            let x = match leading {
                Leading::Passed(all) => self.m.part(all, k),
                _ if self.calls.heads.of_no_known_type.get(k) == Some(&true) => {
                    let dom = self.m.pi_dom(pi);
                    self.m.variable(k as u32, dom).1
                }
                _ => self.block_parameter(cx, k, prefix.at)?.0.val,
            };
            ty = self.m.pi_cod(pi, x);
        }
        Ok(ty)
    }

    /// The entry of this level is no candidate from here on. If it was one, those that are taken apart go with it.
    pub fn no_candidate(&mut self, cx: Cx, level: u32) -> Cx {
        let all = Vec::from_iter(self.candidate_levels(cx));
        if !all.contains(&level) {
            return cx;
        }
        self.with_candidates(cx, all.into_iter().filter(|&l| l != level))
    }

    /// From here on the candidate of this level is tried, but not taken.
    pub fn is_taken_apart(&mut self, cx: Cx, level: u32) -> Cx {
        let all = Vec::from_iter(self.with_marks(cx));
        if !all.contains(&level) {
            return cx;
        }
        let marked = |l| if l == level { l | TAKEN_APART } else { l };
        self.with_candidates(cx, all.into_iter().map(marked))
    }

    fn with_candidates(&mut self, cx: Cx, all: impl DoubleEndedIterator<Item = u32>) -> Cx {
        let none = self.with_ambient(cx, |it| it.instances = 0);
        all.rev().fold(none, |cx, l| self.a_candidate(cx, l))
    }

    /// A tactic goes on where a look-up is refused, so what is taken apart does not count for it.
    fn for_a_tactic(&mut self, cx: Cx) -> Cx {
        let listed = self.ambient(cx).instances;
        if self.so_far(listed) < TAKEN_APART {
            return cx;
        }
        if let Some(&known) = self.looked.for_tactics.get(&listed) {
            return self.with_ambient(cx, |it| it.instances = known);
        }
        let all = Vec::from_iter(self.candidate_levels(cx));
        let cx = self.with_candidates(cx, all.into_iter());
        (self.looked.for_tactics).insert(listed, self.ambient(cx).instances);
        cx
    }

    /// The levels of the candidate variables with their marks, the innermost first.
    fn with_marks(&self, cx: Cx) -> impl Iterator<Item = u32> {
        let row = |at: u32| Some(self.looked.vars[at.checked_sub(1)? as usize]);
        let all = std::iter::successors(row(self.ambient(cx).instances), move |it| row(it.0));
        let lives = move |l| l < cx.depth() && self.m.entry_at(cx.k, l) != Entry::Dead;
        all.map(|it| it.1).filter(move |l| lives(l & !TAKEN_APART))
    }

    /// The levels of the candidate variables that may be taken, the innermost first.
    pub fn candidate_levels(&self, cx: Cx) -> impl Iterator<Item = u32> {
        self.with_marks(cx).filter(|&l| l < TAKEN_APART)
    }

    /// The levels of those that an `elim` around takes apart.
    fn subjects(&self, cx: Cx) -> impl Iterator<Item = u32> {
        let some = self.so_far(self.ambient(cx).instances) >= TAKEN_APART;
        let all = some.then(|| self.with_marks(cx)).into_iter().flatten();
        all.filter_map(|l| l.checked_sub(TAKEN_APART))
    }

    /// The marked names in scope, which is a read.
    fn marked(&mut self, cx: Cx) -> InScope {
        let header = self.ambient(cx).header;
        if !self.looked.read.contains(&header) {
            self.looked.read.push(header);
            self.looks.instances_are_read(header.checked_sub(1));
        }
        unread::marked(self.tree, header)
    }

    fn glanced(&mut self, cx: Cx) -> Rc<(Vec<Option<Kernel>>, Vec<TmId>)> {
        let (names, header) = (&self.tree[self.marked(cx).names], self.ambient(cx).header);
        let found = self.looked.glanced.entry(header).or_insert_with(|| {
            let global = |name| match self.tree[name] {
                Text::Global(g, _) => Some(g),
                _ => None,
            };
            let all = Vec::from_iter(names.iter().copied().filter_map(global));
            let (mut all, mut found) = (
                self.looks.at_a_glance(&all).into_iter(),
                (Vec::new(), Vec::new()),
            );
            for &name in names {
                let its = global(name).and_then(|_| all.next());
                let (class, named) = its.unwrap_or((None, true));
                found.0.push(class);
                found.1.extend((!named).then_some(name));
            }
            found.into()
        });
        found.clone()
    }

    /// Those that a look-up may have taken so far.
    pub fn instances_by_name(&mut self, cx: Cx) -> Vec<TmId> {
        match self.looked.read.contains(&self.ambient(cx).header) {
            true => self.tree[self.marked(cx).names].to_vec(),
            false => Vec::new(),
        }
    }

    /// What the look-up waits for, and the level of the candidate that holds it. A hole comes last.
    fn look_up_waits(&mut self, cx: Cx, ty: Val) -> Option<(On, Option<u32>)> {
        if self.nothing_open() {
            return None;
        }
        if self.first_open(ty).is_some() {
            // (a solution may not read all of the place at which it stands)
            let ty = self.read_anew(cx, ty);
            if let Some(on) = self.first_open(ty) {
                return Some((on, None));
            }
        }
        self.candidate_waits(cx)
    }

    /// What holds up each look-up here.
    pub fn an_open_candidate(&mut self, cx: Cx) -> Option<On> {
        let cx = self.for_a_tactic(cx);
        Some(self.candidate_waits(cx)?.0)
    }

    /// What is open in `v`, but for what hangs on a hole: a candidate that only a hole can move is tried as it stands.
    fn open_but_holes(&mut self, cx: Cx, v: Val, ty: Val) -> Option<On> {
        self.first_open(v)?;
        // (a value may not read all of the place at which it stands)
        let (mut bare, mut all) = (cx.k, Vec::new());
        bare.lets = Val::NONE;
        let t = self.m.quote_at(bare, v, ty);
        self.all_open(t, &mut all);
        all.into_iter().find(|&on| !self.hangs_on_a_hole(on))
    }

    fn candidate_waits(&mut self, cx: Cx) -> Option<(On, Option<u32>)> {
        let sight = self.sight(cx) as usize;
        if !self.looked.sights[sight].closed {
            for level in Vec::from_iter(self.with_marks(cx).map(|l| l & !TAKEN_APART)) {
                let ty = self.m.type_at(cx.k, level);
                let mut open = self.open_but_holes(cx, ty, Val::NONE);
                if open.is_none() && self.m.entry_at(cx.k, level) == Entry::Let {
                    let value = self.m.value_at(cx.k, level);
                    open = self.open_but_holes(cx, value, ty);
                }
                if let Some(on) = open {
                    return Some((on, Some(level)));
                }
            }
            for (name, d) in unread::helpers(self.tree, self.ambient(cx).header) {
                if let Some((_, ty, _)) = self.helper_in_sight(cx, d, self.tree.at(name))
                    && let Some(on) = self.first_open(ty)
                {
                    return Some((on, None));
                }
            }
            self.looked.sights[sight].closed = true;
        }
        None
    }

    /// What fills the omitted `⦃name⦄` of `head`, or a blank that waits for it. `said`: what the types say it is.
    pub fn look_up(
        &mut self,
        cx: Cx,
        ty: Val,
        at: Place,
        (head, name): (Thing, Name),
        said: Option<Val>,
    ) -> Res<Out> {
        let binder = Thing::Instance(sym(name));
        if self.ambient(cx).opens_a_name {
            return Err(ImplicitRequired::InstanceOfAnOpenedName { binder, head }.at(at));
        }
        if self.ambient(cx).in_axiom_statement {
            return Err(ImplicitRequired::InstanceSearchInAxiomStatement { binder, head }.at(at));
        }
        self.note_choice_sensitivity(cx, antt_tree::made::ChoiceKind::InstanceLookup, at);
        let by_result = false;
        let origin = BlankOrigin::Implicit {
            head,
            binder,
            by_result,
        };
        if self.look_up_waits(cx, ty).is_none() {
            return self.fill_by_a_look_up(cx, ty, at, (head, binder), said);
        }
        let (b, out) = self.blank(cx, ty, at, origin, Role::Instance);
        if let Some(val) = said {
            let tm = self.quote_at(cx, val, ty);
            self.fill(b, Out { tm, val });
        }
        self.waits_to_look_up(cx, (b, ty), at, (head, binder), Speaks::RefusesLast)?;
        Ok(out)
    }

    /// `said`: what the types say, with which the instance that is found is compared.
    fn fill_by_a_look_up(
        &mut self,
        cx: Cx,
        ty: Val,
        at: Place,
        (head, binder): (Thing, Thing),
        said: Option<Val>,
    ) -> Res<Out> {
        let found = self.filled(cx, ty, at, (head, binder), said);
        if let (Err(no), Some(all)) = (&found, &mut self.looked.not_filled)
            && no.kind() == Refused::ImplicitRequired
        {
            all.push((at, binder));
            return Ok(self.blank(cx, ty, at, BlankOrigin::Written, Role::Free).1);
        }
        let found = found?;
        let (val, late) = (said.unwrap_or(found), Late::Types);
        self.same(
            Site::new(cx, at, late),
            Some(ty),
            [found, val],
            false,
            |el, _| {
                let why = NotFilled::DiffersFromTheTypes {
                    found: el.show_at(cx, found, ty),
                };
                el.not_filled(cx, ty, at, (head, binder), why, said)
            },
        )?;
        let tm = self.quote_at(cx, val, ty);
        self.m.hold_always(Held::Read(cx.k, tm, [val, ty]));
        self.note_a_look_up(cx, tm);
        if self.wording {
            let found = self.show_tm(cx, tm);
            self.told.looked_up.push((found, at, [head, binder]));
        }
        Ok(Out { tm, val })
    }

    fn waits_to_look_up(
        &mut self,
        cx: Cx,
        (b, ty): (BlankId, Val),
        at: Place,
        (head, binder): (Thing, Thing),
        speaks: Speaks,
    ) -> Res {
        self.m.meter.probe();
        let fill =
            move |el: &mut El<'_, '_>, said| el.fill_by_a_look_up(cx, ty, at, (head, binder), said);
        let until = move || Until::Asked(Box::new(move |el| Some(el.look_up_waits(cx, ty)?.0)));
        self.wait_to_fill(cx, b, (until(), speaks), move |el, when| {
            if let (When::Last, Some((on, level))) = (when, el.look_up_waits(cx, ty)) {
                if el.sketch && el.is_left_to_a_hole(on) {
                    let fill = move |el: &mut El<'_, '_>, _| fill(el, el.m.solution(b)).map(Some);
                    return (el.wait_to_fill(cx, b, (until(), Speaks::Never), fill)).map(|()| None);
                }
                // (its call goes on with a new blank, for which the look-up outlives the call)
                if el.is_open(b) && el.ending() != Ending::Text {
                    let (new, out) = el.blank(cx, ty, at, el.origin(b).what, Role::Instance);
                    if el.ending() != Ending::Dropped {
                        let speaks = Speaks::WhenAllHasEnded;
                        el.waits_to_look_up(cx, (new, ty), at, (head, binder), speaks)?;
                    }
                    return Ok(Some(out));
                }
                if el.ending() == Ending::Dropped {
                    return Ok(None);
                }
                let (instance, last) = (level.map(|l| el.named_at(cx, l)), el.cause_of(on));
                let through = match on {
                    On::Blank(b) if last != on => Some(crate::told::blank(b)),
                    _ => None,
                };
                return Err(CannotInfer::TermForTheKernelMentionsSomethingOpen {
                    what: ForTheKernel::InstanceArgument {
                        binder,
                        head,
                        instance,
                    },
                    open: meta(last),
                    through,
                }
                .at(at));
            }
            let (found, open) = (fill(el, el.m.solution(b))?, el.is_open(b));
            if !open || el.first_open(found.val).is_some() {
                return Ok(Some(found));
            }
            // what waited for it has to hold of it
            el.run_woken()?;
            let another = el.wording && el.another_is_spoken_of(b, cx, found.tm, ty);
            el.fill(b, found);
            el.woken_hold()
                .map(|()| None)
                .map_err(|no| match no.kind() {
                    Refused::TypeMismatch if another => {
                        let why = NotFilled::DiffersFromTheTypes {
                            found: el.show_at(cx, found.val, ty),
                        };
                        el.not_filled(cx, ty, at, (head, binder), why, None)
                    }
                    _ => no,
                })
        })
    }

    /// The marked `where` functions in scope that could not be lifted for a hole.
    pub fn marked_with_holes(&mut self, cx: Cx) -> Vec<Tm> {
        let names = unread::helpers(self.tree, self.ambient(cx).header);
        let sketch = self.sketch;
        let each = |(name, d)| {
            let (it, ..) = self.helper_in_sight(cx, d, self.tree.at(name))?;
            Some(self.m.zonk(cx.k, it.tm)).filter(|&t| self.m.terms.hole(t))
        };
        names.filter(|_| sketch).filter_map(each).collect()
    }

    /// For a tactic: what the look-up finds, if it is not refused; `None`: nothing fits. Nothing is solved.
    /// `Err`: what it waits for, or what has stopped it short of an answer.
    pub fn filled_by_a_look_up(&mut self, cx: Cx, ty: Val) -> Result<Option<Option<Tm>>, Res<On>> {
        let cx = self.for_a_tactic(cx);
        if let Some((on, _)) = self.look_up_waits(cx, ty) {
            return Err(Ok(on));
        }
        Ok(match self.looked_up(cx, ty, Place::default()) {
            Ok(Answer::Fits(fit)) if self.barred_in(cx, (fit, ty), false).is_none() => {
                let tm = self.quote_at(cx, fit, ty);
                self.m.hold_always(Held::Read(cx.k, tm, [fit, ty]));
                self.note_a_look_up(cx, tm);
                Some(Some(tm))
            }
            Ok(Answer::Apart(_)) => None,
            Err(no) if !crate::drive::blames_the_text(&no) => return Err(Err(no)),
            _ => Some(None),
        })
    }

    /// None: there are no instances, or a type of theirs is open.
    pub fn found_again(&mut self, cx: Cx, goal: Val) -> Option<FoundAgain> {
        const CALLS_TRIED: u32 = 32;
        let (levels, names) = (
            Vec::from_iter(self.candidate_levels(cx)),
            self.marked(cx).names,
        );
        let first = levels.first().map(|&l| self.m.type_at(cx.k, l));
        if first.is_none() && names.is_empty()
            || first.is_some_and(|ty| self.look_up_waits(cx, ty).is_some())
        {
            return None;
        }
        let (mut it, mut todo) = (FoundAgain::default(), std::collections::VecDeque::new());
        for l in levels {
            let mut ty = self.m.type_at(cx.k, l);
            while let (open, View::Sub(base, ..)) = (ty, self.m.view(ty)) {
                ty = if open == base {
                    break;
                } else {
                    self.m.open(base)
                };
            }
            if let Ok(Answer::Fits(_)) = self.looked_up(cx, ty, Place::default()) {
                it.levels.push(l);
                todo.push_back(((Vec::new(), Ok(l)), ty));
            }
        }
        let (mut parents, shown) = (Vec::new(), self.quote(cx, goal));
        for &name in &self.tree[names] {
            let Text::Global(g, passes) = self.tree[name] else {
                continue;
            };
            let row = self.looks.row(g);
            let (Kernel::Def(wire) | Kernel::Sealed(wire)) = row.kernel else {
                continue;
            };
            let shared = row.shared_with(&self.looks.around().blocks);
            if !passes.steps.is_empty() || shared.is_some_and(|it| it != (0, 0)) {
                continue;
            }
            let d = self.m.def_id(wire);
            let (ty, places) = (self.m.type_text(d), &row.telescope);
            let brackets = places.iter().map_while(|it| Some(it.as_ref()?.instance));
            let brackets = Vec::from_iter(brackets);
            if brackets.is_empty() && row.level_names.is_empty() {
                let mut stands = false;
                self.m.rewrite(shown, &mut |m, t, _| {
                    stands |= m.terms.def(t).is_some_and(|it| it.0 == d);
                    None
                });
                let ty = self.m.closed(cx.k.env.lv, ty);
                todo.extend(stands.then_some(((Vec::new(), Err(wire)), ty)));
            } else if brackets.iter().filter(|it| **it).count() == 1 {
                parents.push((wire, ty, brackets, row.level_names.len()));
            }
        }
        let mut left = CALLS_TRIED;
        while let Some(((calls, root), premise)) = todo.pop_front() {
            for (wire, ty, brackets, levels) in &parents {
                let result = (!calls.contains(wire))
                    .then(|| self.over_its_premise(cx, (*ty, brackets, *levels), premise));
                let Some(goal) = result.flatten() else {
                    continue;
                };
                let Some(less) = left.checked_sub(1) else {
                    return Some(it);
                };
                left = less;
                if let Ok(Answer::Fits(fit)) = self.looked_up(cx, goal, Place::default())
                    && self.barred_in(cx, (fit, goal), true).is_none()
                {
                    let call = ([&[*wire], &calls[..]].concat(), root);
                    it.calls.push(call.clone());
                    todo.push_back((call, goal));
                }
            }
        }
        Some(it)
    }

    /// The result type, if it and the one premise are declared types at variables, all of which `premise` tells.
    fn over_its_premise(
        &mut self,
        cx: Cx,
        (mut ty, brackets, levels): (Tm, &[bool], usize),
        premise: Val,
    ) -> Option<Val> {
        let terms = self.m.terms;
        let at_variables = |t: Tm| {
            let (f, args) = terms.app(t).unwrap_or((t, &[]));
            let all = args
                .iter()
                .map(|&x| terms.var(x))
                .collect::<Option<Vec<_>>>();
            matches!(terms.node(f), Node::Data(..) | Node::Record(..)).then_some((f, all?))
        };
        let premise = self.m.former(premise);
        let (mut values, mut found) = (vec![Val::NONE; brackets.len()], vec![None; levels]);
        for (k, &is_it) in brackets.iter().enumerate() {
            let Node::Pi(dom, cod) = terms.node(ty) else {
                return None;
            };
            ty = cod;
            if !is_it {
                continue;
            }
            let (f, variables) = at_variables(dom)?;
            let (own, lv, args) = match (terms.node(f), self.m.view(premise)) {
                (Node::Data(d, s, own), View::Data(e, t, lv, args)) if (d, s) == (e, t) => {
                    (own, lv, args)
                }
                (Node::Record(r, own), View::Record(s, lv, args)) if r == s => (own, lv, args),
                _ => return None,
            };
            for (x, v) in variables.into_iter().zip(args.iter()) {
                let before = std::mem::replace(&mut values[k - 1 - x as usize], v);
                (before == Val::NONE || self.written_alike(cx, before, v)).then_some(())?;
            }
            for (&own, &l) in terms.levels(own).iter().zip(terms.levels(lv.levels())) {
                let (p, 0) = terms.atom(own)? else {
                    return None;
                };
                found[p as usize] = Some(l);
            }
            values[k] = Val::DEAD;
        }
        let named = at_variables(ty)?.1;
        let told = |x: &u32| values[brackets.len() - 1 - *x as usize] != Val::DEAD;
        (!values.contains(&Val::NONE) && named.iter().all(told)).then_some(())?;
        let levels = found.into_iter().collect::<Option<Vec<_>>>()?;
        let lv = Lenv::new(self.m.levels(&levels), cx.k.held());
        Some(self.m.eval_with(Scope::empty(lv), &values, ty))
    }

    fn filled(
        &mut self,
        cx: Cx,
        ty: Val,
        at: Place,
        of: (Thing, Thing),
        said: Option<Val>,
    ) -> Res<Val> {
        let why = match self.looked_up(cx, ty, at)? {
            Answer::Fits(fit) => match self.barred_in(cx, (fit, ty), true) {
                None => return Ok(fit),
                Some(why) => why,
            },
            Answer::Apart(premise) => {
                if let Some(&name) = self.tree[self.marked(cx).not_admitted].first() {
                    let item = self.thing_named(name);
                    return Err(DependsOnUnadmitted::NotAdmitted { item }.at(at));
                }
                let premise = premise.map(|it| it.0);
                NotFilled::NoneFits { premise }
            }
            Answer::Undecided(why) => why,
            Answer::Later => unreachable!("no goal's answer"),
        };
        Err(self.not_filled(cx, ty, at, of, why, said))
    }

    #[cold]
    fn not_filled(
        &mut self,
        cx: Cx,
        ty: Val,
        at: Place,
        (head, binder): (Thing, Thing),
        mut why: NotFilled,
        said: Option<Val>,
    ) -> Finding {
        use NotFilled::*;
        if let PremiseNotFollowed { premise, ring, .. } = &mut why
            && let Some(&(cx, Some(bar), premise)) = self.looked.barred.get(premise)
        {
            let names = match bar {
                (_, (ring, [true, _])) => self.names_in_the_ring(cx, ring, at),
                (of, _) => self.names_on_the_way(cx, premise, of, at),
            };
            ring.extend(names.into_iter().map(|it| self.thing_named(it)));
        }
        if let ArgumentLeftOpen { instance, .. }
        | EndsInAnArgument { instance, .. }
        | GoalNamesAnother { instance, .. }
        | IsTakenApart { instance, .. }
        | PremiseNotFollowed { instance, .. } = &mut why
            && let Thing::Position(level) = *instance
        {
            *instance = self.named_at(cx, level);
        }
        ImplicitRequired::InstanceIsNotFilled {
            binder,
            head,
            wanted: self.show(cx, ty),
            why: Box::new(why),
            forced_to: said.map(|v| self.show_at(cx, v, ty)),
        }
        .at(at)
    }

    /// The variable of this level, as a finding names it.
    pub fn named_at(&self, cx: Cx, level: u32) -> Thing {
        let found = self
            .names_of(cx)
            .find(|it| matches!(it.1, Named::Level(l) if l == level));
        found.map_or(Thing::None, |it| {
            it.0.map_or(Thing::Bare(sym(it.2)), Thing::Var)
        })
    }

    fn thing_named(&self, name: TmId) -> Thing {
        match self.tree[name] {
            Text::Global(g, _) | Text::FromOutside(g) => Thing::Item(g),
            Text::Where(d) | Text::Sibling(d) => Thing::Decl(d),
            _ => Thing::Written(self.tree.at(name)),
        }
    }

    /// Other modules read what is written here.
    fn is_seen_outside(&self, cx: Cx) -> bool {
        let (here, root) = (self.ambient(cx), self.tree[self.tree.root()]);
        let body = matches!(root.kind, DeclKind::Function { .. } | DeclKind::Mutual(_))
            && (here.in_where || !here.declared_type);
        here.listing
            || self.tree.instances.is_some_and(|it| it.public)
                && (!body || !root.sealing.opaque || root.sealing.unfoldable)
    }

    fn looked_up(&mut self, cx: Cx, ty: Val, at: Place) -> Res<Answer> {
        // (nobody knows what a set that was refused would bring)
        for &name in &self.tree[self.marked(cx).not_admitted] {
            if let Text::Global(g, _) = self.tree[name]
                && matches!(self.looks.row(g).kind, antt_tree::rows::Kind::Set)
            {
                let item = self.thing_named(name);
                return Err(DependsOnUnadmitted::NotAdmitted { item }.at(at));
            }
        }
        let inside = self.looked.under_way.replace(true);
        assert!(!inside, "a look-up begins inside another");
        let _until_it_ends = UnderWay(self.looked.under_way.clone());
        self.looked.spoken.clear();
        self.m.binds_anew();
        if self.calls.heads.left_open {
            let all = 0..self.tree[self.tree.root()].slots.min(cx.depth());
            let mut open = Vec::new();
            all.for_each(|l| self.open_in_value(self.m.type_at(cx.k, l), &mut open));
            // (a name is undecided until they are known)
            if std::mem::replace(&mut self.looked.open, open) != self.looked.open {
                self.looked.sight_of.clear();
                self.ends = Default::default();
            }
        }
        (self.looked.sight, self.looked.depth) = (self.sight(cx), cx.depth());
        let ty = self.read_anew(cx, ty);
        if let Some(one) = self.m.only_element(cx.depth(), ty) {
            return Ok(Answer::Fits(self.eval(cx, one)));
        }
        // (a goal is met again as the same node, also much later)
        self.m.forgets_late = true;
        let goal = self.enter(cx, ty);
        let found = self.answer(goal, (None, None), (None, Vec::new()), at);
        self.m.forgets_late = false;
        found
    }

    /// With what has been solved put in, so that equal goals are one value.
    pub fn read_anew(&mut self, cx: Cx, ty: Val) -> Val {
        if !ty.meta() {
            return self.m.open(ty);
        }
        let t = self.quote(cx, ty);
        self.eval(cx, t)
    }

    fn answer(
        &mut self,
        goal: Entered,
        led: (Option<u32>, Barred),
        (speaks, found): (Option<Statement>, Vec<Val>),
        at: Place,
    ) -> Res<Answer> {
        self.m.deeper();
        let (whole, sight, ring) = (goal.whole, self.looked.sight, led.1.map(|it| it.1));
        // (what fits where each name was tried fits where fewer are)
        let of_all = (self
            .looked
            .answers
            .get(&(whole, sight, None, ring, found.clone())))
        .filter(|it| matches!(it, Answer::Fits(_)));
        let question = (whole, sight, led.0, ring, found);
        if let Some(known) = of_all.or(self.looked.answers.get(&question)) {
            return Ok(known.clone());
        }
        self.looked.spoken.push(speaks.map(Rc::new));
        let found = self.entered_goal(goal, led, at);
        self.looked.spoken.pop();
        self.looked.answers.insert(question, found.clone()?);
        found
    }

    fn enter(&mut self, cx: Cx, whole: Val) -> Entered {
        let (mut inner, mut end) = (cx, self.m.former(whole));
        let (mut steps, mut own) = (Vec::new(), Vec::new());
        loop {
            let next = match self.m.view(end) {
                View::Pi(dom, _) if self.is_a_term(dom) => {
                    let (dom, x) = (self.m.pi_dom(end), self.m.terms.binder(self.m.text_in(end)));
                    steps.push(Ok(x));
                    // (so a goal behind it is met again as the same node)
                    let bound = self.bind_again(inner, Called::Hint(x), dom);
                    inner = bound.0;
                    own.push(bound.1);
                    self.m.pi_cod(end, bound.1)
                }
                View::Sub(base, ..) => {
                    steps.push(Err((end, inner.depth())));
                    base
                }
                _ => break,
            };
            end = self.m.former(next);
        }
        Entered {
            cx,
            whole,
            inner,
            end,
            steps,
            own,
        }
    }

    fn entered_goal(
        &mut self,
        goal: Entered,
        (shape, follows): (Option<u32>, Barred),
        at: Place,
    ) -> Res<Answer> {
        let (cx, whole, inner, end, steps) =
            (goal.cx, goal.whole, goal.inner, goal.end, goal.steps);
        let speaks = self.looked.spoken.len() - 1;
        if steps.iter().any(Result::is_ok)
            && let Some(instance) = self.a_blanket(cx, at)?
        {
            let goal = self.show(cx, whole);
            return Ok(Answer::Undecided(NotFilled::EndsInAnArgument {
                goal,
                instance,
            }));
        }
        if !steps.is_empty()
            && let Some(one) = self.m.only_element(inner.depth(), end)
        {
            let one = self.eval(inner, one);
            return Ok(Answer::Fits(self.wrapped(cx, inner, &steps, one)));
        }
        if let View::Pi(..) = self.m.view(end) {
            let goal = self.show(cx, whole);
            return Ok(Answer::Undecided(NotFilled::BindsADimension { goal }));
        }
        let seen = self.see(inner.depth(), end, true);
        let (mut first, mut lacks) = (None::<Val>, None::<(_, bool)>);
        let head = if PLAIN { 0 } else { self.head_seen(seen) };
        let all = self.in_sight(cx, head, at);
        let near = |&(it, keys): &(_, Option<u32>)| {
            (PLAIN || !keys.is_some_and(|k| self.apart(k, seen))).then_some(it)
        };
        let mut all = VecDeque::from_iter(all.iter().filter_map(near).map(|it| (it, false)));
        while let Some((candidate, again)) = all.pop_front() {
            let both = |it| [it, self.wrapped(cx, inner, &steps, it)];
            let fill = again.then(|| first.map(both));
            let around = Around {
                speaks,
                cx,
                whole,
                in_a_subtype: steps.iter().any(Result::is_err),
                shape,
                fill,
            };
            let mut found = self.tried((inner, around), candidate, end, Some(follows), at)?;
            if let Answer::Fits(fit) = found {
                match self.meets_faces(inner, &steps, end, fit) {
                    Asked::Yes => {}
                    Asked::No => found = Answer::Apart(None),
                    Asked::Waits(_) => {
                        let goal = self.show(cx, whole);
                        let instance =
                            candidate.map_or_else(|it| self.thing_named(it), Thing::Position);
                        found = Answer::Undecided(NotFilled::ArgumentLeftOpen { goal, instance });
                    }
                }
            }
            match (found, first) {
                (Answer::Later, _) => all.push_back((candidate, true)),
                (Answer::Apart(premise), _) => {
                    if lacks.is_none_or(|(_, other)| !other && premise.is_some_and(|it| it.1)) {
                        lacks = premise;
                    }
                }
                (Answer::Fits(fit), _)
                    if let Ok(level) = candidate
                        && (self.looked.sights[self.looked.sight as usize].subjects)
                            .contains(&level) =>
                {
                    if !first.is_some_and(|one| self.convert(inner, Some(end), one, fit)) {
                        let (goal, instance) = (self.show(cx, whole), Thing::Position(level));
                        let why = NotFilled::IsTakenApart { goal, instance };
                        return Ok(Answer::Undecided(why));
                    }
                }
                (Answer::Fits(fit), None) => first = Some(fit),
                (Answer::Fits(fit), Some(one)) => {
                    if !self.convert(inner, Some(end), one, fit) {
                        let [first, second] = [one, fit].map(|it| self.show_at(inner, it, end));
                        let goal = self.show(cx, whole);
                        return Ok(Answer::Undecided(NotFilled::TwoFit {
                            goal,
                            first,
                            second,
                        }));
                    }
                }
                (Answer::Undecided(mut why), Some(fit)) if speaks == 0 && self.wording => {
                    if let NotFilled::PremiseNotFollowed { fits, .. } = &mut why {
                        let fit = self.wrapped(cx, inner, &steps, fit);
                        let free = self.barred_in(cx, (fit, whole), true).is_none();
                        *fits = free.then(|| self.show_at(cx, fit, whole));
                    }
                    return Ok(Answer::Undecided(why));
                }
                (undecided, _) => return Ok(undecided),
            }
        }
        Ok(match first {
            Some(fit) => Answer::Fits(self.wrapped(cx, inner, &steps, fit)),
            None => Answer::Apart(lacks),
        })
    }

    pub fn is_a_term(&self, dom: Tm) -> bool {
        !matches!(
            self.m.node(dom),
            Node::Interval | Node::CofSort | Node::PrfSort(_)
        )
    }

    fn convert(&mut self, cx: Cx, ty: Option<Val>, a: Val, b: Val) -> bool {
        a == b || self.ask(cx, ty, a, b) == Asked::Yes
    }

    /// The fit as an element of the whole goal.
    fn wrapped(&mut self, cx: Cx, inner: Cx, steps: &[Result<Name, (Val, u32)>], fit: Val) -> Val {
        if steps.is_empty() {
            return fit;
        }
        if let Some(val) = self
            .short_of(cx, inner, fit)
            .filter(|_| steps.iter().all(Result::is_ok))
        {
            return val;
        }
        let (mut tm, mut depth) = (self.quote(inner, fit), inner.depth());
        for step in steps.iter().rev() {
            let Ok(x) = *step else {
                tm = self.mk(Node::InS(tm));
                continue;
            };
            depth -= 1;
            let shorter = match self.m.terms.app(tm) {
                Some((f, [rest @ .., last])) if self.m.terms.var(*last) == Some(0) => {
                    let f = self.m.out().app(f, rest);
                    self.m.moved_by(f, [depth + 1, depth, depth], &|_, _| None)
                }
                _ => None,
            };
            tm = shorter.unwrap_or_else(|| self.m.out().lam(x, Binder::Term, tm));
        }
        self.eval(cx, tm)
    }

    /// A call whose last arguments are the variables that `inner` adds, and whose others do not reach them: the call short of those.
    fn short_of(&mut self, cx: Cx, inner: Cx, v: Val) -> Option<Val> {
        let (View::Call(d, lv, args) | View::Rigid(d, lv, args)) = self.m.view(v) else {
            return None;
        };
        let rest = args.to(args
            .len()
            .checked_sub((inner.depth() - cx.depth()) as usize)?);
        let mut last = args.from(rest.len()).iter().zip(cx.depth()..);
        let short = !v.meta()
            && last.all(|(x, l)| matches!(self.m.view(x), View::Var(at) if at == l))
            && (rest.iter()).all(|x| self.m.reach(x, &mut self.looked.reach) <= cx.depth());
        short.then(|| self.m.call_value(d, lv, &rest.to_vec()))
    }

    /// The call with the solutions of the blanks that are its levels and arguments, if that leaves none.
    fn solved_call(&mut self, v: Val) -> Option<Val> {
        let v = self.m.open(v);
        let (View::Call(d, lv, args) | View::Rigid(d, lv, args)) = self.m.view(v) else {
            return None;
        };
        let (levels, args) = (
            self.m.levels_at(v),
            Vec::from_iter(args.iter().map(|x| self.m.peek(x))),
        );
        Some(self.m.call_value(d, Lenv::new(levels, lv.held()), &args)).filter(|it| !it.meta())
    }

    /// What fits the end of the goal is what the faces of the subtypes on the way state.
    fn meets_faces(
        &mut self,
        cx: Cx,
        steps: &[Result<Name, (Val, u32)>],
        end: Val,
        val: Val,
    ) -> Asked {
        let mut waits = None;
        let met = steps.iter().enumerate().all(|(k, step)| {
            let Err((sub, first)) = *step else {
                return true;
            };
            let (phi, u) = (self.m.part(sub, 1), self.m.part(sub, 2));
            self.branches(phi).into_iter().all(|s| {
                let (mut want, mut level) = (self.on(u, s), first);
                for later in &steps[k + 1..] {
                    want = match later {
                        Ok(_) => {
                            let x = self.m.value_at(cx.k, level);
                            let (x, f) = (self.m.subst(x, s), self.m.open(want));
                            level += 1;
                            self.m.app(f, x)
                        }
                        Err(_) => self.m.out_s(want),
                    };
                }
                let (there, ty, got) =
                    (self.face(cx, s), self.m.subst(end, s), self.m.subst(val, s));
                match (got != want).then(|| self.ask(there, Some(ty), got, want)) {
                    // (a face that waits for a hole is owed by what fills the hole)
                    Some(Asked::Waits(On::Blank(b))) if self.role(b) == Role::Hole => true,
                    Some(it @ Asked::Waits(_)) => {
                        waits = Some(it);
                        true
                    }
                    asked => asked != Some(Asked::No),
                }
            })
        });
        if met {
            waits.unwrap_or(Asked::Yes)
        } else {
            Asked::No
        }
    }

    fn candidate(&mut self, cx: Cx, which: Candidate, at: Place) -> Res<Prefix> {
        match which {
            Ok(level) => {
                let (out, ty) = self.at_level(cx, level);
                let ty = self.m.former(ty);
                let (head, skeleton, thing) = (Head::Term(out, ty), 0, Thing::Position(level));
                Ok(Prefix {
                    head,
                    skeleton,
                    thing,
                    at,
                })
            }
            Err(name) => {
                // (the name stands in no text)
                let prefix = self.head(cx, name, &mut { List::EMPTY }, true);
                let prefix = prefix.map_err(|no| no.moved_to(at))?;
                Ok(Prefix { at, ..prefix })
            }
        }
    }

    /// Whether the item was declared in a block with an explicit parameter, outside which this place stands.
    fn wants_its_block(&mut self, cx: Cx, g: Item, passes: Passes) -> bool {
        let row = self.looks.row(g);
        !row.blocks.is_empty() && {
            let all = row.shared_with(&self.looks.around().blocks);
            let shared = (self.terms_given(g, passes))
                .unwrap_or_else(|| self.shared_here(cx, g, all.unwrap_or_default()).1);
            (shared..row.block_params()).any(|k| row.telescope[k as usize].is_none())
        }
    }

    /// A private instance in scope that is shut or (`inside`) unfolds to what is private, if the fit names it and other modules read the text.
    fn barred_in(&mut self, cx: Cx, (fit, ty): (Val, Val), inside: bool) -> Option<NotFilled> {
        self.is_seen_outside(cx).then_some(())?;
        let names = self.glanced(cx);
        let barred = |&name: &TmId| {
            let Text::Global(g, _) = self.tree[name] else {
                return None;
            };
            let row = self.looks.row(g);
            let (d, holds) = match row.kernel {
                Kernel::Sealed(d) => (d, None),
                Kernel::Def(d) if row.axiom => (d, None),
                Kernel::Def(d) if row.private && inside => (d, Some(self.shows_private(cx, d)?)),
                _ => return None,
            };
            let private = row.private || Made::Generated.above(&row.name).is_some();
            let twin = (self.twin_here(name)).map(|it| spine(self.m.terms, it.2).0);
            let twin = twin.and_then(|f| self.m.terms.def(f));
            let called = [d, twin.map_or(d, |it| self.m.outer_id(it.0.0).1)];
            (private && !self.looks.stands_by_its_signature(d)).then_some((called, g, holds))
        };
        let barred = Vec::from_iter(names.1.iter().filter_map(barred));
        (!barred.is_empty()).then_some(())?;
        // (what a `let instance` stands for is written)
        let mut written = Vec::new();
        for level in Vec::from_iter(self.candidate_levels(cx)) {
            let (value, ty) = (self.m.value_at(cx.k, level), self.m.type_at(cx.k, level));
            written.push(self.m.quote_at(cx.k, value, ty));
        }
        let (t, mut found) = (self.m.quote_at(cx.k, fit, ty), None);
        self.m.rewrite(t, &mut |m, t, under| {
            if written.contains(&t) && (under == 0 || m.terms.loose(t) == 0) {
                return Some(t);
            }
            let named = m.terms.def(t).map(|it| m.outer_id(it.0.0).1);
            found = found.or(named.and_then(|d| barred.iter().find(|it| it.0.contains(&d))));
            None
        });
        found.map(|&(_, g, holds)| NotFilled::IsPrivate {
            instance: Thing::Item(g),
            holds: holds.map(Thing::Item),
        })
    }

    /// What the body of a definition that unfolds everywhere names that is private and has no body here.
    fn shows_private(&mut self, cx: Cx, d: u32) -> Option<Item> {
        let (mut work, mut met) = (vec![Kernel::Def(d)], Set::default());
        while let Some(it) = work.pop().filter(|_| !self.ambient(cx).listing) {
            let row = self.looks.row_of(it);
            if !met.insert(it) || row.is_some_and(|g| !self.looks.row(g).private) {
                continue;
            }
            let body = match it {
                Kernel::Def(d) if self.looks.stands_by_its_signature(d) => continue,
                Kernel::Def(d) => {
                    let d = self.m.def_id(d);
                    self.m.body_text(d, cx.k.held())
                }
                _ => None,
            };
            match body {
                Some(body) => {
                    self.m.rewrite(body, &mut |m, t, _| {
                        work.extend(crate::seal::item_named(m, t));
                        None
                    });
                }
                // (the constant of a form has no name to keep private)
                None if row.is_none() => {}
                None => return row,
            }
        }
        None
    }

    /// `follows`: none, if the premises are arguments like any other and only the types are compared.
    fn tried(
        &mut self,
        (cx, around): (Cx, Around),
        which: Candidate,
        goal: Val,
        follows: Option<Barred>,
        at: Place,
    ) -> Res<Answer> {
        self.m.meter.probe();
        let calls = &self.calls;
        let marks = (calls.values.len(), calls.slots.len(), calls.levels.len());
        // what a use of the name passes is read in the trial, so that it decides nothing outside
        let passes = matches!(which.map_err(|name| self.tree[name]),
            Err(Text::Global(_, it)) if !it.steps.is_empty() || self.calls.heads.left_open);
        let (trial, premises) = (
            passes.then(|| (self.begin_trial(), self.mark())),
            Vec::new(),
        );
        let prefix = match self.candidate(cx, which, at) {
            Ok(prefix) => prefix,
            Err(no) => {
                if let Some(it) = trial {
                    self.drop_trial(it.0).does_not_count(Because::ItsNoAlone);
                }
                return Err(no);
            }
        };
        let waits = matches!(trial, Some((_, mark)) if !self.still_waiting(mark).is_empty());
        let mut it = Try {
            cx,
            around,
            which,
            prefix,
            goal,
            follows,
            places: Vec::new(),
            trial,
            premises,
            sought: BitSet::NONE,
        };
        let found = if waits {
            let (goal, instance) = (self.show(cx, goal), prefix.thing);
            let why = NotFilled::ArgumentLeftOpen { goal, instance };
            Ok(Answer::Undecided(why))
        } else {
            self.applied_for(&mut it).and_then(|laid| match laid {
                Ok((c, f, held)) => self.met_by(&mut it, c, f, held),
                Err(found) => Ok(found),
            })
        };
        self.calls.values.truncate(marks.0);
        self.calls.slots.truncate(marks.1);
        self.calls.levels.truncate(marks.2);
        let whole = it.trial.map(|it| self.drop_trial(it.0).is_nothing());
        let (compared, found) = match found {
            Ok(Answer::Fits(_)) if whole == Some(false) => {
                let (goal, instance) = (self.show(cx, goal), prefix.thing);
                let why = NotFilled::ArgumentLeftOpen { goal, instance };
                (true, Ok(Answer::Undecided(why)))
            }
            found => (whole.is_some(), found),
        };
        let (Ok(Answer::Undecided(_)), Some(_)) = (&found, follows) else {
            return found;
        };
        let ty = match prefix.head {
            Head::Term(_, ty) => ty,
            Head::Const(_, ty, ..) => self.m.closed(cx.k.env.lv, ty),
        };
        let apart = self.refutes(cx.depth(), goal, ty)
            || compared
                && self.places(prefix.skeleton).flatten().any(|it| it.instance)
                && matches!(
                    self.tried((cx, around), which, goal, None, at)?,
                    Answer::Apart(_)
                );
        if apart {
            Ok(Answer::Apart(None))
        } else {
            found
        }
    }

    /// The arguments before the candidate's end, what takes them, and whether its end has been matched with the goal.
    fn applied_for(&mut self, it: &mut Try) -> Res<Result<(Call, Val, bool), Answer>> {
        let (cx, mut prefix) = (it.cx, it.prefix);
        loop {
            let (mut c, leading) = match prefix.head {
                Head::Const(_, ty, levels, leading) => {
                    let scope = Scope::empty(Lenv::new(levels.all, cx.k.held()));
                    (self.call(&prefix, ty, levels, scope, None), Some(leading))
                }
                Head::Term(out, ty) => {
                    let ty = self.m.former(ty);
                    if let View::Sub(base, ..) = self.m.view(ty) {
                        let val = self.m.out_s(out.val);
                        prefix.head = Head::Term(Out { val, ..out }, base);
                        continue;
                    }
                    let (text, scope) = match self.m.view(ty) {
                        View::Pi(..) => (self.m.text_in(ty), self.m.scope_of(ty)),
                        _ => {
                            let itself = self.m.out().var(0);
                            (itself, self.m.push_on(Scope::empty(Lenv::NONE), ty))
                        }
                    };
                    (self.call(&prefix, text, LevelArgs::NONE, scope, None), None)
                }
            };
            let silent = self.how_many(leading);
            while let Node::Pi(dom, cod) = self.m.node(c.cod) {
                if c.len >= silent && !self.is_a_term(dom) {
                    let goal = self.show(cx, it.goal);
                    return Ok(Err(Answer::Undecided(NotFilled::BindsADimension { goal })));
                }
                let mut is = At::Stated;
                if c.len >= silent {
                    let place;
                    (place, prefix.skeleton) = self.place(prefix.skeleton);
                    if let Some(place) = place.filter(|p| p.instance && it.follows.is_some()) {
                        it.places.push(c.base + c.len);
                        if !self.is_said(it, it.places.len() - 1) {
                            is = At::Instance(place.name);
                        }
                    }
                }
                let (at, by_name) = (prefix.at, false);
                self.calls.slots.push(Slot {
                    was: None,
                    lacks: None,
                    applied: false,
                    dom,
                    is,
                    at,
                    by_name,
                });
                (c.len, c.cod) = (c.len + 1, cod);
            }
            self.lay_leading(cx, &mut c, leading)?;
            for p in 0..c.len {
                if let Slot {
                    is: At::Have(x, ty),
                    dom,
                    ..
                } = self.slot(&c, p)
                {
                    let dom = self.with_blanks(it, &mut c, p, dom)?;
                    // (it read the block's header otherwise, which does not make it apart)
                    if !self.convert(cx, None, ty, dom) {
                        let (goal, instance) = (self.show(cx, it.goal), it.prefix.thing);
                        let why = NotFilled::ArgumentLeftOpen { goal, instance };
                        return Ok(Err(Answer::Undecided(why)));
                    }
                    self.slot_is(&c, p, At::Found);
                    self.know(&mut c, p, x.val);
                }
            }
            if !it.places.is_empty() && self.is_not_led_to(it) {
                return Ok(Err(Answer::Apart(None)));
            }
            let ends = c.len == 0 && leading.is_none() || self.ends_as_written(cx, c.cod);
            let (len, cod) = (c.len, c.cod);
            it.sought = c.unknown.clone();
            let held = ends && !PLAIN && self.fit(cx, &mut c, len, cod, it.goal);
            if !ends {
                self.all_blanks(it, &mut c)?;
            }
            let f = match prefix.head {
                Head::Term(out, _) => out.val,
                _ if ends => Val::NONE,
                _ => self.constant(cx, &mut c, prefix.head),
            };
            if ends {
                return Ok(Ok((c, f, held)));
            }
            let (val, ty) = (self.at_places(&c, f), self.read(&mut c, len, cod));
            prefix.head = Head::Term(Out { val, tm: Tm(0) }, ty);
        }
    }

    /// The text computes to no function type and no subtype.
    fn ends_as_written(&mut self, cx: Cx, t: Tm) -> bool {
        match self.m.node(self.m.terms.head_of(t)) {
            Node::Data(..) | Node::Record(..) | Node::RecTy(..) | Node::Ext(..) | Node::Type(_) => {
                true
            }
            Node::Def(d, _) => !self.m.unfolds(d, cx.k.held()),
            _ => false,
        }
    }

    fn constant(&mut self, cx: Cx, c: &mut Call, head: Head) -> Val {
        let Head::Const(Const::Def(d), ..) = head else {
            unreachable!("a marked definition")
        };
        let ls = self.instance(c).levels();
        let f = self.m.reference(Node::Def(d, ls));
        self.eval(cx, f)
    }

    fn at_places(&mut self, c: &Call, f: Val) -> Val {
        let f = self.m.open(f);
        (self.m).apps(f, self.calls.values[c.base..][..c.len].iter().copied())
    }

    fn all_blanks(&mut self, it: &mut Try, c: &mut Call) -> Res {
        self.in_a_trial(it);
        for p in 0..c.len {
            if !c.is_known(p) {
                let dom = self.slot(c, p).dom;
                let dom = self.with_blanks(it, c, p, dom)?;
                self.blank_at(it, c, p, dom);
            }
        }
        self.make_all_levels(c);
        Ok(())
    }

    fn in_a_trial(&mut self, it: &mut Try) -> Mark {
        it.trial
            .get_or_insert_with(|| (self.begin_trial(), self.mark()))
            .1
    }

    /// The value of a text under the first `k` places, with blanks for what it lacks.
    fn with_blanks(&mut self, it: &mut Try, c: &mut Call, k: usize, t: Tm) -> Res<Val> {
        if self.lacks(c, k, t) {
            self.in_a_trial(it);
        }
        self.supplied(c, k, t, &mut |el, c, p, dom| {
            el.blank_at(it, c, p, dom);
            Ok(())
        })
    }

    fn blank_at(&mut self, it: &mut Try, c: &mut Call, p: usize, dom: Val) {
        let (slot, cx) = (self.slot(c, p), it.cx);
        let x = match self.m.only_element(cx.depth(), dom) {
            Some(one) => self.eval(cx, one),
            None => {
                let (head, binder, by_result) = (c.head, Thing::None, false);
                let origin = BlankOrigin::Implicit {
                    head,
                    binder,
                    by_result,
                };
                let premise = matches!(slot.is, At::Instance(_));
                let role = if premise { Role::Instance } else { Role::Free };
                let (b, out) = self.blank(cx, dom, slot.at, origin, role);
                it.premises.extend(premise.then_some((b, dom, c.base + p)));
                out.val
            }
        };
        self.slot_is(c, p, At::Found);
        self.know(c, p, x);
    }

    /// The type of this place has one element whatever the goal tells of those before it.
    fn shows_one_element(&mut self, it: &Try, c: &mut Call, p: usize) -> bool {
        let (depth, told) = (
            it.cx.depth(),
            it.sought.and(&c.named).down(c.len - p).turned(p),
        );
        let values = Vec::from_iter(told.iter().map(|q| self.value_at(c, q)));
        for q in told.iter() {
            let dom = self.slot(c, q).dom;
            let dom = self.read(c, q, dom);
            self.calls.values[c.base + q] = self.m.fresh_variable(depth + q as u32, dom).1;
        }
        let dom = self.slot(c, p).dom;
        let dom = self.read(c, p, dom);
        (told.iter().zip(values)).for_each(|(q, v)| self.calls.values[c.base + q] = v);
        self.m.only_element(depth + p as u32, dom).is_some()
    }

    /// What two types that have to be the same make of the candidate. Where that waits, it is not apart.
    fn unless_the_same(&mut self, it: &Try, a: Val, b: Val) -> Option<Answer> {
        match (a != b).then(|| self.ask(it.cx, None, a, b))? {
            Asked::Yes => None,
            Asked::No => Some(Answer::Apart(None)),
            Asked::Waits(_) => {
                let (goal, instance) = (self.show(it.cx, it.goal), it.prefix.thing);
                Some(Answer::Undecided(NotFilled::ArgumentLeftOpen {
                    goal,
                    instance,
                }))
            }
        }
    }

    /// The end meets the goal, and the premises are looked up.
    fn met_by(&mut self, it: &mut Try, mut c: Call, f: Val, held: bool) -> Res<Answer> {
        let (cx, goal, at, instance) = (it.cx, it.goal, it.prefix.at, it.prefix.thing);
        if !held {
            let (len, cod, late) = (c.len, c.cod, Late::Types);
            let ty = self.with_blanks(it, &mut c, len, cod)?;
            let differs = match it.trial {
                None => match self.unless_the_same(it, ty, goal) {
                    Some(found) => return Ok(found),
                    None => false,
                },
                Some((_, mark)) => {
                    let compared = self.compare(Site::new(cx, at, late), None, ty, goal, false);
                    matches!(compared, Ok(Compared::Differs(_)))
                        || refuted(compared.map(drop))?
                        || refuted(self.horizon(mark, Ends::ATry))?
                }
            };
            if differs {
                return Ok(Answer::Apart(None));
            }
        }
        let (mut undecided, mut asked, mut first) = (None, BitSet::NONE, 0);
        loop {
            let open = |el: &Self, c: &Call, p| {
                matches!(el.slot(c, p).is, At::Stated | At::Instance(_) | At::Said(_))
                    && !asked.has(p)
            };
            first = (first..c.len).find(|&p| open(self, &c, p)).unwrap_or(c.len);
            // one that has no blank, or one whose blank's type is known
            let ready = |el: &mut Self, c: &mut Call, p| {
                let dom = el.slot(c, p).dom;
                let dom = (open(el, c, p) && !el.lacks(c, p, dom)).then(|| el.read(c, p, dom))?;
                (el.m.open_in(dom) == Open::Nothing).then_some((Ok(p), dom, c.base + p))
            };
            let next = (first..c.len)
                .find_map(|p| ready(self, &mut c, p))
                .or_else(|| {
                    let k =
                        (it.premises.iter()).position(|p| self.m.open_in(p.1) == Open::Nothing)?;
                    let (b, dom, place) = it.premises.remove(k);
                    Some((Err(b), dom, place))
                });
            let Some((which, dom, place)) = next else {
                break;
            };
            let said = match which {
                Ok(p) => {
                    asked.add(p);
                    if let At::Stated = self.slot(&c, p).is {
                        if let Some(one) = self.m.only_element(cx.depth(), dom)
                            && self.shows_one_element(it, &mut c, p)
                        {
                            let one = self.eval(cx, one);
                            self.know(&mut c, p, one);
                        }
                        continue;
                    }
                    c.is_known(p).then(|| self.value_at(&c, p))
                }
                Err(b) => self.m.solution(b),
            };
            // (whatever else were found would be equal to it)
            if said.is_some() && Conv::new(self.m).is_read(cx.depth(), dom) == Reads::AtMostOne {
                continue;
            }
            let agrees = match self.premise(it, place, dom)? {
                Answer::Fits(fit) => match (said, which) {
                    (Some(said), _) => self.convert(cx, Some(dom), said, fit),
                    (_, Ok(p)) => {
                        self.know(&mut c, p, fit);
                        true
                    }
                    (_, Err(b)) => {
                        let mark = self.in_a_trial(it);
                        self.m.solve(b, fit, None);
                        !refuted(self.horizon(mark, Ends::ATry))?
                    }
                },
                Answer::Apart(_) if said.is_some() => false,
                found @ (Answer::Apart(_) | Answer::Later) => return Ok(found),
                found => {
                    undecided = undecided.or(Some(found));
                    true
                }
            };
            if !agrees && undecided.is_none() {
                let premise = self.show(cx, dom);
                undecided = Some(Answer::Undecided(NotFilled::GoalNamesAnother {
                    instance,
                    premise,
                }));
            }
        }
        if let Some(found) = undecided {
            return Ok(found);
        }
        let mut val = Val::NONE;
        if c.unknown.is_empty() && c.open.is_empty() {
            let f = f
                .some()
                .unwrap_or_else(|| self.constant(cx, &mut c, it.prefix.head));
            val = self.at_places(&c, f);
        }
        let open = |el: &mut Self, mark: Mark| {
            let now = el.mark();
            let left = |b| el.is_open(b) && matches!(el.role(b), Role::Free | Role::Instance);
            (mark.blanks..now.blanks).map(BlankId).any(left)
                || (mark.levels..now.levels).any(|k| el.m.level_is_open(FIRST_BLANK + k))
                || !el.still_waiting(mark).is_empty()
        };
        if val == Val::NONE || matches!(it.trial, Some((_, mark)) if open(self, mark)) {
            let goal = self.show(cx, goal);
            return Ok(Answer::Undecided(NotFilled::ArgumentLeftOpen {
                goal,
                instance,
            }));
        }
        if val.meta() {
            val = self.solved_call(val).unwrap_or_else(|| {
                let tm = self.quote_at(cx, val, goal);
                self.eval(cx, tm)
            });
        }
        Ok(Answer::Fits(self.with_helpers_written_out(cx, val)))
    }

    /// The goal is a premise whose text shows another head than its end. The match may wait, and not come so far.
    fn is_not_led_to(&mut self, it: &Try) -> bool {
        let (cx, at) = (it.around.cx, it.prefix.at);
        (it.which.err().zip(it.around.shape)).is_some_and(|(name, shape)| {
            !self.premises_of(cx, name, at).is_empty() && !self.is_filled_by(cx, shape, name, at)
        })
    }

    /// Of its premise with this number.
    fn is_said(&mut self, it: &Try, k: usize) -> bool {
        it.which.is_err_and(|name| {
            let all = self.premises_of(it.around.cx, name, it.prefix.at);
            (all.get(k)).is_some_and(|its| self.the_end_says((it.around.cx, its, it.prefix.at)))
        })
    }

    /// The candidate's premise at this place.
    fn premise(&mut self, it: &Try, place: usize, ty: Val) -> Res<Answer> {
        let (cx, outer, at) = (it.cx, it.around.cx, it.prefix.at);
        let ty = self.read_anew(cx, ty);
        if let Some(one) = self.m.only_element(cx.depth(), ty) {
            return Ok(Answer::Fits(self.eval(cx, one)));
        }
        let k = it.places.iter().position(|&it| it == place);
        // one that names none of the goal's binders is looked up outside them, so that the context does not grow
        let outside = !ty.meta() && self.m.reach(ty, &mut self.looked.reach) <= outer.depth();
        let mut asked = self.enter(if outside { outer } else { cx }, ty);
        let levels = self.looked.depth;
        let goal = self.looked.spoken[it.around.speaks].clone();
        let goal =
            goal.unwrap_or_else(|| self.statement_behind(Vec::new(), it.goal, levels).into());
        self.looked.spoken[it.around.speaks] = Some(goal.clone());
        let its = self.statement_behind(std::mem::take(&mut asked.own), asked.end, levels);
        let (both, premise) = ([&*goal, &its], it.which.err().zip(k));
        let premise = premise.filter(|&(name, k)| k < self.premises_of(outer, name, at).len());
        let premise = premise.map(|(name, k)| (name, k as u32));
        let ring = |el: &mut Self, level| el.ring_of(outer, premise?, level, at);
        let others = [&goal.others(), &its.others()];
        let bar = (it.follows.flatten()).filter(|&(_, (it, how))| ring(self, how[0]) == Some(it));
        let mut found = match bar {
            Some((_, (_, [false, _]))) => (Leads::Level, Vec::new(), Vec::new()),
            _ => self.leads(levels, both, bar.is_some()),
        };
        let mut ties = None;
        // (after a level step one that goes down may follow, by what is handed down)
        let barred = bar.filter(|&(_, (_, [level, kept]))| match found.0 {
            Leads::Level if level && kept => {
                ties.insert(self.leads(levels, others, true)).0 != Leads::Down
            }
            leads => !level || leads != Leads::Down,
        });
        if barred.is_some() {
            found.0 = Leads::Level;
        }
        if found.0 == Leads::Aside && ring(self, false).is_some() {
            found = self.leads(levels, both, true);
        }
        let leads = found.0;
        let goals = [it.goal, it.around.whole].into_iter();
        let itself = (goals.take(2 * usize::from(leads == Leads::Level)))
            .position(|goal| self.convert(cx, None, ty, goal));
        if let (Some(k), false) = (itself, it.around.in_a_subtype) {
            return Ok(match it.around.fill {
                None => Answer::Later,
                Some(None) => Answer::Apart(Some((self.show(cx, ty), false))),
                Some(Some(it)) => Answer::Fits(it[k]),
            });
        }
        let (Some(premise), None, None) = (premise, barred, itself) else {
            let how = barred.filter(|_| self.wording).zip(premise);
            let (instance, premise) = (it.prefix.thing, self.show(cx, ty));
            (self.looked.barred).extend(how.map(|(bar, it)| (premise, (outer, Some(bar), it))));
            let of = barred.map_or(instance, |it| self.thing_named(it.0));
            let why = NotFilled::PremiseNotFollowed {
                instance,
                premise,
                of,
                ring: Vec::new(),
                fits: None,
            };
            return Ok(Answer::Undecided(why));
        };
        let level = leads == Leads::Level && self.may_be_level(outer, premise, at);
        let follows = (leads != Leads::Down).then(|| ring(self, level)).flatten();
        let others = (level && follows.is_some())
            .then(|| ties.unwrap_or_else(|| self.leads(levels, others, true)));
        let follows = follows.filter(|_| {
            !level
                || !(1..goal.paths).contains(&its.paths)
                    && !matches!(others, Some((Leads::Down, ..)))
        });
        let kept = matches!(others, Some((Leads::Level, ..)));
        let follows = follows.map(|it| (premise.0, (it, [level, kept])));
        let mut elsewhere = Vec::new();
        for (its, found) in [(&its, Some(&found)), (&its.others(), others.as_ref())] {
            if let Some(found @ (Leads::Down | Leads::Level, ..)) = found {
                elsewhere.extend(self.found_elsewhere(its, found));
            }
            elsewhere.extend((!elsewhere.is_empty()).then_some(Val::NONE));
        }
        // (the way down is measured in a ring alone)
        let off = !elsewhere.is_empty() && ring(self, false).is_none();
        elsewhere.retain(|_| !off);
        let found = [Some(found), others].map(|it| it.filter(|_| !off));
        let (cx, its) = (asked.cx, its.found_as(found));
        let all = self.premises_of(outer, premise.0, at);
        let shape = self.shape_of_premise((outer, &all[premise.1 as usize], at));
        Ok(
            match self.answer(asked, (Some(shape), follows), (Some(its), elsewhere), at)? {
                // (of a ladder of classes over the same terms the first step is told)
                Answer::Apart(None | Some((_, false))) => {
                    Answer::Apart(Some((self.show(cx, ty), leads != Leads::Level)))
                }
                found => found,
            },
        )
    }
}

/// A comparison of the try has failed.
fn refuted(done: Res) -> Res<bool> {
    match done {
        Err(no) if matches!(no.kind(), Refused::TypeMismatch | Refused::BoundaryMismatch) => {
            Ok(true)
        }
        done => done.map(|()| false),
    }
}
