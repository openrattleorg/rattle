// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Telescopes of lemmas, constructors as functions, and paths.

use crate::list::{Function, Head};
use crate::matcher::{Key, Var};
use crate::tc::Tc;
use antt_values::kept::{PREMISES, of_item};
use antt_values::{
    Binder, Cx, DefId, Entry, Kind, Lenv, Level, Levels, Machine, Name, Node, Scope, Set, Tag, Tm,
    Val, View,
};

/// The head of a lemma, before its levels are chosen.
#[derive(Clone, PartialEq)]
pub enum Lemma {
    Def(Head, DefId),
    /// a constructor, as [`Tc::con_function`] makes it a function
    Con(Head),
    /// a term where the call stands, whose own levels are the pattern levels from the first on
    Term(Tm),
}

/// An argument of an opened telescope.
#[derive(Clone, Copy, Debug)]
pub enum Arg {
    Open(Var),
    Settled(Val),
}

impl Arg {
    pub fn open(&self) -> Option<Var> {
        match *self {
            Arg::Open(var) => Some(var),
            Arg::Settled(_) => None,
        }
    }
}

/// The position of the open argument with this key.
pub fn argument_of(args: &[Arg], key: Key) -> Option<usize> {
    (args.iter()).position(|it| it.open().is_some_and(|var| var.key == key))
}

/// The open arguments, in order.
pub fn open_of(args: &[Arg]) -> Vec<Var> {
    args.iter().filter_map(Arg::open).collect()
}

/// The keys of the open arguments that are marked.
pub fn those_in_brackets(args: &[Arg], in_brackets: &[bool]) -> Vec<Key> {
    let marked = args.iter().zip(in_brackets).filter(|it| *it.1);
    marked.filter_map(|it| Some(it.0.open()?.key)).collect()
}

fn value_of(settled: &[Option<Val>], k: usize) -> Option<Val> {
    *settled.get(k)?
}

fn term_pi(m: &mut Machine, ty: Val) -> Option<(Val, Val)> {
    let pi = m.force(ty);
    (pi.tag() == Tag::Pi).then_some(())?;
    let dom = m.pi_dom(pi);
    let of_the_cube =
        matches!(dom, Val::INTERVAL | Val::COF_SORT) || m.kind_of(dom) == Some(Kind::ProofSort);
    (!of_the_cube).then_some((dom, pi))
}

/// Goes along the telescope as [`Tc::under_its_arguments`] does, and shows each function type in its context.
fn each_argument<'h>(
    m: &mut Machine<'h>,
    (mut cx, mut ty): (Cx, Val),
    settled: &[Option<Val>],
    mut each: impl FnMut(&mut Machine<'h>, Cx, Val),
) -> (Cx, Val) {
    let mut k = 0;
    while let Some((dom, pi)) = term_pi(m, ty) {
        each(m, cx, pi);
        let x = value_of(settled, k).unwrap_or_else(|| {
            let x;
            (cx, x) = m.assume(cx, dom);
            x
        });
        ty = m.pi_cod(pi, x);
        k += 1;
    }
    (cx, ty)
}

fn mentions_its_variable(m: &Machine, pi: Val) -> bool {
    let View::Pi(_, cod) = m.view(pi) else {
        unreachable!("a function type")
    };
    m.terms.rooted(cod) || m.terms.mentions(cod, 0, 1)
}

fn nothing_depends_on_it(m: &mut Machine, cx: Cx, pi: Val) -> bool {
    if !mentions_its_variable(m, pi) {
        return true;
    }
    let dom = m.pi_dom(pi);
    let depth = cx.depth as usize;
    let both = [depth, depth + 1].map(|l| m.var(l, dom));
    let [a, b] = both.map(|x| m.pi_cod(pi, x));
    m.by_spelling(|m| m.conv_ty(depth + 2, a, b))
}

fn premises(m: &mut Machine, cx: Cx, ty: Val, settled: &[Option<Val>]) -> Vec<bool> {
    let mut all = Vec::new();
    each_argument(m, (cx, ty), settled, |m, cx, pi| {
        all.push(value_of(settled, all.len()).is_none() && nothing_depends_on_it(m, cx, pi));
    });
    all
}

