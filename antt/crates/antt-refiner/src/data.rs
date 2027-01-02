// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `data` declarations (s4 §4.9).

use crate::block::Shared;
use crate::decl::Places;
use crate::determined::{Reads, Telescope};
use crate::seal::First;
use crate::skeleton::Implicit;
use crate::unify::Asked;
use crate::wait::Mark;
use crate::{Called, Cx, El, Res};
use antt_tree::Place;
use antt_tree::finding::parts::{NotExplicit, Sortless};
use antt_tree::finding::{
    BlankOrigin, ExpectedType, ImplicitNotDetermined, Meta, Shown, Sym, Thing, TypeMismatch,
    Unsupported,
};
use antt_tree::ids::{self, Table};
use antt_tree::made::{Ask, Made, Signature, What};
use antt_tree::rows::{How, Kernel};
use antt_tree::syntax::{
    Binder, BinderKind, DeclId, DeclKind, Label, LevelId, List, Tm as Text, TmId, Var,
};
use antt_values::write::{ConOf, FieldOf, Named};
use antt_values::{self as values, BlankId, ConId, DataId, Level, Name, Node, Tm};

/// A term with the context in which it was read.
pub type At = (values::Cx, Tm);
pub type Tele = Vec<(Name, At)>;

/// The parameters of a declaration, those of the blocks first.
#[derive(Clone)]
pub struct Params {
    pub cx: Cx,
    pub tele: Tele,
    pub places: Places,
    /// its own
    pub vars: Vec<Var>,
}

pub struct SortOf {
    pub d: DeclId,
    pub params: Params,
    pub indices: Tele,
    pub places: Places,
}

#[derive(Clone)]
pub enum Field {
    Ext(At),
    Rec {
        doms: Tele,
        sort: u32,
        indices: Vec<At>,
    },
}

#[derive(Clone)]
pub struct Con {
    pub name: Label,
    pub sort: u32,
    pub fields: Vec<(Option<Var>, Field)>,
    pub places: Places,
    pub indices: Vec<At>,
    pub dims: Vec<Name>,
    pub boundary: Vec<[At; 2]>,
    /// of the faces' terms
    pub faces_at: Vec<Place>,
}

impl Field {
    pub fn terms(&self) -> Vec<Tm> {
        match self {
            Field::Ext(ty) => vec![ty.1],
            Field::Rec { doms, indices, .. } => (doms.iter().map(|it| it.1.1))
                .chain(indices.iter().map(|it| it.1))
                .collect(),
        }
    }
}

impl Con {
    fn terms(&self) -> Vec<Tm> {
        let more = self
            .indices
            .iter()
            .chain(self.boundary.as_flattened())
            .map(|it| it.1);
        self.fields
            .iter()
            .flat_map(|it| it.1.terms())
            .chain(more)
            .collect()
    }
}

/// A signature, as far as it has been read.
pub struct Sig {
    pub sorts: Vec<SortOf>,
    pub cons: Vec<Con>,
    /// of what the universe has to hold
    pub levels: Vec<Level>,
    pub universe: Level,
    /// path types, each with the universe in which it takes its family, its place and that of its level
    pub spelled: Vec<(Thing, Level, Place, Option<Place>)>,
    pub wire: u32,
    pub own: (DataId, ConId),
}

pub fn not_explicit(kind: BinderKind) -> NotExplicit {
    match kind {
        BinderKind::Instance => NotExplicit::Instance,
        BinderKind::Cof => NotExplicit::Proofs,
        _ => NotExplicit::Implicit,
    }
}

impl El<'_, '_> {
    /// One for each position.
    pub fn names_of_binder(&self, b: Binder) -> Vec<Option<Var>> {
        match b.vars.is_empty() {
            true => vec![None],
            false => self.tree[b.vars].iter().copied().map(Some).collect(),
        }
    }

