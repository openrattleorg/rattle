// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The definitions that are derived from a data declaration (s6 §6.7), and a record's projection functions.

mod by_fields;
mod confusion;
mod text;

use crate::items::Body;
use crate::{Called, El, Res};
use antt_tree::finding::{Internal, KernelKind, KernelRejected, Matter, Said, Thing};
use antt_tree::ids;
use antt_tree::looks::Prim;
use antt_tree::made::{Declared, Role};
use antt_tree::rows::{Derived, Kernel};
use antt_tree::syntax::{DeclId, DeclKind};
use antt_tree::{Finding, Place};
use antt_values::globals::{Data, Field};
use antt_values::view::catch;
use antt_values::{ConId, DataId, Level, Limit, Name, Node, Stopped, Tm};
use std::rc::Rc;
use text::*;

/// What is known of a constructor's field beside its type.
#[derive(Clone)]
struct Of {
    level: Level,
    /// how many parameters and external fields its type stands under
    under: usize,
    /// a later field's type names it; depends on it
    named: bool,
    depended_on: bool,
}

struct Gen<'e, 'a, 'h> {
    el: &'e mut El<'a, 'h>,
    pad: Pad,
    prim: Prim,
    id: DataId,
    data: &'h Data,
    fields: Vec<Vec<Of>>,
    params: Tele,
    /// the whole names of the sorts, and the names of the constructors
    names: (Vec<String>, Vec<String>),
    /// the declaration's levels; one more; its join with the universe
    own: Vec<Level>,
    kappa: (Level, String),
    top: Level,
    at: Place,
    /// the definition that is being written
    in_hand: Thing,
    /// before that: the constructor and the two fields that are being compared
    asked: Option<(u32, (u32, u32))>,
}

