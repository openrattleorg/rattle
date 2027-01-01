// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A clause's left side, from its text and the declared type alone (s6 §6.8, 1).

use super::K;
use super::abbrev::{Shape, Spelled};
use super::witness::{Barred, Walk};
use crate::{Called, Cx, El};
use antt_matches::sem::Covers;
use antt_matches::text::PatStep;
use antt_tree::rows::Kernel;
use antt_tree::syntax::{ArgPat, BinderKind, DeclId, DeclKind, List, Pat, PatHead, PatId, Var};
use antt_values::cube::{FIELDS, INDICES};
use antt_values::hash::Map;
use antt_values::{ConId, Kind, Lenv, Name, Puts, Scope, Tag, Val, View};
use std::cell::OnceCell;
use std::rc::Rc;

/// What stands at a place of the left side.
#[derive(Clone, Copy)]
pub enum Wanted {
    Pat(PatId),
    /// a part of what a `pattern abbrev` stands for, by its number in `Numbered`
    Spelled(PatId, u32),
    /// such a part of the definition whose mark is held, at blanks for its arguments
    Marked(u32),
    Name(Var),
    Nothing,
}

/// The outermost form of what is wanted.
enum Form {
    /// a name or a blank, and the name of its hypothesis
    Whole(Option<Var>, Option<Var>),
    /// each constructor that it may be
    Con(Vec<ConId>),
    /// the labels, or none of a tuple, and the parts
    Record(Vec<(Option<Name>, Wanted)>),
}

pub fn size(shape: &Shape) -> u32 {
    let (mut todo, mut n) = (vec![shape], 0);
    while let Some(it) = todo.pop() {
        n += 1;
        match it {
            Shape::Con(_, parts) => todo.extend(parts.iter().map(|it| &it.1)),
            Shape::Tuple(parts) => todo.extend(parts),
            Shape::Arg(..) => {}
        }
    }
    n
}

/// A node of a shape: a constructor, a tuple, or an argument and whether it has stood before.
#[derive(Clone, Copy)]
enum Node {
    Con(ConId),
    Tuple,
    Arg(usize, bool),
}

/// The nodes of a shape, each with its parts: their places among the fields, and their numbers here.
#[derive(Default)]
pub struct Numbered(OnceCell<Vec<(Node, Vec<(usize, u32)>)>>);

fn parts_of(whole: &Spelled, at: u32) -> (Node, &[(usize, u32)]) {
    let all = whole.numbered.0.get_or_init(|| {
        let (mut todo, mut all) = (vec![&whole.shape], Vec::new());
        while let Some(&it) = todo.get(all.len()) {
            let (node, kids) = match it {
                Shape::Con(c, parts) => (
                    Node::Con(*c),
                    Vec::from_iter(parts.iter().map(|it| (it.0, &it.1))),
                ),
                Shape::Tuple(parts) => (Node::Tuple, parts.iter().enumerate().collect()),
                Shape::Arg(k, again) => (Node::Arg(*k, *again), Vec::new()),
            };
            all.push((
                node,
                kids.iter()
                    .map(|it| it.0)
                    .zip(todo.len() as u32..)
                    .collect(),
            ));
            todo.extend(kids.iter().map(|it| it.1));
        }
        all
    });
    (all[at as usize].0, &all[at as usize].1)
}

impl Wanted {
    fn spelled(el: &mut El, p: PatId) -> Option<(Rc<Spelled>, List<ArgPat>)> {
        let Pat::Con(PatHead::Def(g), args) = el.tree[p] else {
            return None;
        };
        Some((el.spelled_out(g, el.tree.pat_at(p)).ok()?, args))
    }

