// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The findings that are no match's and did not wait, in words.

use super::{Teller, span};
use crate::ast::{Arg, GlobalId, Head, ImplicitBinder, LamBinder, Tm as A, TmRef};
use crate::elab::shows::cubical::Branches;
use crate::elab::shows::error::{self, ElabError, ElabErrorKind as EK};
use crate::elab::shows::kcx::*;
use crate::elab::shows::meta::Undetermined;
use crate::elab::shows::unify::UnifyError;
use crate::elab::shows::{Cx, Elab, KernelRef, ShownMetas, View, view, view_unless_defined};
use crate::matter::boundary_mismatch::ComparedOnAFace as On;
use crate::matter::clauses::{self, UnnamedHypotheses};
use crate::matter::reason::Reason;
use crate::matter::{
    Compared, Matter as M, NamedItem, NotYet, Outstanding, Quoted, ShownTerm, SideIs,
    boundary_mismatch as bm, cannot_infer as ci, constructor_arity as ca,
    depends_on_unadmitted as du, expected_data_type as ed, expected_function_type as ef,
    expected_record as er, expected_type as et, implicit_not_determined as nd,
    implicit_required as ir, internal, kernel_rejected as kr, level_too_large as lt,
    nested_recursion as nr, not_a_signature as ns, not_strictly_positive as sp,
    not_structural as st_, not_yet_supported as ny, numeral_too_large as nt,
    rewrite_needs_path as rp, scope as sc, scrutinee_in_case as si, type_mismatch as tm,
    unsupported as un,
};
use crate::message::Part;
use crate::names;
use crate::scope::GlobalKind;
use crate::span::Span;
use antt_terms::syntax::{Name, RecordId, SortRef, TmId};
use antt_tree::Place;
use antt_tree::finding::parts::{self as p, InACall};
use antt_tree::finding::{self as f, Blank, Finding, Matter, Meets, Meta, Shown, Thing, Why};
use antt_tree::syntax::DeclKind;

type T<'t, 'a, 'g, 'v> = Teller<'t, 'a, 'g, 'v>;

macro_rules! same {
    ($it:expr, $from:ident, $to:ty: $($name:ident),*) => {
        match $it { $(p::$from::$name => <$to>::$name,)* }
    };
}

fn sort(it: p::BinderSort) -> clauses::BinderSort {
    same!(it, BinderSort, clauses::BinderSort: Interval, Cofibrations, Proofs)
}

fn sortless(it: p::Sortless) -> crate::matter::reason::Sortless {
    same!(it, Sortless, crate::matter::reason::Sortless: Pretype, Interval, Cofibrations, Proofs)
}

fn former(it: p::Former) -> clauses::Former {
    same!(it, Former, clauses::Former: Hcom, Com, System, Subtype, ExtensionType, PartialElement)
}

fn not_explicit(it: p::NotExplicit) -> clauses::NotExplicit {
    same!(it, NotExplicit, clauses::NotExplicit: Implicit, Instance, Proofs)
}

pub(super) fn limit(it: f::Limit) -> error::Limit {
    macro_rules! each { ($($n:ident),*) => { match it { $(f::Limit::$n => error::Limit::$n,)* f::Limit::ForAll => error::Limit::Rows } } }
    each!(Steps, Toil, Bytes, Rows, Stack, Ids, Arena, Memory, Body)
}

pub(super) fn meets(it: Meets) -> &'static str {
    match it {
        Meets::LambdasBody => "this λ's body",
        Meets::ClausesBody => "this clause's body",
        Meets::Section => "this section",
        Meets::PathConstructorExpanded => "this path constructor, η-expanded,",
    }
}

/// Where the one type that is shown stands among the refusal's sides.
#[derive(Clone, Copy)]
enum As {
    Neither,
    Expected,
    Actual,
}

/// One of two types.
#[derive(Clone, Copy, PartialEq)]
enum Which {
    Expected,
    Actual,
}

fn n(it: u32) -> usize {
    it as usize
}

