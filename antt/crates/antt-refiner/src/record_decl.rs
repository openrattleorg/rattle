// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `record` declarations (s4 §4.9).

use crate::data::Tele;
use crate::decl::Places;
use crate::determined::{Reads, Telescope};
use crate::{Called, Cx, El, Out, Res};
use antt_tree::finding::{ExpectedRecord, ExpectedType, Matter, Scope, Thing, TypeMismatch};
use antt_tree::ids::Table;
use antt_tree::made::{Ask, Made, Opened, Signature, What};
use antt_tree::rows::{self, How, Kernel};
use antt_tree::syntax::{DeclId, DeclKind, Field, FieldLine, Tm as Text};
use antt_values::hash::Map;
use antt_values::{Name, Node, RecId, Val, View};

/// The names of a record and those behind its lines, each with the record that has it.
type Met = Map<Name, Option<u32>>;

/// A field on the way that `open` lines lead.
struct Step {
    name: Name,
    field: u32,
    /// by which what lies behind it is ordered
    rank: u32,
    /// the value and its type, once they are wanted
    at: Option<(Out, Val)>,
}

impl El<'_, '_> {
    pub fn record(&mut self, d: DeclId, made: &mut Made) -> Res {
        let DeclKind::Record {
            params,
            ty,
            fields,
            lines,
        } = self.tree[d].kind
        else {
            unreachable!("only a record declaration comes here")
        };
        let (mark, at) = (self.mark(), self.tree[d].name.at);
        self.decls.type_choice = None;
        self.decls.twin_owners.clear();
        let opened_before_record = self.snapshot_opened();
        let shared = self.shared()?;
        let params = self.params(&shared, d, params, None)?;
        let Text::Type(l) = self.tree[ty] else {
            return Err(ExpectedType::TypeOfARecordDeclarationIsNoUniverse.at(self.tree.at(ty)));
        };
        self.mark_read(ty);
        let mut blank = None;
        let universe = self.level_over(params.cx, l, self.tree.at(ty), Some(&mut blank))?;
        let (mut cx, mut tele, mut levels, mut skeletons) =
            (params.cx, Tele::new(), Vec::new(), Vec::new());
        // The last field of a record that is cut off at a line is no field of the text.
        let written = fields.take(fields.len() - usize::from(self.mode.ask == Ask::UpToTheOpen));
        let names = self.tree[written]
            .iter()
            .map(|f| (self.name(f.label.name), None));
        let mut met = Met::from_iter(names);
        for (&f, &line) in self.tree[fields].iter().zip(&self.tree[lines]) {
            let mut places = Places::default();
            self.add_leading_places(f.ty, &mut places);
            let own = self.mark();
            let (ty, sort) = self.ty_declared(cx, f.ty)?;
            self.type_ends(cx, own)?;
            levels.push(sort.kan().map_err(|field_is| {
                let (field, ty) = (Thing::Text(f.label.name), self.show_tm(cx, ty.tm));
                ExpectedType::FieldOfARecordInNoUniverse {
                    field,
                    field_is,
                    ty,
                }
                .at(self.tree.at(f.ty))
            })?);
            tele.push((self.name(f.label.name), (cx.k, ty.tm)));
            self.field_has_skeleton(f.var, &places);
            skeletons.push((cx, places));
            let (inner, val) = self.bind(cx, Called::Var(f.var), ty.val);
            cx = inner;
            if line.opened.is_some() {
                let tm = self.mk(Node::Var(0));
                self.field_is_opened(
                    cx,
                    &self.tree[fields],
                    (f, line),
                    (Out { tm, val }, ty.val),
                    &mut met,
                )?;
            }
        }
        self.universe_is_joined(mark, blank, &levels)?;
        if !self.declaration_ends(mark, made)? {
            return Ok(());
        }
        let universe = self.m.solved_level(universe);
        made.rows.push(self.former_row(
            d,
            &params,
            (&Tele::new(), &Places::default()),
            universe,
        )?);
        for ((f, (cx, places)), &(_, ty)) in self.tree[fields].iter().zip(&skeletons).zip(&tele) {
            let it = Telescope {
                ty: self.settled(ty),
                places,
                reads: Reads::AFunction,
            };
            let determined = self.determined(*cx, &it, Thing::Text(f.label.name))?;
            made.rows
                .push(self.declared(f.label.at, Kernel::Unadmitted, places, &determined));
        }
        self.ask_dropped()?;
        self.check_forms()?;
        let (params, fields) = (
            self.named_params(&params.tele, &tele),
            self.all_settled(&tele),
        );
        let direct_choice = self.decls.type_choice.take();
        let opened_in_record = self.diff_opened(&opened_before_record);
        let sig_terms: Vec<_> = params.iter().chain(&fields).map(|it| it.1).collect();
        let type_choice =
            self.resolve_type_choice_from_terms(direct_choice, &sig_terms, &opened_in_record);
        for row in &mut made.rows {
            row.choice.type_choice = type_choice.clone();
        }
        let marked = |public| {
            let these = (fields.iter().zip(&self.tree[lines])).filter(|it| it.1.public == public);
            Vec::from_iter(these.map(|it| it.0.1))
        };
        let (mut shown, private) = (marked(true), marked(false));
        shown.extend(params.iter().map(|it| it.1));
        self.shows_nothing_hidden(d, (&shown, &private), None)?;
        let (whole, levels) = (self.decls.first.clone(), self.level_names());
        let wire = self.looks.new_item(Table::Record, &whole).0;
        let bytes = (self.items.writer).record(self.m, wire, (&levels, universe), &params, &fields);
        self.put_part(What::Record, &whole, bytes, at)?;
        let head = (levels.len() as u32, universe);
        self.is_kept(at, |m| m.record_is_kept(wire, head, &params, &fields))?;
        (made.signature, made.rows[0].kernel) = (Signature::Admitted, Kernel::Record(wire));
        let names = Vec::from_iter(params.iter().map(|it| self.m.text_of(it.0)));
        let n = names.len();
        let hidden = |name: &String| {
            Some(rows::Implicit {
                name: name.clone(),
                instance: false,
            })
        };
        let told = |k: usize| {
            Some(How::ByArguments(
                1u64.checked_shl((n - 1 - k) as u32).unwrap_or(0),
            ))
        };
        for row in &mut made.rows[1..] {
            row.telescope
                .splice(..0, names.iter().map(hidden).chain([None]));
            row.determined.splice(..0, (0..n).map(told).chain([None]));
        }
        self.nothing_is_passed_over()?;
        let put = self.projections(wire, &whole, at, &mut made.rows[1..]);
        put.inspect_err(|_| self.decls.stands = true)?;
        Ok(())
    }

