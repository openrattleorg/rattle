// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Contexts: the values' own, with what the text's names stand for and what holds for the text that is read.

use crate::El;
use antt_tree::finding::Mark;
use antt_tree::syntax::{DeclId, Marks, TmId, Var};
use antt_values as values;
use antt_values::{Name, Subst, Tm, Val};

/// A context. It is persistent: a problem that waits keeps its own. A variable's place is its level.
#[derive(Clone, Copy)]
pub struct Cx {
    pub k: values::Cx,
    names: u32,
    ambient: u32,
}

impl Cx {
    /// Two contexts with one key are one.
    pub fn key(self) -> ([u32; 2], Val) {
        ([self.names, self.ambient], self.k.env.list)
    }
}

/// What a written variable stands for.
#[derive(Clone, Copy)]
pub enum Named {
    /// the entry of this level
    Level(u32),
    /// A term and its type over the first `depth` entries, with no binder of its own: a pattern's variable that a match has solved.
    Term { tm: Tm, ty: Tm, depth: u32 },
    /// out of the text's reach: the subject's name in a case of an `elim` with no motive, by the case's number (matches/)
    Subject(u32),
    /// no name: what is told of the context here, by its number
    Told(u32),
}

impl Named {
    /// The level of the entry, if the name stands for one.
    pub fn entry(self, terms: &values::term::Terms) -> Option<u32> {
        match self {
            Named::Level(l) => Some(l),
            Named::Term { tm, depth, .. } => terms.var(tm).map(|x| depth - 1 - x),
            _ => None,
        }
    }

    /// The term and the type for which the name stands. Its row lies in the chain of `here`, so the first `depth` entries are those under
    /// which it was bound.
    pub fn written(self, m: &mut values::Machine, here: values::Cx) -> Option<[values::At; 2]> {
        let Named::Term { tm, ty, depth } = self else {
            return None;
        };
        let cx = m.outer(here, depth);
        Some([tm, ty].map(|tm| values::At { tm, cx }))
    }
}

/// For goals and refusals alone, with the values' context before it.
#[derive(Clone)]
pub enum Telling {
    Face(Subst),
    Mark(Mark<Tm>),
    /// a written name that hides others and has no entry
    NoEntry(Var),
    /// of the leaf of that number, whose terms are worked out when it is told
    OfALeaf(Mark<Tm>, u32),
}

/// What holds for a stretch of text. A rule that changes it gives the text beneath a context with the new one.
#[derive(Clone, Copy)]
pub struct Ambient {
    /// whose level parameters are in scope
    pub decl: DeclId,
    /// a signature, a shared parameter's type, a `data` or `record` declaration (s4 §4.4)
    pub declared_type: bool,
    /// the innermost candidate variable for look-ups (look.rs)
    pub instances: u32,
    /// how the members of the group and the `where` functions in scope are read (decl.rs, lift.rs)
    pub members: u32,
    /// the match whose recursive calls are served here (matches/)
    pub serving: u32,
    /// the leaf of a match whose body the text is; whether it is read the second time, for the check of clauses
    pub leaf: u32,
    pub second: bool,
    /// the clause in whose statement's context it is read then; 0: where the leaf read it
    pub there: u32,
    /// one more than the local form in whose case the text stands
    pub form: u32,
    /// how many cases hid their subject's name before the recursive call in whose arguments the text stands
    pub compared: u32,
    /// the faces that were assumed (face.rs)
    pub assumed: u32,
    /// the symbols that are assumed (seal.rs)
    pub unfolded: u32,
    /// in the text of an `unfold … in` that is lifted
    pub in_a_form: bool,
    /// one more than the number of the block whose parameters are read; else 0
    pub header: u32,
    /// the text is read once more, for a later name that shares it (seal.rs); 0: it is not
    pub again: u32,
    /// the terms of a `use` line: a look-up takes no private or generated instance
    pub listing: bool,
    /// the name that an `open` line opens, which each use reads again
    pub opens_a_name: bool,
    /// inside an `axiom` statement (or a `mod _` block parameter leading one): tactics, `unfold … in`, and synthesized instance lookups are forbidden
    pub in_axiom_statement: bool,
    /// in the value of a `let` or of a `where` function; in a `where` block
    pub in_a_value: bool,
    pub in_where: bool,
    /// which reading of the innermost `where` function this is: copies of a clause and branches of a face read it again
    pub reading: u32,
    /// what tactics' calls go by (task/)
    pub calls: u32,
    pub copy: u32,
    /// which cases the catch-alls around cover here (seal.rs)
    pub case: u32,
    /// the one in which the innermost `where` function stands
    pub case_outside: u32,
    /// one more than the innermost copy of a local case around (levels.rs)
    pub copied: u32,
    /// a name of a clause that is copied stands for a value with parts
    pub split: bool,
    /// one more than the list of hypotheses that no text names here (hole.rs)
    pub unnamed: u32,
    /// in a term that was read for a host
    pub guest: bool,
    /// one more than the list of variables around the value whose fields are to be strict (seal.rs)
    pub parameters: u32,
}