    /// The names of a binder whose type lies in a universe, bound in turn; `refuse` says what else it is.
    pub fn kan_binder(
        &mut self,
        cx: &mut Cx,
        b: Binder,
        sig: &mut Sig,
        refuse: impl Fn(Option<Thing>, Sortless, Shown) -> ExpectedType,
    ) -> Res<Tele> {
        let (mut known, mut all) = (None, Tele::new());
        for x in self.names_of_binder(b) {
            let (ty, sort) = self.type_of_group(*cx, b.ty, &mut known)?;
            let no =
                |is| refuse(x.map(Thing::Var), is, self.show_tm(*cx, ty.tm)).at(self.tree.at(b.ty));
            sig.levels.push(sort.kan().map_err(no)?);
            let x = x.map_or(Called::Hint(Name(0)), Called::Var);
            all.push((self.binder_name(x), (cx.k, ty.tm)));
            *cx = self.bind(*cx, x, ty.val).0;
        }
        Ok(all)
    }

    fn no_member(&self, ty: TmId) -> Res {
        let member = |t| matches!(self.tree[t], Text::Sibling(_));
        match self
            .names_a_member(ty)
            .then(|| self.find_text(ty, member))
            .flatten()
            .map(|t| (t, self.tree[t]))
        {
            Some((t, Text::Sibling(d))) => Err(Unsupported::InductionInduction {
                member: Thing::Decl(d),
            }
            .at(self.tree.at(t))),
            _ => Ok(()),
        }
    }

    /// The parameters of a declaration (s4 §4.9). `first`: those of the block's first member, which these repeat.
    pub fn params(
        &mut self,
        shared: &Shared,
        d: DeclId,
        written: List<Binder>,
        first: Option<&SortOf>,
    ) -> Res<Params> {
        if let Some((k, at, parameter_is)) = shared.sortless {
            let (x, ty) = shared.binders[k];
            let (parameter, ty) = (
                Some(Thing::Var(x)),
                Some(self.show_tm(shared.read_in[k], ty)),
            );
            return Err(ExpectedType::ParameterOfABlockInNoUniverse {
                parameter,
                parameter_is,
                ty,
            }
            .at(at));
        }
        // (each member reads the blocks' parameters, and two blanks are not equal)
        if let (Some(first), Some((k, at))) = (first, shared.open) {
            let again = self.shared()?;
            let [expected, actual] = [shared.cx, again.cx].map(|cx| {
                let ty = self.m.type_at(cx.k, k as u32);
                self.show(cx, ty)
            });
            let (declared, first, nth) = (Thing::Decl(d), Thing::Decl(first.d), k as u32 + 1);
            let found = TypeMismatch::MutualDataDifferInTheTypeOfAParameter {
                declared,
                first,
                nth,
                expected,
                actual,
            };
            return Err(found.at(at));
        }
        let each = |(cx, &(x, ty)): (&Cx, &(Var, Tm))| (self.name(self.tree[x].name), (cx.k, ty));
        let mut it = Params {
            tele: shared
                .read_in
                .iter()
                .zip(&shared.binders)
                .map(each)
                .collect(),
            cx: self.with_ambient(shared.cx, |it| (it.declared_type, it.decl) = (true, d)),
            places: shared.places.clone(),
            vars: Vec::new(),
        };
        self.add_places(written, &mut it.places);
        let (declared, at) = (Thing::Decl(d), self.tree[d].name.at);
        if let Some(first) = first.filter(|f| f.params.tele.len() != it.places.at.len()) {
            let (takes, first_takes) = (it.places.at.len() as u32, first.params.tele.len() as u32);
            let found = TypeMismatch::MutualDataDifferInTheNumberOfParameters {
                declared,
                takes,
                first: Thing::Decl(first.d),
                first_takes,
            };
            return Err(found.at(at));
        }
        for &b in &self.tree[written] {
            let (mut known, place) = (None, self.tree.at(b.ty));
            for x in self.names_of_binder(b) {
                self.no_member(b.ty)?;
                let (mut ty, sort) = self.type_of_group(it.cx, b.ty, &mut known)?;
                if let Err(parameter_is) = sort.kan() {
                    let (parameter, ty) = (x.map(Thing::Var), Some(self.show_tm(it.cx, ty.tm)));
                    return Err(ExpectedType::ParameterInNoUniverse {
                        parameter,
                        parameter_is,
                        ty,
                    }
                    .at(place));
                }
                let x = x.ok_or_else(|| TypeMismatch::ParameterWithoutAName.at(place))?;
                if let Some(first) = first {
                    let theirs = self.m.type_at(first.params.cx.k, it.cx.depth());
                    let there = self.m.outer(first.params.cx.k, it.cx.depth());
                    let theirs = self.m.quote(there, theirs);
                    let theirs = self.eval(it.cx, theirs);
                    if self.ask(it.cx, None, ty.val, theirs) != Asked::Yes {
                        let found = TypeMismatch::MutualDataDifferInTheTypeOfAParameter {
                            declared,
                            first: Thing::Decl(first.d),
                            nth: it.cx.depth() + 1,
                            expected: self.show(it.cx, theirs),
                            actual: self.show(it.cx, ty.val),
                        };
                        return Err(found.at(place));
                    }
                    self.owe_type(it.cx, ty.tm, place);
                    ty.val = theirs;
                }
                it.tele
                    .push((self.name(self.tree[x].name), (it.cx.k, ty.tm)));
                it.cx = self.bind(it.cx, Called::Var(x), ty.val).0;
                it.vars.push(x);
            }
        }
        if let Some(first) = first
            && let Some(k) = (it.places.implicit.iter().zip(&first.params.places.implicit))
                .position(|(a, b)| a != b)
        {
            let found = TypeMismatch::MutualDataDifferInImplicitParameters {
                declared,
                first: Thing::Decl(first.d),
                nth: k as u32 + 1,
            };
            return Err(found.at(at));
        }
        Ok(it)
    }

