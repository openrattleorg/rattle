// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Blocks' parameters, `mutual` functions and `open` lines (s4 §4.12).

use crate::decl::{Places, Stated};
use crate::text::Rule;
use crate::wait::Mark;
use crate::{Called, Cx, El, Goal, Out, Res, Sort};
use antt_tree::finding::parts::{ClosedByAConstructor, FieldNamedBy, Sortless};
use antt_tree::finding::{
    CannotInfer, DependsOnUnadmitted, ExpectedRecord, ExpectedType, Mark as Told, Matter,
    NotASignature, NotYetSupported, Scope, Thing, TypeMismatch,
};
use antt_tree::made::{Ask, Made, Opened, Role, Signature};
use antt_tree::rows::{How, Kernel};
use antt_tree::syntax::{
    ArgKind, ArgPat, BinderKind, DeclId, DeclKind, List, Opened as Listed, Pat, PatHead,
    Tm as Text, TmId, Var,
};
use antt_tree::{Finding, Place};
use antt_values::hash::Map;
use antt_values::{Binder, Labels, Lenv, Name, Node, Open, Tag, Tm, Val, View};

/// The parameters of the blocks around the group.
pub struct Shared {
    pub cx: Cx,
    /// each with its type, under those before it
    pub binders: Vec<(Var, Tm)>,
    /// where each type was read
    pub read_in: Vec<Cx>,
    pub places: Places,
    /// the first that lies in no universe, with the place of its type
    pub sortless: Option<(usize, Place, Sortless)>,
    /// the first whose type the headers leave open, with the place of its type
    pub open: Option<(usize, Place)>,
}

impl Shared {
    pub fn len(&self) -> usize {
        self.binders.len()
    }
}

impl El<'_, '_> {
    /// The blocks' parameters, which each group reads (s4 §4.12).
    pub fn shared(&mut self) -> Res<Shared> {
        let mut it = Shared {
            cx: self.empty_cx(),
            binders: Vec::new(),
            read_in: Vec::new(),
            places: Places::default(),
            sortless: None,
            open: None,
        };
        let mut types_at = Vec::new();
        let first = match self.tree[self.tree.root()].kind {
            DeclKind::Mutual(members) if !members.is_empty() => {
                self.tree[self.tree[members][0]].kind
            }
            kind => kind,
        };
        let of_a_type = matches!(first, DeclKind::Data { .. } | DeclKind::Record { .. });
        for (block, k) in self.tree[self.tree.blocks].iter().zip(1..) {
            self.add_places(block.params, &mut it.places);
            for b in &self.tree[block.params] {
                let at = self.tree.at(b.ty);
                let proof = |written_so| match of_a_type {
                    true => {
                        let (parameter, parameter_is, ty) = (None, Sortless::Proofs, None);
                        Err(ExpectedType::ParameterOfABlockInNoUniverse {
                            parameter,
                            parameter_is,
                            ty,
                        }
                        .at(at))
                    }
                    false => {
                        Err(NotYetSupported::CofibrationParameterOfABlock { written_so }.at(at))
                    }
                };
                if b.kind == BinderKind::Cof {
                    return proof(true);
                }
                if b.vars.is_empty() {
                    return Err(TypeMismatch::ParameterOfABlockWithoutAName.at(at));
                }
                let mut known = None;
                for &x in &self.tree[b.vars] {
                    let header = self.mark_cx(it.cx, Told::Header(k - 1));
                    let in_axiom = self.tree[self.tree.root()].sealing.axiom;
                    let header = self.with_ambient(header, |it| {
                        it.declared_type = true;
                        it.header = k;
                        it.in_axiom_statement |= in_axiom;
                    });
                    let (ty, sort) = self.type_of_group(header, b.ty, &mut known)?;
                    if sort == Sort::Proof {
                        return proof(false);
                    }
                    it.sortless = it
                        .sortless
                        .or(sort.kan().err().map(|s| (it.binders.len(), at, s)));
                    it.read_in.push(it.cx);
                    types_at.push(at);
                    it.cx = self.bind(it.cx, Called::Var(x), ty.val).0;
                    let (known, open) = (it.binders.len(), self.m.open_in_term(ty.tm));
                    self.calls.heads.of_no_known_type.truncate(known);
                    self.calls.heads.of_no_known_type.push(open == Open::Terms);
                    it.binders.push((x, ty.tm));
                }
            }
            self.calls.heads.left_open |= !self.nothing_open();
        }
        let open = (it.binders.iter()).position(|b| self.m.first_in_term(b.1).is_some());
        it.open = open.map(|k| (k, types_at[k]));
        Ok(it)
    }