    fn form(self, el: &mut El) -> Option<Form> {
        el.m.meter.probe();
        let tree = el.tree;
        let p = match self {
            Wanted::Name(x) => return Some(Form::Whole(Some(x), None)),
            Wanted::Nothing => return Some(Form::Whole(None, None)),
            Wanted::Pat(p) => p,
            Wanted::Marked(at) => {
                return Some(match parts_of(el.matches.marked.as_ref()?, at) {
                    (Node::Con(c), _) => Form::Con(vec![c]),
                    (Node::Tuple, parts) => Form::Record(
                        parts
                            .iter()
                            .map(|it| (None, Wanted::Marked(it.1)))
                            .collect(),
                    ),
                    _ => Form::Whole(None, None),
                });
            }
            Wanted::Spelled(p, at) => {
                let (whole, args) = Wanted::spelled(el, p)?;
                return match parts_of(&whole, at) {
                    (Node::Con(c), _) => Some(Form::Con(vec![c])),
                    (Node::Tuple, parts) => {
                        let parts = parts.iter().map(|it| (None, Wanted::Spelled(p, it.1)));
                        Some(Form::Record(parts.collect()))
                    }
                    (Node::Arg(k, false), _)
                        if let Some(&ArgPat::Explicit(p)) = tree[args].get(k) =>
                    {
                        Wanted::Pat(p).form(el)
                    }
                    _ => Some(Form::Whole(None, None)),
                };
            }
        };
        Some(match tree[p] {
            Pat::Blank => Form::Whole(None, None),
            Pat::Var(x) => Form::Whole(Some(x), None),
            Pat::Hyp(x, h) => Form::Whole(Some(x), Some(h)),
            Pat::Tuple(parts) => Form::Record(
                tree[parts]
                    .iter()
                    .map(|&p| (None, Wanted::Pat(p)))
                    .collect(),
            ),
            Pat::Record { parts, .. } => Form::Record(
                tree[parts]
                    .iter()
                    .map(|it| (Some(el.name(it.0.name)), Wanted::Pat(it.1)))
                    .collect(),
            ),
            Pat::Con(PatHead::Con(items), _) => {
                let each = |&item| match el.looks.row(item).kernel {
                    Kernel::Con(c) => Some(el.m.con_id(c.data, c.con)),
                    _ => None,
                };
                Form::Con(tree[items].iter().filter_map(each).collect())
            }
            Pat::Con(PatHead::Def(_), _) => return Wanted::Spelled(p, 0).form(el),
            Pat::Con(PatHead::Own(..), _) => return None,
        })
    }