impl<'a, 'g, 'v> T<'_, 'a, 'g, 'v> {
    // ---- names

    fn bare(&self, it: Thing) -> NamedItem {
        let instance = matches!(it, Thing::Instance(_) | Thing::Label(_, true));
        self.el
            .label_named(&self.label(it))
            .of_an_instance(instance)
    }

    /// Its text; of a projection's label, without the dot.
    fn label(&self, it: Thing) -> String {
        self.text(it).trim_start_matches('.').to_string()
    }

    fn boxed(&self, it: Thing) -> Box<NamedItem> {
        Box::new(self.bare(it))
    }

    fn all(&self, all: &[Thing]) -> Vec<NamedItem> {
        all.iter().map(|it| self.bare(*it)).collect()
    }

    fn perhaps(&self, it: Option<Thing>) -> Option<NamedItem> {
        it.map(|it| self.bare(it))
    }

    pub(super) fn kernel(&self, it: Thing) -> Option<KernelRef> {
        let Thing::Item(g) = it else { return None };
        Some(self.el.seen.row(GlobalId(g.0)).kernel)
    }

    /// As a term that is printed at the declaration would write it.
    fn as_printed(&self, it: Thing) -> NamedItem {
        match self.kernel(it).and_then(|it| self.el.whole_name_of(it)) {
            Some(whole) => self.el.named_in(&self.root.cx, whole),
            None => self.bare(it),
        }
    }

    fn constructor(&self, it: Thing) -> NamedItem {
        let whole = self.kernel(it).and_then(|it| self.el.whole_name_of(it));
        match self.kernel(it).zip(whole) {
            Some((KernelRef::Con(c), whole)) => self.el.constructor_named(None, (c, whole)),
            _ => self.bare(it),
        }
    }

    pub(super) fn sort_of(&self, c: GlobalId) -> String {
        let row = self.el.seen.row(c);
        match row.kind {
            GlobalKind::Con { sort } => self.el.seen.row(sort).name.to_string(),
            _ => row.name.to_string(),
        }
    }

    fn declared(&self) -> nr::Declared {
        let (tree, root) = (self.tree, self.tree.root());
        let all = match tree[root].kind {
            DeclKind::Mutual(all) => tree[all].to_vec(),
            _ => vec![root],
        };
        nr::Declared(all.into_iter().map(|d| self.bare(Thing::Decl(d))).collect())
    }

    fn of_the_module(&self, it: Thing) -> NamedItem {
        let (prefix, name) = (self.el.seen.prefix(), self.text(it));
        let module = prefix.strip_suffix('.').filter(|it| !it.is_empty());
        let whole = format!("{prefix}{}", self.declared_as(it));
        NamedItem::made(
            Some(&whole),
            module,
            names::written(&name).into_owned(),
            false,
        )
    }

    fn record(&self, it: Thing) -> Option<RecordId> {
        match self.kernel(it)? {
            KernelRef::Record(id) => Some(id),
            _ => None,
        }
    }

    fn private_fields(&self, record: Thing) -> Vec<NamedItem> {
        let Some(id) = self.record(record) else {
            return Vec::new();
        };
        let (el, fields) = (&*self.el, self.el.record_read(id).expect("admitted").fields);
        let hidden = (0..fields.len()).filter(|k| el.field_is_hidden(id, *k));
        el.fields_as_data(&Vec::from_iter(
            hidden.map(|k| el.terms().field(fields, k).0),
        ))
    }

    fn undetermined(&mut self, it: Meta) -> Undetermined {
        match it {
            Meta::Blank(b) => Undetermined::Meta(self.meta(b)),
            Meta::Level(k) => Undetermined::Level(self.level_meta(k)),
        }
    }

    // ---- text

    fn text_at(&mut self, at: Place) -> Option<TmRef> {
        let found = self.node(at);
        self.lacks |= found.is_none();
        found
    }

    fn quoted(&mut self, at: Place) -> Quoted {
        match self.node(at) {
            Some(node) => self.el.quoted(node),
            None => self.el.quoted_span(span(at)),
        }
    }

    /// The digits or the quoted text of the literal at this place.
    fn literal(&mut self, at: Place) -> String {
        match self.node(at).map(|it| self.el.ast.get(it)) {
            Some(A::Numeral(it) | A::Text(it)) => it.to_string(),
            Some(A::Dim(crate::ast::Dim::One)) => "1".into(),
            _ => "0".into(),
        }
    }

    /// The constructor's call at this place: its node, the candidates, the name as written.
    fn call(&mut self, at: Place) -> (Option<TmRef>, Vec<GlobalId>, String) {
        let Some(e) = self.text_at(at) else {
            return (None, Vec::new(), "?".into());
        };
        (Some(e), self.el.con_candidates(e), self.el.con_head(e).0)
    }

    /// Of the one candidate: its name, explicit fields and dimensions, and the explicit arguments written.
    fn counts(&mut self, at: Place) -> (NamedItem, usize, usize, usize) {
        let (e, candidates, name) = self.call(at);
        let (Some(e), Some(c)) = (e, candidates.first()) else {
            return (self.el.named_so(&name, None), 0, 0, 0);
        };
        let row = self.el.seen.row(*c);
        let dims = match row.kernel {
            KernelRef::Con(c) => (self.el.data_read(c.data)).map_or(0, |d| d.con(c).dims as usize),
            _ => 0,
        };
        let fields = row.telescope.iter().filter(|it| it.is_none()).count();
        let named = self.el.named_bare(row.name, None);
        (named, fields, dims, self.el.con_written_explicit(e))
    }

    // ---- terms

    fn both(&mut self, it: Shown) -> (Cx, Val) {
        (self.cx(it), self.val(it))
    }

    fn part(&mut self, it: Shown) -> Part {
        let (cx, v) = self.both(it);
        self.el.show_val(&cx, self.st, &v)
    }

    fn part_tm(&mut self, it: Shown) -> Part {
        let (cx, t) = (self.cx(it), self.tm(it));
        self.el.show_tm(&cx, self.st, t)
    }

    fn term_tm(&mut self, it: Shown) -> ShownTerm {
        ShownTerm::of(&self.part_tm(it))
    }

    fn whole(&mut self, it: Shown) -> ShownTerm {
        let (cx, v) = self.both(it);
        self.el.shown_whole(&cx, self.st, v)
    }

    /// `it` without its last argument, if that is explicit, the variable `k`, and named nowhere else.
    fn short_of(&self, cx: &Cx, it: TmId, k: u32) -> Option<TmId> {
        use antt_terms::syntax::{Ix, Tm};
        let ts = self.el.terms();
        let Tm::App(f, x) = ts.get(it) else {
            return None;
        };
        let (mut head, mut place, mut named) = (f, 0, false);
        while let Tm::App(g, _) = ts.get(head) {
            (head, place) = (g, place + 1);
        }
        let explicit = match ts.get(head) {
            Tm::Var(_) | Tm::OutS(_) => true,
            Tm::Def(d, _) => (self
                .el
                .seen
                .row_of_kernel(&[KernelRef::Def(d), KernelRef::Sealed(d)]))
            .is_some_and(|row| row.telescope.get(place).is_none_or(Option::is_none)),
            _ => false,
        };
        let depth = cx.lvl().0;
        crate::elab::derived::free_levels(ts, f, depth, &mut |l| named |= l == depth - 1 - k);
        (explicit && !named && ts.get(x) == Tm::Var(Ix(k))).then_some(f)
    }

    fn only_lines(&mut self, ty: impl Into<Option<Shown>>) -> Option<clauses::OnlyLines> {
        let t = self.tm(ty.into()?);
        crate::elab::shows::only_lines(self.el.terms(), t)
    }

    fn level_shown(&self, it: f::ShownLevel) -> crate::matter::ShownLevel {
        self.el.level_as_written(&self.level(it))
    }

    fn data_type(&mut self, it: Shown) -> Option<SortRef> {
        let v = self.both(it).1;
        match view(self.st, v) {
            View::Data { sort, .. } => Some(sort),
            _ => None,
        }
    }

    fn holds(&mut self, face: Shown) -> bool {
        let (cx, face) = (self.cx(face), self.tm(face));
        let phi = self.el.cof_val(&cx, self.st, face);
        cx.k.entails(self.st, phi)
    }

    /// `ty` without its subtypes and the proofs that it takes.
    fn opened(&mut self, cx: &Cx, mut ty: Val) -> Val {
        loop {
            ty = match view(self.st, ty) {
                View::SubTy(sub) => sub[0],
                View::Pi { dom, cod, .. } => match view(self.st, dom) {
                    View::PrfType(phi) if cx.k.entails(self.st, phi) => {
                        self.st.inst(cod, Val::STAR)
                    }
                    _ => return ty,
                },
                _ => return ty,
            }
        }
    }

    // ---- the shapes of refusals

    fn open<F: Into<M>>(
        &mut self,
        at: Span,
        b: Blank,
        finding: impl FnOnce(Box<clauses::Undetermined>) -> F,
    ) -> ElabError {
        let m = self.meta(b);
        self.el.finds_undetermined(m, at, finding)
    }

    fn rests(&self, at: Span, on: &str, finding: du::Finding) -> ElabError {
        self.el.finds_to_rest_on(at, on, || finding)
    }

    /// One type is shown; `stuck`: with what its head waits on.
    fn one<F: Into<M>>(
        &mut self,
        at: Span,
        ty: Shown,
        (stuck, side): (bool, As),
        finding: impl FnOnce(ShownTerm, Reason) -> F,
    ) -> ElabError {
        let (cx, v) = self.both(ty);
        let (shown, metas) = self.el.shown(&cx, self.st, &v, false);
        let mut why = self.el.whose(&metas);
        if stuck {
            let base = self.opened(&cx, v);
            why = why.then(self.el.waits_on(&cx, self.st, base));
        }
        let refusal = why.finds(at, |reason| finding(ShownTerm::of(&shown), reason));
        match side {
            As::Neither => refusal,
            As::Expected => refusal.with_sides(Some(shown), None),
            As::Actual => refusal.with_sides(None, Some(shown)),
        }
    }

    /// What the core has computed was too dear to compute again: the refusal is told plainly.
    fn gave_up(&mut self, at: Span) -> ElabError {
        self.lacks = true;
        ElabError::internal(at, "")
    }

    /// Of the text around the place.
    fn who_shares(&self, at: Place) -> ny::ReadAgain {
        use antt_tree::syntax::{DeclId, Tm as Text, TmId as Node};
        let (tree, holds) = (self.tree, |e| span(self.tree.at(e)).covers(span(at)));
        let names = |e| matches!(tree[Node::new(e)], Text::Pi(all, _) if tree[all].iter().any(|it| it.vars.len() > 1 && holds(it.ty)));
        let shared = |d| match tree[DeclId::new(d)].kind {
            DeclKind::Data { cons, .. } => tree[cons].iter().filter(|it| holds(it.ty)).count() > 1,
            _ => false,
        };
        match () {
            _ if (0..tree.tms()).any(names) => ny::ReadAgain::ForEachName,
            _ if (0..tree.decls()).any(shared) => ny::ReadAgain::ForEachConstructor,
            _ if at.end <= tree[tree.root()].name.at.start => ny::ReadAgain::ForEachDeclaration,
            _ => ny::ReadAgain::ForEachName,
        }
    }

    /// The place is that of a case of an `elim`.
    fn is_a_case(&self, at: Span) -> bool {
        let its = |it: &'_ A| matches!(it, A::Elim { cases, .. } if cases.iter().any(|c| c.con_span.start == at.start));
        self.el.ast.terms().any(its)
    }

    /// A record type is shown with its fields.
    fn by_fields<F: Into<M>>(
        &mut self,
        at: Span,
        ty: Shown,
        finding: impl FnOnce(ShownTerm, Vec<NamedItem>, Reason) -> F,
    ) -> (ElabError, Part) {
        let (cx, v) = self.both(ty);
        let base = self.opened(&cx, v);
        let head = self.st.head_in_a_share(base);
        let Some(tele) = self.st.record_tele(head) else {
            return (self.gave_up(at), self.el.show_val(&cx, self.st, &v));
        };
        let finding = |_: &Elab<'a>, of, fields, reason| finding(of, fields, reason);
        (self.el).refused_by_the_fields_of(&cx, self.st, (&v, &tele), at, finding)
    }

    /// Two types were found to differ. `shown`: which is read back first; `said`: whose blanks are explained first.
    fn differ<F: Into<M>>(
        &mut self,
        at: Span,
        [expected, actual]: [Shown; 2],
        why: Option<&Why>,
        (shown, said, sides): (Which, Which, bool),
        finding: impl Fn(ShownTerm, ShownTerm, Reason) -> F,
    ) -> ElabError {
        let ((cx, e), a) = (self.both(expected), self.val(actual));
        let why = why.map(|it| self.why_of(it, [expected, actual]));
        let [(want, of_want), (got, of_got)] = match shown {
            Which::Expected => self.el.show_two_vals_metas(&cx, self.st, &e, &a),
            Which::Actual => {
                let [got, want] = self.el.show_two_vals_metas(&cx, self.st, &a, &e);
                [want, got]
            }
        };
        let (mut metas, more) = match said {
            Which::Expected => (of_want, of_got),
            Which::Actual => (of_got, of_want),
        };
        metas.extend(more);
        let why = self.because(why.as_ref(), &metas);
        let refuse = |why: error::Legend| {
            let (e, a) = (ShownTerm::of(&want), ShownTerm::of(&got));
            let refusal = why.finds(at, |reason| finding(e, a, reason));
            match sides {
                true => refusal.with_sides(Some(want.clone()), Some(got.clone())),
                false => refusal,
            }
        };
        (self.el).noting_what_has_holes(&cx, self.st, &metas, (None, [a, e]), why, refuse)
    }

    fn because(&self, why: Option<&UnifyError>, metas: &ShownMetas) -> error::Why {
        match why {
            Some(why) => self.el.because_and_whose(why, metas),
            None => self.el.whose(metas).into(),
        }
    }

    /// By `two_types`. With no `why`, a binder does not fit its place. Whether a blank and a binder that no text names are shown.
    /// Records the two types, so that the session tells what they compute to.
    fn misfit<F: Into<M>>(
        &mut self,
        at: Span,
        [expected, actual]: [Shown; 2],
        why: Option<&Why>,
        finding: impl Fn(ShownTerm, ShownTerm, Reason) -> F,
    ) -> (ElabError, bool) {
        use crate::matter::{Compared, SideIs};
        let ((cx, e), a) = (self.both(expected), self.val(actual));
        let (want, got, metas) = self.el.two_types(&cx, self.st, &e, &a, at, false);
        let escapes = !metas.is_empty() && !metas.not_in_scope.is_empty();
        let (types, are) = (Compared::Types, [SideIs::Expected, SideIs::Found]);
        let texts = [want.print(), got.print()];
        let sides = [0, 1].map(|k| (are[k].words(), &*texts[k]));
        (self.el).compute_sides_later(
            &cx,
            self.st,
            at,
            types.words(),
            sides,
            &metas.printed,
            [e, a],
        );
        self.el.the_sides_are(types, are);
        let refuse = |why: error::Legend| {
            why.finds(at, |it| {
                finding(ShownTerm::of(&want), ShownTerm::of(&got), it)
            })
        };
        let Some(why) = why.map(|it| self.why(it, Some(expected))) else {
            return (refuse(self.el.whose(&metas)), escapes);
        };
        let why = self.el.because_and_whose(&why, &metas);
        let refuse = |why| refuse(why).with_sides(Some(want.clone()), Some(got.clone()));
        let compared = (None, [a, e]);
        let refusal = (self.el).noting_what_has_holes(&cx, self.st, &metas, compared, why, refuse);
        (refusal, escapes)
    }

    fn together(&mut self, [a, b]: [Shown; 2]) -> (Part, Part, error::Legend) {
        let ((cx, a), b) = (self.both(a), self.val(b));
        let [(a, mut metas), (b, more)] =
            (self.el).shown_together(&cx, self.st, None, [&a, &b], false, false);
        metas.extend(more);
        (a, b, self.el.whose(&metas))
    }

    /// A premise of `vin`, `vproj` or a pair at a composite type. `printed`: definitions with holes among the two are named.
    fn premise<F: Into<M>>(
        &mut self,
        at: Span,
        [ty, got, want]: [Shown; 3],
        (why, printed): (&Why, bool),
        finding: impl Fn(ShownTerm, ShownTerm, Reason) -> F,
    ) -> ElabError {
        let ((cx, g), w, ty) = (self.both(got), self.val(want), self.val(ty));
        let why = self.why(why, Some(got));
        let [(got, mut shown), (want, more)] =
            (self.el).shown_together(&cx, self.st, None, [&g, &w], false, false);
        shown.extend(more);
        let why = self.el.because(&why);
        let why = self.el.and_whose(why, &shown);
        let (shown, values) = match printed {
            true => (shown, [g, w]),
            false => (ShownMetas::default(), [w, g]),
        };
        let refuse = |why: error::Legend| {
            why.finds(at, |it| {
                finding(ShownTerm::of(&got), ShownTerm::of(&want), it)
            })
        };
        (self.el).noting_what_has_holes(&cx, self.st, &shown, (Some(ty), values), why, refuse)
    }

    /// The innermost entries of `cx`, but for proofs.
    pub(super) fn innermost(&mut self, cx: &Cx, how_many: u32) -> Vec<Val> {
        let all = (0..how_many.min(cx.k.lvl().0))
            .rev()
            .map(|i| cx.k.value(self.st, i));
        all.filter(|v| *v != Val::STAR).collect()
    }

    /// Their names, and whether each is a dimension.
    fn unwritten(&mut self, cx: &Cx, how_many: u32) -> Vec<(String, bool)> {
        let all = self.innermost(cx, how_many).into_iter();
        let name = |v| {
            (
                self.el.show_val(cx, self.st, &v).print().into_text(),
                v.tag() == antt_values::Tag::Dim,
            )
        };
        all.map(name).collect()
    }

    /// `cx` on the face, which is one clause.
    fn on_face(&mut self, cx: Cx, face: Shown) -> Cx {
        let (outer, face) = (self.cx(face), self.tm(face));
        let phi = self.el.cof_val(&outer, self.st, face);
        match self.el.branches(&cx, self.st, phi) {
            Branches::Split(mut one) if one.len() == 1 => cx.with_kernel(one.remove(0).1),
            _ => cx,
        }
    }

    /// Where a part meets the earlier one: its own equations, and these before the earlier one's.
    pub(super) fn meeting(&mut self, face: Shown, earlier: Shown) -> [Val; 2] {
        let (cx, phi, psi) = (self.cx(face), self.tm(face), self.tm(earlier));
        let [phi, psi] = [phi, psi].map(|it| self.el.cof_val(&cx, self.st, it));
        let mut clause = |phi: Val| match self.el.branches(&cx, self.st, phi) {
            Branches::Split(mut one) if one.len() == 1 => Some(one.remove(0)),
            _ => None,
        };
        let (Some((both, _)), Some((_, there))) = (clause(phi), clause(psi)) else {
            return [phi, phi];
        };
        let own = Vec::from_iter(both.0.into_iter().filter(|it| !there.entails(self.st, *it)));
        let both = (own.iter().rev()).fold(psi, |rest, it| self.st.both(*it, rest));
        let both = match self.el.branches(&cx, self.st, both) {
            Branches::Split(one) if one.len() == 1 => self.st.all_of(&one[0].0.0),
            _ => phi,
        };
        [
            if own.is_empty() {
                both
            } else {
                self.st.all_of(&own)
            },
            both,
        ]
    }

    fn formula(&mut self, cx: &Cx, it: Val) -> Face {
        let read = self.el.read_back_a_formula(cx, self.st, it);
        let (_, part, unnamed) = (self.el).show_formula_read_back(cx, cx, self.st, &read);
        (part, unnamed)
    }

    /// The binder of the tube whose body stands at `at`, if the text names it.
    pub(super) fn binder_of_a_tube(&mut self, at: Place) -> Option<crate::token::TokIx> {
        let body = self.node(at);
        let its = |node: &A| match node {
            A::Hcom { tubes, .. } | A::Com { tubes, .. } => {
                (tubes.iter().find(|it| Some(it.body) == body)).map(|it| it.dim)
            }
            _ => None,
        };
        (self.el.ast.terms().find_map(its)).filter(|j| self.el.text(*j) != "_")
    }

    /// Where the tube whose body stands at `at` starts: `j = r` by its binder, or `r`.
    fn start(&mut self, at: Place, r: Shown) -> ShownTerm {
        let ((cx, start), binder) = (self.both(r), self.binder_of_a_tube(at));
        let Some(j) = binder.filter(|_| start.tag() == antt_values::Tag::Dim) else {
            return ShownTerm::of(&self.el.show_val(&cx, self.st, &start));
        };
        let cx = cx.bind_id(
            self.st,
            self.el.name(j),
            self.el.binder_id(j),
            Val::INTERVAL,
        );
        let j = self.el.last_entry(&cx, self.st);
        let face = self.st.m.equation(j, start);
        let read = (self.el).read_back_a_formula(&cx, self.st, face);
        ShownTerm::of(&self.el.show_formula_read_back(&cx, &cx, self.st, &read).1)
    }

    fn face(&mut self, face: Shown, shown_in: Option<&Cx>) -> Face {
        let (cx, t) = (self.cx(face), self.tm(face));
        let phi = self.el.cof_val(&cx, self.st, t);
        let read = self.el.read_back_a_formula(&cx, self.st, phi);
        let shown_in = shown_in.unwrap_or(&cx);
        let (_, part, unnamed) = (self.el).show_formula_read_back(&cx, shown_in, self.st, &read);
        (part, unnamed)
    }

    /// Two parts of one former, or a tube and the cap, differ on `face`.
    fn parts(
        &mut self,
        at: Span,
        (face, earlier): (Shown, Option<Shown>),
        (ty, [got, want]): (Option<Shown>, [Shown; 2]),
        (why, are): (&Why, [SideIs; 2]),
        finding: impl Fn(ShownTerm, [ShownTerm; 2], UnnamedHypotheses, Reason) -> bm::Finding,
    ) -> ElabError {
        let ((cx, g), w, ty) = (self.both(got), self.val(want), ty.map(|it| self.val(it)));
        let cx = self.on_face(cx, face);
        let why = self.why(why, Some(got));
        let (face, of_the_face) = match earlier {
            Some(earlier) => {
                let (outer, [_, both]) = (self.cx(face), self.meeting(face, earlier));
                self.formula(&outer, both)
            }
            None => self.face(face, None),
        };
        let compared = match are.clone() {
            [SideIs::ThisPartOf { former }, SideIs::TheCap] => Some(On::PartAndTheCap { former }),
            [_, SideIs::EarlierPartOf { former }] => Some(On::PartAndAnEarlierPart { former }),
            _ => None,
        };
        let _printing = compared.map(|it| self.printing(at, &face, it));
        let [(got, mut shown), (want, more)] =
            (self.el).show_two_vals_metas_capped(&cx, self.st, ty, &g, &w);
        shown.extend(more);
        shown.after_what_no_text_names(of_the_face);
        shown.tells_of_its_hypotheses_apart();
        let why = self.el.because_and_whose(&why, &shown);
        let unnamed = self.sides_later(&cx, at, (&got, &want), are, &shown, [g, w]);
        let refuse = |why: error::Legend| {
            let sides = [ShownTerm::of(&got), ShownTerm::of(&want)];
            let found = |it| finding(ShownTerm::of(&face), sides, unnamed.clone(), it);
            Elab::with_unnamed_hyps(why.finds(at, found), &shown.unnamed_hyps)
        };
        (self.el).noting_what_has_holes(&cx, self.st, &shown, (ty, [g, w]), why, refuse)
    }

    /// A limit that is met while this lives leaves the refusal its kind, place and face.
    fn printing(&self, at: Span, face: &Part, compared: On) -> crate::elab::DecidingGuard {
        self.el.deciding(|| crate::elab::FailedFace {
            face: face.clone(),
            compared,
            at,
            steps: self.st.steps(),
        })
    }

    fn sides_later(
        &mut self,
        cx: &Cx,
        at: Span,
        (got, want): (&Part, &Part),
        are: [SideIs; 2],
        shown: &ShownMetas,
        values: [Val; 2],
    ) -> UnnamedHypotheses {
        let texts = (got.print(), want.print());
        let sides = [(are[0].words(), &*texts.0), (are[1].words(), &*texts.1)];
        let what = Compared::Values.words();
        (self.el).compute_sides_later(cx, self.st, at, what, sides, &shown.printed, values);
        self.el.the_sides_are(Compared::Values, are);
        let each = shown.unnamed_hyps.iter();
        UnnamedHypotheses(each.map(|h| self.el.named_bare(h, None)).collect())
    }

    /// The binders that stand between a cube's last dimension, the innermost entry of `cx`, and the body at `at`.
    fn further_binders(&mut self, cx: &Cx, at: Place, what: Meets) -> Vec<LamBinder> {
        let innermost = |it: &(u32, crate::ast::BinderId)| it.0 + 1 == cx.lvl().0;
        let last = cx.names_by_level().into_iter().find(innermost);
        let (Some(body), Some((_, last))) = (self.node(at), last) else {
            return Vec::new();
        };
        let el = &*self.el;
        let after = |all: Vec<LamBinder>| {
            let is_it = |b: &LamBinder| b.bound().is_some_and(|tok| el.binder_id(tok) == last);
            let k = all.iter().position(is_it)?;
            Some(all[k + 1..].to_vec())
        };
        let found = match what {
            Meets::LambdasBody => el.ast.terms().find_map(|node| match node {
                A::Lam(binders, under) => {
                    let (all, its) = el.ast.whole_lambda(binders, *under, false);
                    (its == body).then(|| after(all)).flatten()
                }
                _ => None,
            }),
            _ => self.back.decls.iter().find_map(|d| {
                use crate::ast::{ArgPat, Pat};
                let crate::scope::ScopedKind::Function { clauses, .. } = &d.kind else {
                    return None;
                };
                let its = |c: &&crate::scope::Clause| c.body == body && std::ptr::eq(&d.ast, el.ast);
                let crate::scope::ClauseLhs::Patterns { pats, .. } = &clauses.iter().find(its)?.lhs
                else {
                    return None;
                };
                let is_it = |q: &ArgPat| matches!(q, ArgPat::Explicit(Pat::Var(t) | Pat::Anon(t)) if el.binder_id(*t) == last);
                let k = pats.iter().position(is_it)?;
                let one = |q: &ArgPat| match q {
                    ArgPat::Explicit(Pat::Var(t)) => Some(LamBinder::Name(*t)),
                    ArgPat::Explicit(Pat::Anon(t)) => Some(LamBinder::Anon(*t)),
                    _ => None,
                };
                pats[k + 1..].iter().map(one).collect()
            }),
        };
        found.unwrap_or_default()
    }

    /// A term differs from what its type requires on a face. `cube`: what meets an extension type's boundary, and the binders that no text writes.
    fn off_its_boundary(
        &mut self,
        at: Place,
        cube: Option<(Meets, u32)>,
        [face, ty, got, want]: [Shown; 4],
        why: &Why,
    ) -> ElabError {
        let ((cx, g), w, ty) = (self.both(got), self.val(want), self.val(ty));
        let unwritten = cube.map_or(0, |it| it.1);
        let binders = self.unwritten(&cx, unwritten);
        let cx = self.on_face(cx, face);
        let (why, depth) = (self.why(why, Some(got)), cx.lvl().0);
        let escapes = match &why {
            UnifyError::Scope { meta, variable } if unwritten > 0 => {
                let site = self.el.metas.entry(*meta).origin.site();
                variable.1 >= depth - unwritten && at.start <= site.start && site.end <= at.end
            }
            _ => false,
        };
        let further = match cube {
            Some((what @ (Meets::LambdasBody | Meets::ClausesBody), _)) => {
                self.further_binders(&cx, at, what)
            }
            _ => Vec::new(),
        };
        let moved = (self.el).at_the_further_binders(&cx, self.st, &further, ty, [g, w]);
        let at = span(at);
        let (cx, ty, values) = moved.unwrap_or((cx, ty, [g, w]));
        let (face, of_the_face) = self.face(face, cube.map(|_| &cx));
        let compared = cube.map_or(On::TermAndTheFacesOfItsSubtype, |(what, _)| {
            let what = crate::elab::shows::what_meets_a_boundary(meets(what));
            On::WhatMeetsTheBoundaryOfItsExtensionType { what }
        });
        let _printing = self.printing(at, &face, compared);
        let [(got, mut shown), (want, more)] =
            (self.el).show_two_vals_metas_capped(&cx, self.st, Some(ty), &values[0], &values[1]);
        shown.extend(more);
        shown.after_what_no_text_names(of_the_face);
        let why = self.el.because(&why);
        let told = |it: &&crate::elab::shows::NotInScope| {
            let printed = names::shown(&it.name);
            !binders.iter().any(|(name, _)| *name == printed)
        };
        let left = Vec::from_iter(shown.not_in_scope.iter().filter(told).cloned());
        shown.not_in_scope = left.into();
        shown.tells_of_its_hypotheses_apart();
        let why = self.el.and_whose(why, &shown);
        let are = [SideIs::Found, SideIs::Required];
        let unnamed = self.sides_later(&cx, at, (&got, &want), are, &shown, values);
        let mut places = Vec::new();
        error::beneath_unwritten(&binders, &mut places);
        let one = |(name, dimension): &(String, bool)| clauses::UnwrittenBinder {
            name: self.el.named_so(name, None),
            dimension: *dimension,
        };
        let beneath = (!binders.is_empty())
            .then(|| Box::new(clauses::Beneath(binders.iter().map(one).collect())));
        let refuse = |why: error::Legend| {
            let [face, g, w] = [&face, &got, &want].map(ShownTerm::of);
            let (unnamed, waited) = (unnamed.clone(), None);
            let found = |reason| match cube {
                Some((what, _)) => bm::Finding::DiffersFromTheBoundaryOfItsExtensionType {
                    beneath: beneath.clone(),
                    face,
                    what: Box::new(crate::elab::shows::what_meets_a_boundary(meets(what))),
                    got: g,
                    want: w,
                    unnamed,
                    reason,
                    waited,
                },
                None => bm::Finding::DiffersFromTheFacesOfItsSubtype {
                    face,
                    got: g,
                    want: w,
                    unnamed,
                    reason,
                    waited,
                },
            };
            let sides = [(SideIs::Found, &got), (SideIs::Required, &want)];
            let mut refusal =
                (why.finds(at, found)).beginning_with_where_they_differ(Compared::Values, sides);
            refusal.related.extend(places.iter().cloned());
            if escapes {
                refusal.hint(" — a blank here cannot use a binder that the text leaves out: write a λ that binds it".to_string());
            }
            Elab::with_unnamed_hyps(refusal, &shown.unnamed_hyps)
        };
        (self.el).noting_what_has_holes(&cx, self.st, &shown, (Some(ty), values), why, refuse)
    }

    /// Of the λ that is refused at `binder`: how many names it has bound, and how many are left.
    fn names_of_a_lambda(&self, at: Place, binder: &p::AtBinder, bound: u32) -> (usize, usize) {
        use antt_tree::syntax::{LamBinder as B, Tm, TmId};
        let tree = self.tree;
        let names = |k: TmId| {
            let Tm::Lam(binders, _) = tree[k] else {
                return None;
            };
            let each = |it: &B| match *it {
                B::Var(x) | B::Implicit(_, x) => vec![Some(x)],
                B::Typed(xs, _) => tree[xs].iter().copied().map(Some).collect(),
                B::Pattern(..) => vec![None],
            };
            let all = Vec::from_iter(tree[binders].iter().flat_map(each));
            let nth = match *binder {
                p::AtBinder::Name { written } => {
                    (all.iter()).position(|x| x.map(Thing::Var) == Some(written))?
                }
                _ if tree.at(k) != at
                    || self
                        .in_hand
                        .is_some_and(|e| e != k && matches!(tree[e], Tm::Lam(..))) =>
                {
                    return None;
                }
                _ => all.iter().take(n(bound) + 1).rposition(Option::is_none)?,
            };
            Some((nth, all.len() - nth))
        };
        ((0..tree.tms()).map(TmId::new).find_map(names)).unwrap_or((n(bound), 1))
    }

    fn skeleton_of(&mut self, d: antt_tree::syntax::DeclId) -> Vec<Option<ImplicitBinder>> {
        let scoped = self.back.decls[d.ix()];
        let crate::scope::ScopedKind::Function { ty, .. } = &scoped.kind else {
            return Vec::new();
        };
        let around = self.el.in_arena(&scoped.ast);
        let skeleton = self.el.skeleton(*ty);
        self.el.back_to(around);
        skeleton
    }

    fn or_a_lambda(&mut self, at: Place, mut refusal: ElabError) -> ElabError {
        let c = self.call(at).2;
        refusal.hint(format!(" — `{c}` without all its arguments has only the type that its declaration gives it: for this type, write a λ that gives it its missing arguments and dimensions"));
        refusal
    }

    /// What a constructor's rule peels off `ty`.
    fn peeled(&mut self, ty: Shown) -> Peeled {
        let (outer, whole) = self.both(ty);
        let (mut cx, mut ty, mut terms, mut cubes) = (outer.clone(), whole, Vec::new(), Vec::new());
        loop {
            let (el, st) = (&*self.el, &mut *self.st);
            match view(st, ty) {
                View::Pi { name, dom, cod } => {
                    match view_unless_defined(st, dom) {
                        View::IType => cubes.push(false),
                        View::CofType | View::PrfType(_) => break,
                        _ if !cubes.is_empty() => break,
                        _ => terms.push(name),
                    }
                    cx = cx.bind_hidden(st, name, dom);
                    let x = el.last_entry(&cx, st);
                    ty = st.inst(cod, x);
                }
                View::Ext(node) => {
                    cubes.push(st.is_a_type_of_paths(node));
                    let mut is = Vec::new();
                    for name in st.ext_names(node) {
                        cx = cx.bind_hidden(st, name, Val::INTERVAL);
                        is.push(el.last_entry(&cx, st));
                    }
                    ty = st.dims(node, &is);
                }
                _ => break,
            }
        }
        Peeled {
            outer,
            whole,
            cx,
            reached: ty,
            terms,
            cubes,
        }
    }

    /// How the arguments of the call at `at` lie on the fields of the point constructor `c`.
    fn laid(&mut self, at: Place, c: Thing) -> Laid {
        let (mut it, mut args, mut next) = (Laid::default(), Vec::new(), self.text_at(at));
        while let Some(e) = next.take() {
            match self.el.ast.get(e) {
                A::App(f, arg) => {
                    args.insert(0, Some(arg.clone()));
                    next = Some(*f);
                }
                A::OpApp { args: operands, .. } => {
                    args.splice(0..0, operands.iter().map(|a| a.map(Arg::Explicit)));
                }
                _ => {}
            }
        }
        let Thing::Item(c) = c else { return it };
        let fields = self.el.seen.row(GlobalId(c.0)).telescope;
        (it.fields, it.args) = (fields.len(), args.len());
        let mut args = args.iter().peekable();
        for (k, field) in fields.iter().enumerate() {
            match (field, args.peek()) {
                (Some(x), Some(Some(Arg::Named(label, _)))) if self.el.fits(*label, x) => {
                    it.written += 1;
                }
                (Some(_), _) => {
                    it.left_out += 1;
                    continue;
                }
                (None, Some(None)) => it.open.push(k),
                (None, Some(_)) => it.written += 1,
                (None, None) => {
                    it.missing = Some(k);
                    break;
                }
            }
            args.next();
        }
        it
    }

    /// The hint that binders fill implicit fields too; `field`: the one that was refused.
    fn at_a_missing_field(
        &mut self,
        at: Place,
        c: Thing,
        field: usize,
        no: ElabError,
    ) -> ElabError {
        match (self.laid(at, c).missing, self.node(at), c) {
            (Some(first), Some(e), Thing::Item(c)) if first <= field => {
                (self.el).at_a_missing_field(no, (GlobalId(c.0), e), first..=field)
            }
            _ => no,
        }
    }

    fn bound(&self, names: &[Name]) -> tm::Bound {
        let one = |x: &Name| self.el.named_bare(&self.el.terms().name_str(*x), None);
        tm::Bound(names.iter().map(one).collect())
    }

    /// Of a name that two fields have: that it stands in the list of one of the record's `open` lines, if it does.
    fn perhaps_listed(&self, it: &f::TypeMismatch, mut refusal: ElabError) -> ElabError {
        use f::TypeMismatch as Y;
        let tree = self.tree;
        if let (
            Y::FieldNamedLikeAnOpenedOne { field, record }
            | Y::TwoOpenedFieldsNamedAlike { field, record, .. },
            DeclKind::Record { lines, .. },
        ) = (it, tree[tree.root()].kind)
        {
            let (name, ts) = (self.text(*field), self.el.terms());
            let listed = tree[lines].iter().filter_map(|it| it.opened);
            // (a name that is no field's own was given by a list further in)
            let fields = match self.kernel(*record) {
                Some(KernelRef::Record(r)) => self.el.record_read(r).map(|it| it.fields),
                _ => None,
            };
            let lent = fields.is_some_and(|all| {
                (0..all.len()).all(|k| *ts.name_str(ts.field(all, k).0) != *name)
            });
            if lent || (listed.flat_map(|it| &tree[it.1])).any(|it| tree.name(it.name.name) == name)
            {
                refusal.message.add_aside(&format!("(`{}` stands in the list of an `open` line, where `as` can give it another name)", names::shown(&name)));
            }
        }
        refusal
    }

    /// What the text at `at` is, which was read and is in no term.
    pub(super) fn dropped_text(&self, at: Place) -> String {
        use antt_tree::syntax::{CallId, LamBinder as B, Tm, TmId};
        let tree = self.tree;
        let within = |e: &TmId| tree.at(*e).start <= at.start && at.end <= tree.at(*e).end;
        let annotates = |k| match tree[TmId::new(k)] {
            Tm::Lam(binders, _) => tree[binders].iter().any(
                |it| matches!(*it, B::Typed(_, a) | B::Pattern(_, Some(a)) if tree.at(a) == at),
            ),
            _ => false,
        };
        if (0..tree.tms()).any(annotates) {
            return "this binder's annotation".into();
        }
        let calls = (0..tree.calls()).map(|k| tree[CallId::new(k)]);
        let around = calls.filter(|it| tree[it.args].iter().any(within));
        let Some(call) = around.max_by_key(|it| it.name_at.start) else {
            let calls_back = |k| match tree[TmId::new(k)] {
                Tm::App(head, _) if let Tm::Sibling(f) | Tm::Where(f) = tree[head] => {
                    matches!(tree[f].kind, DeclKind::Function { .. }) && within(&TmId::new(k))
                }
                _ => false,
            };
            return match (0..tree.tms()).any(calls_back) {
                true => "this recursive call".into(),
                false => "this parameter's type".into(),
            };
        };
        match &*self.text(Thing::Item(call.tactic)) {
            "grind" | "grind_qf" => "this entry of the list".into(),
            "rw⁻¹" => "this entry of the `rw` list".into(),
            tactic => format!("this entry of the `{tactic}` list"),
        }
    }

    /// The function in whose `where` block `it` stands.
    fn holds_the_block_of(&self, it: Thing) -> Option<Thing> {
        let (tree, Thing::Decl(g)) = (self.tree, it) else {
            return None;
        };
        let holds = |d: &antt_tree::syntax::DeclId| match tree[*d].kind {
            DeclKind::Function { clauses, .. } => {
                (tree[clauses].iter()).any(|c| tree[c.wheres].contains(&g))
            }
            _ => false,
        };
        let all = (0..tree.decls()).map(antt_tree::syntax::DeclId::new);
        { all }.find(holds).map(Thing::Decl)
    }

    /// What a telescope declares; a field behind its record.
    fn declares(&self, it: Thing) -> NamedItem {
        let root = self.tree.root();
        match (it, self.tree[root].kind) {
            (Thing::Text(_), DeclKind::Record { .. }) => {
                let name = format!("{}.{}", self.text(Thing::Decl(root)), self.text(it));
                self.el.named_bare(&name, None)
            }
            _ => self.bare(it),
        }
    }

    /// Whether the call in which the label at `at` stands has a block's parameter of that name already.
    fn the_block_gives(&self, at: Place, name: &str) -> bool {
        use antt_tree::syntax::{ArgKind, Tm, TmId};
        let tree = self.tree;
        let here = |a: &antt_tree::syntax::Arg| matches!(a.kind, ArgKind::Named(it, _) if it.label.at == at);
        let shared = (0..tree.tms()).find_map(|k| match tree[TmId::new(k)] {
            Tm::App(head, args) if tree[args].iter().any(here) => match tree[head] {
                Tm::Global(g, _) => self.el.module_prefix_of(&self.el.seen.row(GlobalId(g.0))),
                _ => None,
            },
            _ => None,
        });
        let params = tree[tree.blocks].iter().flat_map(|b| &tree[b.params]);
        let names = params
            .flat_map(|b| &tree[b.vars])
            .take(shared.map_or(0, |it| n(it.1)));
        names.into_iter().any(|x| tree.name(tree[*x].name) == name)
    }

    /// The implicit binder whose name stands at `at`.
    fn binder_at(&self, at: Place) -> Option<NamedItem> {
        let tree = self.tree;
        let mut all = (0..tree.vars()).map(|k| tree[antt_tree::syntax::Var::new(k)]);
        let x = all.find(|x| x.at == at)?;
        Some((self.el.named_bare(tree.name(x.name), None)).of_an_instance(x.instance))
    }

    /// The unifier's reason; of a pretype, with what to write instead.
    fn why_of(&mut self, why: &Why, [one, other]: [Shown; 2]) -> UnifyError {
        let mut why = self.why(why, Some(one));
        if let UnifyError::SolutionPretype { hint, .. } = &mut why {
            let hints = [self.tm(other), self.tm(one)]
                .map(|t| crate::elab::shows::line_hint(self.el.terms(), t));
            *hint = hints.into_iter().find(|it| !it.is_empty()).unwrap_or("");
        }
        why
    }

    /// What the elaborator knew of the text when it came to `at`.
    pub(super) fn arrive_at(&mut self, at: Place) {
        use antt_tree::syntax::DeclId;
        let tree = self.tree;
        let root = tree.root();
        let members = match tree[root].kind {
            DeclKind::Mutual(all) => tree[all].to_vec(),
            _ => vec![root],
        };
        // (the parameters of the blocks around stand before the first member)
        let inside = tree[tree.blocks].is_empty()
            || members
                .first()
                .is_some_and(|d| tree[*d].name.at.start <= at.start);
        let past = |d: &DeclId| match tree[*d].kind {
            DeclKind::Function { ty, .. } => {
                tree.at(ty).end <= at.start || at.end <= tree.at(ty).start && inside
            }
            _ => false,
        };
        let in_a_body = members.iter().all(past);
        self.el.signature_state = in_a_body.then_some(crate::report::Signature::Admitted);
    }
}