    /// The line `open f use …` under a field, which is the innermost variable.
    fn field_is_opened(
        &mut self,
        cx: Cx,
        own: &[Field],
        (f, line): (Field, FieldLine),
        (out, ty): (Out, Val),
        met: &mut Met,
    ) -> Res {
        let head = self.m.former(ty);
        let View::Record(id, ..) = self.m.view(head) else {
            let actual = self.show(cx, ty);
            return Err(
                ExpectedRecord::OpenedFieldOfNoDeclaredRecord { actual }.at(self.tree.at(f.ty))
            );
        };
        let (r, listed) = (self.m.outer_id(id.0).1, line.opened.expect("a line").1);
        let asked = self.mode.ask == Ask::UpToTheOpen
            && own.iter().rev().nth(1).is_some_and(|it| it.var == f.var);
        let found = self.opened_fields(cx, f.ty, (out, ty), (listed, None))?;
        let other = |(it, found): (&antt_tree::syntax::Opened, &Opened)| {
            it.ahead
                .is_some_and(|told| told != (found.row, found.fixity))
        };
        let names = self.tree[listed].iter();
        let mut untold = names
            .clone()
            .zip(&found)
            .find(|&it| other(it))
            .map(|it| it.0.name.at);
        if let Some((at, told)) = line.star {
            let fields = 0..self.m.terms.labels(self.m.labels(head)).len() as u32;
            let first = fields
                .filter(|&k| !self.looks.field_is_hidden(r, k))
                .find_map(|k| self.looks.field(r, k));
            untold = untold.or((told != first).then_some(at));
        }
        let first = Step {
            name: self.name(f.label.name),
            field: 0,
            rank: 0,
            at: Some((out, head)),
        };
        let (mut brought, mut way) = (Vec::new(), vec![first]);
        let listed = Vec::from_iter(names.map(|it| self.name(it.name.name)));
        let clash = self.walk_opened(
            id,
            &listed,
            asked && listed.is_empty(),
            &mut way,
            met,
            &mut brought,
        );
        if let (Some(at), Ok(())) = (untold, clash) {
            return Err(Scope::RecordOfAnOpenedFieldIsNotTold.at(at));
        }
        brought.sort_by(|a, b| a.0.cmp(&b.0));
        let mut found = found;
        found.iter_mut().for_each(|it| it.labels.clear());
        for (_, label, from) in brought {
            let (labels, at) = (vec![self.m.text_of(label)], f.label.at);
            match self.opened_name(cx, at, from, &[(label, at)]) {
                Err(no) if matches!(no.matter, Matter::Scope(Scope::PrivateField { .. })) => {}
                it => found.push(Opened { labels, ..it? }),
            }
        }
        self.tell_opened(asked, found, f.label.at)?;
        let Err((name, from, first)) = clash else {
            return Ok(());
        };
        let thing = |el: &Self, r| {
            el.looks
                .row_of(Kernel::Record(r))
                .map_or(Thing::None, Thing::Item)
        };
        let (field, record) = (Thing::Bare(crate::told::sym(name)), thing(self, from));
        Err(match first {
            None => {
                let it = own
                    .iter()
                    .find(|f| self.name(f.label.name) == name)
                    .expect("a field of this record");
                TypeMismatch::FieldNamedLikeAnOpenedOne { field, record }.at(it.label.at)
            }
            Some(first) if first == from => {
                TypeMismatch::RecordOpenedTwice { record }.at(f.label.at)
            }
            Some(first) => TypeMismatch::TwoOpenedFieldsNamedAlike {
                field,
                first: thing(self, first),
                record,
            }
            .at(f.label.at),
        })
    }