#[derive(Clone, Copy)]
struct Row {
    outer: u32,
    /// its place in the chain, from 1
    place: u32,
    var: Option<Var>,
    named: Named,
    hint: Name,
    /// the row further out that names the same variable
    hides: u32,
    /// how many entries there are after it
    depth: u32,
    /// it makes the last of them
    binds: bool,
}

/// The chains of names. One chain is laid out, so that a walk down a text finds each name at once.
#[derive(Default)]
pub struct Names {
    rows: Vec<Row>,
    laid: Vec<u32>,
    of_var: Vec<u32>,
    ambients: Vec<Ambient>,
    tellings: Vec<(values::Cx, Telling)>,
}

impl Names {
    pub fn begin(&mut self, vars: usize, root: Ambient) {
        let none = Row {
            outer: 0,
            place: 0,
            var: None,
            named: Named::Level(0),
            hint: Name(0),
            hides: 0,
            depth: 0,
            binds: false,
        };
        self.rows.clear();
        self.rows.push(none);
        self.laid.clear();
        self.laid.push(0);
        self.of_var.clear();
        self.of_var.resize(vars, 0);
        self.tellings.clear();
        self.ambients.clear();
        self.ambients.push(root);
    }

    fn cut(&mut self, len: usize) {
        while self.laid.len() > len {
            let row = self.rows[self.laid.pop().expect("a row") as usize];
            if let Some(x) = row.var {
                self.of_var[x.ix()] = row.hides;
            }
        }
    }

    fn is_laid(&self, at: u32) -> bool {
        self.laid.get(self.rows[at as usize].place as usize) == Some(&at)
    }

    #[inline]
    fn lay(&mut self, at: u32) {
        if !self.is_laid(at) {
            self.lay_anew(at);
        }
    }

    fn lay_anew(&mut self, at: u32) {
        let up = |&r: &u32| Some(self.rows[r as usize].outer);
        let new =
            Vec::from_iter(std::iter::successors(Some(at), up).take_while(|&r| !self.is_laid(r)));
        self.cut(self.rows[at as usize].place as usize + 1 - new.len());
        for r in new.into_iter().rev() {
            self.laid.push(r);
            if let Some(x) = self.rows[r as usize].var {
                self.of_var[x.ix()] = r;
            }
        }
    }

    fn push(
        &mut self,
        outer: u32,
        var: Option<Var>,
        named: Named,
        hint: Name,
        (depth, binds): (u32, bool),
    ) -> u32 {
        self.lay(outer);
        let place = self.rows[outer as usize].place + 1;
        self.cut(place as usize);
        let at = self.rows.len() as u32;
        let hides = var.map_or(0, |x| std::mem::replace(&mut self.of_var[x.ix()], at));
        self.rows.push(Row {
            outer,
            place,
            var,
            named,
            hint,
            hides,
            depth,
            binds,
        });
        self.laid.push(at);
        at
    }