    /// What it writes for the fields and dimensions of this constructor.
    fn fields(self, el: &mut El, c: ConId) -> Vec<Wanted> {
        el.m.meter.probe();
        let (con, looks, tree) = (el.m.con_of(c).2, el.looks, el.tree);
        let mut all = vec![Wanted::Nothing; con.fields.len() + con.dims as usize];
        let (p, at) = match self {
            Wanted::Pat(p) => (p, 0),
            Wanted::Spelled(p, at) => (p, at),
            Wanted::Marked(at) if let Some(whole) = &el.matches.marked => {
                (parts_of(whole, at).1.iter()).for_each(|&(k, at)| all[k] = Wanted::Marked(at));
                return all;
            }
            _ => return all,
        };
        if let Some((whole, args)) = Wanted::spelled(el, p) {
            let (node, parts) = parts_of(&whole, at);
            if let Node::Arg(k, _) = node
                && let Some(&ArgPat::Explicit(p)) = tree[args].get(k)
            {
                return Wanted::Pat(p).fields(el, c);
            }
            parts
                .iter()
                .for_each(|&(k, at)| all[k] = Wanted::Spelled(p, at));
            return all;
        }
        let Pat::Con(_, args) = tree[p] else {
            return all;
        };
        let row = looks.row(looks.row_of(Kernel::Con(el.wire_con(c))).expect("a row"));
        let names = row.telescope.iter().take(con.fields.len());
        let mut names =
            Vec::from_iter(names.map(|it| it.as_ref().map(|it| (&*it.name, it.instance))));
        names.resize(all.len(), None);
        Left::laid_out(el, &names, args, Some(c))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Step {
    Con(ConId, usize),
    Field(Name),
}

#[derive(Clone)]
struct Place(usize, Vec<Step>);

enum Waits {
    /// a variable stands for the pattern, whose type has no head form yet
    Pattern(Wanted, Place, Val),
    Equation([Val; 3]),
}

/// Variables for names, blanks and what is left out, and what the indices make of them.
pub struct Left<'c> {
    cx: Cx,
    covers: &'c Covers<K>,
    /// not solved, each at its type as it now stands
    open: Vec<Val>,
    solved: Vec<(Val, Val)>,
    now: Puts,
    waits: Vec<Waits>,
    names: Vec<(Var, Val, Val)>,
    /// a field and the name of its hypothesis
    hypotheses: Vec<(Val, Var)>,
    spelled: Vec<Met>,
    /// the patterns that a definition heads, each with the type at which it was met
    heads: Vec<(PatId, Val)>,
}

/// The variables for the arguments that clauses do not match are the same, so that a clause does not pay for the signature.
#[derive(Default)]
pub struct Shared {
    bound: Map<(([u32; 2], Val), Val), (Cx, Val)>,
    parts: Map<[Val; 2], Val>,
}

impl El<'_, '_> {
    /// The codomain at `x`; with none, the domain.
    pub fn part_of_a_pi(&mut self, pi: Val, x: Val) -> Val {
        if let Some(&known) = self.matches.shared_by_clauses.parts.get(&[pi, x]) {
            return known;
        }
        let part = if x == Val::NONE {
            self.m.pi_dom(pi)
        } else {
            self.m.pi_cod(pi, x)
        };
        self.matches.shared_by_clauses.parts.insert([pi, x], part);
        part
    }
}

/// What a part of a `pattern abbrev` matches, and its type: the whole (None), or an argument.
pub type Met = (PatId, Option<usize>, [Val; 2]);

/// The clause cannot be stated.
pub struct Stuck;

/// A left side over Γ and Δ.
pub struct Stated {
    pub cx: Cx,
    /// values and types
    pub columns: Vec<(Val, Val)>,
    /// each with its value and type
    pub names: Vec<(Var, Val, Val)>,
    pub hypotheses: Vec<(Val, Var)>,
    pub spelled: Vec<Met>,
}

/// Of a pattern that may be this constructor's and writes names and blanks alone: for each field its name, and its hypothesis's.
pub fn flat_names(el: &mut El, p: PatId, c: ConId) -> Option<Vec<(Option<Var>, Option<Var>)>> {
    matches!(Wanted::Pat(p).form(el)?, Form::Con(cons) if cons.contains(&c)).then_some(())?;
    let fields = Wanted::Pat(p).fields(el, c);
    let each = |it: Wanted| match it.form(el)? {
        Form::Whole(x, h) => Some((x, h)),
        _ => None,
    };
    fields.into_iter().map(each).collect()
}

/// The constructors that each row writes, from the outside in, at places that the rows share.
#[derive(Default)]
pub struct Writes {
    /// the place around, and the step from it; none for a column
    places: Vec<Option<(usize, Step)>>,
    numbers: Map<(usize, Step), usize>,
    rows: Vec<Vec<(usize, Vec<ConId>)>>,
}

impl Writes {
    pub fn of(el: &mut El, rows: &[Vec<Wanted>]) -> Writes {
        let (mut it, columns) = (Writes::default(), rows.iter().map(Vec::len).max());
        it.places = vec![None; columns.unwrap_or(0)];
        for row in rows {
            let (mut todo, mut all) = (Vec::from_iter(row.iter().copied().zip(0..)), Vec::new());
            todo.reverse();
            while let Some((wanted, at)) = todo.pop() {
                let parts = match wanted.form(el) {
                    Some(Form::Con(cons)) => {
                        let fields = |&c| {
                            wanted
                                .fields(el, c)
                                .into_iter()
                                .zip((0..).map(move |k| Step::Con(c, k)))
                        };
                        let parts = Vec::from_iter(
                            cons.iter().filter(|_| cons.len() == 1).flat_map(fields),
                        );
                        all.push((at, cons));
                        parts
                    }
                    Some(Form::Record(parts)) => {
                        let each = |(k, (label, part)): (usize, (Option<Name>, _))| {
                            (
                                part,
                                Step::Field(label.unwrap_or_else(|| el.m.out().position(k))),
                            )
                        };
                        parts.into_iter().enumerate().map(each).collect()
                    }
                    _ => Vec::new(),
                };
                for (part, step) in parts.into_iter().rev() {
                    let new = it.places.len();
                    let there = *it.numbers.entry((at, step)).or_insert(new);
                    it.places.extend((there == new).then_some(Some((at, step))));
                    todo.push((part, there));
                }
            }
            it.rows.push(all);
        }
        it
    }

    /// The rows before the k-th whose constructors these columns have.
    pub fn before(&self, el: &mut El, k: usize, columns: &[(Val, Val)]) -> Vec<usize> {
        let mut met = Map::default();
        el.m.meter.charge(k as u64 / 16);
        let has = |(_, row): &(_, &Vec<(_, Vec<_>)>)| {
            (row.iter()).all(|(at, cons)| {
                let found = self.at(el, *at, columns, &mut met);
                found.is_some_and(|it| it.1.is_some_and(|c| cons.contains(&c)))
            })
        };
        Vec::from_iter(self.rows[..k].iter().enumerate().filter(has).map(|it| it.0))
    }