struct Peeled {
    outer: Cx,
    whole: Val,
    cx: Cx,
    reached: Val,
    terms: Vec<Name>,
    /// for each line or cube, whether it is a path
    cubes: Vec<bool>,
}

#[derive(Default)]
struct Laid {
    fields: usize,
    args: usize,
    written: usize,
    left_out: usize,
    /// the fields at a section's open places
    open: Vec<usize>,
    /// the first field that no argument reaches
    missing: Option<usize>,
}

impl Laid {
    fn counts(&self) -> Box<tm::Fields> {
        let (fields, implicit_left_out) = (self.fields, self.left_out);
        Box::new(tm::Fields {
            fields,
            implicit_left_out,
        })
    }
}

type Face = (
    Part,
    crate::elab::shows::Few<crate::elab::shows::NotInScope>,
);

fn boundary(t: &mut T<'_, '_, '_, '_>, at: Place, it: &f::BoundaryMismatch) -> ElabError {
    use bm::Finding as F;
    use f::BoundaryMismatch as B;
    let here = span(at);
    let are = |former: &clauses::Former, cap: bool| {
        let this = SideIs::ThisPartOf {
            former: former.clone(),
        };
        let earlier = SideIs::EarlierPartOf {
            former: former.clone(),
        };
        [this, if cap { SideIs::TheCap } else { earlier }]
    };
    match *it {
        B::CapOfAPairAtACompositeType {
            face,
            ty,
            want,
            got,
            ref reason,
        } => {
            let face = t.term_tm(face);
            t.premise(
                here,
                [ty, got, want],
                (reason, false),
                |got, want, reason| F::CapOfAPairAtACompositeType {
                    face: face.clone(),
                    want,
                    got,
                    reason,
                },
            )
        }
        B::SecondComponentOfAVin {
            face,
            ty,
            want,
            got,
            ref reason,
        } => {
            let face = t.term_tm(face);
            t.premise(
                here,
                [ty, got, want],
                (reason, false),
                |got, want, reason| F::SecondComponentOfAVin {
                    face: face.clone(),
                    want,
                    got,
                    reason,
                },
            )
        }
        B::SidesOfAPairAtACompositeTypeDisagree {
            face,
            earlier,
            ty,
            got,
            want,
            ref reason,
        } => {
            let (cx, [own, _]) = (t.cx(face), t.meeting(face, earlier));
            let (face, earlier) = (ShownTerm::of(&t.formula(&cx, own).0), t.term_tm(earlier));
            t.premise(
                here,
                [ty, got, want],
                (reason, true),
                |got, want, reason| {
                    let (face, earlier) = (face.clone(), earlier.clone());
                    F::SidesOfAPairAtACompositeTypeDisagree {
                        face,
                        earlier,
                        got,
                        want,
                        reason,
                    }
                },
            )
        }
        B::DiffersFromTheBoundaryOfItsExtensionType {
            unwritten,
            face,
            what,
            ty,
            got,
            want,
            ref reason,
            ..
        } => t.off_its_boundary(at, Some((what, unwritten)), [face, ty, got, want], reason),
        B::DiffersFromTheFacesOfItsSubtype {
            face,
            ty,
            got,
            want,
            ref reason,
            ..
        } => t.off_its_boundary(at, None, [face, ty, got, want], reason),
        B::PartsDisagree {
            former: of,
            face,
            earlier,
            ty,
            got,
            want,
            ref reason,
            ..
        } => {
            let (of, given) = (former(of), t.holds(face));
            let before = earlier;
            let earlier = (!t.holds(earlier)).then(|| ShownTerm::of(&t.face(earlier, None).0));
            let found = |face, [got, want]: [_; 2], unnamed, reason| F::PartsDisagree {
                former: of.clone(),
                face: (!given).then_some(face),
                earlier: earlier.clone(),
                got,
                want,
                unnamed,
                reason,
                waited: None,
            };
            t.parts(
                here,
                (face, Some(before)),
                (ty, [got, want]),
                (reason, are(&of, false)),
                found,
            )
        }
        B::TextDiffersBetweenAlternatives {
            face,
            earlier,
            ty,
            got,
            want,
            ref reason,
            ..
        } => {
            let before = earlier;
            let (given, earlier) = (t.holds(face), ShownTerm::of(&t.face(earlier, None).0));
            let found =
                |face, [got, want]: [_; 2], unnamed, reason| F::TextDiffersBetweenAlternatives {
                    face: (!given).then_some(face),
                    earlier: earlier.clone(),
                    got,
                    want,
                    unnamed,
                    reason,
                    waited: None,
                };
            let are = are(&clauses::Former::PartialElement, false);
            t.parts(
                here,
                (face, Some(before)),
                (Some(ty), [got, want]),
                (reason, are),
                found,
            )
        }
        B::TubeDoesNotStartAtTheCap {
            former: of,
            face,
            start,
            ty,
            got,
            want,
            ref reason,
            ..
        } => {
            let (of, start) = (former(of), t.start(at, start));
            let found = |face, [got, want]: [_; 2], unnamed, reason| F::TubeDoesNotStartAtTheCap {
                former: of.clone(),
                face,
                got,
                start: start.clone(),
                want,
                unnamed,
                reason,
                waited: None,
            };
            t.parts(
                here,
                (face, None),
                (Some(ty), [got, want]),
                (reason, are(&of, true)),
                found,
            )
        }
        B::BoundaryConditionFailedAfterWaiting { .. } => unreachable!("told elsewhere"),
    }
}

fn cannot_infer(t: &mut T<'_, '_, '_, '_>, at: Place, it: &f::CannotInfer) -> ElabError {
    use ci::Finding as F;
    use f::CannotInfer as C;
    let here = span(at);
    let finding = match *it {
        C::AgreementOfFacesWaits { waits_for } => {
            let m = waits_for.map(|b| t.meta(b));
            let waits_for = m.map(|m| Box::new(t.el.undetermined_as_data(m)));
            F::AgreementOfFacesWaits { waits_for }
        }
        C::BareHoleWhereNoTypeIsKnown => F::BareHoleWhereNoTypeIsKnown,
        C::BlankForABinderSort { wanted } => F::BlankForABinderSort {
            wanted: sort(wanted),
        },
        C::BlankForADimension => F::BlankForADimension,
        C::BlankWhereNoTypeIsKnown => F::BlankWhereNoTypeIsKnown,
        C::ConstructorAtAnOpenType {
            expected,
            undetermined,
        } => {
            let ((_, all, name), cx) = (t.call(at), t.cx(expected));
            let (constructor, each) = (
                t.el.named_so(&name, None),
                t.el.behind_their_types(&cx, &all),
            );
            let why = match all.len() > 1 {
                true => ci::StatesNoType::SeveralDeclareIt,
                false => ci::StatesNoType::NotExactlyApplied,
            };
            return t.open(here, undetermined, |undetermined| {
                F::ConstructorAtAnOpenType {
                    constructor,
                    why,
                    undetermined,
                    each,
                }
            });
        }
        C::SharedConstructorAtAnOpenType {
            call,
            expected,
            undetermined,
        } => {
            let ((_, all, name), cx) = (t.call(call), t.cx(expected));
            let (constructor, each) = (
                t.el.named_so(&name, None),
                t.el.behind_their_types(&cx, &all),
            );
            return t.open(here, undetermined, |undetermined| {
                F::SharedConstructorAtAnOpenType {
                    constructor,
                    undetermined,
                    each,
                }
            });
        }
        C::ConstructorNeedsItsType { call } => {
            let (_, all, name) = t.call(call);
            let each = t.el.behind_their_types(&t.root.cx, &all);
            F::ConstructorNeedsItsType {
                constructor: t.el.named_so(&name, None),
                each,
            }
        }
        C::DimensionWhereATermIsRead => F::DimensionWhereATermIsRead,
        C::EmptySystemAsAType => F::EmptySystemAsAType,
        C::ImplicitBinderAnswersNothing { written } => F::ImplicitBinderAnswersNothing {
            written: t.bare(written),
        },
        C::LevelLeftBlank => F::LevelLeftBlank,
        C::NamesNoImplicitOfTheSignature { written, ref here } => {
            F::NamesNoImplicitOfTheSignature {
                written: t.bare(written),
                here: t.all(here),
            }
        }
        C::NoTypeIsKnownHere { of } => F::NoTypeIsKnownHere {
            of: same!(of, CheckedOnly, ci::CheckedOnly: Unfold, Endpoint, Numeral, QuotedText, Lambda, EmptyRecord, Tuple, RecordValue, Elim, System, Hcom, Vin),
        },
        C::NotDeterminedByTheOpenedValue { open } => {
            let open = t.undetermined(open);
            F::NotDeterminedByTheOpenedValue {
                open: Box::new(t.el.first_open_as_data(open)),
            }
        }
        C::NotDeterminedByTheWhereBlock { function, open } => {
            let (open, root) = (t.undetermined(open), t.root());
            let all =
                t.el.tell_at_the_horizon(&root, t.st, Vec::new())
                    .unwrap_or_default();
            let its = all.iter().find(|it| it.span == here);
            let mut tried = its.map_or(Vec::new(), crate::report::tried_lines);
            tried.retain(|line| line.starts_with("tried:"));
            let line = |it: String| NotYet::of(Outstanding::WhatWasTriedForABlank, it.into());
            F::NotDeterminedByTheWhereBlock {
                function: t.bare(function),
                open: Box::new(t.el.first_open_as_data(open)),
                tried: tried.into_iter().map(line).collect(),
            }
        }
        C::NumeralAtAnOpenType {
            expected,
            undetermined,
        }
        | C::QuotedTextAtAnOpenType {
            expected,
            undetermined,
        } => {
            let ((cx, ty), m, text) = (t.both(expected), t.meta(undetermined), t.literal(at));
            let variable = t.el.variable_of_undetermined_type(&cx, t.st, m, ty);
            let variable = variable.map(|x| t.el.named_bare(&x, None));
            let text = t.el.quoted_as_kept(&text);
            return t.open(here, undetermined, |undetermined| match it {
                C::NumeralAtAnOpenType { .. } => F::NumeralAtAnOpenType {
                    digits: text,
                    variable,
                    undetermined,
                },
                _ => F::QuotedTextAtAnOpenType {
                    written: text,
                    variable,
                    undetermined,
                },
            });
        }
        C::ArgumentsOfAnImportAreNotThere => F::ArgumentsOfAnImportAreNotThere,
        C::OpenOfTwoRecords => F::OpenOfTwoRecords,
        C::PathConstructorShortOfItsDimensions => {
            let (constructor, explicit_fields, dimensions, written) = t.counts(at);
            F::PathConstructorShortOfItsDimensions {
                constructor,
                dimensions,
                explicit_fields,
                written,
            }
        }
        C::PatternOfARecordAtAnOpenType { undetermined } => {
            let found = |undetermined| F::PatternOfARecordAtAnOpenType { undetermined };
            return t.open(here, undetermined, found);
        }
        C::TuplePatternAtAnOpenType { undetermined } => {
            let found = |undetermined| F::TuplePatternAtAnOpenType { undetermined };
            return t.open(here, undetermined, found);
        }
        C::SectionOfAConstructorStatesNoType => {
            let (_, all, name) = t.call(at);
            F::SectionOfAConstructorStatesNoType {
                constructor: t.el.named_so(&name, None),
                why: match all.len() > 1 {
                    true => ci::SectionStatesNoType::SeveralDeclareIt,
                    false => ci::SectionStatesNoType::PathConstructor,
                },
            }
        }
        C::TacticAsATerm { tactic } => F::TacticAsATerm {
            tactic: t.bare(tactic),
        },
        C::TacticAtItsFullArityHasNoGoal
        | C::TacticCallEndedByAnOptionHasNoGoal
        | C::TacticThatCouldTakeFewerHasNoGoal
        | C::TacticThatCouldTakeMoreHasNoGoal
        | C::TacticWithNoArgumentHasNoGoal => {
            let node = t.text_at(at).map(|node| (node, t.el.ast.get(node)));
            let Some((
                _,
                A::Tactic {
                    tactic,
                    shape,
                    name_at,
                    args,
                    options,
                    ..
                },
            )) = node
            else {
                return ElabError::internal(here, "no call of a tactic stands here");
            };
            let (tactic, shape, name_at, at) = (*tactic, *shape, *name_at, here);
            let call = crate::elab::shows::call_words::Written {
                tactic,
                shape,
                name_at,
                args,
                options,
                at,
            };
            return t.el.tactic_needs_a_goal::<()>(call).expect_err("a refusal");
        }
        C::TcoeMayBeginElsewhere { actual, expected } => {
            let ((cx, has), starts) = (t.both(actual), t.val(expected));
            return t
                .el
                .tcoe_begins_elsewhere(&cx, t.st, None, [has, starts], here);
        }
        C::TermForTheKernelMentionsSomethingOpen {
            ref what,
            open,
            through,
        } => {
            use p::ForTheKernel as W;
            let an_entry = matches!(what, W::Entry);
            let what = match *what {
                W::TypeInABranch => {
                    "the type under this cofibration, in one of its branches,".into()
                }
                W::Entry => "this entry".into(),
                W::UniverseOfAType => "the universe of this type".into(),
                W::ParametersOfAnElim => "the data type this `elim` splits (its parameters)".into(),
                W::GoalOfAnElim => "the type this `elim` must produce".into(),
                W::ValueAroundACall => "a value around this call".into(),
                W::Clause if t.is_a_case(here) => "this case's body".into(),
                W::Clause => "this clause's body".into(),
                W::InstanceArgument {
                    binder,
                    head,
                    instance,
                } => {
                    let (x, head) = (t.binder(binder).shown(), t.text(head));
                    let head = names::shown(&head);
                    match instance.map(|it| t.text(it)) {
                        None => format!("the type of `{x}` of `{head}`"),
                        Some(c) => format!(
                            "the instance `{}`, which `{x}` of `{head}` may be,",
                            names::shown(&c)
                        ),
                    }
                }
            };
            let (open, through) = (t.undetermined(open), through.map(|b| t.meta(b)));
            t.el.metas.came_through.set(through);
            let mut refusal = t.el.not_fit_for_the_kernel(open, here, &what);
            if an_entry {
                t.el.asks_first_for((open, true), here, &mut refusal);
            }
            return refusal;
        }
        C::TypeDependsOnTheTermItself => F::TypeDependsOnTheTermItself,
        C::TypeOfAWhereFunctionMentionsSomethingOpen {
            function,
            outer,
            mentions,
        } => {
            let open = t.undetermined(mentions);
            F::TypeOfAWhereFunctionMentionsSomethingOpen {
                function: t.bare(function),
                outer: t.bare(t.holds_the_block_of(function).unwrap_or(outer)),
                mentions: Box::new(t.el.first_open_as_data(open)),
                decided_by: Box::new(t.el.what_decides(open)),
            }
        }
        C::UnfoldInMentionsSomethingOpen { mentions } => {
            let open = t.undetermined(mentions);
            let (mentions, decided_by) = (t.el.first_open_as_data(open), t.el.what_decides(open));
            F::UnfoldInMentionsSomethingOpen {
                mentions,
                decided_by,
            }
        }
        C::WhetherItIsAType { term, sort } => {
            let (term, m) = (t.term_tm(term), t.meta(sort));
            F::WhetherItIsAType {
                term,
                sort: Box::new(t.el.open_by_its_own_origin(m)),
            }
        }
    };
    ElabError::of(here, finding)
}

fn wrong_constructor(
    t: &mut T<'_, '_, '_, '_>,
    at: Place,
    it: &f::ConstructorOfWrongType,
) -> ElabError {
    use f::ConstructorOfWrongType as C;
    let (call, expected) = match *it {
        C::AtNoDataType { expected } => (at, expected),
        C::OfAnotherDataType { call, expected } => (call, expected),
    };
    let Peeled {
        outer,
        whole,
        cx,
        reached,
        ..
    } = t.peeled(expected);
    let (Some(mut head), all, _) = t.call(call) else {
        return ElabError::internal(span(at), "no constructor stands here");
    };
    while let A::App(f, _) = t.el.ast.get(head) {
        head = *f;
    }
    let whole = (cx.lvl() != outer.lvl()).then_some((&outer, &whole));
    let here = (head, span(at));
    match view(t.st, reached) {
        View::Data { sort, .. } => {
            (t.el).of_another_data_type((&outer, &cx), t.st, (&reached, sort), whole, &all, here)
        }
        _ if matches!(it, C::OfAnotherDataType { .. }) => t.gave_up(span(at)),
        _ => t.el.not_a_data_type(&cx, t.st, &reached, whole, &all, here),
    }
}