    /// A blank in a declaration's universe is the join of what it has to hold.
    pub fn universe_is_joined(&mut self, mark: Mark, blank: Option<u32>, holds: &[Level]) -> Res {
        if let Some(p) = blank {
            self.text_ends(mark)?;
            let join = holds
                .iter()
                .fold(self.m.level_nat(0), |all, &l| self.m.level_max(all, l));
            let join = self.m.solved_level(join);
            self.m.solve_level(p, join);
        }
        Ok(())
    }

    /// `false`: it is not put.
    pub fn declaration_ends(&mut self, mark: Mark, made: &mut Made) -> Res<bool> {
        self.text_ends(mark)?;
        (made.signature, made.unsolved) = (Signature::HasHoles, self.unsolved(mark));
        Ok(self.holes_met() == 0 && made.unsolved.is_empty())
    }

    /// The parameters as the kernel has them: `_` is `p<k>`, primed past the names that are taken.
    pub fn named_params(&mut self, tele: &Tele, taken: &Tele) -> Named {
        let (mut all, levels) = (self.all_settled(tele), self.level_names());
        for (k, it) in (1..).zip(&mut all).filter(|it| it.1.0 == Name(0)) {
            let mut name = format!("p{k}");
            it.0 = self.m.name(&name);
            while tele.iter().chain(taken).any(|x| x.0 == it.0) || levels.contains(&&*name) {
                name.push('\'');
                it.0 = self.m.name(&name);
            }
        }
        all
    }

    pub fn settled(&mut self, (k, t): At) -> Tm {
        self.m.zonk(k, t)
    }

    pub fn pis(&mut self, tele: &[(Name, At)], end: Tm) -> Tm {
        tele.iter().rev().fold(end, |t, &(x, a)| {
            let a = self.settled(a);
            self.m.out().pi(x, a, t)
        })
    }