    /// The value at a place, with its type and its constructor. What stands around it has the constructor of the step.
    fn at(
        &self,
        el: &mut El,
        at: usize,
        columns: &[(Val, Val)],
        met: &mut Map<usize, Found>,
    ) -> Found {
        if let Some(&known) = met.get(&at) {
            return known;
        }
        el.m.deeper();
        let mut part = |(around, step)| {
            let [v, ty] = self.at(el, around, columns, met)?.0;
            match step {
                Step::Con(c, k) => {
                    let fields = begins_with(el, v, ty)?.1;
                    Some(match k < el.m.con_of(c).2.fields.len() {
                        true => (
                            fields[k],
                            el.m.entry_type(ty, el.m.con_ref(c).at, k, |_, j| fields[j]),
                        ),
                        false => (fields[k], Val::INTERVAL),
                    })
                }
                Step::Field(label) => {
                    let all = el.m.record_fields(ty)?.2;
                    let k = el.m.terms.labels(all).iter().position(|&it| it == label)?;
                    Some((el.m.proj(v, label), el.m.field_type(ty, v, k)))
                }
            }
        };
        let it = match self.places[at] {
            None => columns.get(at).copied(),
            Some(step) => part(step),
        };
        let found = it.map(|(v, ty)| {
            let (v, ty) = (el.m.force(v), el.m.force(ty));
            ([v, ty], begins_with(el, v, ty).map(|it| it.0))
        });
        met.insert(at, found);
        found
    }
}

type Found = Option<([Val; 2], Option<ConId>)>;

/// The constructor and the fields of a head form at a type's.
fn begins_with(el: &mut El, v: Val, ty: Val) -> Option<(ConId, Vec<Val>)> {
    let (c, fields) = match (el.m.view(v), el.m.view(ty)) {
        (View::PathCon(c, _, all), _) => (c, all.from(el.m.con_of(c).1.params.len())),
        (_, View::Data(..)) if !v.neutral() && v.tag() != Tag::Obj => {
            el.m.as_con(v).expect("a constructor")
        }
        _ => return None,
    };
    Some((c, fields.to_vec()))
}

/// Whether the value, of this type, has the pattern's constructors, and these names their values.
pub fn fits(el: &mut El, wanted: Wanted, (v, ty): (Val, Val), names: &[(Var, Val)]) -> bool {
    el.m.deeper();
    match wanted.form(el) {
        None => false,
        Some(Form::Whole(x, _)) => names
            .iter()
            .all(|it| Some(it.0) != x || el.m.force(it.1) == el.m.force(v)),
        Some(Form::Record(parts)) => {
            let ty = el.m.force(ty);
            let Some((.., labels)) = el.m.record_fields(ty) else {
                return false;
            };
            parts.into_iter().enumerate().all(|(k, (label, part))| {
                let label = label.unwrap_or_else(|| el.m.out().position(k));
                let all = el.m.terms.labels(labels);
                all.iter().position(|&it| it == label).is_some_and(|k| {
                    let field = (el.m.proj(v, label), el.m.field_type(ty, v, k));
                    fits(el, part, field, names)
                })
            })
        }
        Some(Form::Con(cons)) => {
            let (v, ty) = (el.m.force(v), el.m.force(ty));
            let Some((c, fields)) = begins_with(el, v, ty) else {
                return false;
            };
            let own = el.m.con_ref(c).at;
            let count = el.m.con_of(c).2.fields.len();
            cons.contains(&c)
                && (wanted.fields(el, c).into_iter().enumerate()).all(|(k, p)| {
                    let of = match k < count {
                        true => el.m.entry_type(ty, own, k, |_, j| fields[j]),
                        false => Val::INTERVAL,
                    };
                    fits(el, p, (fields[k], of), names)
                })
        }
    }
}

impl<'c> Left<'c> {
    pub fn new(cx: Cx, covers: &'c Covers<K>) -> Self {
        Left {
            cx,
            covers,
            open: Vec::new(),
            solved: Vec::new(),
            now: Puts::default(),
            waits: Vec::new(),
            names: Vec::new(),
            hypotheses: Vec::new(),
            spelled: Vec::new(),
            heads: Vec::new(),
        }
    }

    /// The patterns that a definition heads and that were met so far, also where the side cannot be stated.
    pub fn heads(&mut self, el: &mut El) -> Vec<(PatId, Cx, Val)> {
        let all = std::mem::take(&mut self.heads).into_iter();
        all.map(|(p, ty)| (p, self.cx, self.now(el, ty))).collect()
    }

    fn now(&mut self, el: &mut El, v: Val) -> Val {
        el.m.put(v, &mut self.now, &mut el.matches.reach)
    }

    fn head(&mut self, el: &mut El, v: Val) -> Val {
        let v = self.now(el, v);
        el.m.force(v)
    }