fn unadmitted(t: &mut T<'_, '_, '_, '_>, at: Place, it: &f::DependsOnUnadmitted) -> ElabError {
    use du::Finding as F;
    use f::DependsOnUnadmitted as D;
    let here = span(at);
    let (on, finding) = match *it {
        D::DataTypeOfAConstructorNotAdmitted { call } => {
            let (_, all, name) = t.call(call);
            let not = |c: &&GlobalId| !matches!(t.el.seen.row(**c).kernel, KernelRef::Con(_));
            let sort = all.iter().find(not).map_or(name.clone(), |c| t.sort_of(*c));
            let finding = F::DataTypeOfAConstructorNotAdmitted {
                constructor: t.el.named_so(&name, None),
                data_type: t.el.named_bare(&sort, None),
                one_of_several: all.len() != 1,
            };
            return t.rests(here, &sort, finding);
        }
        D::DerivedDefinitionsOfWhatWasNotAdmitted { sort } => (
            sort,
            F::DerivedDefinitionsOfWhatWasNotAdmitted { sort: t.bare(sort) },
        ),
        D::DerivedDefinitionsWereRefused { sort } => (
            sort,
            F::DerivedDefinitionsWereRefused {
                sort: t.bare(sort),
                why: underived(t, sort),
            },
        ),
        D::NotAdmitted { item } => (item, F::NotAdmitted { item: t.bare(item) }),
        D::OpenedRecordNotAdmitted { record } => (
            record,
            F::OpenedRecordNotAdmitted {
                record: t.bare(record),
            },
        ),
        D::UnfoldingOfIt { item } => (item, F::UnfoldingOfIt { item: t.bare(item) }),
        D::TypeOfAConstructorEndsInIt { item } => {
            return ElabError::of(here, F::TypeOfAConstructorEndsInIt { item: t.bare(item) });
        }
        D::WhereFunctionWasNotElaborated { function } => {
            let function = t.bare(function);
            return ElabError::of(here, F::WhereFunctionWasNotElaborated { function });
        }
    };
    t.rests(here, &t.text(on), finding)
}

fn underived(t: &T<'_, '_, '_, '_>, sort: Thing) -> NotYet {
    let why = match t.kernel(sort) {
        Some(KernelRef::Sort(s)) => t.el.underived(s).1,
        _ => String::new(),
    };
    NotYet::of(Outstanding::WhyNothingIsDerived, why.into())
}

fn no_data_type(t: &mut T<'_, '_, '_, '_>, at: Span, it: &f::ExpectedDataType) -> ElabError {
    use ed::Finding as F;
    use f::ExpectedDataType as E;
    match *it {
        E::ElimWithAMotiveOnAnOpenType { undetermined } => {
            t.open(at, undetermined, |undetermined| {
                F::ElimWithAMotiveOnAnOpenType { undetermined }
            })
        }
        E::ElimWithAMotiveOnNoDataType { actual } => {
            let (cx, ty) = t.both(actual);
            let shown = t.el.show_val(&cx, t.st, &ty);
            let actual = ShownTerm::of(&shown);
            let found = |reason| F::ElimWithAMotiveOnNoDataType { actual, reason };
            (t.el.waits_on(&cx, t.st, ty).finds(at, found)).with_sides_as_data(None, Some(shown))
        }
        E::FcoeAtADataTypeWithoutIndices { data_type } => {
            let data_type = t.as_printed(data_type);
            ElabError::of(at, F::FcoeAtADataTypeWithoutIndices { data_type })
        }
        E::TcoeAtADataTypeWithoutIndices { data_type } => {
            let data_type = t.as_printed(data_type);
            ElabError::of(at, F::TcoeAtADataTypeWithoutIndices { data_type })
        }
        E::LineOfATcoeIsAnother { data_type, line } => {
            let data_type = t.as_printed(data_type);
            t.one(at, line, (true, As::Neither), |line, reason| {
                F::LineOfATcoeIsAnother {
                    data_type,
                    line,
                    reason,
                }
            })
        }
        E::LineOfATcoeIsOpen {
            data_type,
            undetermined,
        } => {
            let data_type = t.as_printed(data_type);
            let found = |undetermined| F::LineOfATcoeIsOpen {
                data_type,
                undetermined,
            };
            t.open(at, undetermined, found)
        }
        E::LineOfAnFcoeIsNoDataType { line } => {
            t.one(at, line, (true, As::Neither), |line, reason| {
                F::LineOfAnFcoeIsNoDataType { line, reason }
            })
        }
        E::LineOfAnFcoeIsOpen { undetermined } => t.open(at, undetermined, |undetermined| {
            F::LineOfAnFcoeIsOpen { undetermined }
        }),
        E::TcoeOfAnOpenType { undetermined } => t.open(at, undetermined, |undetermined| {
            F::TcoeOfAnOpenType { undetermined }
        }),
        E::TcoeOfNoDataType { actual } => {
            t.one(at, actual, (true, As::Actual), |actual, reason| {
                F::TcoeOfNoDataType { actual, reason }
            })
        }
    }
}

fn no_function(t: &mut T<'_, '_, '_, '_>, at: Span, it: &f::ExpectedFunctionType) -> ElabError {
    use ef::Finding as F;
    use f::ExpectedFunctionType as E;
    let (expects, has) = ((false, As::Expected), (false, As::Actual));
    match *it {
        E::AppliedAtAnOpenType { undetermined } => t.open(at, undetermined, |undetermined| {
            F::AppliedAtAnOpenType { undetermined }
        }),
        E::LambdaAtAnOpenType { undetermined } => t.open(at, undetermined, |undetermined| {
            F::LambdaAtAnOpenType { undetermined }
        }),
        E::AppliedAtNoFunctionType { actual, head, left } => {
            let (cx, ty) = t.both(actual);
            let reached = view(t.st, ty);
            let over = crate::elab::shows::term::takes_no_argument(t.st, &reached)
                && !matches!(head, Thing::None | Thing::Var(_));
            let head = t.text(head);
            let over = (over && !head.contains([' ', ')'])).then_some(n(left));
            (t.el).applied_to_an_argument_too_many(&cx, t.st, &ty, at, over, &head)
        }
        E::ClauseBindsTooFewDimensions {
            writes,
            arity,
            expected,
            ..
        } => {
            let in_the_match = None;
            t.one(at, expected, expects, |expected, reason| {
                F::ClauseBindsTooFewDimensions {
                    writes: n(writes),
                    arity: n(arity),
                    expected,
                    reason,
                    in_the_match,
                }
            })
        }
        E::PatternAtNoFunctionType { pattern, expected } => {
            let (in_the_match, written, declared) = (None, None, None);
            let pattern = t.perhaps(pattern);
            t.one(at, expected, (true, As::Expected), |expected, reason| {
                F::PatternAtNoFunctionType {
                    pattern,
                    expected,
                    reason,
                    in_the_match,
                    written,
                    declared,
                }
            })
        }
        E::CubeAppliedToTooFewDimensions {
            given,
            arity,
            actual,
        } => {
            let (given, arity) = (n(given), n(arity));
            t.one(at, actual, has, |actual, reason| {
                F::CubeAppliedToTooFewDimensions {
                    given,
                    arity,
                    actual,
                    reason,
                }
            })
        }
        E::DeclaredImplicitAtNoFunctionType {
            head,
            implicit,
            actual,
        } => {
            let (head, implicit) = (t.boxed(head), t.boxed(implicit));
            t.one(at, actual, has, |actual, reason| {
                F::DeclaredImplicitAtNoFunctionType {
                    head,
                    implicit,
                    actual,
                    reason,
                }
            })
        }
        E::DimensionAppliedToAnArgument => ElabError::of(at, F::DimensionAppliedToAnArgument),
        E::LambdaAtNoFunctionType {
            at: ref binder,
            bound_already,
            expected,
        } => {
            let place = Place {
                start: at.start,
                end: at.end,
            };
            let (bound_already, left) = t.names_of_a_lambda(place, binder, bound_already);
            let binder = match *binder {
                p::AtBinder::Name { written } => ef::AtBinder::Name {
                    written: t.bare(written),
                },
                p::AtBinder::TuplePattern => ef::AtBinder::TuplePattern,
                p::AtBinder::PatternOfARecord => ef::AtBinder::PatternOfARecord,
            };
            let (cx, ty) = t.both(expected);
            let waits = !t.el.waits_on(&cx, t.st, ty).is_empty();
            t.one(at, expected, (true, As::Expected), |expected, reason| {
                F::LambdaAtNoFunctionType {
                    at: binder,
                    bound_already,
                    left,
                    expected,
                    waits,
                    reason,
                }
            })
        }
        E::LambdaBindsTooFewDimensions {
            binds,
            arity,
            expected,
        } => {
            let (binds, arity) = (n(binds), n(arity));
            t.one(at, expected, expects, |expected, reason| {
                F::LambdaBindsTooFewDimensions {
                    binds,
                    arity,
                    expected,
                    reason,
                }
            })
        }
        E::OpenPlaceOfASectionTakesNoArgument { of, at: ty } => {
            let (of, (_, v)) = (
                clauses::Operator(t.perhaps(of.filter(|it| !matches!(it, Thing::Var(_))))),
                t.both(ty),
            );
            let open = matches!(view(t.st, v), View::Flex(..));
            t.one(at, ty, (false, As::Neither), |at, reason| {
                F::OpenPlaceOfASectionTakesNoArgument {
                    of,
                    at,
                    open,
                    reason,
                }
            })
        }
        E::OperandsOfASectionShortOfACube {
            of,
            left,
            arity,
            actual,
        } => {
            let (of, left, arity) = (
                clauses::Operator(t.perhaps(of.filter(|it| !matches!(it, Thing::Var(_))))),
                n(left),
                n(arity),
            );
            t.one(at, actual, has, |actual, reason| {
                F::OperandsOfASectionShortOfACube {
                    of,
                    left,
                    arity,
                    actual,
                    reason,
                }
            })
        }
        E::SectionAtACubeOfMoreDimensions {
            open,
            arity,
            expected,
        } => {
            let (open, arity) = (n(open), n(arity));
            t.one(at, expected, expects, |expected, reason| {
                F::SectionAtACubeOfMoreDimensions {
                    open,
                    arity,
                    expected,
                    reason,
                }
            })
        }
        E::SectionLeavesMoreOpenThanIsBound {
            open,
            expected,
            binds,
        } => {
            let (open, binds) = (n(open), n(binds));
            t.one(at, expected, expects, |expected, reason| {
                F::SectionLeavesMoreOpenThanIsBound {
                    open,
                    expected,
                    binds,
                    reason,
                }
            })
        }
        E::SectionOfMorePlacesThanAreBound {
            open,
            bound,
            expected,
        } => {
            let (open, bound) = (n(open), n(bound));
            t.one(at, expected, expects, |expected, reason| {
                F::SectionOfMorePlacesThanAreBound {
                    open,
                    bound,
                    expected,
                    reason,
                }
            })
        }
    }
}

fn no_record(t: &mut T<'_, '_, '_, '_>, place: Place, it: &f::ExpectedRecord) -> ElabError {
    use er::Finding as F;
    use f::ExpectedRecord as E;
    let at = span(place);
    let (expects, has) = ((true, As::Expected), (true, As::Actual));
    let applied_first = |t: &mut T<'_, '_, '_, '_>, of: Shown, refusal| {
        let (cx, ty) = t.both(of);
        t.el.perhaps_applied_first(&cx, t.st, refusal, (ty, at))
    };
    match *it {
        E::OpenAtNoRecord { opens, actual } => {
            let opens = t.perhaps(opens);
            t.one(at, actual, has, |actual, reason| F::OpenAtNoRecord {
                opens,
                actual,
                reason,
            })
        }
        E::OpenedFieldOfNoDeclaredRecord { actual } => {
            let found = |actual, reason| F::OpenedFieldOfNoDeclaredRecord { actual, reason };
            t.one(at, actual, (true, As::Neither), found)
        }
        E::PatternOfARecordAtNoRecord { expected } => {
            let found = |expected, reason| F::PatternOfARecordAtNoRecord { expected, reason };
            t.one(at, expected, expects, found)
        }
        E::PositionAtAnOpenType {
            asked,
            undetermined,
        } => {
            let found = |undetermined| F::PositionAtAnOpenType {
                asked,
                undetermined,
            };
            t.open(at, undetermined, found)
        }
        E::ProjectionAtAnOpenType {
            field,
            undetermined,
        } => {
            let field = t.bare(field);
            let found = |undetermined| F::ProjectionAtAnOpenType {
                field,
                undetermined,
            };
            t.open(at, undetermined, found)
        }
        E::RecordValueAtAnOpenType { undetermined } => t.open(at, undetermined, |undetermined| {
            F::RecordValueAtAnOpenType { undetermined }
        }),
        E::TupleAtAnOpenType { undetermined } => t.open(at, undetermined, |undetermined| {
            F::TupleAtAnOpenType { undetermined }
        }),
        E::PositionAtNoProduct { asked, actual } => {
            let found = |actual, reason| F::PositionAtNoProduct {
                asked,
                actual,
                reason,
            };
            let refusal = t.one(at, actual, has, found);
            applied_first(t, actual, refusal)
        }
        E::ProjectionAtNoRecord { field, actual } => {
            let field = t.bare(field);
            let found = |actual, reason| F::ProjectionAtNoRecord {
                field,
                actual,
                reason,
            };
            let refusal = t.one(at, actual, has, found);
            applied_first(t, actual, refusal)
        }
        E::RecordValueAtNoRecordType { expected } => {
            let ty = t.both(expected).1;
            let at_a_universe = matches!(view(t.st, ty), View::Type);
            t.one(at, expected, expects, |expected, reason| {
                F::RecordValueAtNoRecordType {
                    expected,
                    at_a_universe,
                    reason,
                }
            })
        }
        E::TupleAtADeclaredRecord { expected } => {
            let found = |expected, reason| F::TupleAtADeclaredRecord { expected, reason };
            t.one(at, expected, (false, As::Expected), found)
        }
        E::TupleAtALabeledRecord { expected } | E::TuplePatternAtALabeledRecord { expected } => {
            let (refusal, shown) = t.by_fields(at, expected, |expected, fields, reason| match it {
                E::TupleAtALabeledRecord { .. } => F::TupleAtALabeledRecord {
                    expected,
                    fields,
                    reason,
                },
                _ => F::TuplePatternAtALabeledRecord {
                    expected,
                    fields,
                    reason,
                },
            });
            refusal.with_sides(Some(shown), None)
        }
        E::TupleAtNoProduct { expected } => {
            let ty = t.both(expected).1;
            let first = match t.node(place).map(|it| t.el.ast.get(it)) {
                Some(A::Tuple(parts)) => parts.first().copied(),
                _ => None,
            };
            let opens_a_lambda = |first: TmRef| {
                let before = Span::new(at.start as usize, t.el.span(first).start as usize);
                matches!(t.el.ast.get(first), A::Lam(..))
                    && t.el.written_at(before).trim_end() == "("
            };
            let a_lambda_was_meant = first.is_some_and(opens_a_lambda)
                && matches!(view(t.st, ty), View::Pi { .. } | View::Ext(_));
            t.one(at, expected, expects, |expected, reason| {
                F::TupleAtNoProduct {
                    expected,
                    reason,
                    a_lambda_was_meant,
                }
            })
        }
        E::TuplePatternAtNoProduct { expected } => {
            let found = |expected, reason| F::TuplePatternAtNoProduct { expected, reason };
            t.one(at, expected, (false, As::Expected), found)
        }
    }
}

fn no_type(t: &mut T<'_, '_, '_, '_>, at: Span, it: &f::ExpectedType) -> ElabError {
    use et::Finding as F;
    use f::ExpectedType as E;
    macro_rules! in_no_universe {
        ($name:ident { $($field:ident: $value:expr,)* } $is:ident, $ty:ident) => {
            F::$name { $($field: $value,)* $is: sortless($is), only_lines: t.only_lines($ty) }
        };
    }
    let finding = match *it {
        E::ArgumentOfAPrintedBlank { blank, argument_is } => F::ArgumentOfAPrintedBlank {
            blank: t.quoted(blank),
            argument_is: sort(argument_is),
        },
        E::ArgumentOfARecursiveFieldInNoUniverse {
            argument,
            argument_is,
            ty,
        } => in_no_universe!(
            ArgumentOfARecursiveFieldInNoUniverse { argument: t.perhaps(argument), } argument_is, ty
        ),
        E::BOfAVTypeInNoUniverse { b_is, ty } => in_no_universe!(BOfAVTypeInNoUniverse {} b_is, ty),
        E::BaseOfASubtype { base_is } => F::BaseOfASubtype {
            base_is: sort(base_is),
        },
        E::BinderSortAsATerm { written } => F::BinderSortAsATerm {
            written: sort(written),
        },
        E::CodomainOfAFunctionType { codomain_is } => F::CodomainOfAFunctionType {
            codomain_is: sort(codomain_is),
        },
        E::CofibrationAsATerm => F::CofibrationAsATerm,
        E::ComponentInNoUniverse {
            labeled,
            component_is,
            ty,
        } => {
            in_no_universe!(ComponentInNoUniverse { labeled: labeled, } component_is, ty)
        }
        E::FamilyOfAnExtensionTypeInNoUniverse { family_is, ty } => {
            in_no_universe!(FamilyOfAnExtensionTypeInNoUniverse {} family_is, ty)
        }
        E::FieldOfAConstructorInNoUniverse {
            field,
            field_is,
            ty,
        } => in_no_universe!(
            FieldOfAConstructorInNoUniverse { field: t.perhaps(field), } field_is, ty
        ),
        E::FieldOfARecordInNoUniverse {
            field,
            field_is,
            ty,
        } => {
            in_no_universe!(FieldOfARecordInNoUniverse { field: t.bare(field), } field_is, ty)
        }
        E::IndexInNoUniverse {
            index,
            index_is,
            ty,
        } => {
            in_no_universe!(IndexInNoUniverse { index: t.perhaps(index), } index_is, ty)
        }
        E::LetBindsABinderSort { binds, annotated } => F::LetBindsABinderSort {
            binds: sort(binds),
            annotated,
        },
        E::LineOfACoeInNoUniverse { line_is, ty } => {
            in_no_universe!(LineOfACoeInNoUniverse {} line_is, ty)
        }
        E::LineOfAComInNoUniverse { line_is, ty } => {
            in_no_universe!(LineOfAComInNoUniverse {} line_is, ty)
        }
        E::NotAType { term, actual } => {
            let ((cx, a), term) = (t.both(actual), t.tm(term));
            let term = if let antt_terms::syntax::Tm::The(_, it) = t.el.terms().get(term) {
                it
            } else {
                term
            };
            let (shown, of_type) = t.el.shown(&cx, t.st, &a, false);
            let (what, mut metas) = t.el.show_tm_metas(&cx, t.st, term);
            metas.extend(of_type);
            let stuck = t.el.waits_on(&cx, t.st, a);
            let (term, actual) = (ShownTerm::of(&what), ShownTerm::of(&shown));
            let found = |reason| F::NotAType {
                term,
                actual,
                reason,
            };
            let refusal = t.el.whose(&metas).then(stuck).finds(at, found);
            return refusal.with_sides(None, Some(shown));
        }
        E::ParameterInNoUniverse {
            parameter,
            parameter_is,
            ty,
        } => in_no_universe!(
            ParameterInNoUniverse { parameter: t.perhaps(parameter), } parameter_is, ty
        ),
        E::ParameterOfABlockInNoUniverse {
            parameter,
            parameter_is,
            ty,
        } => in_no_universe!(
            ParameterOfABlockInNoUniverse { parameter: t.perhaps(parameter), } parameter_is, ty
        ),
        E::SignatureIsABinderSort { signature_is } => F::SignatureIsABinderSort {
            signature_is: sort(signature_is),
        },
        E::TypeOfADataDeclarationEndsOtherwise => F::TypeOfADataDeclarationEndsOtherwise,
        E::TypeOfARecordDeclarationIsNoUniverse => F::TypeOfARecordDeclarationIsNoUniverse,
        E::TypeOfAnAxiomIsAPretype { axiom, as_written } => F::TypeOfAnAxiomIsAPretype {
            axiom: t.of_the_module(axiom),
            as_written,
        },
        E::UnfoldInOfNoType { sort: its } => F::UnfoldInOfNoType {
            sort: its.map(sort),
        },
    };
    ElabError::of(at, finding)
}