impl Tc<'_, '_> {
    /// A constructor at these levels of its own: the ascribed function, and how many parameters it takes.
    fn con_at(&mut self, head: &Head, own: &[Level]) -> Option<(Tm, usize)> {
        let c = self.constructor(head)?;
        let (d, data, con, info) = self.m.con_of(c);
        (con.dims < 2).then_some(())?;
        let (cx, given, fields) = (self.cx, head.args.len(), info.fields.len());
        let levels = self.levels_of(head, own);
        let levels = self.m.levels(&levels);
        let lv = Lenv::new(levels, cx.held());
        let (at, mut all) = (Scope::empty(lv), Vec::new());
        all.extend(head.args.iter().map(|&x| self.m.eval_in(cx.env, x)));
        let tele = [&data.params[given..], &info.fields].concat();
        let names = [&data.names[given..], &con.names[..fields]].concat();
        let (inner, doms) = self.telescope_after(cx, (at, &mut all), &tele, &names);
        let (ty, body) = match &info.path {
            None => {
                let mut args = all[..data.params.len()].to_vec();
                args.extend(
                    info.target
                        .iter()
                        .map(|&it| self.m.later_with(at, &all, it)),
                );
                let ty = self.m.data_value(d, con.sort, lv, &args);
                let own = Vec::from_iter((0..fields as u32).rev().map(|x| self.m.out().var(x)));
                (self.m.quote(inner, ty), self.mk(Node::Con(c, &own)))
            }
            Some(path) => {
                let (under, i) = self.m.assume(inner, Val::INTERVAL);
                let family = self
                    .m
                    .eval_with(at, &[&all[..], &[i]].concat(), path.target);
                let ends = [(inner, Val::ZERO), (inner, Val::ONE), (under, i)];
                let [from, to, body] = ends.map(|(cx, r)| {
                    let all = self.m.run_of(&[&all[..], &[r]].concat());
                    let it = self.m.path_con(c, lv, all);
                    self.m.quote_at(cx, it, family)
                });
                let family = self.m.quote(under, family);
                (self.path_type(family, from, to), self.path(body))
            }
        };
        Some((self.ascribed(&doms, ty, body).0, data.params.len() - given))
    }

    /// The premises of a definition that is not local and is given distinct variables or nothing: these change nothing in what
    /// depends on what, so its declared type tells. None also past 64 arguments, or if the type takes long to read.
    fn kept_premises(&mut self, lemma: &Lemma) -> Option<Vec<bool>> {
        let (d, args) = match lemma {
            Lemma::Def(head, d) => (*d, &head.args[..]),
            Lemma::Term(t) => (self.m.terms.def(*t)?.0, &[][..]),
            Lemma::Con(_) => return None,
        };
        let (cx, mut seen) = (self.cx, Set::default());
        let mut a_new_variable = |t: &Tm| {
            let level = self.m.terms.var(*t).map(|x| cx.depth - 1 - x);
            level.is_some_and(|l| self.m.entry_at(cx, l) == Entry::Var && seen.insert(l))
        };
        (args.iter().all(&mut a_new_variable) && !self.locals.contains(&d)).then_some(())?;
        let find = |m: &mut Machine, held| {
            let lv = Lenv::new(Levels::NONE, held);
            let ty = m.def_type(d, lv);
            let all = premises(m, Cx::empty(lv), ty, &[]);
            let bits = all
                .iter()
                .rev()
                .fold(0, |bits, &it| bits << 1 | u64::from(it));
            [all.len() as u64, bits]
        };
        let [count, bits] = of_item(self.m, |m| m, (PREMISES, d, cx.held()), find)?;
        (count <= u64::BITS.into()).then(|| {
            (args.len() as u64..count)
                .map(|k| bits >> k & 1 == 1)
                .collect()
        })
    }

    /// The lemma at the levels `own`, shifted to a context of `depth` entries that extends the call's.
    pub fn lemma_term(&mut self, lemma: &Lemma, depth: u32, own: &[Level]) -> Tm {
        let t = match lemma {
            Lemma::Def(head, d) => self.def_at(head, *d, own),
            Lemma::Con(head) => self.con_at(head, own).expect("one dimension at most").0,
            Lemma::Term(t) => self.at_levels(*t, own),
        };
        self.m.shift(t, depth - self.cx.depth)
    }

    /// The type of such a term, without checking the term again where its head or an ascription tells it. `None` if its head's levels are too large to write (`Machine::small_levels`).
    pub fn type_of_lemma(&mut self, cx: Cx, t: Tm) -> Option<Val> {
        if let Node::The(ty, _) = self.m.node(t) {
            return Some(self.m.eval_in(cx.env, ty));
        }
        self.m.small_levels(self.m.terms.head_of(t)).ok()?;
        let it = self.m.eval_in(cx.env, t);
        self.own_type(it).or_else(|| self.infer(cx, t).ok())
    }