    /// The row of a type former.
    pub fn former_row(
        &mut self,
        d: DeclId,
        params: &Params,
        more: (&Tele, &Places),
        universe: Level,
    ) -> Res<antt_tree::made::Declared> {
        let (mut places, end) = (params.places.clone(), self.mk(Node::Type(universe)));
        places.implicit.extend(&more.1.implicit);
        places.at.extend(&more.1.at);
        let (ty, empty) = (
            self.pis(&[&params.tele[..], more.0].concat(), end),
            self.empty_cx(),
        );
        let determined = self.determined(
            empty,
            &Telescope {
                ty,
                places: &places,
                reads: Reads::AFunction,
            },
            Thing::Decl(d),
        )?;
        Ok(self.declared(
            self.tree[d].name.at,
            Kernel::Unadmitted,
            &places,
            &determined,
        ))
    }

    fn sort_declared(
        &mut self,
        shared: &Shared,
        d: DeclId,
        sig: &mut Sig,
    ) -> Res<(LevelId, Place)> {
        let DeclKind::Data { params, mut ty, .. } = self.tree[d].kind else {
            unreachable!("a data type")
        };
        let params = self.params(shared, d, params, sig.sorts.first())?;
        let (mut cx, mut indices, mut places) = (params.cx, Vec::new(), Places::default());
        while let Text::Pi(binders, cod) = self.tree[ty] {
            self.mark_read(ty);
            self.add_places(binders, &mut places);
            for &b in &self.tree[binders] {
                self.no_member(b.ty)?;
                let refuse = |index, index_is, ty| ExpectedType::IndexInNoUniverse {
                    index,
                    index_is,
                    ty: Some(ty),
                };
                indices.extend(self.kan_binder(&mut cx, b, sig, refuse)?);
            }
            ty = cod;
        }
        let Text::Type(l) = self.tree[ty] else {
            return Err(ExpectedType::TypeOfADataDeclarationEndsOtherwise.at(self.tree.at(ty)));
        };
        self.mark_read(ty);
        sig.sorts.push(SortOf {
            d,
            params,
            indices,
            places,
        });
        Ok((l, self.tree.at(ty)))
    }