    fn tells(&mut self, cx: Cx, it: Telling) -> u32 {
        let named = Named::Told(self.tellings.len() as u32);
        self.tellings.push((cx.k, it));
        self.rows.push(Row {
            outer: cx.names,
            place: self.rows[cx.names as usize].place + 1,
            var: None,
            named,
            hint: Name(0),
            hides: 0,
            depth: cx.depth(),
            binds: false,
        });
        self.rows.len() as u32 - 1
    }

    pub fn telling(&self, number: u32) -> &(values::Cx, Telling) {
        &self.tellings[number as usize]
    }

    pub fn depth_at(&self, at: u32) -> u32 {
        self.rows[at as usize].depth
    }

    /// How many entries there are before it.
    pub fn depth_before(&self, at: u32) -> u32 {
        let it = self.rows[at as usize];
        it.depth - u32::from(it.binds)
    }

    /// The row of this number: the one before it, and what it says.
    pub fn row(&self, at: u32) -> (u32, Option<Var>, Named, Name) {
        let r = self.rows[at as usize];
        (r.outer, r.var, r.named, r.hint)
    }

    fn find(&mut self, at: u32, x: Var) -> Option<Named> {
        self.lay(at);
        let (mut r, place) = (self.of_var[x.ix()], self.rows[at as usize].place);
        while self.rows[r as usize].place > place {
            r = self.rows[r as usize].hides;
        }
        (r != 0).then(|| self.rows[r as usize].named)
    }
}

/// What a binder is called: by the text, or by a name that no text can use.
#[derive(Clone, Copy)]
pub enum Called {
    Var(Var),
    Hint(Name),
}

impl Cx {
    pub const EMPTY: Cx = Cx {
        k: values::Cx::empty(values::Lenv::NONE),
        names: 0,
        ambient: 0,
    };

    pub fn depth(self) -> u32 {
        self.k.depth
    }

    pub fn last_row(self) -> u32 {
        self.names
    }

    /// The index here of the entry of this level.
    pub fn index(self, level: u32) -> u32 {
        self.k.depth - 1 - level
    }
}

impl El<'_, '_> {
    pub fn empty_cx(&mut self) -> Cx {
        Cx::EMPTY
    }

    /// What is inferred here may decide the arguments of a form's constant, which do not go by its spelling.
    pub fn infers_by_value(&self, cx: Cx) -> bool {
        let here = &self.names.ambients[cx.ambient as usize];
        here.in_a_form || here.in_where || self.lifts.for_a_twin
    }

    pub fn ambient(&self, cx: Cx) -> Ambient {
        self.names.ambients[cx.ambient as usize]
    }

    pub fn with_ambient(&mut self, cx: Cx, change: impl FnOnce(&mut Ambient)) -> Cx {
        let mut it = self.ambient(cx);
        change(&mut it);
        self.names.ambients.push(it);
        let ambient = self.names.ambients.len() as u32 - 1;
        Cx { ambient, ..cx }
    }

    /// The kernel's name of a binder.
    pub fn binder_name(&mut self, called: Called) -> Name {
        match called {
            Called::Var(x) => self.name(self.tree[x].name),
            Called::Hint(name) => name,
        }
    }

    fn entered(&mut self, cx: Cx, k: values::Cx, called: Called) -> Cx {
        let (hint, level) = (self.binder_name(called), Named::Level(cx.depth()));
        let var = match called {
            Called::Var(x) => Some(x),
            Called::Hint(_) => None,
        };
        assert!(self.names.depth_at(cx.names) <= cx.depth());
        let names = self.names.push(cx.names, var, level, hint, (k.depth, true));
        let inner = Cx { k, names, ..cx };
        if let (true, Some(x)) = (self.mode.hovers, var) {
            self.hover(inner, || crate::hover::Noted::Bound(x));
        }
        match var {
            Some(x) if self.tree[x].instance => self.a_candidate(inner, cx.depth()),
            _ => inner,
        }
    }

    /// One more variable of this type, or of 𝕀, 𝔽 or a proof sort.
    pub fn bind(&mut self, cx: Cx, called: Called, ty: Val) -> (Cx, Val) {
        // (a type that is read back from here shows its value, without the `let`s of its text)
        let ty = self.m.open(ty);
        let (k, x) = self.m.assume(cx.k, ty);
        (self.entered(cx, k, called), x)
    }