    fn unknown(&mut self, el: &mut El, of: Val) -> Val {
        let (ty, x);
        ty = self.now(el, of);
        let key = (self.cx.key(), ty);
        (self.cx, x) = match el.matches.shared_by_clauses.bound.get(&key) {
            Some(&known) => known,
            None => el.bind(self.cx, Called::Hint(Name(0)), ty),
        };
        (el.matches.shared_by_clauses.bound).insert(key, (self.cx, x));
        self.open.push(x);
        x
    }

    /// The constructor of the case that a name or a blank covers here; `Some(None)`: a record that is opened.
    fn covered(&self, el: &El, at: &Place) -> Option<Option<ConId>> {
        let same = |(a, b): (&PatStep<K>, &Step)| match (*a, *b) {
            (PatStep::Con(c, k), Step::Con(d, j)) => (c, k) == (d, j),
            (PatStep::Tuple(_, label), Step::Field(f)) => label == super::pats::label(el, f),
            _ => false,
        };
        let here = |it: &&(antt_matches::text::PatPlace<K>, _, _)| {
            it.0.column == at.0
                && it.0.path.len() == at.1.len()
                && it.0.path.iter().zip(&at.1).all(same)
        };
        self.covers.iter().find(here).map(|it| it.1)
    }

    /// The value for which it stands at this type.
    fn value(&mut self, el: &mut El, wanted: Wanted, at: &Place, ty: Val) -> Result<Val, Stuck> {
        let (mut own, mut met) = (wanted, Vec::new());
        if let Wanted::Spelled(p, at) = wanted
            && let Some((whole, args)) = Wanted::spelled(el, p)
            && let (Node::Arg(k, false), _) = parts_of(&whole, at)
            && let ArgPat::Explicit(arg) = el.tree[args][k]
        {
            met.push((p, Some(k)));
            own = Wanted::Pat(arg);
        }
        if let Wanted::Pat(p) = own
            && let Pat::Con(PatHead::Def(_), _) = el.tree[p]
        {
            met.push((p, None));
            self.heads.push((p, ty));
        }
        let v = self.value_of(el, wanted, at, ty)?;
        (self.spelled).extend(met.into_iter().map(|(p, k)| (p, k, [v, ty])));
        Ok(v)
    }

    fn value_of(&mut self, el: &mut El, wanted: Wanted, at: &Place, ty: Val) -> Result<Val, Stuck> {
        el.m.deeper();
        let form = wanted.form(el).ok_or(Stuck)?;
        let covered = match form {
            Form::Whole(..) => self.covered(el, at),
            _ => None,
        };
        let former = match (&form, covered) {
            (Form::Whole(..), None) => Val::NONE,
            _ => self.head(el, ty),
        };
        let v = match (el.m.view(former), &form, covered) {
            (View::Nothing, ..) => self.unknown(el, ty),
            (View::Data(..), _, Some(Some(c))) => {
                self.constructor(el, c, Wanted::Nothing, at, former)?
            }
            (View::Data(d, sort, ..), Form::Con(cons), _) => {
                let own = |c: &&ConId| matches!(el.m.con_of(**c), (of, _, con, _) if (of, con.sort) == (d, sort));
                let own = cons.iter().find(own);
                self.constructor(el, *own.ok_or(Stuck)?, wanted, at, former)?
            }
            (View::Record(..) | View::RecTy(..), Form::Whole(..) | Form::Record(_), _) => {
                let (labels, mut fields) = (el.m.labels(former), Vec::new());
                for (k, &f) in el.m.terms.labels(labels).iter().enumerate() {
                    let part = match &form {
                        Form::Record(parts) => parts
                            .iter()
                            .enumerate()
                            .find(|it| it.1.0.map_or(it.0 == k, |g| f == g)),
                        _ => None,
                    };
                    let ty = el.m.entry_type(former, FIELDS, k, |_, j| fields[j]);
                    let (part, at) = (
                        part.map_or(Wanted::Nothing, |it| it.1.1),
                        self.then(at, Step::Field(f)),
                    );
                    fields.push(self.value(el, part, &at, ty)?);
                }
                el.m.record_value(labels, &fields)
            }
            _ if former.stuck() => {
                let x = self.unknown(el, ty);
                self.waits.push(Waits::Pattern(wanted, at.clone(), x));
                return Ok(x);
            }
            _ => return Err(Stuck),
        };
        if let Form::Whole(x, h) = form {
            self.names.extend(x.map(|x| (x, v, ty)));
            self.hypotheses.extend(h.map(|h| (v, h)));
        }
        Ok(v)
    }

    fn then(&self, at: &Place, step: Step) -> Place {
        match self.covers.is_empty() {
            true => Place(0, Vec::new()),
            false => Place(at.0, [&at.1[..], &[step]].concat()),
        }
    }