    /// One signature: a data type, or those of a block.
    pub fn data(&mut self, sorts: &[DeclId], made: &mut Made) -> Res {
        let (mark, cons_of) = (self.mark(), |el: &Self, d: DeclId| match el.tree[d].kind {
            DeclKind::Data { cons, .. } => cons,
            _ => unreachable!("a data type"),
        });
        if let Ask::Derived(data) = self.mode.ask {
            made.derived = self.derive(data, sorts)?;
            return Ok(());
        }
        let wire = self.looks.new_item(Table::Data, &self.decls.first).0;
        self.decls.type_choice = None;
        self.decls.twin_owners.clear();
        let opened_before_data = self.snapshot_opened();
        let own = self
            .m
            .reserve_data(wire, sorts.iter().map(|&d| cons_of(self, d).len()).sum());
        let (shared, mut blank, universe) = (self.shared()?, None, self.m.level_nat(0));
        let (cons, levels, spelled) = Default::default();
        let mut sig = Sig {
            sorts: Vec::new(),
            cons,
            levels,
            universe,
            spelled,
            wire,
            own,
        };
        for &d in sorts {
            let (l, at) = self.sort_declared(&shared, d, &mut sig)?;
            self.same_levels(shared.cx, d, sorts[0])?;
            let l = self.level_over(
                sig.sorts[sig.sorts.len() - 1].params.cx,
                l,
                at,
                Some(&mut blank),
            )?;
            if d != sorts[0] && l != sig.universe {
                let (declared, first) = (Thing::Decl(d), Thing::Decl(sorts[0]));
                let (ends_in, first_ends_in) = (self.show_level(l), self.show_level(sig.universe));
                return Err(TypeMismatch::MutualDataInDifferentUniverses {
                    declared,
                    ends_in,
                    first,
                    first_ends_in,
                }
                .at(at));
            }
            sig.universe = l;
        }
        // (a place that no use can give is told before a constructor uses the type)
        for it in &sig.sorts {
            let mut types = it.params.tele.iter().chain(&it.indices);
            if types.all(|&(_, a)| !self.m.terms.hole(a.1)) {
                let more = (&it.indices, &it.places);
                self.former_row(it.d, &it.params, more, sig.universe)?;
            }
        }
        for (&d, sort) in sorts.iter().zip(0..) {
            let all = &self.tree[cons_of(self, d)];
            let (cx, mut last) = (sig.sorts[sort as usize].params.cx, None::<(TmId, First)>);
            for con in all {
                let first = last.filter(|it| it.0 == con.ty).map(|it| it.1);
                let read = match sig
                    .cons
                    .last()
                    .filter(|_| first.is_some_and(|it| it.serves))
                {
                    Some(it) => Con {
                        name: con.name,
                        ..it.clone()
                    },
                    None => {
                        let (cx, mark) = (self.once_more(cx, first)?, self.mark());
                        let read = self.until_it_ends(|el| {
                            el.constructor(&mut sig, cx, sort, con.name, con.ty)
                        })?;
                        self.type_ends(cx, mark)?;
                        last = Some((con.ty, self.first_reading(con.ty, cx, &read.terms(), mark)));
                        read
                    }
                };
                sig.cons.push(read);
            }
        }
        self.universe_is_joined(mark, blank, &sig.levels)?;
        self.families_lie_in(&mut sig)?;
        let (whole, universe) = (
            self.declaration_ends(mark, made)?,
            self.m.solved_level(sig.universe),
        );
        if !whole {
            // (an implicit place that no use can give is at fault, and not the use that left it open)
            let open = made.unsolved.iter().filter_map(|it| match it.open {
                Meta::Blank(b) => Some(self.origin(BlankId(b.0)).what),
                Meta::Level(_) => None,
            });
            for it in Vec::from_iter(open) {
                if let BlankOrigin::Implicit { head, binder, .. }
                | BlankOrigin::Field {
                    con: head,
                    field: binder,
                } = it
                    && let (Thing::OwnCon(d, k), Thing::Implicit(Sym(0))) = (head, binder)
                {
                    let mut its = sig.cons.iter().filter(|c| sorts[c.sort as usize] == d);
                    self.no_field_is_out_of_reach(
                        d,
                        its.nth(k as usize).expect("a constructor of this type"),
                    )?;
                }
            }
            for it in &sig.sorts {
                let end = self.mk(Node::Type(universe));
                let ty = self.pis(&[&it.params.tele[..], &it.indices].concat(), end);
                if !self.m.terms.hole(ty) {
                    self.former_row(it.d, &it.params, (&it.indices, &it.places), universe)?;
                }
            }
            return Ok(());
        }
        for (it, sort) in sig.sorts.iter().zip(0..) {
            made.rows.push(self.former_row(
                it.d,
                &it.params,
                (&it.indices, &it.places),
                universe,
            )?);
            for con in sig.cons.iter().filter(|c| c.sort == sort) {
                made.rows
                    .push(self.declared(con.name.at, Kernel::Unadmitted, &con.places, &[]));
            }
        }
        self.ask_dropped()?;
        self.check_forms()?;
        let direct_choice = self.decls.type_choice.take();
        let opened_in_data = self.diff_opened(&opened_before_data);
        let mut sig_terms = Vec::new();
        for it in &sig.sorts {
            for &(_, a) in it.params.tele.iter().chain(&it.indices) {
                sig_terms.push(self.settled(a));
            }
        }
        for con in &sig.cons {
            for (_, field) in &con.fields {
                match field {
                    Field::Ext(a) => sig_terms.push(self.settled(*a)),
                    Field::Rec { doms, indices, .. } => {
                        for &(_, a) in doms {
                            sig_terms.push(self.settled(a));
                        }
                        for &a in indices {
                            sig_terms.push(self.settled(a));
                        }
                    }
                }
            }
            for &a in con.indices.iter().chain(con.boundary.as_flattened()) {
                sig_terms.push(self.settled(a));
            }
        }
        let type_choice =
            self.resolve_type_choice_from_terms(direct_choice, &sig_terms, &opened_in_data);
        for row in &mut made.rows {
            row.choice.type_choice = type_choice.clone();
        }
        self.put_data(&sig, universe)?;
        (0..sig.cons.len()).try_for_each(|k| self.fields_determined(&sig, k))?;
        made.signature = Signature::Admitted;
        let (data, mut rows, mut con) = (sig.wire, made.rows.iter_mut(), 0..);
        for sort in 0..sorts.len() as u32 {
            rows.next().expect("a row").kernel = Kernel::Sort(ids::Sort { data, sort });
            for _ in sig.cons.iter().filter(|c| c.sort == sort) {
                rows.next().expect("a row").kernel = Kernel::Con(ids::Con {
                    data,
                    con: con.next().expect("a number"),
                });
            }
        }
        let cons = (made.rows.iter_mut()).filter(|row| matches!(row.kernel, Kernel::Con(_)));
        for (row, k) in cons.zip(0..) {
            row.determined = self.told_by_fields(&sig, k);
        }
        self.nothing_is_passed_over()?;
        made.derived = (self.derive(data, sorts)).inspect_err(|_| self.decls.stands = true)?;
        Ok(())
    }