    /// The value at the end of the way, and its type.
    fn reached(&mut self, way: &mut [Step]) -> (Out, Val) {
        let known = way.iter().rposition(|it| it.at.is_some());
        for k in known.expect("where it begins") + 1..way.len() {
            let ((value, ty), name) = (way[k - 1].at.expect("reached"), way[k].name);
            let inner = self.m.field_type(ty, value.val, way[k].field as usize);
            let (tm, val) = (
                self.mk(Node::Proj(value.tm, name)),
                self.m.proj(value.val, name),
            );
            way[k].at = Some((Out { tm, val }, self.m.former(inner)));
        }
        way[way.len() - 1].at.expect("reached")
    }

    /// Walks the fields to which an `open` line leads from the end of the way, a value of the record type `id`. If `seen` (the names are
    /// asked for, and this module looks through all the way), each goes to `brought`, with the record that has or lends it.
    /// Err: a name that was met before, its record, and where it was met.
    fn walk_opened(
        &mut self,
        id: RecId,
        listed: &[Name],
        seen: bool,
        way: &mut Vec<Step>,
        met: &mut Met,
        brought: &mut Vec<(Vec<u32>, Name, (Out, Val))>,
    ) -> Result<(), (Name, u32, Option<u32>)> {
        self.m.deeper();
        self.m.meter.walk(1);
        let (r, record, terms) = (self.m.outer_id(id.0).1, self.m.record(id), self.m.terms);
        let labels = terms.labels(record.labels);
        // (the other names are brought all the same, so that the first clash is what is told)
        let mut clash = Ok(());
        for (&name, k) in (if listed.is_empty() { labels } else { listed })
            .iter()
            .zip(0..)
        {
            let opened = if listed.is_empty() {
                self.looks.line_under(r, k)
            } else {
                None
            };
            let again = met.contains_key(&name);
            match met.get(&name) {
                Some(_) if opened.is_some() && way.iter().any(|it| it.name == name) => {}
                Some(&first) => clash = clash.and(Err((name, r, first))),
                None => _ = met.insert(name, Some(r)),
            }
            let seen = seen && !(listed.is_empty() && self.looks.field_is_hidden(r, k));
            if seen && !(again && brought.iter().any(|it| it.1 == name)) {
                let lender = way.len() - usize::from(!listed.is_empty());
                let from = self.reached(&mut way[..lender]);
                brought.push((way.iter().map(|it| it.rank).collect(), name, from));
            }
            if let Some((through, lends)) = opened {
                let lends = Vec::from_iter(lends.iter().map(|it| self.m.name(&it.name)));
                // (lines that list their names come first, the last before the others)
                let rank = if lends.is_empty() {
                    k | 1 << 31
                } else {
                    (1 << 31) - 1 - k
                };
                let (field, at) = (k, None);
                way.push(Step {
                    name,
                    field,
                    rank,
                    at,
                });
                // (a record type at variables says which it is with no value)
                let (head, args) = match terms.node(record.fields[k as usize]) {
                    Node::App(head, args) => (terms.node(head), args),
                    it => (it, &[][..]),
                };
                let inner = match head {
                    Node::Record(it, _) if args.iter().all(|&x| terms.var(x).is_some()) => Some(it),
                    _ => match self.reached(way) {
                        (_, ty) if let View::Record(it, ..) = self.m.view(ty) => Some(it),
                        _ => None,
                    },
                };
                if let Some(it) = inner {
                    let inner = self.walk_opened(it, &lends, seen && through, way, met, brought);
                    clash = clash.and(inner);
                }
                way.pop();
            }
        }
        clash
    }
}