    pub fn pi_shared(&mut self, shared: &Shared, t: Tm) -> Tm {
        shared.binders.iter().rev().fold(t, |t, &(x, a)| {
            let x = self.name(self.tree[x].name);
            self.m.out().pi(x, a, t)
        })
    }

    /// The binder that a Π's domain asks of a λ.
    pub fn binder_for(&self, dom: Tm) -> Binder {
        match self.m.node(dom) {
            Node::Interval => Binder::Dim,
            Node::CofSort => Binder::Cof,
            Node::PrfSort(phi) => Binder::Proof(phi),
            _ => Binder::Term,
        }
    }

    pub fn lam_shared(&mut self, shared: &Shared, t: Tm) -> Tm {
        shared.binders.iter().rev().fold(t, |t, &(x, a)| {
            let (x, binder) = (self.name(self.tree[x].name), self.binder_for(a));
            self.m.out().lam(x, binder, t)
        })
    }

    /// A closed term at the blocks' variables, in their context.
    pub fn at_shared(&mut self, shared: &Shared, f: Tm) -> Tm {
        let all = Vec::from_iter((0..shared.len() as u32).rev().map(|x| self.m.out().var(x)));
        self.m.out().app(f, &all)
    }

    /// The first `n` binders of a closed type or term, and what stands beneath them.
    pub fn beneath(&self, mut t: Tm, n: usize) -> (Vec<Tm>, Tm) {
        let mut all = Vec::new();
        for _ in 0..n {
            if let Node::Moved(inner, []) = self.m.node(t) {
                t = inner;
            }
            all.push(t);
            t = *self.m.terms.children(t).last().expect("a binder");
        }
        (all, t)
    }

    /// Where bodies are read: under the symbols of `top`, with the blocks' parameters at the types that the closed type `ty` gives them.
    pub fn under_guard(&mut self, shared: &Shared, top: Cx, ty: Tm) -> Cx {
        if self.symbols(top).is_empty() && shared.binders.iter().all(|it| !self.m.terms.hole(it.1))
        {
            return shared.cx;
        }
        let mut cx = top;
        for (&(x, _), pi) in shared.binders.iter().zip(self.beneath(ty, shared.len()).0) {
            let a = self.eval(cx, self.m.terms.children(pi)[0]);
            cx = self.bind(cx, Called::Var(x), a).0;
        }
        cx
    }

    pub fn mutual(&mut self, block: DeclId, members: &[DeclId], made: &mut Made) -> Res {
        let data = |d: &&DeclId| matches!(self.tree[**d].kind, DeclKind::Data { .. });
        match members.iter().filter(data).count() {
            _ if members.is_empty() => Ok(()),
            0 => self.declare_functions(block, members, made),
            all if all == members.len() => self.data(members, made),
            _ => Err(self.mixed_block(members)),
        }
    }