fn implicit_required(t: &mut T<'_, '_, '_, '_>, at: Span, it: &f::ImplicitRequired) -> ElabError {
    use f::ImplicitRequired as I;
    use ir::{Finding as F, NotFilled as N};
    use p::NotFilled as W;
    let (binder, head, wanted, why, forced_to) = match *it {
        I::ImplicitArgumentOfABinderSort { binder, head, is } => {
            let (binder, head, is) = (t.bare(binder), t.bare(head), sort(is));
            return ElabError::of(at, F::ImplicitArgumentOfABinderSort { binder, head, is });
        }
        I::InstanceOfAnOpenedName { binder, head } => {
            let (binder, head) = (t.bare(binder), t.bare(head));
            return ElabError::of(at, F::InstanceOfAnOpenedName { binder, head });
        }
        I::InstanceSearchInAxiomStatement { binder, head } => {
            let (binder, head) = (t.bare(binder), t.bare(head));
            return ElabError::of(at, F::InstanceSearchInAxiomStatement { binder, head });
        }
        I::InstanceIsNotFilled {
            binder,
            head,
            wanted,
            ref why,
            forced_to,
        } => (binder, head, wanted, &**why, forced_to),
    };
    let ((cx, goal), mut asked) = (t.both(wanted), Vec::new());
    let why = match *why {
        W::ArgumentLeftOpen { goal, instance } => N::ArgumentLeftOpen {
            goal: t.whole(goal),
            instance: t.bare(instance),
        },
        W::IsTakenApart { goal, instance } => N::IsTakenApart {
            goal: t.whole(goal),
            instance: t.bare(instance),
        },
        W::BindsADimension { goal } => N::BindsADimension {
            goal: t.whole(goal),
        },
        W::EndsInAnArgument { goal, instance } => N::EndsInAnArgument {
            goal: t.whole(goal),
            instance: t.bare(instance),
        },
        W::DiffersFromTheTypes { found } => {
            let value = t.val(found);
            let shut = match forced_to {
                Some(_) => Default::default(),
                None => (t.el).waits_on_as(&cx, t.st, value, crate::matter::reason::Waits::AValue),
            };
            let (shut, places) = shut.into_reason();
            asked = places;
            N::DiffersFromTheTypes {
                found: t.whole(found),
                shut,
            }
        }
        W::GoalNamesAnother { instance, premise } => N::GoalNamesAnother {
            instance: t.bare(instance),
            premise: t.whole(premise),
        },
        W::IsPrivate { instance, holds } => {
            let name = t.text(instance);
            let generated = antt_text::names::Made::Generated.above(&name).is_some();
            let declared = |it| match it {
                Thing::Item(g) => match t.el.seen.row(GlobalId(g.0)).kind {
                    GlobalKind::Con { sort } => Thing::Item(antt_tree::Item(sort.0)),
                    _ => it,
                },
                _ => it,
            };
            N::IsPrivate {
                instance: t.el.named_bare(&name, None),
                generated,
                shows: holds.map(|it| t.bare(declared(it))),
                a_type: matches!(
                    holds.and_then(|it| t.kernel(declared(it))),
                    Some(KernelRef::Sort(_) | KernelRef::Record(_))
                ),
            }
        }
        W::NoneFits { premise } => N::NoneFits {
            premise: premise.map(|it| t.whole(it)),
        },
        W::PremiseNotFollowed {
            instance,
            premise,
            of,
            ref ring,
            fits,
        } => N::PremiseNotFollowed {
            instance: t.bare(instance),
            premise: t.whole(premise),
            of: t.bare(of),
            ring: ring.iter().map(|&it| t.bare(it)).collect(),
            fits: fits.map(|it| t.whole(it)),
        },
        W::TwoFit {
            goal,
            first,
            second,
        } => {
            let inner = t.cx(first);
            let mut two = [first, second].map(|it| {
                let v = t.val(it);
                let v = t.st.solved(v);
                inner.k.quote(t.st, v)
            });
            for k in 0..inner.lvl().0.saturating_sub(cx.lvl().0) {
                let [Some(one), Some(other)] = two.map(|it| t.short_of(&inner, it, k)) else {
                    break;
                };
                two = [one, other];
            }
            let [first, second] = two.map(|it| {
                let v = inner.k.eval(t.st, it);
                t.el.shown_whole(&inner, t.st, v)
            });
            N::TwoFit {
                goal: t.whole(goal),
                first,
                second,
            }
        }
    };
    let head = t.head_name(
        head,
        Place {
            start: at.start,
            end: at.end,
        },
    );
    let (names, forced_to) = (
        (
            t.bare(binder),
            t.el.label_named(head.trim_start_matches('.')),
        ),
        forced_to.map(|it| t.val(it)),
    );
    (t.el).instance_is_not_filled(&cx, t.st, names, (goal, forced_to), (why, asked), at)
}

fn by_the_kernel(t: &mut T<'_, '_, '_, '_>, at: Span, it: &f::KernelRejected) -> ElabError {
    use f::KernelRejected as R;
    use kr::Finding as F;
    // (by the dimensions' own names)
    let named = |t: &mut T<'_, '_, '_, '_>, face: Shown| {
        let (cx, face) = (t.cx(face), t.tm(face));
        let phi = t.el.cof_val(&cx, t.st, face);
        let face = t.el.face_name(&cx, t.st, phi);
        t.el.show_tm(&cx, t.st, face).plain()
    };
    let needed = |t: &mut T<'_, '_, '_, '_>, face| ShownTerm::of(&named(t, face));
    let unless_true = |t: &mut T<'_, '_, '_, '_>, face| {
        let it = named(t, face);
        (!matches!(&*it.print(), "0 = 0" | "⊤")).then(|| ShownTerm::of(&it))
    };
    let finding = match *it {
        R::DeadFaceOfAnExtensionType { face } => F::DeadFaceOfAnExtensionType {
            face: t.term_tm(face),
        },
        R::EmptySystemAtAPartialType { needed: it } => F::EmptySystemAtAPartialType {
            needed: needed(t, it),
        },
        R::EmptySystemWhereOneMustBeDefined { needed } => F::EmptySystemWhereOneMustBeDefined {
            needed: unless_true(t, needed),
        },
        R::FaceMentionsACofibrationVariable { of, face, family }
        | R::FaceMentionsAnOuterDimension { of, face, family } => {
            let (cx, phi, family) = (t.cx(face), t.tm(face), t.tm(family));
            let Some(A::Ext(dims, a, faces)) = t.text_at(of).map(|it| t.el.ast.get(it)) else {
                return ElabError::internal(at, "no extension type stands here");
            };
            let face = faces
                .iter()
                .find(|it| span(crate::trees::lower::place(it.cof_span)) == at);
            let Some(face) = face else {
                return t.gave_up(at);
            };
            return t
                .el
                .face_not_closed(&cx, t.st, dims, (*a, family), face, phi);
        }
        R::FacesDoNotCoverAPartialType { needed: it } => F::FacesDoNotCoverAPartialType {
            needed: needed(t, it),
        },
        R::FacesDoNotCoverBranchesOfAPartialType {
            needed: it,
            ref bare,
        } => {
            let (it, bare) = (
                needed(t, it),
                bare.iter().map(|it| needed(t, *it)).collect(),
            );
            F::FacesDoNotCoverBranchesOfAPartialType { needed: it, bare }
        }
        R::FacesDoNotCoverTheContext { together } => F::FacesDoNotCoverTheContext {
            together: ShownTerm::of(&t.part(together)),
        },
        R::FacesDoNotCoverWhereOneMustBeDefined { needed } => {
            F::FacesDoNotCoverWhereOneMustBeDefined {
                needed: unless_true(t, needed),
            }
        }
        R::HcomInAPretype { expected } => {
            let (cx, ty) = t.both(expected);
            let ty = cx.k.quote(t.st, ty);
            let only_lines = crate::elab::shows::only_lines(t.el.terms(), ty);
            let expected = ShownTerm::of(&t.el.show_tm(&cx, t.st, ty));
            F::HcomInAPretype {
                expected,
                only_lines,
            }
        }
        R::RefusedByTheKernel { ref refused } => {
            let EK::KernelRejected(kind) =
                super::words::kind(f::Kind::KernelRejected(refused.kind))
            else {
                unreachable!("the kernel's kind")
            };
            let (met, said) = (refused.limit.map(limit), t.said(refused.sentence));
            let asked = format!(" of `{}", crate::values::denied::A_JUDGMENT);
            let most = antt_terms::level::Level::INPUT_MAX;
            let too_large = lt::Finding::BeyondTheBoundForWrittenLevels { most };
            let said = match kind {
                antt_terms::ErrorKind::LevelTooLarge if said.message.contains(&asked) => {
                    ElabError::of(at, too_large).message.finding()
                }
                // (the author has never seen the statement of a question)
                _ => (said
                    .message
                    .split_once("`: ")
                    .filter(|it| it.0.ends_with(&asked)))
                .map_or(&*said.message, |it| it.1)
                .to_string(),
            };
            let refused = error::refused_by_the_kernel((kind, met), said.into());
            let whose = Reason(Vec::new());
            return ElabError::of(at, F::RefusedByTheKernel { refused, whose }).limited_by(met);
        }
        R::VinAtAnotherDimension {
            written,
            of_the_type,
        } => F::VinAtAnotherDimension {
            written: t.term_tm(written),
            of_the_type: ShownTerm::of(&t.part(of_the_type)),
        },
        R::VprojAtAnotherDimension {
            written,
            of_the_type,
        } => F::VprojAtAnotherDimension {
            written: t.term_tm(written),
            of_the_type: ShownTerm::of(&t.part(of_the_type)),
        },
        R::DerivedDefinitionAtTooLargeALevel { .. }
        | R::DerivedDefinitionMetALimit { .. }
        | R::PreparingTheDerivedDefinitionsMetALimit { .. }
        | R::ElaborationMetALimit { .. } => unreachable!("the session's"),
    };
    ElabError::of(at, finding)
}

fn nested(t: &mut T<'_, '_, '_, '_>, at: Place, written: Place) -> ElabError {
    let (declared, written) = (t.declared(), t.quoted(written));
    let Some(head) = t.text_at(at) else {
        return ElabError::internal(span(at), "no type stands here");
    };
    (t.el).inside_another_type(&t.root.cx, head, (declared, written))
}

fn no_signature(t: &mut T<'_, '_, '_, '_>, place: Place, it: &f::NotASignature) -> ElabError {
    use f::NotASignature as N;
    use ns::Finding as F;
    let finding = match *it {
        N::BinderOfARecursiveFieldNotExplicit { binder, written } => {
            let (binder, written) = (t.perhaps(binder), not_explicit(written));
            F::BinderOfARecursiveFieldNotExplicit { binder, written }
        }
        N::BoundaryInParentheses { ref dimensions } => F::BoundaryInParentheses {
            dimensions: t.all(dimensions),
        },
        N::CoeAlongAnotherType { position } => F::CoeAlongAnotherType {
            declared: t.declared(),
            position: t.bare(position),
        },
        N::CoeLeavesItsSort { position, line_in } => F::CoeLeavesItsSort {
            position: t.bare(position),
            line_in: t.bare(line_in),
        },
        N::CoeWithoutIndices { position } => F::CoeWithoutIndices {
            position: t.bare(position),
        },
        N::ComInAFace { position, indices } => F::ComInAFace {
            position: t.bare(position),
            indices: n(indices),
        },
        N::CompositionAppliedInAFace {
            coercion,
            arguments,
        } => F::CompositionAppliedInAFace {
            coercion,
            arguments: n(arguments),
        },
        N::CompositionShortOfTheArgumentsOfAField {
            constructor,
            nth_field,
            arguments,
            bound,
        } => F::CompositionShortOfTheArgumentsOfAField {
            constructor: t.bare(constructor),
            nth_field: n(nth_field),
            arguments: n(arguments),
            bound: n(bound),
        },
        N::DoesNotEndInItsType {
            declared,
            mentions_a_declared_type,
        } => F::DoesNotEndInItsType {
            declared: t.bare(declared),
            mentions_a_declared_type,
        },
        N::EndsInADefinition {
            definition,
            declared,
            why,
        } => F::EndsInADefinition {
            definition: t.named(definition),
            declared: t.bare(declared),
            why: same!(why, NoPathType, ns::NoPathType: Sealed, NotRead, StuckApplication, NotAnExtensionType, SeveralDimensions, NotTheTwoEndpoints, FamilyComputed, EndpointComputed, FurtherArguments, EndpointNotInTheFamily, FamilyNotAType, OtherLevels),
        },
        N::EndsInASection { operator, declared } => F::EndsInASection {
            operator: match t.node(place).map(|it| t.el.ast.get(it)) {
                Some(A::OpApp {
                    op: Head::Global(g, _),
                    ..
                }) => t.el.named_by_its_row(*g),
                _ => t.named(operator),
            },
            declared: t.bare(declared),
        },
        N::EndsInASibling {
            declared_under,
            ends_in,
        } => F::EndsInASibling {
            declared_under: t.bare(declared_under),
            ends_in: t.bare(ends_in),
        },
        N::EndsInAnotherItem { head, declared } => F::EndsInAnotherItem {
            head_is: match t.kernel(head) {
                Some(KernelRef::Sort(_)) => ns::Item::DataType,
                Some(KernelRef::Con(_)) => ns::Item::Constructor,
                Some(KernelRef::Record(_)) => ns::Item::Record,
                Some(KernelRef::Field(_)) => ns::Item::Projection,
                Some(KernelRef::Set) => ns::Item::Ruleset,
                Some(KernelRef::Tactic(_)) => ns::Item::Tactic,
                _ => ns::Item::NotLoaded,
            },
            head: t.named(head),
            declared: t.bare(declared),
        },
        N::ConstructorOfAnotherTypeInAFace { head } => {
            let (_, all, name) = t.call(head);
            let candidates = Vec::from_iter(all.iter().map(|c| t.el.named_by_its_row(*c)));
            let whole = match &candidates[..] {
                [only] => only.whole(),
                _ => None,
            };
            let (constructor, declared) = (t.el.named_so(&name, whole), t.declared());
            F::ConstructorOfAnotherTypeInAFace {
                constructor,
                candidates,
                declared,
            }
        }
        N::DefinitionInAFace { definition } => F::DefinitionInAFace {
            definition: t.named(definition),
            declared: t.declared(),
        },
        N::DimensionNotExplicit {
            binder,
            written,
            is_a_dimension,
        } => F::DimensionNotExplicit {
            binder: t.perhaps(binder),
            written: not_explicit(written),
            is_a_dimension,
        },
        N::DimensionNotNamed { dimension_at } => F::DimensionNotNamed {
            dimension_at: span(dimension_at),
        },
        N::DimensionsInSeveralTelescopes {
            ref outer,
            ref inner,
        } => F::DimensionsInSeveralTelescopes {
            outer: t.all(outer),
            inner: t.all(inner),
        },
        N::DimensionsWithoutABoundary { ref dimensions } => F::DimensionsWithoutABoundary {
            dimensions: t.all(dimensions),
        },
        N::FamilyLeftImplicit { declared, indices } => F::FamilyLeftImplicit {
            declared: t.bare(declared),
            indices: n(indices),
        },
        N::CoeInAFace => F::CoeInAFace,
        N::FieldAfterADimension {
            dimension,
            dimension_at,
        } => F::FieldAfterADimension {
            dimension: t.perhaps(dimension),
            dimension_at: span(dimension_at),
        },
        N::NotAFieldsForm { written } => F::NotAFieldsForm {
            declared: t.declared(),
            written: t.quoted(written),
        },
        N::HoleInAFace => F::HoleInAFace,
        N::InductionRecursion {
            data,
            function,
            ref through,
            ref closed_by,
        } => {
            let closed = |it: &p::ClosedByAConstructor| ns::ClosedByAConstructor {
                named_by: t.of_the_module(it.named_by),
                constructor: t.bare(it.constructor),
            };
            F::InductionRecursion {
                data: Box::new(t.of_the_module(data)),
                function: Box::new(t.of_the_module(function)),
                through: through.iter().map(|it| t.of_the_module(*it)).collect(),
                closed_by: closed_by.as_deref().map(closed).map(Box::new),
            }
        }
        N::LambdaInAFace => F::LambdaInAFace,
        N::NotInTheGrammarOfFaces => F::NotInTheGrammarOfFaces {
            declared: t.declared(),
        },
        N::ParameterOfATargetNotUniform { nth } => F::ParameterOfATargetNotUniform { nth: n(nth) },
        N::PathInAnotherType {
            declared,
            mentions_a_declared_type,
        } => F::PathInAnotherType {
            declared: t.bare(declared),
            mentions_a_declared_type,
        },
        N::RecursiveFieldInAnExternalArgument => F::RecursiveFieldInAnExternalArgument,
        N::TargetNotAsDeclared {
            sort,
            indices,
            ref fault,
        } => F::TargetNotAsDeclared {
            sort: t.bare(sort),
            indices: n(indices),
            fault: match *fault {
                p::TargetsFault::Parameter { nth } => ns::TargetsFault::Parameter { nth: n(nth) },
                p::TargetsFault::Indices { given, named } => ns::TargetsFault::Indices {
                    given: n(given),
                    named,
                },
            },
        },
        N::TargetTakesNoLevels { sort } => F::TargetTakesNoLevels { sort: t.bare(sort) },
        N::TcoeInAFace => F::TcoeInAFace,
    };
    ElabError::of(span(place), finding)
}

fn not_yet(t: &mut T<'_, '_, '_, '_>, at: Place, it: &f::NotYetSupported) -> ny::Finding {
    use f::NotYetSupported as N;
    use ny::Finding as F;
    match *it {
        N::CofibrationParameterOfABlock { written_so } => {
            F::CofibrationParameterOfABlock { written_so }
        }
        N::InSOrOutSWritten { ins } => F::InSOrOutSWritten { ins },
        N::MentionsAnArgumentNotShared { argument } => F::MentionsAnArgumentNotShared {
            argument: t.bare(argument),
        },
        N::NoConfusionNotDerivedForAnIndexedFamily { sort } => {
            F::NoConfusionNotDerivedForAnIndexedFamily { sort: t.bare(sort) }
        }
        N::NothingIsDerivedForTheSort { sort } => F::NothingIsDerivedForTheSort {
            sort: t.bare(sort),
            why: underived(t, sort),
        },
        N::UnfoldInOutsideADefinition => F::UnfoldInOutsideADefinition,
        N::UnfoldInReadMoreThanOnce => F::UnfoldInReadMoreThanOnce,
        N::UnfoldInUsesARecursiveCall => F::UnfoldInUsesARecursiveCall,
        N::ReadAgainWhileOpen {
            tactic,
            open,
            again,
        } => {
            let open = t.undetermined(open);
            F::ReadAgainWhileOpen {
                holds: Box::new(match tactic {
                    None => ny::MadeAnew::AForm,
                    Some(it) if matches!(t.kernel(it), Some(KernelRef::Tactic(_))) => {
                        ny::MadeAnew::ACall {
                            tactic: t.named(it),
                        }
                    }
                    Some(it) => ny::MadeAnew::ATypeOf {
                        constructor: (it != Thing::None).then(|| t.named(it)),
                    },
                }),
                open: Box::new(t.el.first_open_as_data(open)),
                decided_by: t.el.what_decides(open),
                again: match again {
                    p::ReadAgain::ForEachName => t.who_shares(at),
                    p::ReadAgain::OnEachSide => ny::ReadAgain::OnEachSide,
                    p::ReadAgain::InEachCase => ny::ReadAgain::InEachCase,
                },
            }
        }
        N::CallInATypeGivesTwoTerms { tactic } => F::CallInATypeGivesTwoTerms {
            tactic: t.named(tactic),
        },
        N::UnfoldInTakesAnIdleVariable { variable } => F::UnfoldInTakesAnIdleVariable {
            variable: t.bare(variable),
        },
    }
}