impl Gen<'_, '_, '_> {
    fn v(&mut self, name: &str) -> V {
        // (with the nodes that bind and name it)
        self.el.m.holds_beside(192);
        let name = self.el.m.name(name);
        self.pad.fresh(name)
    }

    fn ps(&self) -> Vec<E> {
        vars(&bound(&self.params))
    }

    fn def(&mut self, id: u32, levels: &[Level]) -> E {
        let (d, levels) = (self.el.m.def_id(id), self.el.m.levels(levels));
        closed(self.el.m.reference(Node::Def(d, levels)))
    }

    /// A derived definition at the parameters.
    fn derived(&mut self, id: u32, kappa: bool) -> E {
        let levels = Vec::from_iter(
            self.own
                .iter()
                .copied()
                .chain(kappa.then_some(self.kappa.0)),
        );
        app(&self.def(id, &levels), self.ps())
    }

    fn begins(&mut self, whole: &str) {
        self.in_hand = Thing::Bare(crate::told::sym(self.el.m.name(whole)));
    }

    fn put(&mut self, whole: &str, kappa: bool, tele: &[(V, E)], ty: E, body: E) -> Res<u32> {
        self.el.m.meter.anew();
        self.el.m.price_terms_anew();
        self.begins(whole);
        let all = [&self.params[..], tele].concat();
        let (ty, body) = (pis(&all, ty), lams(&bound(&all), body));
        let [ty, body] = [ty, body].map(|e| self.el.written_out(&mut self.pad, &e));
        let more = kappa.then_some(&*self.kappa.1);
        let put =
            self.el
                .put_def_with(Role::Derived, whole, more, ty, Body::Defined(body), self.at);
        let definition = self.in_hand;
        put.map(|it| it.0).map_err(|no| match &no.matter {
            Matter::KernelRejected(KernelRejected::RefusedByTheKernel { refused }) => {
                match (refused.kind, refused.sentence) {
                    (KernelKind::LevelTooLarge, sentence) => {
                        KernelRejected::DerivedDefinitionAtTooLargeALevel {
                            definition,
                            sentence,
                        }
                        .at(self.at)
                    }
                    (KernelKind::ResourceLimit, sentence) => {
                        KernelRejected::DerivedDefinitionMetALimit {
                            definition,
                            limit: refused.limit,
                            sentence,
                        }
                        .at(self.at)
                    }
                    (_, sentence) => Internal::DerivedDefinitionRejectedByTheKernel {
                        definition,
                        sentence,
                    }
                    .at(self.at),
                }
            }
            _ => no,
        })
    }

    fn universe(&mut self, l: Level) -> E {
        self.el.universe_text(l)
    }

    fn succ(&mut self, l: Level) -> Level {
        self.el.m.level_succ(l)
    }

    fn unit(&mut self, l: Level) -> E {
        let (r, levels) = (self.el.m.record_id(self.prim.unit), self.el.m.levels(&[l]));
        closed(self.el.m.reference(Node::Record(r, levels)))
    }

    fn sort(&mut self, s: u32, indices: &[E]) -> E {
        let levels = self.el.m.levels(&self.own);
        let former = closed(self.el.m.reference(Node::Data(self.id, s, levels)));
        app(
            &former,
            self.ps().into_iter().chain(indices.iter().cloned()),
        )
    }

    fn con(&self, c: usize, fields: Vec<E>) -> E {
        Rc::new(X::Con(ConId(self.data.first_con.0 + c as u32), fields))
    }

    fn indexed(&self, s: u32) -> bool {
        !self.data.sorts[s as usize].indices.is_empty()
    }

    /// The type of a sort's elements, each with its indices before it where the sort has some: two elements may stand at different ones.
    fn whole(&mut self, s: u32) -> E {
        match self.indexed(s) {
            true => Rc::new(X::Times(self.family(s, "x"))),
            false => self.sort(s, &[]),
        }
    }

    /// `c` at these fields, as an element of `whole`.
    fn whole_con(&mut self, c: usize, fields: Vec<E>) -> E {
        let con = &self.data.cons[c];
        if !self.indexed(con.sort) {
            return self.con(c, fields);
        }
        let env = self.env(c, &fields);
        let at = |&t: &Tm| Rc::new(X::At(t, env.clone(), env.len()));
        let mut parts = Vec::from_iter(con.indices.iter().map(at));
        parts.push(self.con(c, fields));
        tuple(parts)
    }

    fn cons_of(&self, s: u32) -> Vec<usize> {
        (0..self.data.cons.len())
            .filter(|&c| self.data.cons[c].sort == s)
            .collect()
    }

    fn field_vars(&mut self, c: usize) -> Vec<V> {
        let all = &self.data.cons[c].names[..self.fields[c].len()];
        all.iter().map(|&x| self.pad.fresh(x)).collect()
    }

    /// What the types of a constructor's fields stand under, where these are the fields.
    fn env(&mut self, c: usize, fields: &[E]) -> Rc<[E]> {
        self.el.m.meter.charge(fields.len() as u64);
        let external = |(f, x): (&Field, &E)| matches!(f, Field::Ext(_)).then(|| x.clone());
        (self.ps().into_iter())
            .chain(
                self.data.cons[c]
                    .fields
                    .iter()
                    .zip(fields)
                    .filter_map(external),
            )
            .collect()
    }

    /// Of a recursive field: its arguments, its sort and its indices.
    fn recursive(&mut self, c: usize, k: usize, env: &Rc<[E]>) -> Option<(Tele, u32, Vec<E>)> {
        let Field::Rec {
            doms,
            sort,
            indices,
            names,
        } = &self.data.cons[c].fields[k]
        else {
            return None;
        };
        let under = self.fields[c][k].under;
        let ys = Vec::from_iter(names.iter().map(|&y| self.pad.fresh(y)));
        let env: Rc<[E]> = env[..under].iter().cloned().chain(vars(&ys)).collect();
        let at = |t, n| Rc::new(X::At(t, env.clone(), under + n));
        let tele = ys
            .iter()
            .zip(doms)
            .enumerate()
            .map(|(n, (&y, &a))| (y, at(a, n)))
            .collect();
        Some((
            tele,
            *sort,
            indices.iter().map(|&e| at(e, doms.len())).collect(),
        ))
    }

    fn field_type(&mut self, c: usize, k: usize, env: &Rc<[E]>) -> E {
        match (&self.data.cons[c].fields[k], self.recursive(c, k, env)) {
            (_, Some((doms, sort, indices))) => pis(&doms, self.sort(sort, &indices)),
            (&Field::Ext(t), _) => Rc::new(X::At(t, env.clone(), self.fields[c][k].under)),
            _ => unreachable!(),
        }
    }

    fn field_tele(&mut self, c: usize, xs: &[V]) -> Tele {
        let env = self.env(c, &vars(xs));
        (0..xs.len())
            .map(|k| (xs[k], self.field_type(c, k, &env)))
            .collect()
    }

    /// The indices of a sort, and an element called `name`.
    fn family(&mut self, s: u32, name: &str) -> Tele {
        let sort = &self.data.sorts[s as usize];
        let is = Vec::from_iter(sort.names.iter().map(|&i| self.pad.fresh(i)));
        let env: Rc<[E]> = self.ps().into_iter().chain(vars(&is)).collect();
        let each = |(k, (&i, &a))| (i, Rc::new(X::At(a, env.clone(), self.params.len() + k)));
        let mut tele = Tele::from_iter(is.iter().zip(&sort.indices).enumerate().map(each));
        tele.push((self.v(name), self.sort(s, &vars(&is))));
        tele
    }

    /// The fields with a hypothesis called `name` after each recursive one: all binders, the fields, the hypotheses by field.
    fn method(&mut self, c: usize, name: &str) -> (Vec<V>, Vec<V>, Vec<Option<V>>) {
        let (xs, mut all, mut hyps) = (self.field_vars(c), Vec::new(), Vec::new());
        for (k, &x) in xs.iter().enumerate() {
            let h = matches!(self.data.cons[c].fields[k], Field::Rec { .. }).then(|| self.v(name));
            all.extend([x].into_iter().chain(h));
            hyps.push(h);
        }
        (all, xs, hyps)
    }

    fn elim(&mut self, s: u32, level: Level, motives: Vec<E>, methods: Vec<E>) -> E {
        let levels = self.el.m.levels(&[&self.own[..], &[level]].concat());
        let head = closed(self.el.m.elim_node(self.id, s, levels));
        app(&head, self.ps().into_iter().chain(motives).chain(methods))
    }

    /// The eliminator of a sort that computes nothing at the other sorts.
    fn elim_alone(
        &mut self,
        s: u32,
        level: Level,
        motive: E,
        mut method: impl FnMut(&mut Self, usize) -> E,
    ) -> E {
        let data = self.data;
        let each = |t| match t == s {
            true => motive.clone(),
            false => lams(&bound(&self.family(t, "_")), self.unit(level)),
        };
        let motives = (0..data.sorts.len() as u32).map(each).collect();
        let each = |c: usize| match self.data.cons[c].sort == s {
            true => method(self, c),
            false => lams(&self.method(c, "_").0, tuple([])),
        };
        let methods = (0..data.cons.len()).map(each).collect();
        self.elim(s, level, motives, methods)
    }

    /// `elim_alone` for a motive over `whole`. It is told the element, which is x where the sort has no index.
    fn elim_whole(
        &mut self,
        (s, x): (u32, V),
        level: Level,
        motive: impl FnOnce(&mut Self, E) -> E,
        method: impl FnMut(&mut Self, usize) -> E,
    ) -> E {
        let (all, it) = match self.indexed(s) {
            true => {
                let all = bound(&self.family(s, "x"));
                (all.clone(), tuple(vars(&all)))
            }
            false => (vec![x], var(x)),
        };
        let motive = lams(&all, motive(self, it));
        self.elim_alone(s, level, motive, method)
    }

    /// The eliminator `f` at an element of `whole`.
    fn at_whole(&self, s: u32, f: &E, it: E) -> E {
        match self.data.sorts[s as usize].indices.len() {
            0 => app(f, [it]),
            n => app(f, (0..=n).map(|k| proj(&it, k))),
        }
    }

    /// The eliminator `f` as a function on `whole`.
    fn on_whole(&mut self, s: u32, f: E) -> E {
        if !self.indexed(s) {
            return f;
        }
        let x = self.v("x");
        lams(&[x], self.at_whole(s, &f, var(x)))
    }

    fn motives(&mut self) -> Tele {
        let data = self.data;
        let each = |s| {
            (
                self.v("P"),
                pis(&self.family(s, "x"), self.universe(self.kappa.0)),
            )
        };
        (0..data.sorts.len() as u32).map(each).collect()
    }

    /// For each recursive field y two parts: `first` at its sort, indices, `y ȳ` and `h ȳ`, and the hypothesis h.
    fn memo(
        &mut self,
        c: usize,
        name: &str,
        types: bool,
        first: impl Fn(u32, Vec<E>, E) -> E,
    ) -> (Vec<V>, Vec<V>, Vec<E>) {
        let (all, xs, hyps) = self.method(c, name);
        let (env, mut parts) = (self.env(c, &vars(&xs)), Vec::new());
        for (k, h) in hyps.into_iter().enumerate() {
            if let (Some(h), Some((doms, sort, mut args))) = (h, self.recursive(c, k, &env)) {
                let ys = bound(&doms);
                let [x, h_at] = [xs[k], h].map(|f| app(&var(f), vars(&ys)));
                args.push(x);
                let first = first(sort, args, h_at.clone());
                parts.extend(if types {
                    [pis(&doms, first), pis(&doms, h_at)]
                } else {
                    [lams(&ys, first), var(h)]
                });
            }
        }
        (all, xs, parts)
    }

    fn below_types(&mut self, ps: &Tele, found: &mut [Derived]) -> Res<Vec<E>> {
        let (sorts, high, top) = (
            self.data.sorts.len() as u32,
            self.succ(self.top),
            self.universe(self.top),
        );
        let (mut methods, mut shared) = (Vec::new(), Vec::new());
        for c in 0..self.data.cons.len() {
            let (all, xs, parts) =
                self.memo(c, "B", true, |s, args, _| app(&var(ps[s as usize].0), args));
            let parts = Tele::from_iter(parts.into_iter().map(|a| (self.v("_"), a)));
            let body = if parts.is_empty() {
                self.unit(self.top)
            } else {
                Rc::new(X::Times(parts))
            };
            methods.push(lams(&all, body));
            if sorts > 1 {
                let (env, mut tele, mut hyps) =
                    (self.env(c, &vars(&xs)), Tele::new(), all.iter().skip(1));
                for (k, x) in self.field_tele(c, &xs).into_iter().enumerate() {
                    tele.push(x);
                    if let Some((doms, ..)) = self.recursive(c, k, &env) {
                        tele.push((*hyps.next().expect("a hypothesis"), pis(&doms, top.clone())));
                    }
                    hyps.next();
                }
                let m = self.v("m");
                shared.push((
                    m,
                    pis(&tele, top.clone()),
                    std::mem::replace(&mut methods[c], var(m)),
                ));
            }
        }
        let motives =
            Vec::from_iter((0..sorts).map(|s| lams(&bound(&self.family(s, "_")), top.clone())));
        let each = Vec::from_iter(
            (0..sorts).map(|s| self.elim(s, high, motives.clone(), methods.clone())),
        );
        if sorts == 1 {
            return Ok(each);
        }
        let types = Tele::from_iter(
            (0..sorts).map(|s| (self.v("_"), pis(&self.family(s, "x"), top.clone()))),
        );
        let whole = antt_tree::names::Made::Belows.below(&self.names.0[0]);
        let all = self.put(
            &whole,
            true,
            ps,
            Rc::new(X::Times(types)),
            lets(&shared, tuple(each)),
        )?;
        found[0].belows = Some(all);
        let all = app(&self.derived(all, true), vars(&bound(ps)));
        Ok((0..sorts as usize).map(|s| proj(&all, s)).collect())
    }

    fn below(&mut self, s: u32, ps: &Tele, found: &mut [Derived]) -> Res {
        let (data, sorts) = (self.data, self.data.sorts.len() as u32);
        let each = |it: &Derived| {
            app(
                &self.derived(it.below_ty.expect("derived"), true),
                vars(&bound(ps)),
            )
        };
        let below = Vec::from_iter(found.iter().map(each));
        let (steps, mut tele) = (Vec::from_iter((0..sorts).map(|_| self.v("F"))), ps.clone());
        for t in (0..sorts).filter(|&t| t != s).chain([s]) {
            let mut family = self.family(t, "x");
            let args = vars(&bound(&family));
            family.push((self.v("_"), app(&below[t as usize], args.clone())));
            tele.push((
                steps[t as usize],
                pis(&family, app(&var(ps[t as usize].0), args)),
            ));
        }
        let motive = |t: u32| {
            let family = bound(&self.family(t, "x"));
            lams(&family, app(&below[t as usize], vars(&family)))
        };
        let motives = (0..sorts).map(motive).collect();
        let method = |c| {
            let (all, _, parts) = self.memo(c, "b", false, |t, args, h| {
                app(&var(steps[t as usize]), args.into_iter().chain([h]))
            });
            lams(&all, tuple(parts))
        };
        let methods = (0..data.cons.len()).map(method).collect();
        let (body, family) = (
            self.elim(s, self.top, motives, methods),
            self.family(s, "x"),
        );
        let (args, name) = (vars(&bound(&family)), self.names.0[s as usize].clone());
        let ty = pis(&family, app(&below[s as usize], args.clone()));
        let memo = self.put(&format!("{name}.below"), true, &tele, ty, body)?;
        tele.extend(family);
        let at = app(&self.derived(memo, true), vars(&bound(&tele)));
        let body = app(&var(steps[s as usize]), args.iter().cloned().chain([at]));
        let rec = self.put(
            &format!("{name}.rec_below"),
            true,
            &tele,
            app(&var(ps[s as usize].0), args),
            body,
        )?;
        (found[s as usize].below, found[s as usize].rec) = (Some(memo), Some(rec));
        Ok(())
    }

    fn all(&mut self) -> Res<Vec<Derived>> {
        let (sorts, ps) = (self.data.sorts.len() as u32, self.motives());
        let level_names = Vec::from_iter(self.el.level_names().into_iter().map(String::from));
        let mut found = vec![
            Derived {
                level_names,
                kappa: self.kappa.1.clone(),
                ..Derived::default()
            };
            sorts as usize
        ];
        let below = self.below_types(&ps, &mut found)?;
        for (s, body) in (0..sorts).zip(below) {
            if self.data.info().plain {
                self.no_confusion(s, &mut found[s as usize])?;
                self.by_fields(s, &mut found[s as usize])?;
            }
            let ty = pis(&self.family(s, "x"), self.universe(self.top));
            let whole = format!("{}.Below", self.names.0[s as usize]);
            found[s as usize].below_ty = Some(self.put(&whole, true, &ps, ty, body)?);
        }
        (0..sorts).try_for_each(|s| self.below(s, &ps, &mut found))?;
        // (the kernel holds the built-in modules as a text of its own, and there `Id` and `◌≤◌` have none; no library's module is named so)
        let built_in = self.names.0.iter().any(|it| it.starts_with("Prim."));
        if !self.data.info().plain && !built_in {
            self.confusion_over_indices(&mut found)?;
        }
        Ok(found)
    }

    /// No confusion for each sort of a signature with an index. Where that meets a limit, there is none for any sort, and what stood before stays.
    fn confusion_over_indices(&mut self, found: &mut Vec<Derived>) -> Res {
        let (mark, before) = (self.el.lifts_mark(), found.clone());
        let made = catch(
            self,
            |it| it.el.m,
            |it| {
                it.el.m.meter.anew();
                for c in 0..it.data.cons.len() {
                    it.fields[c] = it.el.fields_of(it.data, c, true, &mut it.asked);
                }
                (0..)
                    .zip(&mut *found)
                    .try_for_each(|(s, found)| it.no_confusion(s, found))
            },
        );
        let met = match made {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(no)) => match &no.matter {
                Matter::KernelRejected(KernelRejected::DerivedDefinitionMetALimit {
                    limit,
                    ..
                }) if *limit != Some(antt_tree::finding::Limit::Body) => *limit,
                _ => return Err(no),
            },
            Err(Stopped::Limit(it @ Limit::Body)) => antt_values::limit::limit(it),
            Err(Stopped::Limit(it)) => Some(crate::drive::limit_of(it)),
            Err(Stopped::Broke) => {
                return Err(Finding::internal(self.at, "deriving a definition failed"));
            }
        };
        met.into_iter().for_each(|it| self.el.looks.felt(it));
        self.el.lifts_back_to(mark);
        *found = before;
        Ok(())
    }
}