    /// The members that a declaration names, each with the place, and the constructor by which it does.
    fn members_named(&self, d: DeclId, all: &mut Vec<(DeclId, Place, Option<u32>)>) {
        self.m.meter.probe();
        let tree = self.tree;
        let (mut texts, mut pats) = (Vec::new(), Vec::new());
        let args = |it: &ArgPat| match *it {
            ArgPat::Explicit(p) | ArgPat::Named(_, p) => Some(p),
            ArgPat::PassedOver { .. } => None,
        };
        match tree[d].kind {
            DeclKind::Data { params, ty, cons } => {
                texts.extend(
                    tree[params]
                        .iter()
                        .map(|b| b.ty)
                        .chain([ty])
                        .chain(tree[cons].iter().map(|c| c.ty)),
                );
            }
            DeclKind::Function { ty, clauses } => {
                texts.push(ty);
                for c in &tree[clauses] {
                    pats.extend(tree[c.pats.unwrap_or_default()].iter().filter_map(args));
                    texts.push(c.body);
                    tree[c.wheres]
                        .iter()
                        .for_each(|&g| self.members_named(g, all));
                }
            }
            DeclKind::Open { value, .. } => texts.push(value),
            _ => {}
        }
        for t in texts {
            tree.walk(t, |t| {
                match tree[t] {
                    Text::Sibling(it) => all.push((it, tree.at(t), None)),
                    Text::OwnCon(it, k) => all.push((it, tree.at(t), Some(k))),
                    Text::Elim { cases, .. } => pats.extend(tree[cases].iter().map(|c| c.pat)),
                    _ => {}
                }
                true
            });
        }
        while let Some(p) = pats.pop() {
            match tree[p] {
                Pat::Con(head, inner) => {
                    if let PatHead::Own(it, k) = head {
                        all.push((it, tree.pat_at(p), Some(k)));
                    }
                    pats.extend(tree[inner].iter().filter_map(args));
                }
                Pat::Tuple(parts) => pats.extend(&tree[parts]),
                Pat::Record { parts, .. } => pats.extend(tree[parts].iter().map(|it| it.1)),
                _ => {}
            }
        }
    }

    /// A block of data types and functions is refused by what its members name (s4 §4.12).
    fn mixed_block(&mut self, members: &[DeclId]) -> Finding {
        let each = |&d| {
            let mut all = Vec::new();
            self.members_named(d, &mut all);
            (d, all)
        };
        let all = Map::from_iter(members.iter().map(each));
        let named = |d| all.get(&d).into_iter().flatten().copied();
        let tree = self.tree;
        let is_data = |d: DeclId| matches!(tree[d].kind, DeclKind::Data { .. });
        let mut forward = None;
        for &d in members.iter().filter(|&&d| is_data(d)) {
            let (mut functions, mut before, mut first) = (Vec::new(), Vec::new(), None);
            for (f, at, _) in named(d).filter(|it| !is_data(it.0)) {
                // (each member that is reached, with the one before it on a shortest way)
                let (mut reached, mut next) = (vec![(f, 0)], 0);
                while let Some(&(it, _)) = reached.get(next) {
                    for (to, _, by) in named(it) {
                        if to == d {
                            let way = std::iter::successors(Some(next), |&k| Some(reached[k].1))
                                .take_while(|&k| k > 0);
                            let mut through =
                                Vec::from_iter(way.map(|k| Thing::Decl(reached[k].0)));
                            through.reverse();
                            let closed = |k| ClosedByAConstructor {
                                named_by: Thing::Decl(it),
                                constructor: Thing::OwnCon(d, k),
                            };
                            let (data, function, closed_by) =
                                (Thing::Decl(d), Thing::Decl(f), by.map(closed).map(Box::new));
                            return NotASignature::InductionRecursion {
                                data,
                                function,
                                through,
                                closed_by,
                            }
                            .at(at);
                        }
                        if members.contains(&to) && reached.iter().all(|it| it.0 != to) {
                            reached.push((to, next));
                        }
                    }
                    next += 1;
                    self.m.meter.walk(members.len() as u64);
                }
                functions.extend((!functions.contains(&Thing::Decl(f))).then_some(Thing::Decl(f)));
                before.extend(reached.iter().map(|it| it.0));
                first = first.or(Some(at));
            }
            if let (Some(at), None) = (first, &forward) {
                let before = members
                    .iter()
                    .filter(|m| before.contains(m))
                    .map(|&m| Thing::Decl(m))
                    .collect();
                forward = Some(
                    Scope::MutualBlockOnlyNeedsSplitting {
                        data: Thing::Decl(d),
                        functions,
                        before,
                    }
                    .at(at),
                );
            }
        }
        if let Some(found) = forward {
            return found;
        }
        let first = *members.iter().find(|&&d| !is_data(d)).expect("a function");
        Scope::MutualBlockOfDataAndDefinitions {
            first_function: Thing::Decl(first),
        }
        .at(self.tree[first].name.at)
    }