    /// What a clause of `d` writes at these many columns.
    pub fn of_a_clause(el: &El, d: DeclId, pats: List<ArgPat>, columns: usize) -> Vec<Wanted> {
        let DeclKind::Function { ty, .. } = el.tree[d].kind else {
            unreachable!("a function")
        };
        let name = |(kind, x): (_, Option<Var>)| {
            let x = x.filter(|_| kind != BinderKind::Explicit)?;
            Some((el.tree.name(el.tree[x].name), kind == BinderKind::Instance))
        };
        let names = el.written_binders(ty).into_iter().take(columns).map(name);
        Left::laid_out(el, &Vec::from_iter(names), pats, None)
    }

    /// What is written for each place of a telescope whose implicit places have names, and for as many explicit places beyond it as are
    /// written.
    fn laid_out(
        el: &El,
        names: &[Option<(&str, bool)>],
        args: List<ArgPat>,
        con: Option<ConId>,
    ) -> Vec<Wanted> {
        let (tree, mut rest, mut all) = (el.tree, &el.tree[args], Vec::new());
        let explicit = |it: &ArgPat| matches!(it, ArgPat::Explicit(_));
        while all.len() < names.len() || rest.iter().any(explicit) {
            let (k, run) = (
                all.len(),
                rest.iter().take_while(|it| !explicit(it)).count(),
            );
            let Some(name) = names.get(k).copied().flatten() else {
                rest = &rest[run..];
                all.push(match rest.split_off_first() {
                    Some(&ArgPat::Explicit(p)) => Wanted::Pat(p),
                    _ => Wanted::Nothing,
                });
                continue;
            };
            let next = rest
                .iter()
                .position(|it| !matches!(it, ArgPat::PassedOver { .. }));
            let named = next.and_then(|at| match rest[at] {
                ArgPat::Named(by, p) if (tree.name(by.label.name), by.instance) == name => {
                    rest = &rest[at + 1..];
                    Some(Wanted::Pat(p))
                }
                _ => None,
            });
            let passed = tree[args].iter().find_map(|&it| match it {
                ArgPat::PassedOver {
                    con: of,
                    field,
                    var,
                    ..
                } if field as usize == k => {
                    let Kernel::Con(of) = el.looks.row(of).kernel else {
                        return None;
                    };
                    (con.map(|c| el.wire_con(c)) == Some(of)).then_some(Wanted::Name(var))
                }
                _ => None,
            });
            all.push(named.or(passed).unwrap_or(Wanted::Nothing));
        }
        all
    }

    /// The left side of a function of type `ty`, and what `Marked` matches of its result. `matched`: the places of the covered cases count
    /// from the last column.
    pub fn state(
        &mut self,
        el: &mut El,
        mut ty: Val,
        wanted: &[Wanted],
        matched: bool,
    ) -> Result<Stated, Stuck> {
        let (cx, mut columns) = (self.cx, Vec::new());
        while columns.len() < wanted.len() {
            let (former, from) = (self.head(el, ty), columns.len());
            if let Wanted::Marked(_) = wanted[from] {
                columns.push((
                    self.value(el, wanted[from], &Place(from, Vec::new()), ty)?,
                    ty,
                ));
                break;
            }
            let dom = match el.m.view(former) {
                View::Pi(..) => el.part_of_a_pi(former, Val::NONE),
                View::Ext(..) => Val::INTERVAL,
                _ => return Err(Stuck),
            };
            for j in from..from + el.m.binds(former) {
                let column = if matched { (j + 1) % wanted.len() } else { j };
                columns.push((
                    self.value(el, wanted[j], &Place(column, Vec::new()), dom)?,
                    dom,
                ));
            }
            let these = Vec::from_iter(columns[from..].iter().map(|it| it.0));
            ty = match el.m.kind(former) {
                Kind::Pi => el.part_of_a_pi(former, these[0]),
                _ => {
                    let dims = el.m.run_of(&these);
                    el.m.family(former, dims)
                }
            };
        }
        let (cx, mut there) = self.bound(el, cx)?;
        let (names, hypotheses) = (
            std::mem::take(&mut self.names),
            std::mem::take(&mut self.hypotheses),
        );
        let spelled = std::mem::take(&mut self.spelled);
        let mut over = |v| {
            let v = self.now(el, v);
            el.m.put(v, &mut there, &mut el.matches.reach)
        };
        Ok(Stated {
            spelled: spelled
                .into_iter()
                .map(|(p, k, it)| (p, k, it.map(&mut over)))
                .collect(),
            cx,
            columns: columns
                .into_iter()
                .map(|(v, ty)| (over(v), over(ty)))
                .collect(),
            names: (names.into_iter().map(|(x, v, ty)| (x, over(v), over(ty)))).collect(),
            hypotheses: hypotheses.into_iter().map(|(v, h)| (over(v), h)).collect(),
        })
    }