impl El<'_, '_> {
    /// The levels of a constructor's fields, and if it `compares`, which of them later ones name and depend on (s6 §6.7).
    fn fields_of(
        &mut self,
        data: &Data,
        c: usize,
        compares: bool,
        asked: &mut Option<(u32, (u32, u32))>,
    ) -> Vec<Of> {
        let (mut cx, types) = (self.empty_cx(), &data.info().cons[c].fields);
        let (mut all, mut under, n) = (Vec::new(), data.params.len(), types.len());
        for (k, &a) in data.params.iter().chain(types).enumerate() {
            let ty = self.eval(cx, a);
            if let Some(k) = k.checked_sub(data.params.len()) {
                let antt_values::view::Sort::Kan(level) = self.m.sort_of(cx.depth(), ty) else {
                    unreachable!("a type")
                };
                all.push(Of {
                    level,
                    under,
                    named: false,
                    depended_on: false,
                });
                under += usize::from(matches!(data.cons[c].fields[k], Field::Ext(_)));
            }
            cx = self.bind(cx, Called::Hint(Name(0)), ty).0;
        }
        let values = self.m.entries_from(cx.k.env.list, 0);
        for k in (0..n).filter(|_| compares) {
            for d in self
                .free_in(types[k])
                .into_iter()
                .filter_map(|x| k.checked_sub(x as usize + 1))
            {
                all[d].named = true;
                if !all[d].depended_on {
                    *asked = Some((c as u32, (k as u32, d as u32)));
                    let (l, mut other) = (
                        data.params.len() + d,
                        values[..data.params.len() + k].to_vec(),
                    );
                    let here =
                        self.m
                            .eval_with(antt_values::Scope::empty(cx.k.env.lv), &other, types[k]);
                    other[l] = self
                        .m
                        .variable(cx.depth(), self.m.type_at(cx.k, l as u32))
                        .1;
                    let there =
                        self.m
                            .eval_with(antt_values::Scope::empty(cx.k.env.lv), &other, types[k]);
                    let same = |m: &mut antt_values::Machine| {
                        m.conv_ty(cx.depth() as usize + 1, here, there)
                    };
                    all[d].depended_on = !self.m.by_spelling(same);
                }
            }
        }
        all
    }