    /// Tells what a line names. A run that is made for this line alone ends here.
    pub fn tell_opened(&mut self, asked: bool, found: Vec<Opened>, at: Place) -> Res {
        self.lifts.opened = Some(found);
        match asked && self.mode.ask == Ask::UpToTheOpen {
            true => {
                self.take_failures()?;
                self.lifts.answered = true;
                crate::declined(at, "only the `open` line was checked in this run")
            }
            false => Ok(()),
        }
    }

    /// The value of an `open` line and its type, a record type with the fields that are listed.
    pub fn opened_value(&mut self, cx: Cx, d: DeclId) -> Res<(Out, Val)> {
        let DeclKind::Open {
            value,
            names,
            defines,
            record,
        } = self.tree[d].kind
        else {
            unreachable!("an open line")
        };
        let said = record.map(|g| (Thing::Item(g), self.looks.row(g).kernel));
        if let Some((record, Kernel::Unadmitted)) = said {
            let it = DependsOnUnadmitted::OpenedRecordNotAdmitted { record };
            return Err(it.at(self.tree.at(value)));
        }
        self.lifts.steps = (!defines).then(Vec::new);
        let reading = self.with_ambient(cx, |it| it.opens_a_name = !defines);
        let before = self.read.mark();
        let read = self.synth(reading, value, true);
        if !defines {
            self.forget_read(before, Rule::OpensAName);
        }
        let (own, (out, ty)) = (self.lifts.steps.take().unwrap_or_default(), read?);
        let mut found = self.opened_fields(cx, value, (out, ty), (names, said))?;
        for it in &mut found {
            it.labels
                .splice(..0, own.iter().map(|it| self.m.text_of(it.0)));
        }
        let rows = |all: &[Opened]| Vec::from_iter(all.iter().map(|it| it.row));
        match self.lifts.lines.iter().find(|it| it.0 == d) {
            Some(before) if before.1 != rows(&found) => {
                return Err(CannotInfer::OpenOfTwoRecords.at(self.tree.at(value)));
            }
            Some(_) => {}
            None => self.lifts.lines.push((d, rows(&found))),
        }
        let other = |(it, found): &(&Listed, &Opened)| {
            it.ahead
                .is_some_and(|told| told != (found.row, found.fixity))
        };
        if let Some((it, _)) = self.tree[names].iter().zip(&found).find(other) {
            let operator = Thing::Text(it.name.name);
            return Err(Scope::RecordOfAnOpenIsNotTold { operator }.at(it.name.at));
        }
        if self.mode.ask == Ask::UpToTheOpen {
            found.iter_mut().for_each(|it| it.labels.clear());
        }
        self.tell_opened(d.ix() + 1 == self.tree.decls(), found, self.tree.at(value))?;
        Ok((out, ty))
    }

    /// What each listed name is, of a term in hand whose text is `e`. `said`: the record that a host names.
    pub fn opened_fields(
        &mut self,
        cx: Cx,
        e: TmId,
        (out, ty): (Out, Val),
        (names, said): (List<Listed>, Option<(Thing, Kernel)>),
    ) -> Res<Vec<Opened>> {
        let at = self.tree.at(e);
        let inside = self.unwrapped(cx, at, out, ty)?.1;
        let inside = self.m.former(inside);
        let is = |(_, it)| matches!(self.m.view(inside), View::Record(r, ..) if it == Kernel::Record(self.m.outer_id(r.0).1));
        if !said.is_none_or(is) || self.m.record_fields(inside).is_none() {
            let found = ExpectedRecord::OpenAtNoRecord {
                opens: said.map(|it| it.0),
                actual: self.show(cx, ty),
            };
            return Err(found.at(at).waiting_on(self.waits_on(inside)));
        }
        self.told.fields_opened.clear();
        let tree = self.tree;
        let each = |it: &Listed| {
            let labels = tree[it.under].iter().chain([&it.field]);
            let labels = Vec::from_iter(labels.map(|l| (self.name(l.name), l.at)));
            self.opened_name(cx, at, (out, ty), &labels)
        };
        tree[names].iter().map(each).collect()
    }