    /// The same variable as when this context last got one of this type so.
    pub fn bind_again(&mut self, cx: Cx, called: Called, ty: Val) -> (Cx, Val) {
        let ty = self.m.open(ty);
        let (k, x) = self.m.assume_so(cx.k, ty, true);
        (self.entered(cx, k, called), x)
    }

    /// `bind`, of a binder that may be written `_`: it is shown by `hint`.
    pub fn bind_shown(&mut self, cx: Cx, called: Called, hint: Name, ty: Val) -> (Cx, Val) {
        let bound = self.bind(cx, called, ty);
        self.names.rows[bound.0.names as usize].hint = hint;
        bound
    }

    /// A `let`. The value's check has held.
    pub fn define(&mut self, cx: Cx, called: Called, ty: Val, value: Val) -> Cx {
        let k = self.m.define(cx.k, ty, value);
        self.entered(cx, k, called)
    }

    /// The variable stands for this from here on; no entry is made.
    pub fn rename(&mut self, cx: Cx, x: Var, named: Named) -> Cx {
        if let Named::Term { tm, ty, depth } = named {
            let fits = |t| self.m.terms.fits(t, depth);
            assert!(depth <= cx.depth() && fits(tm) && fits(ty));
        }
        let hint = self.name(self.tree[x].name);
        let names = self
            .names
            .push(cx.names, Some(x), named, hint, (cx.depth(), false));
        Cx { names, ..cx }
    }

    /// The context in which the names that were bound from this depth on are out of the text's reach.
    pub fn blind_from(&mut self, cx: Cx, depth: u32) -> Cx {
        let up = |&r: &u32| Some(self.names.rows[r as usize].outer);
        let since = |&r: &u32| self.names.rows[r as usize].depth > depth;
        let rows = Vec::from_iter(std::iter::successors(Some(cx.names), up).take_while(since));
        let outer = rows
            .last()
            .map_or(cx.names, |&r| self.names.rows[r as usize].outer);
        let again = |names, &r: &u32| {
            let it = self.names.rows[r as usize];
            match it.binds || it.var.is_none() {
                true => (self.names).push(names, None, it.named, it.hint, (it.depth, it.binds)),
                false => names,
            }
        };
        let names = rows.iter().rev().fold(outer, again);
        Cx { names, ..cx }
    }

    /// None: nothing has bound it on the way here.
    pub fn named(&mut self, cx: Cx, x: Var) -> Option<Named> {
        self.names.find(cx.names, x)
    }

    /// The context under one clause of a cofibration, or under more symbols.
    pub fn face(&mut self, cx: Cx, s: Subst) -> Cx {
        let (k, names) = (
            self.m.under(cx.k, s),
            self.names.tells(cx, Telling::Face(s)),
        );
        Cx { k, names, ..cx }
    }

    /// The context in which goals and refusals tell that these variables have no entry.
    pub fn with_no_entry(&mut self, cx: Cx, these: &[Var]) -> Cx {
        let these = these.iter().filter(|_| self.tells());
        Vec::from_iter(these).into_iter().fold(cx, |cx, &x| {
            let names = self.names.tells(cx, Telling::NoEntry(x));
            Cx { names, ..cx }
        })
    }

    /// The context with a mark for goals and refusals.
    pub fn mark_cx(&mut self, cx: Cx, mark: Mark<Tm>) -> Cx {
        let names = self.names.tells(cx, Telling::Mark(mark));
        Cx { names, ..cx }
    }

    /// The context for the text `e`.
    #[inline]
    pub fn arrived(&mut self, cx: Cx, e: TmId) -> Cx {
        if !self.tree.marks(e).has(Marks::GUEST) || self.ambient(cx).guest {
            return cx;
        }
        let cx = self.mark_cx(cx, Mark::Guest(e));
        self.with_ambient(cx, |it| it.guest = true)
    }