fn scope(t: &mut T<'_, '_, '_, '_>, it: &f::Scope) -> sc::Finding {
    use f::Scope as S;
    use sc::{Finding as F, NoPattern as N};
    match *it {
        S::DefinitionIsNoPattern {
            definition,
            ref why,
        } => {
            use p::NoPattern as W;
            let mut term = |it| ShownTerm::of(&t.part(it));
            let why = Box::new(match *why {
                W::CannotBeHeld => N::CannotBeHeld,
                W::Leaves { argument } => N::Leaves { argument },
                W::MatchesMore { matched } => N::MatchesMore {
                    matched: term(matched),
                },
                W::NoAbbrevByItself => N::NoAbbrevByItself,
                W::NoConstructorForACase => N::NoConstructorForACase,
                W::OfAnotherType { its, matched } => N::OfAnotherType {
                    its: term(its),
                    matched: term(matched),
                },
                W::Stops { at } => N::Stops { at: term(at) },
                W::StopsAtALiteral { at } => N::StopsAtALiteral { at: term(at) },
                W::Takes { arguments } => N::Takes { arguments },
                W::Twice { matched } => N::Twice {
                    matched: term(matched),
                },
            });
            let definition = match definition {
                Thing::Item(_) => t.named(definition),
                _ => t.of_the_module(definition),
            };
            F::DefinitionIsNoPattern { definition, why }
        }
        S::CatchAllNamedLikeAConstructor {
            variable,
            constructor,
        } => {
            use crate::elab::shows::matches_sem::forms::constructor_to_write;
            let written = match constructor {
                Thing::Item(c) => constructor_to_write(t.el.seen, &t.el.place(), GlobalId(c.0)),
                _ => None,
            };
            let constructor = written.map(|it| t.el.named_so(&it, None));
            F::CatchAllNamedLikeAConstructor {
                variable: t.bare(variable),
                constructor,
            }
        }
        S::NoTailHelperAtThePosition {
            constructor,
            position,
        } => F::NoTailHelperAtThePosition {
            constructor: t.bare(constructor),
            position: n(position),
        },
        S::PatternOfARecordWithPrivateFields { record } => F::PatternOfARecordWithPrivateFields {
            private: t.private_fields(record),
            record: t.as_printed(record),
        },
        S::RecordValueWithPrivateFields { record } => F::RecordValueWithPrivateFields {
            private: t.private_fields(record),
            record: t.as_printed(record),
        },
        S::PrivateField { field, record } => F::PrivateField {
            field: t.bare(field),
            record: Box::new(t.as_printed(record)),
            module: None,
        },
        S::HiddenInWhatIsShown {
            declared,
            hidden,
            through,
            in_the_signature,
            by_a_form,
            in_a_block,
            may_go_on_the_line,
        } => F::HiddenInWhatIsShown {
            declared: t.bare(declared),
            hidden: Box::new(t.named(hidden)),
            through: through.map(|it| Box::new(t.named(it))),
            in_the_signature,
            by_a_form,
            in_a_block,
            may_go_on_the_line,
            a_bundle: t.tree[t.tree.root()].sealing.bundle,
            of_a_bundle: matches!(hidden, Thing::Item(g) if t.el.seen.row(GlobalId(g.0)).kind == GlobalKind::Bundle),
        },
        S::RecordOfAnOpenIsNotTold { operator } => F::RecordOfAnOpenIsNotTold {
            operator: t.bare(operator),
        },
        S::RecordOfAnOpenedFieldIsNotTold => F::RecordOfAnOpenedFieldIsNotTold,
        S::UnfoldingOfNoDefinition { item } => F::UnfoldingOfNoDefinition {
            item: t.named(item),
        },
        S::UnfoldingOfWhatDoesNotUnfoldHere { definition } => F::UnfoldingOfWhatDoesNotUnfoldHere {
            definition: t.named(definition),
        },
        S::MarkedUnfoldableAndUnfoldsAlready { definition } => {
            F::MarkedUnfoldableAndUnfoldsAlready {
                definition: t.of_the_module(definition),
            }
        }
        S::MutualBlockMarkedUnfoldableAndUnfoldsAlready => {
            F::MutualBlockMarkedUnfoldableAndUnfoldsAlready
        }
        S::TacticInAxiomStatement { tactic } => F::TacticInAxiomStatement {
            tactic: t.bare(tactic),
        },
        S::UnfoldInAxiomStatement => F::UnfoldInAxiomStatement,
        S::ChoiceSensitiveAxiomCone {
            axiom,
            dep,
            cause,
            from_body,
        } => {
            use crate::matter::scope::ChoiceCause as To;
            use antt_tree::finding::parts::ChoiceCause as From;
            let cause = match cause {
                From::Tactic => To::Tactic,
                From::HeuristicCutoff => To::HeuristicCutoff,
                From::UnfoldIn => To::UnfoldIn,
                From::InstanceLookup => To::InstanceLookup,
            };
            F::ChoiceSensitiveAxiomCone {
                axiom: t.of_the_module(axiom),
                dep: t.of_the_module(dep),
                cause,
                from_body,
            }
        }
        S::MutualBlockOfDataAndDefinitions { first_function } => {
            F::MutualBlockOfDataAndDefinitions {
                first_function: t.of_the_module(first_function),
            }
        }
        S::MutualBlockOnlyNeedsSplitting {
            data,
            ref functions,
            ref before,
        } => {
            let all = |all: &[Thing]| all.iter().map(|it| t.of_the_module(*it)).collect();
            let (data, functions, before) = (t.of_the_module(data), all(functions), all(before));
            F::MutualBlockOnlyNeedsSplitting {
                data,
                functions,
                before,
            }
        }
    }
}

fn mismatch(t: &mut T<'_, '_, '_, '_>, place: Place, it: &f::TypeMismatch) -> ElabError {
    use Which::{Actual, Expected};
    use f::TypeMismatch as Y;
    use tm::Finding as F;
    let at = span(place);
    let open = |t: &mut T<'_, '_, '_, '_>, b| {
        let m = t.meta(b);
        Box::new(t.el.open(m))
    };
    let plain = (false, As::Neither);
    match *it {
        Y::OfATerm {
            expected,
            actual,
            ref reason,
        } => {
            let (cx, why) = (t.cx(expected), t.why_of(reason, [expected, actual]));
            let (expected, actual) = (t.val(expected), t.val(actual));
            let refusal = t.el.mismatch(&cx, t.st, &actual, &expected, &why, at);
            let Some(e) = t.node(place) else {
                return refusal;
            };
            match t.el.con_headed(e) && t.counts(place).2 > 0 {
                true => t.or_a_lambda(place, refusal),
                false => t.el.beside_a_short_constructor(refusal, e),
            }
        }
        Y::ChosenByATactic {
            expected,
            actual,
            ref reason,
        } => {
            let found = |expected, actual, reason| F::ChosenByATactic {
                expected,
                actual,
                reason,
            };
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                (Expected, Actual, false),
                found,
            )
        }
        Y::NamedImplicitAlreadyDetermined {
            given,
            written,
            known,
        } => {
            let given = t.el.named_implicit(&t.binder(given));
            let found = |known, written, reason| F::NamedImplicitAlreadyDetermined {
                given: given.clone(),
                written,
                known,
                reason,
            };
            t.differ(at, [known, written], None, (Expected, Actual, false), found)
        }
        Y::IndexOfAConstructor {
            constructor,
            target,
            expected,
            ref reason,
        } => {
            let (cx, why) = (t.cx(expected), t.why(reason, Some(expected)));
            let (constructor, types) =
                (t.constructor(constructor), [t.val(target), t.val(expected)]);
            (t.el).index_of_a_constructor(&cx, t.st, constructor, types, &why, at)
        }
        Y::AnnotationAgainstTheDomain {
            expected,
            actual,
            ref reason,
        } => {
            let how = (Expected, Actual, true);
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                how,
                |expected, actual, reason| F::AnnotationAgainstTheDomain {
                    expected,
                    actual,
                    reason,
                },
            )
        }
        Y::ComLandsElsewhere {
            actual,
            expected,
            ref reason,
        } => {
            let how = (Expected, Actual, false);
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                how,
                |expected, actual, reason| F::ComLandsElsewhere {
                    actual,
                    expected,
                    reason,
                },
            )
        }
        Y::OfAPathConstructorApplication {
            expected,
            actual,
            ref reason,
        } => {
            let (cx, has) = t.both(actual);
            let short_of_arguments = matches!(view(t.st, has), View::Pi { .. });
            let (why, how) = (
                (!short_of_arguments).then_some(reason),
                (Expected, Actual, true),
            );
            let refusal = t.differ(
                at,
                [expected, actual],
                why,
                how,
                |expected, actual, reason| F::OfAPathConstructorApplication {
                    expected,
                    actual,
                    short_of_arguments,
                    reason,
                },
            );
            let unwritten = |l: u32| cx.names_by_level().iter().all(|it| it.0 != l);
            let last = cx.k.lookup(t.st, 0).map(|it| it.ty);
            let peeled = matches!(last, Some(Val::INTERVAL)) && unwritten(cx.lvl().0 - 1);
            match t.why(reason, Some(expected)) {
                UnifyError::Scope { variable, .. } if peeled && unwritten(variable.1) => {
                    t.or_a_lambda(place, refusal)
                }
                _ => refusal,
            }
        }
        Y::MotiveGivesAnotherType {
            expected,
            actual,
            ref reason,
        } => {
            let how = (Actual, Actual, true);
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                how,
                |expected, actual, reason| F::MotiveGivesAnotherType {
                    expected,
                    actual,
                    reason,
                },
            )
        }
        Y::MotiveHasAnotherType {
            expected,
            actual,
            ref reason,
        } => {
            let how = (Actual, Expected, true);
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                how,
                |expected, actual, reason| F::MotiveHasAnotherType {
                    expected,
                    actual,
                    reason,
                },
            )
        }
        Y::KeptFieldHasAnotherType {
            field,
            names,
            expected,
            actual,
            ref reason,
            in_part,
        } => {
            let (field, names, how) = (t.bare(field), t.boxed(names), (Actual, Actual, true));
            // (for what the two compute to)
            let ((cx, e), a) = (t.both(expected), t.val(actual));
            let (want, got, shown) = t.el.two_types(&cx, t.st, &e, &a, at, false);
            let (texts, are) = (
                [want.print(), got.print()],
                [SideIs::Expected, SideIs::Found],
            );
            let sides = [0, 1].map(|k| (are[k].words(), &*texts[k]));
            let what = Compared::Types.words();
            (t.el).compute_sides_later(&cx, t.st, at, what, sides, &shown.printed, [e, a]);
            t.el.the_sides_are(Compared::Types, are);
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                how,
                |expected, actual, reason| {
                    let (field, names) = (field.clone(), names.clone());
                    F::KeptFieldHasAnotherType {
                        field,
                        names,
                        expected,
                        actual,
                        reason,
                        in_part,
                    }
                },
            )
        }
        Y::FcoeVariesTheParameters {
            data_type,
            actual,
            dimension,
            expected,
            ref reason,
        } => {
            let (data_type, dimension) = (Box::new(t.as_printed(data_type)), t.boxed(dimension));
            let how = (Actual, Actual, true);
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                how,
                |expected, actual, reason| {
                    let (data_type, dimension) = (data_type.clone(), dimension.clone());
                    F::FcoeVariesTheParameters {
                        data_type,
                        actual,
                        dimension,
                        expected,
                        reason,
                    }
                },
            )
        }
        Y::TcoeBeginsElsewhere {
            actual,
            expected,
            ref reason,
        } => {
            let how = (Actual, Actual, true);
            t.differ(
                at,
                [expected, actual],
                Some(reason),
                how,
                |expected, actual, reason| F::TcoeBeginsElsewhere {
                    actual,
                    expected,
                    reason,
                },
            )
        }
        Y::PlaceOfASectionAgainstItsBinder { of, wants, binds } => {
            let of = clauses::Operator(t.perhaps(of.filter(|it| !matches!(it, Thing::Var(_)))));
            let found = |wants, binds, reason| F::PlaceOfASectionAgainstItsBinder {
                of: of.clone(),
                wants,
                binds,
                reason,
            };
            t.misfit(at, [wants, binds], None, found).0
        }
        Y::ConstructorUsedAsAFunction {
            constructor: c,
            field,
            wants,
            binds,
        } => {
            use tm::FilledByABinder as B;
            let (of_a_path, laid) = (t.counts(place).2 > 0, t.laid(place, c));
            let constructor = if of_a_path {
                t.bare(c)
            } else {
                t.constructor(c)
            };
            let its = match laid.open.contains(&n(field)) {
                _ if of_a_path => B::NextArgument,
                true => B::OpenPlace,
                false => B::NextMissingField,
            };
            let found = |wants, binds, reason| {
                let (constructor, place) = (constructor.clone(), its.clone());
                F::ConstructorUsedAsAFunction {
                    constructor,
                    place,
                    wants,
                    binds,
                    reason,
                }
            };
            let (mut refusal, escapes) = t.misfit(at, [wants, binds], None, found);
            if of_a_path && escapes {
                refusal = t.or_a_lambda(place, refusal);
            }
            let before = laid.missing.filter(|_| of_a_path).unwrap_or(0);
            t.at_a_missing_field(place, c, before + n(field), refusal)
        }
        Y::ConstructorGivenTooFewArguments {
            constructor: c,
            expected,
        } => {
            let (laid, binders) = (t.laid(place, c), t.peeled(expected).terms);
            let finding = F::ConstructorGivenTooFewArguments {
                constructor: t.constructor(c),
                written: laid.written,
                counts: laid.counts(),
                bound: t.bound(&binders),
            };
            let field = laid.missing.unwrap_or(0) + binders.len().saturating_sub(laid.open.len());
            t.at_a_missing_field(place, c, field, ElabError::of(at, finding))
        }
        Y::ConstructorDoesNotFitTheBinders {
            constructor: c,
            expected,
        } => {
            let (laid, binders) = (t.laid(place, c), t.peeled(expected).terms);
            let finding = F::ConstructorDoesNotFitTheBinders {
                constructor: t.constructor(c),
                written: laid.written,
                left_open: laid.open.len(),
                bound: t.bound(&binders),
                counts: laid.counts(),
                takes: laid.open.len() + laid.missing.map_or(0, |k| laid.fields - k),
            };
            ElabError::of(at, finding)
        }
        Y::TooManyArgumentsForThisConstructor { constructor, call } => {
            let laid = t.laid(call, constructor);
            let (fields, implicit_left_out, written) = (laid.fields, laid.left_out, laid.args);
            let finding = F::TooManyArgumentsForThisConstructor {
                fields,
                implicit_left_out,
                written,
            };
            ElabError::of(at, finding)
        }
        Y::CapOfWhatHasAnUnknownType { undetermined } => {
            use crate::elab::shows::forms::Finding::CapOfWhatHasAnUnknownType as Cap;
            let found = |its_type| M::of_a_tactic(Cap { its_type });
            of_the_call(t.open(at, undetermined, found), t, "cap")
        }
        Y::CapOfWhatIsOfNoCompositeType { its_type } => {
            use crate::elab::shows::forms::Finding::CapOfWhatIsOfNoCompositeType as Cap;
            let its_type = ShownTerm::of(&t.part(its_type));
            of_the_call(
                ElabError::of(at, M::of_a_tactic(Cap { its_type })),
                t,
                "cap",
            )
        }
        Y::ConstructorBuildsAnotherType {
            constructor,
            builds,
            expected,
            ref reason,
        } => {
            let ((cx, v), target) = (t.both(builds), t.peeled(expected).reached);
            let why = t.why(reason, Some(expected));
            let data = match constructor {
                Thing::Item(c) => t.sort_of(GlobalId(c.0)),
                _ => String::new(),
            };
            let (shown, metas) = t.el.show_val_metas(&cx, t.st, &target);
            let (why, constructor) = (t.el.because_and_whose(&why, &metas), t.boxed(constructor));
            let builds = Box::new(t.el.named_bare(&data, None));
            (t.el).noting_what_has_holes(&cx, t.st, &metas, (None, [v, target]), why, |why| {
                why.finds(at, |reason| F::ConstructorBuildsAnotherType {
                    constructor: constructor.clone(),
                    builds: builds.clone(),
                    expected: ShownTerm::of(&shown),
                    reason,
                })
                .with_sides(
                    Some(shown.clone()),
                    Some(names::shown(&data).into_owned().into()),
                )
            })
        }
        Y::BareConstructorAtOtherParameters {
            constructor,
            expected,
            ..
        } => {
            let node = t.node(place);
            let unwritten = node.is_some_and(|it| t.el.ast.stands_in_no_text(it));
            let guest = node.is_some_and(|it| t.el.ast.guest(it).is_some());
            let whole = t.kernel(constructor).and_then(|it| t.el.whole_name_of(it));
            let whole =
                (whole.filter(|_| !guest)).map(|it| t.el.quoted_as_kept(&t.el.whole_name_said(it)));
            let constructor = t.boxed(constructor);
            t.one(
                at,
                expected,
                (false, As::Expected),
                |expected, mut reason| {
                    // (the type is not to be pasted)
                    reason.0.retain(|it| {
                        !matches!(it, crate::matter::reason::Clause::NotInScope { .. })
                    });
                    F::BareConstructorAtOtherParameters {
                        constructor,
                        expected,
                        whole,
                        unwritten,
                        guest,
                        reason,
                    }
                },
            )
        }
        Y::PlainConstructorBuildsAnotherType {
            expected,
            actual,
            ref reason,
        } => {
            let ((cx, a), e) = (t.both(actual), t.peeled(expected).reached);
            let why = t.why(reason, Some(expected));
            let [(want, metas), (got, _)] =
                (t.el).shown_together(&cx, t.st, None, [&e, &a], false, false);
            let why = t.el.because_and_whose(&why, &metas);
            (t.el).noting_what_has_holes(&cx, t.st, &metas, (None, [e, a]), why, |why| {
                let (expected, actual) = (ShownTerm::of(&want), ShownTerm::of(&got));
                why.finds(at, |reason| F::PlainConstructorBuildsAnotherType {
                    expected,
                    actual,
                    reason,
                })
                .with_sides(Some(want.clone()), Some(got.clone()))
            })
        }
        Y::EquivalenceOfAVprojIsAnother {
            ty,
            given,
            of_the_type,
            ref reason,
        } => {
            let of = [ty, given, of_the_type];
            t.premise(at, of, (reason, true), |given, of_the_type, reason| {
                F::EquivalenceOfAVprojIsAnother {
                    given,
                    of_the_type,
                    reason,
                }
            })
        }
        Y::ExpectedTypeBindsMoreThanTheConstructorTakes {
            constructor,
            has,
            remaining,
            reaching,
        } => {
            let (has, reaching, whose) = t.together([has, reaching]);
            whose.finds(at, |reason| {
                F::ExpectedTypeBindsMoreThanTheConstructorTakes {
                    constructor: t.bare(constructor),
                    has: ShownTerm::of(&has),
                    remaining: n(remaining),
                    reaching: ShownTerm::of(&reaching),
                    reason,
                }
            })
        }
        Y::SectionTakesADimension { of, at: its, binds } => {
            let (its, binds, whose) = t.together([its, binds]);
            whose.finds(at, |reason| F::SectionTakesADimension {
                of: clauses::Operator(t.perhaps(of.filter(|it| !matches!(it, Thing::Var(_))))),
                at: ShownTerm::of(&its),
                binds: ShownTerm::of(&binds),
                reason,
            })
        }
        Y::MutualDataDifferInTheTypeOfAParameter {
            declared,
            first,
            nth,
            expected,
            actual,
        } => {
            let (a, e, whose) = t.together([actual, expected]);
            let found = |reason| F::MutualDataDifferInTheTypeOfAParameter {
                declared: t.boxed(declared),
                first: t.boxed(first),
                nth: n(nth),
                expected: ShownTerm::of(&e),
                actual: ShownTerm::of(&a),
                reason,
            };
            let told = whose.finds(at, found).with_sides(Some(e), Some(a));
            match declared {
                Thing::Decl(d) => told.came_out_of(t.back.decls[d.ix()].ast.tree()),
                _ => told,
            }
        }
        Y::CofibrationVariableExpected { actual } => t.one(at, actual, plain, |actual, reason| {
            F::CofibrationVariableExpected { actual, reason }
        }),
        Y::IntervalVariableExpected { actual } => t.one(at, actual, plain, |actual, reason| {
            F::IntervalVariableExpected { actual, reason }
        }),
        Y::CofibrationVariableOfAnOpenType { waits_on } => {
            let waits_on = open(t, waits_on);
            ElabError::of(at, F::CofibrationVariableOfAnOpenType { waits_on })
        }
        Y::IntervalVariableOfAnOpenType { waits_on } => {
            let waits_on = open(t, waits_on);
            ElabError::of(at, F::IntervalVariableOfAnOpenType { waits_on })
        }
        Y::DimensionExpected { ref found } => {
            use p::NoDimension as D;
            use tm::NoDimension as N;
            let found = match *found {
                D::AnotherForm => N::AnotherForm,
                D::Connection => N::Connection,
                D::NoArgument { nth, arity } => N::NoArgument {
                    nth: n(nth),
                    arity: n(arity),
                },
                D::NoOperand => N::NoOperand,
                D::NoVariableHere => N::NoVariableHere,
                D::Number if !matches!(&*t.literal(place), "0" | "1") => N::AnotherForm,
                D::Number => {
                    let digit = t.literal(place);
                    N::Number {
                        digit: t.el.quoted_as_kept(&digit),
                    }
                }
                D::VariableOfAnOpenType { waits_on } => N::VariableOfAnOpenType {
                    waits_on: open(t, waits_on),
                },
                D::VariableOfAnotherType { actual } => {
                    return t.one(at, actual, (false, As::Actual), |actual, reason| {
                        let found = N::VariableOfAnotherType { actual, reason };
                        F::DimensionExpected { found }
                    });
                }
            };
            ElabError::of(at, F::DimensionExpected { found })
        }
        _ => of_records(t, place, it),
    }
}