    /// All or none (s6 §6.7).
    pub fn derive(&mut self, wire: u32, sorts: &[DeclId]) -> Res<Vec<(ids::Sort, Derived)>> {
        let (tree, at, id) = (self.tree, self.tree[sorts[0]].name.at, self.m.data_id(wire));
        let cons = |&d: &DeclId| match tree[d].kind {
            DeclKind::Data { cons, .. } => {
                (tree[cons].iter()).map(|c| antt_tree::names::bare(tree.name(c.name.name)).into())
            }
            _ => unreachable!("a data type"),
        };
        let names = (
            sorts.iter().map(|&d| self.whole_name(d)).collect(),
            sorts.iter().flat_map(cons).collect(),
        );
        let (data, Some(prim)) = (self.m.data(id), self.looks.prim()) else {
            return Ok(Vec::new());
        };
        if data.cons.iter().any(|c| c.dims > 0) {
            return Ok(Vec::new());
        }
        if tree[tree.root()].sealing.derives_nothing {
            let level_names = Vec::from_iter(self.level_names().into_iter().map(String::from));
            let none = Derived {
                level_names,
                ..Derived::default()
            };
            let each = |sort| (ids::Sort { data: wire, sort }, none.clone());
            return Ok((0..sorts.len() as u32).map(each).collect());
        }
        let (mut pad, mut kappa) = (Pad::default(), String::from("κ"));
        while self.level_names().contains(&&*kappa) {
            kappa.push('\'');
        }
        let ps = Vec::from_iter(data.names.iter().map(|&x| pad.fresh(x)));
        let env: Rc<[E]> = vars(&ps).into();
        let at_k = |(k, (&x, &a)): (usize, (&V, &Tm))| (x, Rc::new(X::At(a, env.clone(), k)));
        let more = self.m.level_param(data.levels);
        let mut it = Gen {
            params: ps.iter().zip(&data.params).enumerate().map(at_k).collect(),
            fields: Vec::new(),
            own: (0..data.levels).map(|p| self.m.level_param(p)).collect(),
            top: self.m.level_max(more, data.universe),
            kappa: (more, kappa),
            el: self,
            pad,
            prim,
            id,
            data,
            names,
            at,
            in_hand: Thing::Decl(sorts[0]),
            asked: None,
        };
        let (mark, sorts) = (
            it.el.looks.mark(),
            (0..).map(|sort| ids::Sort { data: wire, sort }),
        );
        let (before, mentioned) = (it.el.m.meter.apart(), it.el.items.mentioned);
        let all = |it: &mut Gen| {
            for c in 0..data.cons.len() {
                let fields = it.el.fields_of(data, c, data.info().plain, &mut it.asked);
                it.fields.push(fields);
            }
            it.all()
        };
        let found = catch(&mut it, |it| it.el.m, all);
        it.el.m.meter.back(before);
        let (definition, asked) = (it.in_hand, it.asked);
        let prepared = it.fields.len() == data.cons.len();
        if !matches!(found, Ok(Ok(_))) {
            self.looks.back_to(mark);
        }
        // (what is derived holds no text)
        self.items.writer.mentions.truncate(mentioned);
        self.items.mentioned = mentioned;
        match found {
            Ok(found) => Ok(sorts.zip(found?).collect()),
            Err(Stopped::Limit(it @ Limit::Body)) => antt_values::limit::limit(it),
            Err(Stopped::Limit(it)) => {
                self.looks.felt(crate::drive::limit_of(it));
                let (data, limit) = (wire, crate::drive::limit_of(it));
                Err(match prepared {
                    true => KernelRejected::DerivedDefinitionMetALimit {
                        definition,
                        limit: Some(limit),
                        sentence: Said::NOTHING,
                    },
                    false => KernelRejected::PreparingTheDerivedDefinitionsMetALimit {
                        data,
                        limit,
                        asked,
                    },
                }
                .at(at))
            }
            Err(Stopped::Broke) => Err(Finding::internal(at, "deriving a definition failed")),
        }
    }