    pub fn mark_a_leaf(&mut self, cx: Cx, mark: Mark<Tm>, at: u32) -> Cx {
        let names = self.names.tells(cx, Telling::OfALeaf(mark, at));
        Cx { names, ..cx }
    }

    /// The names, the innermost first.
    pub fn names_of(&self, cx: Cx) -> impl Iterator<Item = (Option<Var>, Named, Name)> {
        let rows = &self.names.rows;
        let up = |r: &Row| (r.outer != 0).then(|| rows[r.outer as usize]);
        let first = (cx.names != 0).then(|| rows[cx.names as usize]);
        std::iter::successors(first, up).map(|r| (r.var, r.named, r.hint))
    }

    /// The written variables that `cx` names beyond `outer`, which it extends.
    pub fn named_since(&self, cx: Cx, outer: Cx) -> Vec<Var> {
        let up = |&r: &u32| Some(self.names.rows[r as usize].outer);
        let since = std::iter::successors(Some(cx.names), up).take_while(|&r| r != outer.names);
        since
            .filter_map(|r| self.names.rows[r as usize].var)
            .collect()
    }

    /// The two have bound the same written variables since they parted.
    pub fn named_alike(&self, a: Cx, b: Cx) -> bool {
        let rows = &self.names.rows;
        let named = |mut r: u32| {
            while r != 0 && rows[r as usize].var.is_none() {
                r = rows[r as usize].outer;
            }
            r
        };
        let (mut a, mut b) = (named(a.names), named(b.names));
        while a != b && a != 0 && b != 0 && rows[a as usize].var == rows[b as usize].var {
            (a, b) = (named(rows[a as usize].outer), named(rows[b as usize].outer));
        }
        a == b
    }

    /// A term of the context `from` in one that extends it.
    pub fn weaken(&mut self, tm: Tm, from: Cx, to: Cx) -> Tm {
        let mut last = from.names;
        while last != 0 && !self.names.rows[last as usize].binds {
            last = self.names.rows[last as usize].outer;
        }
        self.names.lay(to.names);
        let [inner, outer] = [to.names, last].map(|r| self.names.rows[r as usize].place);
        let within = outer <= inner && self.names.is_laid(last);
        assert!(within, "a term is moved out of its binders");
        self.m.weaken(values::At { tm, cx: from.k }, to.k)
    }

    /// The names of `cx`, as far as they reach, over other values for its entries, for fewer or for more.
    pub fn with_values(&mut self, cx: Cx, k: values::Cx) -> Cx {
        let shared = self.m.outer(cx.k, cx.depth().min(k.depth));
        assert!(
            self.m.extends(k, shared),
            "the values do not extend the context that is named"
        );
        let mut names = cx.names;
        while self.names.rows[names as usize].depth > k.depth {
            names = self.names.rows[names as usize].outer;
        }
        Cx { k, names, ..cx }
    }

    pub fn eval(&mut self, cx: Cx, t: Tm) -> Val {
        self.m.eval_in(cx.k.env, t)
    }

    /// The value, or a cell for it.
    pub fn later(&mut self, cx: Cx, t: Tm) -> Val {
        self.m.later_in(cx.k.env, t)
    }

    pub fn quote(&mut self, cx: Cx, v: Val) -> Tm {
        self.quote_at(cx, v, Val::NONE)
    }

    pub fn quote_at(&mut self, cx: Cx, v: Val, ty: Val) -> Tm {
        let computed = self.computed_for_a_form(cx, cx.k, v, ty);
        computed.unwrap_or_else(|| self.m.quote_at(cx.k, v, ty))
    }

    /// The arguments of a form's constant do not go by the spelling of what is inferred.
    pub fn computed_for_a_form(
        &mut self,
        cx: Cx,
        k: antt_values::Cx,
        v: Val,
        ty: Val,
    ) -> Option<Tm> {
        self.lifts.for_a_form = self.ambient(cx).in_a_form;
        let found = self.infers_by_value(cx).then(|| self.computed(k, v, ty));
        self.lifts.for_a_form = false;
        found?
    }
}