    /// Closes `body : ty` over the binders: the λ with its function type ascribed, and that type.
    pub fn ascribed(&mut self, doms: &[(Name, Tm)], mut ty: Tm, mut body: Tm) -> (Tm, Tm) {
        for &(x, dom) in doms.iter().rev() {
            ty = self.m.out().pi(x, dom, ty);
            body = self.m.out().lam(x, Binder::Term, body);
        }
        (self.mk(Node::The(ty, body)), ty)
    }

    /// Evaluates the types `tele`, which are written in the scope `at`, each at variables for the earlier ones. Gives `cx` extended by all, and each as a term of the context before it.
    pub fn telescope(
        &mut self,
        cx: Cx,
        at: Scope,
        tele: &[Tm],
        names: &[Name],
    ) -> (Cx, Vec<(Name, Tm)>) {
        self.telescope_after(cx, (at, &mut Vec::new()), tele, names)
    }

    /// The same, where `tele` stands under the values `earlier` too; the new variables join them.
    fn telescope_after(
        &mut self,
        mut cx: Cx,
        (at, earlier): (Scope, &mut Vec<Val>),
        tele: &[Tm],
        names: &[Name],
    ) -> (Cx, Vec<(Name, Tm)>) {
        let mut all = Vec::new();
        for (&t, &name) in tele.iter().zip(names) {
            let (ty, x);
            ty = self.m.eval_with(at, earlier, t);
            all.push((name, self.m.quote(cx, ty)));
            (cx, x) = self.m.assume(cx, ty);
            earlier.push(x);
        }
        (cx, all)
    }

    /// The type of paths: `family` is a term under the dimension (named `i`), and the ends are terms outside it.
    pub fn path_type(&mut self, family: Tm, from: Tm, to: Tm) -> Tm {
        let name = self.m.name("i");
        let i = self.m.out().var(0);
        let faces = [(Node::Zero, from), (Node::One, to)].map(|(end, it)| {
            let end = self.mk(end);
            [self.mk(Node::Eq(i, end)), self.m.shift(it, 1)]
        });
        self.m.out().named(Node::Ext(1, family, &faces), &[name])
    }

    /// The path whose body, under the dimension (named `i`), is given.
    pub fn path(&mut self, body: Tm) -> Tm {
        let name = self.m.name("i");
        self.m.out().named(Node::ExtLam(body), &[name])
    }

    /// A constructor as an ascribed function, at pattern levels, of the parameters that `head.args` leaves and of its fields, under their declared names.
    /// One with a dimension ends in a path; `None` with two or more. `in_brackets` is false of the parameters and follows the row's telescope for the fields.
    pub fn con_function(&mut self, head: &Head) -> Option<Function> {
        let levels = self.pattern_levels(head);
        let own = Vec::from_iter(levels.iter().map(|&p| self.m.level_param(p)));
        let (term, params) = self.con_at(head, &own)?;
        let marks =
            (self.row(head).telescope.iter()).map(|it| it.as_ref().is_some_and(|it| it.instance));
        Some(Function {
            term,
            ty: self.type_of_lemma(self.cx, term)?,
            levels,
            in_brackets: std::iter::repeat_n(false, params).chain(marks).collect(),
        })
    }

    /// If the type computes to a function type whose argument is a term (no dimension, cofibration or proof of one): the domain, and the head form.
    pub fn term_pi(&mut self, ty: Val) -> Option<(Val, Val)> {
        term_pi(self.m, ty)
    }

    /// Opens up to `most` such arguments, each at its value in `settled` or at a new rigid variable (`own` 0), made in order. Also what is left of the type.
    pub fn open_some(
        &mut self,
        mut ty: Val,
        settled: &[Option<Val>],
        most: usize,
    ) -> (Vec<Arg>, Val) {
        let mut args = Vec::new();
        while args.len() < most
            && let Some((dom, pi)) = self.term_pi(ty)
        {
            let (arg, x) = match value_of(settled, args.len()) {
                Some(v) => (Arg::Settled(v), v),
                None => {
                    let (level, x) = self.rigid(dom);
                    let (key, own, ty) = (Key::Rigid(level), 0, dom);
                    (Arg::Open(Var { key, own, ty }), x)
                }
            };
            args.push(arg);
            ty = self.m.pi_cod(pi, x);
        }
        (args, ty)
    }

    /// Opens all such arguments, those with no value at variables that extend `cx`.
    pub fn under_its_arguments(&mut self, cx: Cx, ty: Val, settled: &[Option<Val>]) -> (Cx, Val) {
        each_argument(self.m, (cx, ty), settled, |_, _, _| ())
    }