    /// Constructor number k as the function of its type's parameters and its fields that it is.
    fn type_of_con(&mut self, sig: &Sig, k: usize) -> Tm {
        let (id, levels, params) = (
            self.m.data_id(sig.wire),
            self.own_levels(),
            sig.sorts[0].params.tele.len() as u32,
        );
        let data = self.m.data(id);
        let info = &data.info().cons[k];
        let depth = params + info.fields.len() as u32;
        let at = Vec::from_iter((0..params).map(|l| self.mk(Node::Var(depth - 1 - l))));
        let former = self.m.reference(Node::Data(id, data.cons[k].sort, levels));
        let end = self.m.out().app(former, &[&at, &info.target[..]].concat());
        self.m
            .out()
            .pis(&[&data.params[..], &info.fields].concat(), end)
    }

    /// `fields_determined` for fields that nothing names and a face has left open.
    fn no_field_is_out_of_reach(&mut self, d: DeclId, con: &Con) -> Res {
        let places = con.places.implicit.iter().zip(&con.places.at);
        for (k, (place, &at)) in places.enumerate() {
            let (Some(Name(0)), Some((_, Field::Ext(own)))) =
                (place.map(|it| it.name), con.fields.get(k))
            else {
                continue;
            };
            let later = con.fields[k + 1..].iter().flat_map(|it| match &it.1 {
                Field::Ext(ty) => vec![*ty],
                Field::Rec { doms, indices, .. } => {
                    (doms.iter().map(|it| it.1).chain(indices.clone())).collect()
                }
            });
            let names = |(cx, t): At| {
                let (t, index) = (self.m.zonk(cx, t), cx.depth - 1 - own.0.depth);
                self.m.terms.hole(t) || self.m.terms.mentions(t, index, index + 1)
            };
            if !later.chain(con.indices.clone()).any(names) {
                let of = Thing::Decl(d);
                return Err(ImplicitNotDetermined::WithNoName { of }.at(at));
            }
        }
        Ok(())
    }

    /// An implicit field with no name is determined by what follows it (s4 §4.9).
    fn fields_determined(&mut self, sig: &Sig, k: usize) -> Res {
        let (con, params) = (&sig.cons[k], &sig.sorts[0].params.places);
        if !con
            .places
            .implicit
            .iter()
            .flatten()
            .any(|it| it.name == Name(0))
        {
            return Ok(());
        }
        let implicit = [&vec![None; params.at.len()], &con.places.implicit[..]].concat();
        let places = Places {
            implicit,
            at: [&params.at[..], &con.places.at].concat(),
        };
        let (ty, empty, of) = (
            self.type_of_con(sig, k),
            self.empty_cx(),
            Thing::Decl(sig.sorts[con.sort as usize].d),
        );
        self.determined(
            empty,
            &Telescope {
                ty,
                places: &places,
                reads: Reads::AConstructor,
            },
            of,
        )
        .map(drop)
    }