fn of_records(t: &mut T<'_, '_, '_, '_>, place: Place, it: &f::TypeMismatch) -> ElabError {
    use f::TypeMismatch as Y;
    use tm::Finding as F;
    let (at, plain, expects) = (span(place), (false, As::Neither), (false, As::Expected));
    match *it {
        Y::FieldNameAtAProduct { field, of } => {
            let field = t.bare(field);
            t.one(at, of, plain, |of, reason| F::FieldNameAtAProduct {
                field,
                of,
                reason,
            })
        }
        Y::HasNoField {
            of,
            label,
            named_by,
        } => {
            let label = t.bare(label);
            let named_by =
                same!(named_by, FieldNamedBy, tm::FieldNamedBy: PatternOfARecord, Projection, Open);
            let found = |of, fields, reason| F::HasNoField {
                of,
                label,
                named_by,
                fields,
                reason,
            };
            t.by_fields(at, of, found).0
        }
        Y::MissingField { field, of } => {
            let field = t.bare(field);
            let found = |of, fields, reason| F::MissingField {
                field,
                of,
                fields,
                reason,
            };
            t.by_fields(at, of, found).0
        }
        Y::NotAField { label, of } => {
            let label = t.bare(label);
            let found = |of, fields, reason| F::NotAField {
                label,
                of,
                fields,
                reason,
            };
            t.by_fields(at, of, found).0
        }
        Y::PatternOfARecordLeavesOutAField { of, field } => {
            let field = t.bare(field);
            let found = |of, fields, reason| F::PatternOfARecordLeavesOutAField {
                of,
                field,
                fields,
                reason,
            };
            t.by_fields(at, of, found).0
        }
        Y::NotAFieldOfTheRecord {
            label,
            expected,
            updated,
        } => {
            let ((cx, ty), updated) = (t.both(expected), updated.map(|it| t.tm(it)));
            let View::Record { id, app } = view(t.st, ty) else {
                return t.gave_up(at);
            };
            let decl = t.el.record_read(id).expect("admitted");
            let fields: Vec<Name> = match updated {
                Some(r) => t.el.offered(&cx, t.st, (r, id, app.whole), at),
                None => {
                    let field = |k| t.el.terms().field(decl.fields, k).0;
                    (0..decl.fields.len()).map(field).collect()
                }
            };
            let wanted = t.el.terms().name(&t.label(label));
            let finding = F::NotAFieldOfTheRecord {
                label: t.bare(label),
                record: Box::new(t.el.named_in(&cx, &decl.name)),
                fields: t.el.fields_as_data(&fields),
                further_in: t.el.fields_as_data(&t.el.leading_to(id, wanted)),
                an_update: updated.is_some(),
            };
            ElabError::of(at, finding)
        }
        Y::RecordHasNoField { field, term, ty } => {
            let ((cx, ty), term) = (t.both(ty), t.tm(term));
            let View::Record { id, app } = view(t.st, ty) else {
                return t.gave_up(at);
            };
            let offered = t.el.offered(&cx, t.st, (term, id, app.whole), at);
            let wanted = t.el.terms().name(&t.label(field));
            let elsewhere = (t.el).a_field_elsewhere(&cx, t.st, (term, id), (wanted, at));
            let decl = t.el.record_read(id).expect("admitted");
            let finding = F::RecordHasNoField {
                record: Box::new(t.el.named_in(&cx, &decl.name)),
                field: t.bare(field),
                elsewhere: Box::new(elsewhere),
                fields: t.el.fields_as_data(&offered),
            };
            ElabError::of(at, finding)
        }
        Y::ProductHasFewerComponents { asked, of } => {
            let ty = t.both(of).1;
            let View::RecTy(tele) = view(t.st, ty) else {
                return t.gave_up(at);
            };
            let has = tele.remaining(t.st);
            t.one(at, of, plain, |of, reason| F::ProductHasFewerComponents {
                asked,
                has,
                of,
                reason,
            })
        }
        Y::TupleOfAnotherLength {
            written,
            wanted,
            expected,
        } => {
            let (written, wanted) = (n(written), n(wanted));
            t.one(at, expected, plain, |expected, reason| {
                F::TupleOfAnotherLength {
                    written,
                    wanted,
                    expected,
                    reason,
                }
            })
        }
        Y::TuplePatternOfAnotherLength {
            written,
            expected,
            wanted,
            ..
        } => {
            let in_the_match = None;
            let matched = None;
            t.one(at, expected, expects, |expected, reason| {
                F::TuplePatternOfAnotherLength {
                    in_the_match,
                    matched,
                    written: n(written),
                    expected,
                    wanted: n(wanted),
                    reason,
                }
            })
        }
        Y::NoImplicitArgumentOfThatName {
            given,
            ref expected,
            applied,
        } => {
            let label = t.text(given);
            let mut flags = (t.the_block_gives(place, &label), false);
            if let (Some((_, ty)), Thing::Label(_, false), []) = (applied, given, &expected[..]) {
                let ty = t.both(ty).1;
                flags.1 = t.el.names_a_field(t.st, ty, &label);
            }
            let named = expected.iter().filter(|it| t.text(**it) != "_");
            let finding = F::NoImplicitArgumentOfThatName {
                given: t.bare(given),
                the_block_gives_it: flags.0,
                names_a_field: flags.1,
                expected: named.map(|it| t.bare(*it)).collect(),
            };
            ElabError::of(at, finding)
        }
        Y::NamesNoImplicitField {
            written,
            constructor,
        } => {
            let (ts, name) = (t.el.terms(), t.text(written));
            let params = match t.kernel(constructor) {
                Some(KernelRef::Con(c)) => t.el.data_read(c.data).map(|d| d.params),
                _ => None,
            };
            let named = |all, k| *ts.name_str(ts.field(all, k).0) == *name;
            let a_parameter = params.is_some_and(|all| (0..all.len()).any(|k| named(all, k)));
            ElabError::of(
                at,
                F::NamesNoImplicitField {
                    written: t.bare(written),
                    a_parameter,
                },
            )
        }
        Y::NotALiteralOfTheExtension { expected } => {
            let (digits, natives) = (t.literal(place), t.el.seen.native_bindings());
            let ext = t.data_type(expected).and_then(|it| natives.ext_of(it));
            let finding = F::NotALiteralOfTheExtension {
                extension: t
                    .el
                    .named_extension(ext.and_then(|it| natives.name(it)).unwrap_or("?")),
                digits: t.el.quoted_as_kept(&digits),
            };
            ElabError::of(at, finding)
        }
        Y::NumeralHasNoMeaning { expected } => {
            let digits = t.literal(place);
            let digits = t.el.quoted_as_kept(&digits);
            t.one(at, expected, (true, As::Expected), |expected, reason| {
                F::NumeralHasNoMeaning {
                    digits,
                    expected,
                    reason,
                }
            })
        }
        Y::QuotedTextHasNoMeaning { expected } => {
            let (written, natives) = (t.literal(place), t.el.seen.native_bindings());
            let ext = t.data_type(expected).and_then(|it| natives.ext_of(it));
            let not_read_by =
                (ext.and_then(|it| natives.name(it))).map(|it| t.el.named_extension(it));
            let written = t.el.quoted_as_kept(&written);
            t.one(at, expected, expects, |expected, reason| {
                F::QuotedTextHasNoMeaning {
                    written,
                    expected,
                    not_read_by,
                    reason,
                }
            })
        }
        Y::PartialElementOffItsFace { defined_on } => {
            let defined_on = ShownTerm::of(&t.part(defined_on));
            ElabError::of(at, F::PartialElementOffItsFace { defined_on })
        }
        Y::ImplicitBehindAFaceThatDoesNotHold { implicit, face } => {
            let (implicit, face) = (t.bare(implicit), ShownTerm::of(&t.part(face)));
            ElabError::of(at, F::ImplicitBehindAFaceThatDoesNotHold { implicit, face })
        }
        Y::PointConstructorAtAPath {
            constructor,
            expected,
            own,
        } => {
            let Peeled {
                cx, reached, cubes, ..
            } = t.peeled(expected);
            let fields = match constructor {
                Thing::Item(c) => t.el.seen.row(GlobalId(c.0)).telescope,
                _ => &[][..],
            };
            let may_be_mapped = cubes == [true]
                && fields.iter().filter(|it| it.is_none()).count() == 1
                && Elab::missing_before_an_implicit_field(fields, 0).is_none();
            let (cx, its) = own.map_or((cx, reached), |it| t.both(it));
            let (shown, metas) = t.el.shown(&cx, t.st, &its, false);
            let (constructor, of) = (t.bare(constructor), ShownTerm::of(&shown));
            t.el.whose(&metas)
                .finds(at, |reason| F::PointConstructorAtAPath {
                    constructor,
                    of,
                    may_be_mapped,
                    reason,
                })
        }
        Y::PointConstructorAtATypeEndingInAPath { expected, binders } => {
            let name = t.call(place).2;
            let (constructor, binders) = (t.el.named_so(&name, None), n(binders));
            t.one(at, expected, expects, |expected, reason| {
                F::PointConstructorAtATypeEndingInAPath {
                    constructor,
                    expected,
                    binders,
                    reason,
                }
            })
        }
        Y::TooManyArgumentsForAConstructor => {
            let (constructor, explicit_fields, _, written) = t.counts(place);
            let finding = F::TooManyArgumentsForAConstructor {
                constructor,
                explicit_fields,
                written,
            };
            ElabError::of(at, finding)
        }
        Y::PretypeAsATerm { ty } => ElabError::of(
            at,
            F::PretypeAsATerm {
                only_lines: t.only_lines(ty),
            },
        ),
        Y::VinAtAnOpenType { undetermined } => t.open(at, undetermined, |undetermined| {
            F::VinAtAnOpenType { undetermined }
        }),
        Y::VprojOfAnOpenType { undetermined } => t.open(at, undetermined, |undetermined| {
            F::VprojOfAnOpenType { undetermined }
        }),
        Y::VinAtNoVType { expected } => {
            t.one(at, expected, (true, As::Neither), |expected, reason| {
                F::VinAtNoVType { expected, reason }
            })
        }
        Y::VprojOfNoVType { actual } => t.one(at, actual, (true, As::Neither), |actual, reason| {
            F::VprojOfNoVType { actual, reason }
        }),
        Y::WrittenLevelAboveWhatIsNeeded { at_least, needed } => {
            let (at_least, needed) = (t.level_shown(at_least), t.level_shown(needed));
            ElabError::of(at, F::WrittenLevelAboveWhatIsNeeded { at_least, needed })
        }
        Y::WrongNumberOfLevelArguments { of, takes, given } => {
            let (node, counts) = (t.node(place), (n(takes), n(given)));
            match (of, node.map(|it| t.el.ast.get(it))) {
                (_, Some(A::Head(Head::Derived(it)))) => {
                    let of =
                        t.el.named_bare(&t.el.derived_name(it.sort, &it.which), None);
                    let ((takes, given), hides) = (counts, None);
                    ElabError::of(
                        at,
                        F::WrongNumberOfLevelArguments {
                            of,
                            takes,
                            given,
                            hides,
                        },
                    )
                }
                (Thing::Item(g), Some(A::Head(head))) => {
                    let levels = t.el.seen.row(GlobalId(g.0)).level_names.len();
                    let passed =
                        head.passes().is_some_and(|it| !it.is_empty()) && levels > n(takes);
                    let row = t.el.seen.row(GlobalId(g.0));
                    (t.el).wrong_number_of_levels(&row, counts, passed, (at, node))
                }
                _ => {
                    let (of, (takes, given), hides) = (t.named(of), counts, None);
                    ElabError::of(
                        at,
                        F::WrongNumberOfLevelArguments {
                            of,
                            takes,
                            given,
                            hides,
                        },
                    )
                }
            }
        }
        _ => match of_names(t, it) {
            Some(finding) => t.perhaps_listed(it, ElabError::of(at, finding)),
            None => unworded(EK::TypeMismatch, at, it.code()),
        },
    }
}

/// Those that show no term.
fn of_names(t: &mut T<'_, '_, '_, '_>, it: &f::TypeMismatch) -> Option<tm::Finding> {
    use f::TypeMismatch as Y;
    use tm::Finding as F;
    macro_rules! alike {
        ($($plain:ident),*; $($one:ident $field:ident $how:ident),*; $($more:tt)*) => {
            match *it {
                $(Y::$plain => F::$plain,)*
                $(Y::$one { $field } => F::$one { $field: t.$how($field) },)*
                $($more)*
            }
        };
    }
    let levels = |t: &T<'_, '_, '_, '_>, all: &[Thing]| t.all(all);
    Some(alike!(
        BinderAnnotatedAsAProof, DimensionBinderAnnotatedOtherwise, LevelArgumentsNotAfterTheName,
        NotACofibrationVariable, NotAnIntervalVariable, ParameterOfABlockWithoutAName,
        ParameterWithoutAName, PatternAtAnExtensionType;
        DimensionArgumentInAFaceNotPlain constructor bare,
        EndpointsOfAPathTypeLeftImplicit path_type named,
        FieldGivenTwice field bare,
        FieldTwiceInAPattern field bare,
        ImplicitBinderAtAnExtensionType written bare,
        PathTypeGivenTooManyArguments path_type named,
        PathTypeOverTheParametersOfABlock path_type named,
        PatternBindsAFieldWithImplicits field bare,
        RecursiveFieldInAFaceAppliedOtherwise field bare,
        TuplePatternAtADeclaredRecord record as_printed;
        Y::BinderOfAnInfinitaryFieldIsNoName { nth_binder } => {
            F::BinderOfAnInfinitaryFieldIsNoName { nth_binder: n(nth_binder) }
        }
        Y::CofibrationExpected { a_variable } => F::CofibrationExpected { a_variable },
        Y::DimensionBoundByAnImplicitPattern { arity, written } => {
            F::DimensionBoundByAnImplicitPattern { arity: n(arity), written: t.bare(written) }
        }
        Y::FamilyOfAPathTypeInAnotherUniverse { path_type, takes_it_in, declared, is_in } => {
            F::FamilyOfAPathTypeInAnotherUniverse {
                path_type: t.named(path_type),
                takes_it_in: t.level_shown(takes_it_in),
                declared: t.boxed(declared),
                is_in: t.level_shown(is_in),
            }
        }
        Y::LevelArgumentOfAPathTypeIsAnother { path_type, declared, is_in, given } => {
            F::LevelArgumentOfAPathTypeIsAnother {
                path_type: t.named(path_type),
                declared: t.boxed(declared),
                is_in: t.level_shown(is_in),
                given: t.level_shown(given),
            }
        }
        Y::FieldGivenWholeAndInPart { field, part } => {
            F::FieldGivenWholeAndInPart { field: t.bare(field), part: t.bare(part) }
        }
        Y::FieldNamedLikeAnOpenedOne { field, record } => F::FieldNamedLikeAnOpenedOne {
            field: t.bare(field),
            record: Box::new(t.as_printed(record)),
        },
        Y::RecordOpenedTwice { record } => {
            F::RecordOpenedTwice { record: Box::new(t.as_printed(record)) }
        }
        Y::TwoOpenedFieldsNamedAlike { field, first, record } => F::TwoOpenedFieldsNamedAlike {
            field: t.bare(field),
            first: Box::new(t.as_printed(first)),
            record: Box::new(t.as_printed(record)),
        },
        Y::ImplicitNamedAgain { implicit, of, before_the_next_explicit, .. } => {
            F::ImplicitNamedAgain {
                in_the_match: None,
                implicit: t.bare(implicit),
                of: t.bare(of),
                before_the_next_explicit,
            }
        }
        Y::InOtherBrackets { binder, binds } => F::InOtherBrackets { binder: t.bare(binder), binds },
        Y::MissingFieldsOfARecord { record, ref fields } => {
            F::MissingFieldsOfARecord { record: t.as_printed(record), fields: t.all(fields) }
        }
        Y::MotivesAreNotOneForEachType { written, data_type } => {
            let declared = match t.kernel(data_type) {
                Some(KernelRef::Sort(s)) => t.el.data_read(s.data),
                _ => None,
            };
            let sorts = declared.into_iter().flat_map(|d| d.sorts.iter());
            let types = sorts.map(|it| t.el.named_as_said(&it.name)).collect();
            F::MotivesAreNotOneForEachType { written: n(written), types }
        }
        Y::MutualDataDifferInImplicitParameters { declared, first, nth } => {
            let (declared, first, nth) = (t.bare(declared), t.boxed(first), n(nth));
            F::MutualDataDifferInImplicitParameters { declared, first, nth }
        }
        Y::MutualDataDifferInLevelParameters { declared, levels: ref its, first, ref first_levels } => {
            F::MutualDataDifferInLevelParameters {
                declared: t.of_the_module(declared),
                levels: levels(t, its),
                first: Box::new(t.of_the_module(first)),
                first_levels: levels(t, first_levels),
            }
        }
        Y::MutualFunctionsDifferInLevelParameters { declared, levels: ref its, first, ref first_levels } => {
            F::MutualFunctionsDifferInLevelParameters {
                declared: t.of_the_module(declared),
                levels: levels(t, its),
                first: Box::new(t.of_the_module(first)),
                first_levels: levels(t, first_levels),
            }
        }
        Y::MutualDataDifferInTheNumberOfParameters { declared, takes, first, first_takes } => {
            F::MutualDataDifferInTheNumberOfParameters {
                declared: t.bare(declared),
                takes: n(takes),
                first: t.boxed(first),
                first_takes: n(first_takes),
            }
        }
        Y::MutualDataInDifferentUniverses { declared, ends_in, first, first_ends_in } => {
            F::MutualDataInDifferentUniverses {
                declared: t.bare(declared),
                ends_in: t.level_shown(ends_in),
                first: t.boxed(first),
                first_ends_in: t.level_shown(first_ends_in),
            }
        }
        Y::NamedOrLevelArgumentInAFace { constructor, nth_field, named } => {
            F::NamedOrLevelArgumentInAFace {
                constructor: t.bare(constructor),
                nth_field: n(nth_field),
                named: named.map(|it| t.boxed(it)),
            }
        }
        Y::PathTypeGivenTooFewArguments { path_type, nth } => {
            F::PathTypeGivenTooFewArguments { path_type: t.named(path_type), nth: n(nth) }
        }
        Y::PatternAtABinderSort { domain_is } => {
            F::PatternAtABinderSort { domain_is: sort(domain_is) }
        }
        Y::PatternNamesNoImplicit { written, of, nth, ref here } => F::PatternNamesNoImplicit {
            written: t.bare(written),
            of: t.bare(of),
            nth: n(nth),
            here: t.all(here),
        },
        Y::ProofOfACofibrationNamed { name, domain } => {
            F::ProofOfACofibrationNamed { name: t.bare(name), domain: t.quoted(domain) }
        }
        Y::RecursiveFieldWhereADimensionIsExpected { constructor, field } => {
            let (constructor, field) = (t.bare(constructor), t.bare(field));
            F::RecursiveFieldWhereADimensionIsExpected { constructor, field }
        }
        Y::TakesNoLevelArguments { after } => F::TakesNoLevelArguments {
            after: same!(after, Unleveled, tm::Unleveled: Constructor, Variable, WhereBoundFunction, Hole),
        },
        Y::TupleAtACompositeType { components } => {
            F::TupleAtACompositeType { components: n(components) }
        }
        Y::WrongNumberOfArgumentsForAModule { takes, given } => {
            F::WrongNumberOfArgumentsForAModule { takes: n(takes), given: n(given) }
        }
        _ => return None,
    ))
}

fn case(t: &mut T<'_, '_, '_, '_>, it: &p::Case) -> Box<si::Case> {
    use antt_tree::syntax::{Tm as Text, TmId as Node};
    let tree = t.tree;
    let cases = (0..tree.tms()).map(Node::new).flat_map(|e| match tree[e] {
        Text::Elim { cases, .. } => {
            Vec::from_iter(tree[cases].iter().enumerate().map(|(k, case)| (e, k, case)))
        }
        _ => Vec::new(),
    });
    // (a host may give several cases one place)
    let holds = |body| {
        let mut holds = false;
        tree.walk(body, |e| {
            holds |= Some(e) == t.in_hand;
            !holds
        });
        holds
    };
    let placed = cases.filter(|one| tree.pat_at(one.2.pat) == it.pattern);
    let (e, k, _) = placed
        .min_by_key(|it| !holds(it.2.body))
        .expect("a case of the tree");
    let node = t.node_of(e);
    let A::Elim { cases, .. } = t.el.ast.get(node) else {
        unreachable!("an elim is lowered from one")
    };
    let found = cases[k].clone();
    let written = t.subject_as_written(it.variable, it.pattern);
    let variable = written.map_or_else(
        || t.text(it.variable),
        |it| it.trim_matches(['«', '»']).into(),
    );
    Box::new(crate::elab::shows::matches_sem::forms::case_as_data(
        t.el, &variable, &found,
    ))
}

fn unworded(kind: EK, at: Span, code: &str) -> ElabError {
    ElabError::new(kind, at, format!("this is refused ({code})"))
}