    fn constructor(
        &mut self,
        el: &mut El,
        c: ConId,
        wanted: Wanted,
        at: &Place,
        ty: Val,
    ) -> Result<Val, Stuck> {
        let (_, _, con, info) = el.m.con_of(c);
        let (count, own) = (con.fields.len(), el.m.con_ref(c).at);
        let wanted = wanted.fields(el, c);
        let mut all = el.m.params(ty).to_vec();
        let params = all.len();
        for (k, &wanted) in wanted.iter().enumerate() {
            let of = match k < count {
                true => el.m.entry_type(ty, own, k, |_, j| all[params + j]),
                false => Val::INTERVAL,
            };
            let at = self.then(at, Step::Con(c, k));
            all.push(self.value(el, wanted, &at, of)?);
        }
        let (lv, indices) = (Lenv::of(el.m.part(ty, 0)), el.m.indices(ty));
        for (k, &target) in info.target.iter().enumerate() {
            let target =
                el.m.later_with(Scope::empty(lv), &all[..params + count], target);
            let of = el.m.entry_type(ty, INDICES, k, |_, j| indices.get(j));
            self.equation(el, [of, target, indices.get(k)])?;
        }
        Ok(match con.dims {
            0 => el.m.con_value(c, &all[params..]),
            _ => {
                let all = el.m.run_of(&all);
                el.m.path_con(c, lv, all)
            }
        })
    }

    fn equation(&mut self, el: &mut El, it: [Val; 3]) -> Result<(), Stuck> {
        if !self.waits.is_empty() || !self.unify(el, it)? {
            self.waits.push(Waits::Equation(it));
        }
        Ok(())
    }

    fn is_open(&self, el: &El, v: Val) -> bool {
        v.tag() == Tag::Var
            && self
                .open
                .iter()
                .any(|&x| x.tag() == Tag::Var && el.m.aux(x) == el.m.aux(v))
    }

    /// The head form; at a type with η, the variable that it is.
    fn up_to_eta(&mut self, el: &mut El, v: Val, ty: Val) -> Val {
        let (v, depth) = (el.m.force(v), self.cx.depth() as usize);
        if matches!(el.m.view(ty), View::Data(..) | View::Type(_)) || v.tag() == Tag::Var {
            return v;
        }
        let mut all = self.open.iter().copied().filter(|x| x.tag() == Tag::Var);
        let is = |m: &mut antt_values::Machine, x| {
            m.conv_ty(depth, m.part(x, 0), ty) && m.conv(depth, ty, v, x)
        };
        all.find(|&x| el.m.by_spelling(|m| is(m, x))).unwrap_or(v)
    }