    /// What the labels lead to, with all the projections on the way.
    pub fn opened_name(
        &mut self,
        cx: Cx,
        at: Place,
        mut here: (Out, Val),
        labels: &[(Name, Place)],
    ) -> Res<Opened> {
        let outer = self.lifts.steps.replace(Vec::new());
        let mut group = None;
        let found: Res = labels.iter().try_for_each(|&(name, written)| {
            let noted = self.told.hovers.len();
            let found =
                self.project_label(cx, (at, written), here, (name, None), FieldNamedBy::Open);
            let found = found.map_err(|no| match (&no.matter, group) {
                (
                    &Matter::ExpectedRecord(ExpectedRecord::ProjectionAtNoRecord {
                        actual, ..
                    }),
                    Some(group),
                ) => {
                    let opens = None;
                    ExpectedRecord::OpenAtNoRecord { opens, actual }.at(group)
                }
                _ => no,
            })?;
            group = Some(written);
            self.the_last_field_counts(noted, None);
            here = (self.valued(cx, found.0), found.1);
            Ok(())
        });
        let steps = std::mem::replace(&mut self.lifts.steps, outer).expect("steps");
        found?;
        self.told.fields_opened.push(here.0.tm);
        let (_, row, fixity) = steps[steps.len() - 1];
        Ok(Opened {
            row,
            labels: steps.iter().map(|it| self.m.text_of(it.0)).collect(),
            fixity,
        })
    }

    /// The definition that takes the parameters of a `module` line, or lists the terms of a `use` line.
    fn listing(
        &mut self,
        shared: &Shared,
        d: DeclId,
        value: TmId,
        mark: Mark,
        made: &mut Made,
    ) -> Res {
        let ((head, args), cx, at) = (self.head_and_args(value), shared.cx, self.tree.at(value));
        let mut passes_on = None;
        if let Text::Global(g, passes) = self.tree[head] {
            let row = self.looks.row(g);
            if row.kernel == Kernel::Unadmitted {
                let item = Thing::Item(g);
                return Err(DependsOnUnadmitted::NotAdmitted { item }.at(self.tree.at(head)));
            }
            let shared = row
                .shared_with(&self.looks.around().blocks)
                .unwrap_or_default()
                .1;
            let passed = self.terms_given(g, passes).unwrap_or(shared);
            let takes = row
                .telescope
                .iter()
                .skip(passed as usize)
                .filter(|it| it.is_none())
                .count() as u32;
            let given = self.tree[args]
                .iter()
                .filter(|a| matches!(a.kind, ArgKind::Explicit(_)))
                .count() as u32;
            // (of a line that was not admitted nothing is known, and the check below says so)
            if takes != given && row.kernel != Kernel::Unadmitted {
                return Err(TypeMismatch::WrongNumberOfArgumentsForAModule { takes, given }.at(at));
            }
            passes_on = (args.is_empty() && !passes.steps.is_empty()).then_some(g);
        }
        let unit = self.mk(Node::RecTy(Labels(0), &[]));
        let (goal, reading) = (
            self.eval(cx, unit),
            self.with_ambient(cx, |it| it.listing = true),
        );
        let before = self.read.mark();
        let mut out = self.check(reading, value, Goal::wanted(goal))?;
        self.text_ends(mark)?;
        (made.signature, made.unsolved) = (Signature::Admitted, self.unsolved(mark));
        let (ty, places) = (self.pi_shared(shared, unit), shared.places.clone());
        let determined = places
            .implicit
            .iter()
            .map(|it| it.map(|_| How::ByArguments(0)))
            .collect();
        let it = Stated {
            d,
            ty: self.finished(ty),
            places,
            determined,
        };
        made.rows = vec![self.row(&it, Kernel::Unadmitted)];
        if self.holes_met() > 0 || !made.unsolved.is_empty() {
            return Ok(());
        }
        if let Some(g) = passes_on {
            self.forget_read(before, Rule::PassesOn);
            let call = self.m.open(out.val);
            if call.tag() != Tag::Call {
                let item = Thing::Item(g);
                return Err(DependsOnUnadmitted::NotAdmitted { item }.at(at));
            }
            let listed = self.m.step(call);
            out.tm = self.quote(cx, listed);
            (self.m).hold_always(antt_values::hold::Held::Read(
                cx.k,
                out.tm,
                [listed, Val::NONE],
            ));
        }
        let t = self.with_computed_solutions(cx, out.tm, false);
        let (f, mut args) = antt_values::data::spine(self.m.terms, t);
        if let Node::Def(g, levels) = self.m.node(f) {
            let mut ty = self.m.def_type(g, Lenv::new(levels, cx.k.held()));
            for (k, u) in args.iter_mut().enumerate() {
                ty = self.m.force(ty);
                let dom = self.m.pi_dom(ty);
                let plain = matches!(
                    self.m.node(*u),
                    Node::Var(_)
                        | Node::Def(..)
                        | Node::Data(..)
                        | Node::Record(..)
                        | Node::Type(_)
                );
                let sort = matches!(
                    self.m.view(dom),
                    View::Interval | View::CofSort | View::ProofSort(_)
                );
                if !plain && !sort {
                    let (whole, dom) = (
                        antt_tree::names::where_bound(&self.decls.first, &k.to_string()),
                        self.quote(cx, dom),
                    );
                    let what = "an argument that cannot be closed";
                    *u = (self.lift(cx, Role::Where, &whole, [dom, *u], at)?)
                        .map_err(|_| Finding::internal(at, what))?;
                }
                let u = self.later(cx, *u);
                ty = self.m.pi_cod(ty, u);
            }
        }
        let body = self.m.out().app(f, &args);
        let body = self.lam_shared(shared, body);
        self.ask_dropped()?;
        let kernel = self.put_plain(&it, body, None)?.0;
        self.check_forms()?;
        made.rows[0].kernel = kernel;
        Ok(())
    }