/// A call waits in vain for what is open in its sight.
fn call_waits(t: &mut T<'_, '_, '_, '_>, place: Place, it: &f::RewriteUndetermined) -> ElabError {
    use crate::elab::shows::forms::{Finding as F, GoesBy, TypeOrValue};
    use crate::tactic::At;
    use f::RewriteUndetermined as R;
    let (R::WaitsForWhatItGoesBy { tactic, open, goal }
    | R::WaitsWhereItsTermIsRead { tactic, open, goal }) = *it;
    let ((cx, goal), open, name) = (t.both(goal), t.undetermined(open), t.text(tactic));
    let sight = t.el.open_in_sight(&cx, t.st, Some(goal), true);
    let first =
        |it: TmId| (t.el.metas).first_undetermined_in_what_is_not_zonked(t.el.terms(), it, true);
    let found = sight
        .iter()
        .find(|it| first(it.0) == Some(open))
        .or(sight.first());
    let (tactic, at) = (t.bare(tactic), span(place));
    let mut refusal = match (it, found) {
        (R::WaitsWhereItsTermIsRead { .. }, _) => {
            let what = found.map_or("the goal", |it| &it.1);
            let no = t.el.not_fit_for_the_kernel(open, at, what);
            At::told_anew(no, |refusal| F::WaitsWhereItsTermIsRead { tactic, refusal })
        }
        _ => {
            let of = found.and_then(|it| it.1.split('`').nth(1));
            let written = |x: &&str| {
                cx.writable(t.el)
                    .iter()
                    .flatten()
                    .any(|n| *names::shown(&t.el.terms().name_str(*n)) == **x)
            };
            let of_the_goal = found.is_some_and(|it| it.1 == "the goal");
            let goes_by = match of_the_goal {
                true => GoesBy::Goal,
                false => GoesBy::Hypothesis {
                    name: of.filter(written).map(|x| t.el.named_so(x, None)),
                },
            };
            let (open_in, part) = match found.is_some_and(|it| it.1.starts_with("the value")) {
                true => (TypeOrValue::Value, "value"),
                false => (TypeOrValue::Type, "type"),
            };
            let what = if of_the_goal {
                goes_by.in_words()
            } else {
                format!("the {part} of {}", goes_by.in_words())
            };
            let no = t.el.not_fit_for_the_kernel(open, at, &what);
            At::told_anew(no, |refusal| F::WaitsForWhatItGoesBy {
                tactic,
                goes_by,
                open_in,
                refusal,
            })
        }
    };
    t.el.asks_first_for((open, true), at, &mut refusal);
    open_too(t, &mut refusal);
    of_the_call(refusal, t, &name)
}

/// Beside a call that has waited in vain for one blank: the others that the text has left open.
pub(super) fn open_too(t: &T<'_, '_, '_, '_>, refusal: &mut ElabError) {
    let named = |at| {
        (refusal.related.iter())
            .any(|it| matches!(it, error::Related::Introduced { at: its, .. } if *its == at))
    };
    let lines = t.el.toks.lines(t.el.src);
    let others = t
        .made
        .told
        .blanks
        .iter()
        .filter(|it| (it.owed || it.one_of_many) && it.solution.is_none() && it.solved_at.is_none())
        .filter_map(|it| {
            let what = match it.origin {
                f::BlankOrigin::Written if !named(span(it.at)) => "the `_`".to_string(),
                f::BlankOrigin::Implicit { head, binder, .. } if !named(span(it.at)) => {
                    let (binder, head) = (t.binder(binder), t.text(head));
                    let binder = names::brackets(
                        binder.instance,
                        format_args!("{}", names::shown(&binder.name)),
                    );
                    format!("{binder} of `{}`", names::shown(&head))
                }
                _ => return None,
            };
            let place = crate::message::Place::new(t.el.src, &lines, span(it.at));
            Some(format!(
                "{what} at {}",
                crate::message::antt_syntax::part(&place.into())
            ))
        });
    let mut others = Vec::from_iter(others);
    others.dedup();
    if let Some(more @ 1..) = others.len().checked_sub(8) {
        others.truncate(8);
        others.push(format!("and {more} more"));
    }
    if !others.is_empty() {
        refusal.message.add_aside(&format!(
            "(open too, and to be written unless that decides them: {})",
            others.join(", ")
        ));
    }
}

fn of_the_call(mut refusal: ElabError, t: &T<'_, '_, '_, '_>, tactic: &str) -> ElabError {
    refusal.in_the_call_of(|| t.el.named_bare(tactic, None));
    refusal
}

fn said(t: &mut T<'_, '_, '_, '_>, it: &Finding) -> ElabError {
    t.st.m.meter.probe();
    let (place, at) = (it.at, span(it.at));
    let matter: M = match &it.matter {
        Matter::BoundaryMismatch(it) => return boundary(t, place, it),
        Matter::CannotInfer(it) => return cannot_infer(t, place, it),
        Matter::ConstructorOfWrongType(it) => return wrong_constructor(t, place, it),
        Matter::DependsOnUnadmitted(it) => return unadmitted(t, place, it),
        Matter::ExpectedDataType(it) => return no_data_type(t, at, it),
        Matter::ExpectedFunctionType(it) => return no_function(t, at, it),
        Matter::ExpectedRecord(it) => return no_record(t, place, it),
        Matter::ExpectedType(it) => return no_type(t, at, it),
        Matter::ImplicitRequired(it) => return implicit_required(t, at, it),
        Matter::KernelRejected(it) => return by_the_kernel(t, at, it),
        Matter::NotASignature(it) => return no_signature(t, place, it),
        Matter::TypeMismatch(it) => return mismatch(t, place, it),
        Matter::NestedRecursion(f::NestedRecursion::InsideAnotherType { written }) => {
            return nested(t, place, *written);
        }
        Matter::BySession(k) => return ElabError::from(t.back.refused[n(*k)].clone()),
        Matter::NotYetSupported(it) => not_yet(t, place, it).into(),
        Matter::Scope(it) => scope(t, it).into(),
        Matter::ConstructorArity(it) => match *it {
            f::ConstructorArity::InAFace {
                constructor,
                fields,
                dimensions,
                given,
            } => {
                let (fields, dimensions, given) = (n(fields), n(dimensions), n(given));
                let constructor = t.bare(constructor);
                ca::Finding::InAFace {
                    constructor,
                    fields,
                    dimensions,
                    given,
                }
                .into()
            }
            f::ConstructorArity::InfinitaryFieldBindsTooMany {
                constructor,
                nth_field,
                arguments,
                bound,
            } => {
                let (nth_field, arguments, bound) = (n(nth_field), n(arguments), n(bound));
                let constructor = t.bare(constructor);
                ca::Finding::InfinitaryFieldBindsTooMany {
                    constructor,
                    nth_field,
                    arguments,
                    bound,
                }
                .into()
            }
        },
        Matter::ImplicitNotDetermined(it) => match *it {
            f::ImplicitNotDetermined::ArgumentOfAnInstance { instance } => {
                let argument = t.binder_at(place).filter(|it| it.spelled() != "_");
                let instance = t.bare(instance);
                nd::Finding::ArgumentOfAnInstance { instance, argument }.into()
            }
            f::ImplicitNotDetermined::ArgumentThatIsNeverInferred { of, it_is } => {
                let it_is = same!(it_is, NeverInferred, nd::NeverInferred: Dimension, Cofibration, ProofOfACofibration, RecursiveField);
                let argument = t.binder_at(place).unwrap_or_else(|| t.bare(Thing::None));
                let of = t.declares(of);
                nd::Finding::ArgumentThatIsNeverInferred {
                    argument,
                    of,
                    it_is,
                }
                .into()
            }
            f::ImplicitNotDetermined::InstanceEndsInAnArgument { instance } => {
                let argument = t.binder_at(place).unwrap_or_else(|| t.bare(Thing::None));
                let (instance, argument) = (t.bare(instance), argument.of_an_instance(false));
                nd::Finding::InstanceEndsInAnArgument { instance, argument }.into()
            }
            f::ImplicitNotDetermined::WithNoName { of } => {
                nd::Finding::WithNoName { of: t.declares(of) }.into()
            }
        },
        Matter::Internal(it) => match *it {
            f::Internal::TacticGaveATypeWhereItIsChecked { tactic } => {
                let tactic = t.bare(tactic);
                internal::Finding::TacticGaveATypeWhereItIsChecked { tactic }.into()
            }
            f::Internal::TacticGaveNoTypeWhereItStatesOne { tactic } => {
                let tactic = t.bare(tactic);
                internal::Finding::TacticGaveNoTypeWhereItStatesOne { tactic }.into()
            }
            f::Internal::Invariant { what } => return ElabError::internal(at, what),
            _ => unreachable!("told elsewhere"),
        },
        Matter::LevelTooLarge(it) => match *it {
            f::LevelTooLarge::InferredBeyondTheBound { least, most } => {
                lt::Finding::InferredBeyondTheBound { least, most }.into()
            }
            f::LevelTooLarge::BeyondTheBoundForWrittenLevels { most } => {
                lt::Finding::BeyondTheBoundForWrittenLevels { most }.into()
            }
        },
        Matter::NotStrictlyPositive(it) => match it {
            f::NotStrictlyPositive::LeftOfAnArrow => sp::Finding::LeftOfAnArrow.into(),
            f::NotStrictlyPositive::TypeOfAFieldMentionsTheDeclaration => {
                sp::Finding::TypeOfAFieldMentionsTheDeclaration.into()
            }
        },
        Matter::NotStructural(f::NotStructural::RecursiveCallAtOtherLevels { function }) => {
            st_::Finding::RecursiveCallAtOtherLevels {
                function: t.bare(*function),
            }
            .into()
        }
        Matter::NumeralTooLarge(f::NumeralTooLarge::WrittenOutInConstructors {
            at: ty, ..
        }) => {
            let ((cx, ty), digits) = (t.both(*ty), t.literal(place));
            let (shown, _) = t.el.shown(&cx, t.st, &ty, false);
            let (digits, at) = (t.el.quoted_as_kept(&digits), ShownTerm::of(&shown));
            let most = crate::elab::shows::term::UNARY_NUMERAL_MAX;
            nt::Finding::WrittenOutInConstructors { digits, at, most }.into()
        }
        Matter::RewriteNeedsPath(it) => {
            use f::RewriteNeedsPath as R;
            use rp::Finding as F;
            match *it {
                R::BackOutsideAList => F::BackOutsideAList,
                R::NameOfASetAsATerm => F::NameOfASetAsATerm,
                R::RulesetAsATerm { ruleset } => F::RulesetAsATerm {
                    ruleset: t.bare(ruleset),
                },
            }
            .into()
        }
        Matter::ScrutineeInCase(it) => {
            use f::ScrutineeInCase as S;
            match it {
                S::CallStandsAtTheScrutinee { case: it } => {
                    si::Finding::CallStandsAtTheScrutinee { case: case(t, it) }
                }
                S::ScrutineeInARecursiveCall { case: it } => {
                    si::Finding::ScrutineeInARecursiveCall { case: case(t, it) }
                }
                S::ScrutineeUsedInACase { case: it } => {
                    si::Finding::ScrutineeUsedInACase { case: case(t, it) }
                }
            }
            .into()
        }
        Matter::RewriteUndetermined(it) => return call_waits(t, place, it),
        Matter::TacticRefused(f::TacticRefused::NoCallWithListsAlone) => {
            let found = M::of_a_tactic(crate::elab::shows::forms::Finding::NoCallWithListsAlone);
            return of_the_call(ElabError::of(at, found), t, "first_of");
        }
        Matter::Unsupported(it) => {
            use f::Unsupported as U;
            use un::Finding as F;
            match *it {
                U::ImplicitBinderInsideAType { binder } => F::ImplicitBinderInsideAType {
                    binder: t.perhaps(binder),
                },
                U::InductionInduction { member } => F::InductionInduction {
                    member: t.bare(member),
                },
                U::NoDecisionOverAFunctionField { sort } => {
                    F::NoDecisionOverAFunctionField { sort: t.bare(sort) }
                }
                U::PatternOnAConstructorBeingDeclared => F::PatternOnAConstructorBeingDeclared,
                U::RefersToItsOwnDeclarationGroup { member } => {
                    return t.el.refers_to_its_own_group(&t.text(member), at);
                }
                U::TypeDiffersUnderTheFaces { one, other } => F::TypeDiffersUnderTheFaces {
                    one: t.term_tm(one),
                    other: t.term_tm(other),
                },
            }
            .into()
        }
        _ => return unworded(super::words::kind(it.kind()), at, it.code()),
    };
    ElabError::of(at, matter)
}

/// The hints of a call through whose argument the refusal came out.
fn in_a_call(t: &mut T<'_, '_, '_, '_>, it: &InACall, mut refusal: ElabError) -> ElabError {
    let ((cx, ty), head) = (t.both(it.ty), t.text(it.head));
    let (Some(argument), Some(call)) = (t.node(it.argument), t.node(it.call)) else {
        return refusal;
    };
    let head = if matches!(it.head, Thing::None | Thing::Var(_)) {
        ""
    } else {
        &*head
    };
    let (mut args, mut under) = (Vec::new(), call);
    while let A::App(f, arg) = t.el.ast.get(under) {
        args.push((t.el.span(under), arg.clone()));
        under = *f;
    }
    args.reverse();
    if let A::OpApp { args: operands, .. } = t.el.ast.get(under) {
        let operands = operands.iter().flatten();
        args.splice(
            0..0,
            operands.map(|a| (t.el.span(under), Arg::Explicit(*a))),
        );
    }
    let is_it = |it: &(Span, Arg)| matches!(it.1, Arg::Explicit(a) if a == argument);
    let Some(k) = args.iter().position(is_it) else {
        return refusal;
    };
    let (upto, more) = (args[k].0, &args[k + 1..]);
    let before = (args[..k].iter()).filter(|it| matches!(it.1, Arg::Explicit(_)));
    let before = before.count();
    let tele = match (t.el.ast.get(under), it.head) {
        (A::Head(Head::Global(..) | Head::FromOutside(_) | Head::Derived(_)), _) => {
            t.el.telescope_of(under).0
        }
        (
            A::OpApp {
                op: Head::Global(g, passes),
                ..
            },
            _,
        ) => t.el.global_skeleton(*g, passes).0,
        (_, Thing::Decl(d)) => t.skeleton_of(d),
        (_, Thing::Field(g, _)) => {
            let whole = t.el.seen.row(GlobalId(g.0)).telescope;
            whole
                .splitn(2, Option::is_none)
                .last()
                .unwrap_or_default()
                .to_vec()
        }
        _ => Vec::new(),
    };
    let explicit = (0..).filter(|k| tele.get(*k).is_none_or(Option::is_none));
    let position = explicit.into_iter().nth(before).expect("there is no last");
    let point =
        |c: antt_terms::syntax::ConRef| t.el.data_read(c.data).is_some_and(|d| d.con(c).dims == 0);
    if let (Some(KernelRef::Con(c)), Thing::Item(g)) = (t.kernel(it.head), it.head)
        && point(c)
    {
        let fields = t.el.seen.row(GlobalId(g.0)).telescope.iter();
        let mut written = t.el.con_written_explicit(call);
        if let A::OpApp { args, .. } = t.el.ast.get(call) {
            written += args.iter().filter(|it| it.is_none()).count();
        }
        let over = written.saturating_sub(fields.filter(|it| it.is_none()).count());
        return t
            .el
            .of_a_constructors_argument(refusal, argument, over, head);
    }
    match view(t.st, ty) {
        View::Ext(_) if position != 0 => {
            (t.el).perhaps_one_too_many_for_a_path(&mut refusal, argument, head);
        }
        View::Pi { dom, cod, .. } => {
            let seen = view_unless_defined(t.st, dom);
            if matches!(seen, View::IType | View::CofType | View::PrfType(_)) {
                return refusal;
            }
            if !it.solved {
                let (now, places) = (
                    crate::elab::shows::solutions(t.el),
                    (head, &*tele, position + 1),
                );
                let of = (argument, now);
                (t.el).perhaps_with_arguments_too_many(
                    &cx,
                    t.st,
                    &mut refusal,
                    of,
                    &cod,
                    places,
                    more,
                );
            }
            if more.is_empty() && !antt_text::atoms::has_a_hole(head) {
                let of = (argument, upto);
                (t.el).perhaps_projected_from_the_call(&cx, t.st, &mut refusal, of, ty);
            }
        }
        _ => {}
    }
    refusal
}

/// Whether a member of the group heads it.
fn is_a_member(tree: &antt_tree::Tree, e: antt_tree::syntax::TmId) -> bool {
    use antt_tree::syntax::Tm;
    match tree[e] {
        Tm::App(head, _) => matches!(tree[head], Tm::Sibling(_)),
        it => matches!(it, Tm::Sibling(_)),
    }
}

/// The hints that go by the text around the refusal's place.
fn by_the_text(t: &mut T<'_, '_, '_, '_>, it: &Finding, mut refusal: ElabError) -> ElabError {
    use antt_tree::syntax::{ArgKind, DeclId, Pat, PatHead, Tm, TmId};
    let at = it.at;
    let of_the_line = matches!(
        it.matter,
        Matter::NotASignature(f::NotASignature::CoeLeavesItsSort { .. })
    ) || !matches!(
        t.tree[t.tree.root()].kind,
        DeclKind::Data { .. } | DeclKind::Mutual(_)
    );
    let tree = t.tree;
    let all = || (0..tree.tms()).map(TmId::new);
    let restricted = |k: TmId| matches!(tree[k], Tm::Sub(a, _) if tree.at(a) == at);
    if all().any(restricted)
        && let Some(a) = t.node(at)
    {
        refusal = t.el.of_what_is_restricted(a, refusal);
    }
    let within = |k: TmId| tree.at(k).start <= at.start && at.end <= tree.at(k).end;
    for k in all() {
        match tree[k] {
            Tm::Elim { motives, cases, .. } => {
                let data = |c: &antt_tree::syntax::Case| match tree[c.pat] {
                    Pat::Con(PatHead::Con(all), _) => tree[all].first().copied(),
                    _ => None,
                };
                let of = tree[cases].iter().find_map(data).map(Thing::Item);
                let indices = match of.and_then(|c| t.kernel(c)) {
                    Some(KernelRef::Con(c)) => (t.el.data_read(c.data))
                        .map_or(0, |d| d.sorts[d.con(c).sort as usize].nindices as usize),
                    _ => 0,
                };
                let motive = tree[motives].iter().find(|m| within(**m));
                if let Some(motive) = motive.map(|m| t.node_of(*m)) {
                    use crate::elab::shows::matches_sem::forms::with_what_a_motive_binds;
                    refusal = with_what_a_motive_binds(t.el, motive, indices, refusal);
                }
            }
            Tm::Coe { line, .. } if within(line) && is_a_member(tree, line) && !of_the_line => {
                refusal.message.prepend(
                    "the line of this `fcoe` in a face, read as a sort instance `(z. X p̄ ē)`: ",
                );
            }
            _ => {}
        }
    }
    for d in (0..tree.decls()).map(DeclId::new) {
        let DeclKind::Data { cons, .. } = tree[d].kind else {
            continue;
        };
        let is_an_end = |con: &antt_tree::syntax::Con| {
            let mut end = con.ty;
            while let Tm::Pi(_, cod) = tree[end] {
                end = cod;
            }
            let here = |a: &antt_tree::syntax::Arg| matches!(a.kind, ArgKind::Explicit(e) if tree.at(e) == at);
            matches!(tree[end], Tm::App(_, args) if !is_a_member(tree, end) && tree[args].iter().any(here))
        };
        if tree[cons].iter().any(is_an_end) {
            refusal = crate::elab::shows::decl::perhaps_a_square(refusal, t.bare(Thing::Decl(d)));
        }
    }
    let holds = |k: &TmId| tree.at(*k).start <= at.start && at.end <= tree.at(*k).end;
    let widest = all()
        .filter(holds)
        .max_by_key(|k| tree.at(*k).end - tree.at(*k).start);
    if let Some(text) = widest.map(|k| t.node_of(k)) {
        t.el.perhaps_left_by_a_call(text, &mut refusal);
    }
    refusal
}

/// Whether it is worded here.
fn is_said_here(it: &Finding) -> bool {
    use f::{Internal as I, KernelRejected as R};
    match &it.matter {
        Matter::KernelRejected(
            R::DerivedDefinitionAtTooLargeALevel { .. }
            | R::DerivedDefinitionMetALimit { .. }
            | R::PreparingTheDerivedDefinitionsMetALimit { .. }
            | R::ElaborationMetALimit { .. },
        )
        | Matter::ByATactic { .. }
        | Matter::OfAMatch { .. }
        | Matter::Declined(_) => false,
        Matter::Internal(it) => matches!(
            it,
            I::Invariant { .. }
                | I::TacticGaveATypeWhereItIsChecked { .. }
                | I::TacticGaveNoTypeWhereItStatesOne { .. }
        ),
        _ => true,
    }
}

/// With the hints that the rules around the refused one add. For a finding that did not wait.
pub(super) fn worded(t: &mut T<'_, '_, '_, '_>, it: &Finding) -> ElabError {
    if let Matter::Declined(why) = it.matter {
        return super::plainly(it, &format!(": {why}"));
    }
    let refusal = match is_said_here(it) {
        true => said(t, it),
        false => super::plainly(it, ""),
    };
    hinted(t, it, refusal)
}

pub(super) fn hinted(t: &mut T<'_, '_, '_, '_>, it: &Finding, refusal: ElabError) -> ElabError {
    let refusal = match it.open {
        Some(Meta::Blank(b)) => refusal.about(t.meta(b)),
        _ => refusal,
    };
    let refusal = (it.within.iter()).fold(refusal, |refusal, call| in_a_call(t, call, refusal));
    by_the_text(t, it, refusal)
}