    /// `false`: no step applies yet.
    fn unify(&mut self, el: &mut El, it: [Val; 3]) -> Result<bool, Stuck> {
        el.m.deeper();
        let [ty, a, b] = it.map(|v| self.now(el, v));
        let depth = self.cx.depth() as usize;
        if el.m.by_spelling(|m| m.conv(depth, ty, a, b)) {
            return Ok(true);
        }
        let ty = el.m.force(ty);
        let [x, y] = [a, b].map(|v| self.up_to_eta(el, v, ty));
        let later = |el: &El, v: Val| self.is_open(el, v).then(|| el.m.aux(v));
        let sides = if later(el, x) > later(el, y) {
            [(x, b), (y, a)]
        } else {
            [(y, a), (x, b)]
        };
        for (x, to) in sides {
            if self.is_open(el, x) && self.solve(el, x, to, ty) {
                return Ok(true);
            }
        }
        let entries = |left: &mut Self, el: &mut El, which, xs: &[Val], ys: &[Val]| {
            for k in 0..xs.len() {
                let of = el.m.entry_type(ty, which, k, |_, j| xs[j]);
                if !left.unify(el, [of, xs[k], ys[k]])? {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        match el.m.view(ty) {
            View::Record(..) | View::RecTy(..) => {
                let labels = el.m.terms.labels(el.m.labels(ty));
                let [xs, ys] =
                    [x, y].map(|v| Vec::from_iter(labels.iter().map(|&l| el.m.proj(v, l))));
                return entries(self, el, FIELDS, &xs, &ys);
            }
            View::Data(..) if [x, y].iter().all(|v| !v.neutral() && v.tag() != Tag::Obj) => {
                let [(c, xs), (d, ys)] = [x, y].map(|v| el.m.as_con(v).expect("a constructor"));
                let (xs, ys, at) = (xs.to_vec(), ys.to_vec(), el.m.con_ref(c).at);
                return if c == d {
                    entries(self, el, at, &xs, &ys)
                } else {
                    Err(Stuck)
                };
            }
            _ => {}
        }
        for mut side in [y, x] {
            while el.m.kind_of(side) == Some(Kind::Proj) {
                side = el.m.part(side, 0);
                if self.is_open(el, side) {
                    let of = el.m.type_of(side);
                    let of = self.head(el, of);
                    let (labels, mut fields) = (el.m.labels(of), Vec::new());
                    for k in 0..el.m.terms.labels(labels).len() {
                        let ty = el.m.entry_type(of, FIELDS, k, |_, j| fields[j]);
                        fields.push(self.unknown(el, ty));
                    }
                    let whole = el.m.record_value(labels, &fields);
                    self.solve(el, side, whole, of);
                    return self.unify(el, it);
                }
            }
        }
        Ok(false)
    }

    /// The value, or the type, without these variables.
    fn away(&mut self, el: &mut El, from: &[Val], v: Val, ty: Option<Val>) -> Option<Val> {
        let barred = Barred::of(el.m, from.iter().copied());
        Walk::new(el.m, &mut el.matches.reach, &barred).if_any(self.cx.k, v, ty)
    }

    fn solve(&mut self, el: &mut El, x: Val, to: Val, ty: Val) -> bool {
        let Some(to) = self.away(el, &[x], to, Some(ty)) else {
            return false;
        };
        let mut one = Puts::default();
        one.add(el.m, x, to);
        self.open
            .retain(|&y| y.tag() != Tag::Var || el.m.aux(y) != el.m.aux(x));
        for y in self.open.iter_mut().filter(|y| y.tag() == Tag::Var) {
            let ty = el.m.put(el.m.part(*y, 0), &mut one, &mut el.matches.reach);
            *y = el.m.var_of(el.m.aux(*y) as usize, ty, el.m.binder_of(*y));
        }
        self.solved.push((x, x));
        self.now = Puts::default();
        for (y, value) in &mut self.solved {
            *value = el.m.put(*value, &mut one, &mut el.matches.reach);
            self.now.add(el.m, *y, *value);
        }
        self.open.iter().for_each(|&y| self.now.add(el.m, y, y));
        true
    }

    /// What has waited is taken up until nothing does.
    fn settle(&mut self, el: &mut El) -> Result<(), Stuck> {
        while !self.waits.is_empty() {
            let (mut moved, solved, mut left) = (false, self.solved.len(), Vec::new());
            for it in std::mem::take(&mut self.waits) {
                match it {
                    Waits::Equation(eq) if self.unify(el, eq)? => moved = true,
                    Waits::Pattern(wanted, at, x) if !self.head(el, el.m.part(x, 0)).stuck() => {
                        let ty = el.m.part(x, 0);
                        let v = self.value(el, wanted, &at, ty)?;
                        left.append(&mut self.waits);
                        left.push(Waits::Equation([ty, v, x]));
                        moved = true;
                    }
                    it => left.push(it),
                }
            }
            if !moved && self.solved.len() == solved {
                return Err(Stuck);
            }
            self.waits = left;
        }
        Ok(())
    }

    /// Δ over `cx`, in the order of dependence, and what moves a value there.
    fn bound(&mut self, el: &mut El, mut cx: Cx) -> Result<(Cx, Puts), Stuck> {
        self.settle(el)?;
        if self.solved.is_empty() {
            return Ok((self.cx, Puts::default()));
        }
        let (mut left, mut there) = (self.open.clone(), Puts::default());
        while !left.is_empty() {
            let first =
                left.clone()
                    .into_iter()
                    .enumerate()
                    .find_map(|(k, x)| match el.m.view(x) {
                        View::Var(_) => {
                            let ty = self.now(el, el.m.part(x, 0));
                            Some((k, self.away(el, &left, ty, None)?))
                        }
                        View::Dim(_) => Some((k, Val::INTERVAL)),
                        _ => Some((k, Val::COF_SORT)),
                    });
            let (k, ty) = first.ok_or(Stuck)?;
            let ty = el.m.put(ty, &mut there, &mut el.matches.reach);
            let new;
            (cx, new) = el.bind(cx, Called::Hint(Name(0)), ty);
            there.add(el.m, left.remove(k), new);
        }
        Ok((cx, there))
    }
}