    /// An `open` line among declarations (s4 §4.12).
    pub fn open_line(&mut self, d: DeclId, made: &mut Made) -> Res {
        let (decl, mark) = (self.tree[d], self.mark());
        let DeclKind::Open {
            value,
            defines,
            names,
            ..
        } = decl.kind
        else {
            unreachable!("an open line")
        };
        let lists = defines && names.is_empty();
        self.lifts.for_a_twin = lists;
        let shared = self.shared()?;
        if lists {
            return self.listing(&shared, d, value, mark, made);
        }
        let mut params = (self.tree[self.tree.blocks].iter()).flat_map(|it| &self.tree[it.params]);
        let holes = params.any(|it| self.has_a_hole(it.ty));
        let stands = self.lifts_mark();
        let (out, ty) = self.opened_value(shared.cx, d)?;
        self.text_ends(mark)?;
        if !defines {
            made.signature = Signature::Admitted;
            // (no term stands: the cases in the blocks' parameters are checked with each member)
            self.matches.back_to(Default::default());
            self.ask_dropped_that_is_closed()?;
            self.lifts_back_to(stands);
            return Ok(());
        }
        made.unsolved = self.unsolved(mark);
        if !made.unsolved.is_empty() {
            return Ok(());
        }
        let ty = self.quote(shared.cx, ty);
        let it = self.stated(&shared, d, ty, Places::default())?;
        made.signature = Signature::HasHoles;
        made.rows = vec![self.row(&it, Kernel::Unadmitted)];
        if holes || self.m.terms.hole(it.ty) {
            return Ok(());
        }
        made.signature = Signature::Admitted;
        if self.holes_met() > 0 {
            self.lifts_back_to_but_for(it.ty, stands);
            self.ask_dropped()?;
            return match self.mode.allow_holes {
                true => self.by_signatures(Role::Assumed, &[it], made),
                false => Ok(()),
            };
        }
        let (body, empty) = (self.lam_shared(&shared, out.tm), self.empty_cx());
        self.lift_solutions(body)?;
        let body = self.m.zonk(empty.k, body);
        let body = self.with_types_named(&[], body, self.tree[it.d].name.at)?;
        self.note_closed_type(body, it.ty, shared.cx.k.held());
        self.ask_dropped()?;
        let kernel = self.put_plain(&it, body, None)?.0;
        self.check_forms()?;
        made.rows[0].kernel = kernel;
        Ok(())
    }
}