    /// `R.f` for each field, in order (s4 §4.9).
    /// Each is work of its own; those before one that is refused stand.
    pub fn projections(&mut self, wire: u32, whole: &str, at: Place, rows: &mut [Declared]) -> Res {
        let before = self.m.meter.apart();
        let found = catch(
            self,
            |el| el.m,
            |el| el.each_projection(wire, whole, at, rows),
        );
        self.m.meter.back(before);
        match found {
            Ok(found) => found,
            Err(Stopped::Limit(it @ Limit::Body)) => antt_values::limit::limit(it),
            Err(Stopped::Limit(it)) => {
                let met = crate::drive::limit_of(it);
                self.looks.felt(met);
                let stopped = Box::new(self.stopped(self.mode.steps));
                Err(KernelRejected::ElaborationMetALimit { met, stopped }.at(at))
            }
            Err(Stopped::Broke) => {
                Err(Finding::internal(at, "making a projection function failed"))
            }
        }
    }

    fn each_projection(&mut self, wire: u32, whole: &str, at: Place, rows: &mut [Declared]) -> Res {
        let (id, levels, r) = (self.m.record_id(wire), self.own_levels(), self.m.name("r"));
        let record = self.m.record(id);
        let (n, labels) = (
            record.params.len() as u32,
            self.m.terms.labels(record.labels),
        );
        let params = Vec::from_iter((0..n).rev().map(|x| self.mk(Node::Var(x))));
        let (former, it) = (
            self.m.reference(Node::Record(id, levels)),
            self.mk(Node::Var(0)),
        );
        let dom = self.m.out().app(former, &params);
        let mut env = Vec::from_iter((1..=n).rev().map(|x| self.mk(Node::Var(x))));
        for ((&field, &label), row) in record.fields.iter().zip(labels).zip(rows) {
            self.m.meter.anew();
            let (ty, body) = (
                (self
                    .m
                    .moved_by(field, [env.len() as u32, n + 1, 0], &|_, l| {
                        Some(env[l as usize])
                    }))
                .expect("a variable of the term was given no value"),
                self.mk(Node::Proj(it, label)),
            );
            env.push(body);
            let mut ty = self.m.out().pi(r, dom, ty);
            let mut body = self.m.out().lam(r, antt_values::Binder::Term, body);
            for (&x, &a) in record.names.iter().zip(&record.params).rev() {
                ty = self.m.out().pi(x, a, ty);
                body = self.m.out().lam(x, antt_values::Binder::Term, body);
            }
            let name = format!("{whole}.{}", self.m.text_of(label));
            let put = self.put_def(Role::Projection, &name, ty, Body::Defined(body), at);
            row.kernel = Kernel::Field(put?.0);
        }
        Ok(())
    }
}