    /// [`Tc::which_wait`] on the lemma's type with the levels `shown` put in (inferred anew if it has levels; `ty` if that fails). A level counts as open if it is not shown.
    pub fn looked_over(
        &mut self,
        cx: Cx,
        (lemma, mut ty): (&Lemma, Val),
        levels: &[u32],
        settled: &[Option<Val>],
        shown: &[(u32, Level)],
    ) -> Option<Vec<bool>> {
        let shown_as = |p: u32| Some(shown.iter().find(|it| it.0 == p)?.1);
        let open = levels.iter().any(|&p| shown_as(p).is_none());
        if !levels.is_empty() {
            let own = levels
                .iter()
                .map(|&p| shown_as(p).unwrap_or_else(|| self.m.level_param(p)));
            let own = Vec::from_iter(own);
            let term = self.lemma_term(lemma, cx.depth, &own);
            ty = self.infer(cx, term).unwrap_or(ty);
        }
        self.which_wait(cx, ty, settled, open)
    }

    /// Holds each settled value to its argument's type, in order, as far as `settled` goes. One that is not held is marked as waiting, and its argument is
    /// left open, if a level is open or its type names an argument that is open; otherwise the answer is `None`.
    pub fn which_wait(
        &mut self,
        base: Cx,
        mut ty: Val,
        settled: &[Option<Val>],
        a_level_is_open: bool,
    ) -> Option<Vec<bool>> {
        let (mut cx, mut wait) = (base, Vec::new());
        while let Some((dom, pi)) = self.term_pi(ty)
            && let Some(&value) = settled.get(wait.len())
        {
            let held = value.filter(|&v| self.held(cx, v, dom));
            let waits = value.is_some() && held.is_none();
            if waits && self.reading(base, dom).is_some() && !a_level_is_open {
                return None;
            }
            wait.push(waits);
            let x = held.unwrap_or_else(|| {
                let x;
                (cx, x) = self.m.assume(cx, dom);
                x
            });
            ty = self.m.pi_cod(pi, x);
        }
        Some(wait)
    }

    /// Of a path type with both ends: the end at 0, the end at 1, and the family at 0.
    pub fn ends(&mut self, ty: Val) -> Option<(Val, Val, Val)> {
        let ty = self.m.force(ty);
        let View::Ext(1, ..) = self.m.view(ty) else {
            return None;
        };
        let [zero, one] = [Val::ZERO, Val::ONE].map(|r| self.m.run_of(&[r]));
        let (from, to) = (self.m.on_a_face(ty, zero)?, self.m.on_a_face(ty, one)?);
        Some((from, to, self.m.family(ty, zero)))
    }

    /// For each argument, whether it is a premise: it has no value in `settled`, and [`Tc::nothing_depends_on_it`].
    pub fn premises(&mut self, cx: Cx, ty: Val, settled: &[Option<Val>]) -> Vec<bool> {
        premises(self.m, cx, ty, settled)
    }

    /// The same in the call's context. Large sets ask this of every member at every call, so the answer for a definition is found from
    /// its declared type, on a machine aside and at no cost to the call, if nothing is settled.
    pub fn premises_of(&mut self, lemma: &Lemma, ty: Val, settled: &[Option<Val>]) -> Vec<bool> {
        let bare = settled.iter().all(Option::is_none);
        let kept = bare.then(|| self.kept_premises(lemma)).flatten();
        kept.unwrap_or_else(|| self.premises(self.cx, ty, settled))
    }

    /// Whether the text of the codomain names the bound variable, or may (`Terms::rooted`). `pi` is a head form.
    pub fn mentions_its_variable(&mut self, pi: Val) -> bool {
        mentions_its_variable(self.m, pi)
    }

    /// The text does not name it, or the codomains at two new variables convert, by spelling.
    pub fn nothing_depends_on_it(&mut self, cx: Cx, pi: Val) -> bool {
        nothing_depends_on_it(self.m, cx, pi)
    }

    /// The term and its type with 0 for these level parameters.
    pub fn at_level_0(&mut self, cx: Cx, (t, ty): (Tm, Val), levels: &[u32]) -> (Tm, Val) {
        if levels.is_empty() {
            return (t, ty);
        }
        let (zero, ty) = (self.m.level_nat(0), self.m.quote(cx, ty));
        let zeros = Vec::from_iter(levels.iter().map(|&p| (p, zero)));
        let [t, ty] = [t, ty].map(|t| self.with_levels(t, &zeros));
        (t, self.m.eval_in(cx.env, ty))
    }
}