    /// Which fields tell a constructor's implicit fields exactly, and its type's parameters (s4 §4.11).
    fn told_by_fields(&mut self, sig: &Sig, k: usize) -> Vec<Option<How>> {
        let (params, hidden) = (&sig.sorts[0].params.tele, |it: &(Name, At)| {
            Some(Implicit {
                name: it.0,
                instance: false,
            })
        });
        let implicit = params
            .iter()
            .map(hidden)
            .chain(sig.cons[k].places.implicit.iter().copied())
            .collect();
        let (places, ty, empty) = (
            Places {
                implicit,
                at: Vec::new(),
            },
            self.type_of_con(sig, k),
            self.empty_cx(),
        );
        let mut found = self.how_determined(
            empty,
            &Telescope {
                ty,
                places: &places,
                reads: Reads::AConstructorForPrints,
            },
        );
        found.rotate_left(params.len());
        Vec::from_iter(
            found
                .into_iter()
                .map(|it| it.filter(|it| matches!(it, How::ByArguments(1..)))),
        )
    }

    pub fn all_settled(&mut self, tele: &Tele) -> Named {
        tele.iter().map(|&(x, t)| (x, self.settled(t))).collect()
    }

    fn put_data(&mut self, sig: &Sig, universe: Level) -> Res {
        let params = self.named_params(&sig.sorts[0].params.tele, &Tele::new());
        let sorts = Vec::from_iter(sig.sorts.iter().map(|s| self.all_settled(&s.indices)));
        let terms = |el: &mut Self, all: &[At]| Vec::from_iter(all.iter().map(|&t| el.settled(t)));
        let con = |con: &Con| {
            let field = |(x, field): &(Option<Var>, Field)| {
                let x = x.map_or(Name(0), |x| self.name(self.tree[x].name));
                match field {
                    &Field::Ext(ty) => FieldOf::Ext(x, self.settled(ty)),
                    Field::Rec {
                        doms,
                        sort,
                        indices,
                    } => FieldOf::Rec(x, self.all_settled(doms), *sort, terms(self, indices)),
                }
            };
            ConOf {
                fields: con.fields.iter().map(field).collect(),
                sort: con.sort,
                indices: terms(self, &con.indices),
                dims: con.dims.clone(),
                boundary: con
                    .boundary
                    .iter()
                    .map(|it| it.map(|at| self.settled(at)))
                    .collect(),
            }
        };
        let (cons, levels) = (Vec::from_iter(sig.cons.iter().map(con)), self.level_names());
        for (sort, it) in (0..).zip(&sig.sorts) {
            let mut shown =
                Vec::from_iter(params.iter().chain(&sorts[sort as usize]).map(|it| it.1));
            for con in cons.iter().filter(|it| it.sort == sort) {
                for field in &con.fields {
                    match field {
                        FieldOf::Ext(_, ty) => shown.push(*ty),
                        FieldOf::Rec(_, doms, _, indices) => {
                            shown.extend(doms.iter().map(|it| it.1).chain(indices.iter().copied()))
                        }
                    }
                }
                shown.extend(con.indices.iter().chain(con.boundary.iter().flatten()));
            }
            self.shows_nothing_hidden(it.d, (&shown, &[]), None)?;
        }
        let bytes = (self.items.writer).data(
            self.m,
            sig.wire,
            (&levels, universe),
            &params,
            &sorts,
            &cons,
        );
        let whole = |c: &Con| {
            format!(
                "{}{}",
                self.looks.around().prefix,
                self.tree.name(c.name.name)
            )
        };
        let what = What::Data(
            sig.sorts.iter().map(|s| self.whole_name(s.d)).collect(),
            sig.cons.iter().map(whole).collect(),
        );
        let (name, at) = (self.decls.first.clone(), self.tree[sig.sorts[0].d].name.at);
        let said = self.put_part(what, &name, bytes.clone(), at);
        if let Err(no) = &said {
            self.look_for_the_fault_in_a_face(sig, no.kind(), bytes);
        }
        said?;
        let head = (levels.len() as u32, universe);
        self.is_kept(at, |m| {
            m.data_is_kept(sig.wire, head, &params, &sorts, &cons)
        })
    }
}
