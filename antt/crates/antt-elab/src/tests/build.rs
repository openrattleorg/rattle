// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The surface builder (src/build.rs) held against antt's own scope checker: every group the scope
//! checker makes of a text is built again through the builder's public formers and must come out
//! the same tree, and a module checked with the rebuilt groups must be reported as it is with the
//! scope checker's own. Whatever the builder cannot express shows here at once.

use super::clauses_depth::braces;
use super::nm;
use crate::ast::{self, Ast, Coercion, Tm, TmRef};
use crate::build::{
    self, ArgPat, Argument, Bind, Builder, Case, Coe, Com, Face, Group, Hcom, LamBind, Let,
    LetBind, Lhs, Misuse, MisuseKind, Module, Node, OpHead, Pat, PatHead, Tube, TuplePattern, Var,
};
use crate::incr::key::{GroupKey, NoKey};
use crate::names::{NameRef, NameTable};
use crate::scope::{Clause, ClauseLhs, DataDecl, ModuleId, RecordDecl, Scoped, ScopedKind};
use crate::session::entry::Built;
use crate::span::Span;
use crate::token::TokIx;

struct Re<'a, 'n, 's> {
    names: &'n NameTable<'s, 'static>,
    src: &'a Ast,
    /// when set, binders are generated in the place of written ones ([`Twin`])
    twin: Option<&'a Twin>,
}

/// Where a rebuilding places what it builds, if not where the text has it ([`moved`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum AtTickets {
    /// all of a group at one ticket
    One,
    /// all at one range of the text, its beginning
    OneRange,
    /// each place where the text has it, and no ticket, under a table that is marked as one that a host made
    Ranges,
    /// each place of the text at a ticket of its own
    Each,
    /// as [`AtTickets::Each`], but that the clauses' right sides stay where the text has them: a host's signature and patterns round an
    /// author's body
    AllButBodies,
}

/// The tickets of a rebuilding that places what it builds at tickets.
pub(super) struct Pool {
    pub how: AtTickets,
    /// those not yet used, the least last
    pub free: Vec<Span>,
    /// the group's one ticket
    pub one: Span,
    /// the ticket of each place of the text that has one
    pub given: crate::hash::Map<Span, Span>,
    /// in how many things that keep their places in the text the rebuilding stands: a body
    pub kept: u32,
    /// the rebuilding stands in a `mutual` block, whose members share the block's one ticket
    pub in_a_block: bool,
    /// how many places have been given as tickets
    pub moved: usize,
}

thread_local! {
    /// `Some` while a text is rebuilt at tickets.
    pub(super) static TICKETS: std::cell::RefCell<Option<Pool>> = const { std::cell::RefCell::new(None) };
}

/// Where the rebuilding places what the text has at `at`.
fn moved(at: Span) -> Span {
    TICKETS.with_borrow_mut(|pool| match pool {
        Some(pool) if pool.kept == 0 => {
            pool.moved += 1;
            match pool.how {
                AtTickets::One => pool.one,
                AtTickets::OneRange => Span::at(0),
                AtTickets::Ranges => at,
                AtTickets::Each | AtTickets::AllButBodies => {
                    let free = &mut pool.free;
                    *(pool.given.entry(at)).or_insert_with(|| free.pop().expect("tickets enough"))
                }
            }
        }
        _ => at,
    })
}

/// What `made` builds keeps its places in the text, if `keep`.
fn kept_in_the_text<T>(keep: bool, made: impl FnOnce() -> T) -> T {
    let by = u32::from(keep);
    TICKETS.with_borrow_mut(|pool| pool.iter_mut().for_each(|pool| pool.kept += by));
    let made = made();
    TICKETS.with_borrow_mut(|pool| pool.iter_mut().for_each(|pool| pool.kept -= by));
    made
}

/// For a rebuilding in which each λ's plain binder, each `let`'s, each explicit named binder of a Π and each variable of an explicit
/// pattern is GENERATED, with the written name as its hint: the variable made for each written binder.
#[derive(Default)]
pub(super) struct Twin(std::cell::RefCell<crate::hash::Map<ast::BinderId, Var<'static>>>);

impl Re<'_, '_, '_> {
    fn name(&self, t: TokIx) -> NameRef<'static> {
        self.names.of_token(t)
    }

    fn var(&self, t: TokIx) -> Var<'static> {
        // (a binder that the scope checker itself generated, for a nested action `(← t)`, is taken over as it is, token and all)
        if self.names.generated_ref(t).is_some() {
            return Var::for_test(NameRef::of_name_tok(t), self.names.toks().binder_id(t));
        }
        Var::of(self.names, self.name(t))
    }

    /// [`Re::var`] for a binder that may be a generated one.
    fn free(&self, t: TokIx) -> Var<'static> {
        let Some(twin) = self.twin else {
            return self.var(t);
        };
        let tk = self.names.toks();
        *twin
            .0
            .borrow_mut()
            .entry(tk.binder_id(t))
            .or_insert_with(|| {
                let (tokens, lines) = (tk.tokens(), crate::span::LineMap::new(tk.src()));
                let made = TokIx(tokens.end());
                let by = "a twin".into();
                tokens.grow(crate::token::one_unwritten(
                    tk.src(),
                    tk.text(t),
                    &by,
                    tk.span(t),
                    false,
                    &lines,
                ));
                Var::for_test(NameRef::of_name_tok(made), tk.binder_id(made))
            })
    }

    /// The variable that a use of `id` names.
    fn used(&self, id: ast::BinderId) -> Var<'static> {
        let twin = self.twin.and_then(|twin| twin.0.borrow().get(&id).copied());
        // (a use is made from a `Var`; the test makes one whose id is the use's own)
        twin.unwrap_or_else(|| Var::for_test(self.name(TokIx(0)), id))
    }

    fn blank(&self, t: TokIx) -> build::Blank<'static> {
        build::Blank::for_test(self.var(t))
    }

    /// The variable a use names: the builder makes a use from the binder's occurrence, and the
    /// scoped tree holds the binder's id, the place of that occurrence; any occurrence at that
    /// place gives the same variable.
    fn var_at(&self, id: ast::BinderId, g: &mut Group<'static>, at: Span) -> Node {
        g.local(self.used(id), at)
    }

    fn dim(&self, d: ast::Dim) -> build::Dim<'static> {
        match d {
            ast::Dim::Zero => build::Dim::ZERO,
            ast::Dim::One => build::Dim::ONE,
            ast::Dim::Var(id) => build::Dim::var(self.used(id)),
        }
    }

    fn cof(&self, g: &mut Group<'static>, c: &ast::Cof, at: Span) -> build::Cof<'static> {
        match c {
            ast::Cof::Eq(r, s) => build::Cof::eq(self.dim(*r), self.dim(*s)),
            ast::Cof::And(a, b) => {
                let (a, b) = (self.cof(g, a, at), self.cof(g, b, at));
                g.cof_and(a, b, at)
            }
            ast::Cof::Or(a, b) => {
                let (a, b) = (self.cof(g, a, at), self.cof(g, b, at));
                g.cof_or(a, b, at)
            }
            ast::Cof::Forall(i, body) => {
                let body = self.cof(g, body, at);
                g.cof_forall(self.var(*i), body, at)
            }
            ast::Cof::Var(id) => build::Cof::var(self.used(*id)),
        }
    }

    fn level(&self, g: &mut Group<'static>, l: &ast::Level, at: Span) -> build::Level {
        match l {
            ast::Level::Num(n) => build::Level::num(*n),
            ast::Level::Param(k) => build::Level::param(*k),
            ast::Level::Blank => build::Level::blank(),
            ast::Level::Plus(l, n) => {
                let l = self.level(g, l, at);
                g.level_plus(l, *n, at)
            }
            ast::Level::Max(a, b) => {
                let (a, b) = (self.level(g, a, at), self.level(g, b, at));
                g.level_max(a, b, at)
            }
        }
    }

    fn faces(&self, g: &mut Group<'static>, fs: &[ast::Face]) -> Vec<Face<'static>> {
        fs.iter()
            .map(|f| Face {
                cof: self.cof(g, &f.cof, moved(f.cof_span)),
                at: moved(f.cof_span),
                body: self.tm(g, f.body),
            })
            .collect()
    }

    fn tubes(&self, g: &mut Group<'static>, ts: &[ast::Tube]) -> Vec<Tube<'static>> {
        ts.iter()
            .map(|t| Tube {
                cof: self.cof(g, &t.cof, moved(t.cof_span)),
                at: moved(t.cof_span),
                dim: self.var(t.dim),
                body: self.tm(g, t.body),
            })
            .collect()
    }

    fn tuple_pat(
        &self,
        g: &mut Group<'static>,
        p: &ast::TuplePat,
        at: Span,
    ) -> TuplePattern<'static> {
        match p {
            ast::TuplePat::Name(t) => TuplePattern::name(self.var(*t)),
            ast::TuplePat::Anon(t) => TuplePattern::anon(self.blank(*t)),
            ast::TuplePat::Tuple(ps) => {
                let ps = ps.iter().map(|p| self.tuple_pat(g, p, at)).collect();
                g.tuple_tuple(ps, at)
            }
            ast::TuplePat::Record(labels, ps) => {
                let fields = self.labeled(g, labels, ps, at);
                g.tuple_record(fields, at)
            }
        }
    }

    fn labeled(
        &self,
        g: &mut Group<'static>,
        labels: &ast::Labels,
        ps: &[ast::TuplePat],
        at: Span,
    ) -> crate::build::RecordPattern<'static> {
        let fields = (labels.iter().zip(ps))
            .map(|(l, p)| (self.name(*l), self.tuple_pat(g, p, at)))
            .collect();
        let rest = labels.rest;
        crate::build::RecordPattern { fields, rest }
    }

    fn pat_head(&self, h: &ast::PatHead) -> PatHead<'static> {
        match h {
            ast::PatHead::Con(cs) => PatHead::Con(cs.clone()),
            ast::PatHead::Sibling(t) => PatHead::Sibling(self.name(*t)),
            ast::PatHead::Def(g) | ast::PatHead::As(g, _) => PatHead::Def(*g),
            ast::PatHead::Rest => PatHead::Rest,
        }
    }

    fn pat(&self, g: &mut Group<'static>, p: &ast::Pat, at: Span) -> Pat<'static> {
        match p {
            ast::Pat::Var(t) => Pat::var(self.free(*t)),
            ast::Pat::Anon(t) => Pat::anon(self.blank(*t)),
            ast::Pat::Hyp(x, h) => Pat::hyp(self.var(*x), self.var(*h)),
            ast::Pat::Tuple(ps) => {
                let ps = ps.iter().map(|p| self.pat(g, p, at)).collect();
                g.pat_tuple(ps, at)
            }
            ast::Pat::Record(span, labels, ps) => {
                let fields = (labels.iter().zip(ps))
                    .map(|(l, p)| (self.name(*l), self.pat(g, p, at)))
                    .collect();
                let rest = labels.rest;
                g.pat_record(crate::build::RecordPattern { fields, rest }, moved(*span))
            }
            ast::Pat::Con { con, span, pats } => {
                let span = moved(*span);
                let pats = pats.iter().map(|p| self.arg_pat(g, p, span)).collect();
                g.pat_con(self.pat_head(con), pats, span)
            }
        }
    }

    fn arg_pat(&self, g: &mut Group<'static>, p: &ast::ArgPat, at: Span) -> ArgPat<'static> {
        match p {
            ast::ArgPat::Explicit(p) => ArgPat::explicit(self.pat(g, p, at)),
            ast::ArgPat::Named(f, p) => {
                let p = match p {
                    // (the pun `{x}`: the label is the variable's name)
                    ast::Pat::Var(x) if f.tok == *x => Pat::var(self.var(*x)),
                    p => self.pat(g, p, at),
                };
                match f.instance {
                    true => ArgPat::instance(self.name(f.tok), p),
                    false => ArgPat::named(self.name(f.tok), p),
                }
            }
        }
    }

    fn binders(&self, g: &mut Group<'static>, bs: &[ast::Binder]) -> Vec<Bind<'static>> {
        self.binders_of(g, bs, false)
    }

    /// `of_a_pi`: they are a Π's, whose explicit ones may be generated.
    fn binders_of(
        &self,
        g: &mut Group<'static>,
        bs: &[ast::Binder],
        of_a_pi: bool,
    ) -> Vec<Bind<'static>> {
        let var = |b: &ast::Binder, n: TokIx| match of_a_pi && b.kind == ast::BinderKind::Explicit {
            true => self.free(n),
            false => self.var(n),
        };
        bs.iter()
            .map(|b| match (b.name, b.repeats) {
                (Some(n), true) => Bind::Again { name: var(b, n) },
                (Some(n), false) => Bind::Named {
                    name: var(b, n),
                    kind: b.kind,
                    ty: self.tm(g, b.ty),
                },
                (None, _) => Bind::Domain {
                    kind: b.kind,
                    ty: self.tm(g, b.ty),
                    marker: moved(b.marker.expect("an anonymous binder has its marker")),
                },
            })
            .collect()
    }

    fn head(&self, g: &mut Group<'static>, h: &ast::Head, at: Span) -> Node {
        match h {
            ast::Head::Local(id) => self.var_at(*id, g, at),
            ast::Head::Global(x, passes) => g.global_at(*x, passes.clone(), at),
            ast::Head::FromOutside(x) => g.global_from_outside(*x, at),
            ast::Head::Con(cs) => g.constructor_ref(cs.clone(), at),
            ast::Head::Sibling(t) => g.sibling(self.name(*t), at),
            ast::Head::Where(t) => g.where_ref(self.name(*t), at),
            ast::Head::Hole { name, contents } => {
                let contents = contents.map(|c| self.tm(g, c));
                g.hole(name.map(|n| self.name(n)), contents, at)
            }
            ast::Head::Placeholder => g.placeholder(at),
            ast::Head::Derived(it) => {
                g.derived_at(it.sort, it.which, (it.from_outside, it.passes.clone()), at)
            }
            ast::Head::Opened { .. } => panic!("a finished group holds no opened marker"),
            ast::Head::ProjOf { .. } => {
                panic!(
                    "the scope checker makes an opened name's projection only as an operator's head"
                )
            }
        }
    }

    fn tm(&self, g: &mut Group<'static>, t: TmRef) -> Node {
        let at = moved(self.src.span(t));
        match self.src.get(t) {
            Tm::Head(h) => self.head(g, h, at),
            Tm::App(f, arg) => {
                let f = self.tm(g, *f);
                let arg = match arg {
                    ast::Arg::Explicit(a) => Argument::Explicit(self.tm(g, *a)),
                    ast::Arg::Named(n, a) if n.instance => {
                        Argument::Instance(self.name(n.tok), self.tm(g, *a))
                    }
                    ast::Arg::Named(n, a) => Argument::Named(self.name(n.tok), self.tm(g, *a)),
                    ast::Arg::Levels(ls) => {
                        Argument::Levels(ls.iter().map(|l| self.level(g, l, at)).collect())
                    }
                };
                g.app(f, arg, at)
            }
            Tm::OpApp { op, parts, args } => {
                let op = match op {
                    ast::Head::Local(id) => OpHead::Local(self.used(*id)),
                    ast::Head::Global(x, passes) => OpHead::GlobalAt(*x, passes.clone()),
                    ast::Head::Con(cs) => OpHead::Con(cs.clone()),
                    ast::Head::Sibling(t) => OpHead::Sibling(self.name(*t)),
                    ast::Head::Where(t) => OpHead::Where(self.name(*t)),
                    ast::Head::ProjOf { of, field } => OpHead::ProjOf {
                        of: self.tm(g, *of),
                        field: self.name(*field),
                    },
                    other => panic!("an operator's head is {other:?}"),
                };
                let args = args.iter().map(|a| a.map(|a| self.tm(g, a))).collect();
                let parts = parts.iter().map(|at| moved(*at)).collect();
                g.op_app(op, parts, args, at)
            }
            Tm::Proj(e, f) => {
                let e = self.tm(g, *e);
                g.proj(e, self.name(*f), at)
            }
            Tm::ProjN(e, k, _) => {
                let e = self.tm(g, *e);
                g.proj_n(e, *k, at)
            }
            Tm::Lam(bs, body) => {
                let (bs, body) = self.src.whole_lambda(bs, *body, false);
                let binds = bs
                    .iter()
                    .map(|b| match b {
                        ast::LamBinder::Name(t) => LamBind::Name(self.free(*t)),
                        ast::LamBinder::Anon(t) => LamBind::Anon(self.blank(*t)),
                        ast::LamBinder::Implicit { field, name } if field.instance => {
                            LamBind::Instance {
                                field: self.name(field.tok),
                                name: self.var(*name),
                            }
                        }
                        ast::LamBinder::Implicit { field, name } => LamBind::Implicit {
                            field: self.name(field.tok),
                            name: self.var(*name),
                        },
                        ast::LamBinder::Typed {
                            name,
                            repeats: true,
                            ..
                        } => LamBind::TypedAgain {
                            name: self.var(*name),
                        },
                        ast::LamBinder::Typed { name, ty, .. } => LamBind::Typed {
                            name: self.var(*name),
                            ty: self.tm(g, *ty),
                        },
                        ast::LamBinder::Tuple(ps) => {
                            LamBind::Tuple(ps.iter().map(|p| self.tuple_pat(g, p, at)).collect())
                        }
                        ast::LamBinder::Record(labels, ps) => {
                            LamBind::Record(self.labeled(g, labels, ps, at))
                        }
                        ast::LamBinder::Annotated { labels, parts, ty } => {
                            let ty = self.tm(g, *ty);
                            match labels {
                                None => LamBind::AnnotatedTuple(
                                    parts.iter().map(|p| self.tuple_pat(g, p, at)).collect(),
                                    ty,
                                ),
                                Some(labels) => {
                                    LamBind::AnnotatedRecord(self.labeled(g, labels, parts, at), ty)
                                }
                            }
                        }
                    })
                    .collect();
                let body = self.tm(g, body);
                g.lam(binds, body, at)
            }
            Tm::Pi(bs, cod) => {
                let binds = self.binders_of(g, bs, true);
                let cod = self.tm(g, *cod);
                g.pi(binds, cod, at)
            }
            Tm::Ext(dims, ty, fs) => {
                let dims = dims.iter().map(|d| self.var(*d)).collect();
                let ty = self.tm(g, *ty);
                let fs = self.faces(g, fs);
                g.ext(dims, ty, fs, at)
            }
            Tm::Sub(ty, fs) => {
                let ty = self.tm(g, *ty);
                let fs = self.faces(g, fs);
                g.sub(ty, fs, at)
            }
            Tm::Times(bs) => {
                let binds = self.binders(g, bs);
                g.times(binds, at)
            }
            Tm::RecTy(bs, labels) => {
                let fields = (bs.iter().zip(labels)).map(|(b, label)| {
                    let x = self.var(b.name.expect("a binder"));
                    (self.name(*label), x, self.tm(g, b.ty))
                });
                let fields = fields.collect();
                g.record_type_as(fields, at)
            }
            Tm::Tuple(es) => {
                let es = es.iter().map(|e| self.tm(g, *e)).collect();
                g.tuple(es, at)
            }
            Tm::RecordLit(fs) => {
                let fs = fs
                    .iter()
                    .map(|(n, e)| (self.name(*n), self.tm(g, *e)))
                    .collect();
                g.record_lit(fs, at)
            }
            Tm::RecordUpdate(of, fs) => {
                let of = self.tm(g, *of);
                let fs = fs
                    .iter()
                    .map(|(n, e)| (self.name(*n), self.tm(g, *e)))
                    .collect();
                g.record_update(of, fs, at)
            }
            Tm::Let { pat, ty, val, body } => {
                let pat = match pat {
                    ast::LetPat::Name(t) => LetBind::Name(self.free(*t)),
                    ast::LetPat::Instance(t) => LetBind::Instance(self.free(*t)),
                    ast::LetPat::Arguments(t) => LetBind::Arguments(self.free(*t)),
                    ast::LetPat::Tuple(ps) => {
                        LetBind::Tuple(ps.iter().map(|p| self.tuple_pat(g, p, at)).collect())
                    }
                    ast::LetPat::Record(labels, ps) => {
                        LetBind::Record(self.labeled(g, labels, ps, at))
                    }
                };
                let parts = Let {
                    pat,
                    ty: ty.map(|t| self.tm(g, t)),
                    value: self.tm(g, *val),
                    body: self.tm(g, *body),
                };
                g.let_(parts, at)
            }
            Tm::Unfold(unfolding, body) => {
                let body = self.tm(g, *body);
                g.unfold_in(unfolding.clone(), body, at)
            }
            Tm::Type(l) => {
                let l = self.level(g, l, at);
                g.universe(l, at)
            }
            Tm::I => g.interval(at),
            Tm::F => g.cofibrations(at),
            Tm::Prf(c) => {
                let c = self.cof(g, c, at);
                g.prf(c, at)
            }
            Tm::Dim(d) => g.dim(self.dim(*d), at),
            Tm::Numeral(digits) => g.numeral(digits, at),
            Tm::Text(written) => {
                g.text(&antt_text::quoted::read(written).expect("one spelling"), at)
            }
            Tm::Refused(refusal) => g.refused((**refusal).clone()),
            Tm::Cof(c) => {
                let c = self.cof(g, c, at);
                g.cof(c, at)
            }
            Tm::Sys(fs) => {
                let fs = self.faces(g, fs);
                g.sys(fs, at)
            }
            Tm::Coe {
                kind,
                r,
                s,
                dim,
                line,
                body,
            } => {
                let parts = Coe {
                    from: self.tm(g, *r),
                    to: self.tm(g, *s),
                    dim: self.var(*dim),
                    line: self.tm(g, *line),
                    body: self.tm(g, *body),
                };
                match kind {
                    Coercion::Coe => g.coe(parts, at),
                    Coercion::Formal => g.fcoe(parts, at),
                    Coercion::Total => g.tcoe(parts, at),
                }
            }
            Tm::Hcom { r, s, cap, tubes } => {
                let parts = Hcom {
                    from: self.tm(g, *r),
                    to: self.tm(g, *s),
                    cap: self.tm(g, *cap),
                    tubes: self.tubes(g, tubes),
                };
                g.hcom(parts, at)
            }
            Tm::Com {
                r,
                s,
                dim,
                line,
                cap,
                tubes,
            } => {
                let parts = Com {
                    from: self.tm(g, *r),
                    to: self.tm(g, *s),
                    dim: self.var(*dim),
                    line: self.tm(g, *line),
                    cap: self.tm(g, *cap),
                    tubes: self.tubes(g, tubes),
                };
                g.com(parts, at)
            }
            Tm::V(a) => {
                let a = a.map(|x| self.tm(g, x));
                g.v(a, at)
            }
            Tm::Vin(a) => {
                let a = a.map(|x| self.tm(g, x));
                g.vin(a, at)
            }
            Tm::Vproj(a) => {
                let a = a.map(|x| self.tm(g, x));
                g.vproj(a, at)
            }
            Tm::InS(e) => {
                let e = self.tm(g, *e);
                g.in_s(e, at)
            }
            Tm::OutS(e) => {
                let e = self.tm(g, *e);
                g.out_s(e, at)
            }
            Tm::Tactic {
                tactic,
                shape,
                name_at,
                args,
                options,
                own,
            } => {
                let args = args.iter().map(|a| self.tm(g, *a)).collect();
                let options = (options.iter())
                    .map(|(which, n)| (*which as usize, *n))
                    .collect();
                let name_at = moved(*name_at);
                let call = g.tactic_with(*tactic, *shape as usize, name_at, args, options, at);
                match own.map(|set| self.src.get(set)) {
                    Some(Tm::Head(ast::Head::Global(set, ..))) => {
                        g.with_its_own_set(call, *set, name_at)
                    }
                    _ => call,
                }
            }
            Tm::Back(e) => {
                let e = self.tm(g, *e);
                g.back(e, at)
            }
            Tm::Brought { .. } => unreachable!("the session's own, made after a group is built"),
            Tm::Elim {
                scrut,
                motives,
                cases,
            } => {
                let scrut = scrut.map(|s| self.tm(g, s));
                let motives = motives.iter().map(|m| self.tm(g, *m)).collect();
                let cases = cases
                    .iter()
                    .map(|c| Case {
                        con: self.pat_head(&c.con),
                        at: moved(c.con_span),
                        pats: c
                            .pats
                            .iter()
                            .map(|p| self.arg_pat(g, p, moved(c.con_span)))
                            .collect(),
                        body: self.tm(g, c.body),
                    })
                    .collect();
                g.elim(scrut, motives, cases, at)
            }
            other @ (Tm::PatVar(_)
            | Tm::PatAnon(_)
            | Tm::PatHyp(..)
            | Tm::PatTuple(_)
            | Tm::PatNest(_)) => panic!("a pattern transient is reachable: {other:?}"),
        }
    }
}

/// The level names of `g` that its module blocks do not account for, as name occurrences.
fn names_of(names: &NameTable<'_, 'static>, toks: &[TokIx]) -> Vec<NameRef<'static>> {
    toks.iter().map(|t| names.of_token(*t)).collect()
}

/// The module blocks built so far, by the scope checker's number for each: a block's header is built
/// once and every group of its body is given it.
pub(super) type Blocks = crate::hash::Map<crate::scope::ModuleId, Module<'static>>;

/// `g` built again through the builder's formers.
pub(super) fn rebuild(
    b: &mut Builder<'static>,
    blocks: &mut Blocks,
    names: &NameTable<'_, 'static>,
    g: &Scoped,
    twin: Option<&Twin>,
) -> Result<Built<'static>, Misuse> {
    // (each group has a ticket of its own; a `mutual` block is one group)
    TICKETS.with_borrow_mut(|pool| {
        if let Some(pool) = pool
            && pool.kept == 0
            && !pool.in_a_block
        {
            pool.one = pool.free.pop().expect("tickets enough");
        }
    });
    if let ScopedKind::Mutual(ms) = &g.kind {
        let in_a_block = |now: bool| {
            TICKETS.with_borrow_mut(|pool| pool.iter_mut().for_each(|pool| pool.in_a_block = now));
        };
        in_a_block(true);
        let members = ms
            .iter()
            .map(|m| rebuild(b, blocks, names, m, twin))
            .collect::<Result<Vec<_>, _>>();
        in_a_block(false);
        let levels = names_of(names, &g.levels);
        return build::mutual_with(&levels, members?, g.private, g.sealing.clone());
    }
    let re = Re {
        names,
        src: &g.ast,
        twin,
    };
    // the enclosing module blocks, each built once as a header of its own
    let bounds = |to: &mut Group<'static>, of: std::ops::Range<usize>| {
        for (k, least) in g.ast.level_bounds() {
            if of.contains(&(*k as usize)) {
                let least = re.level(to, least, Span::default());
                to.level_at_least(*k, least, Span::default());
            }
        }
    };
    let mut lev = 0usize;
    for (id, binders, nlev) in &g.modules {
        let own = names_of(names, &g.levels[lev..lev + *nlev as usize]);
        lev += *nlev as usize;
        if blocks.contains_key(id) {
            continue;
        }
        // (a number the scope checker gave to a block no group of which is rebuilt here, a refused
        // header's for one: begin and drop a header for each, so that this block takes its own)
        let mut h = if *id == ModuleId::OF_THE_LINE {
            b.module_line(&own)
        } else {
            // Named and anonymous blocks share one counter. The high bit marks a named
            // block, so strip it before comparing numbers or counting missing headers.
            let number = |id: ModuleId| id.0 & !antt_tree::rows::Block::NAMED;
            let next = blocks
                .sorted()
                .filter(|it| *it.0 != ModuleId::OF_THE_LINE)
                .map(|(k, _)| number(*k) + 1)
                .max()
                .unwrap_or(0);
            for _ in next..number(*id) {
                drop(b.module_group(&[]));
            }
            if id.is_named() {
                b.named_group(&own)
            } else {
                b.module_group(&own)
            }
        };
        bounds(&mut h, lev - *nlev as usize..lev);
        let params = re.binders(&mut h, binders);
        let at = binders
            .first()
            .map_or(Span::default(), |x| g.ast.span(x.ty));
        blocks.insert(*id, h.module_header(params, moved(at))?);
    }
    let mods: Vec<&Module<'static>> = g.modules.iter().map(|(id, _, _)| &blocks[id]).collect();
    let mut gr = b.group(&names_of(names, &g.levels), &mods);
    // (the scope checker reads them off its text, for what is printed: no front end gives them)
    gr.set_opened(g.opened.clone());
    bounds(&mut gr, lev..g.levels.len());
    group_into(b, names, g, &re, &mut gr)?;
    close(names, g, &re, gr)
}

/// The clauses, constructor lines, fields and the rest of `g` put into `gr` (its closer follows).
fn group_into(
    b: &mut Builder<'static>,
    names: &NameTable<'_, 'static>,
    g: &Scoped,
    re: &Re<'_, '_, '_>,
    gr: &mut Group<'static>,
) -> Result<(), Misuse> {
    for (n, f) in &g.fixities {
        gr.fixity(names.of_token(*n), *f);
    }
    match &g.kind {
        ScopedKind::Function { clauses, .. } => {
            for c in clauses {
                // (first, since a twin's variables are made where they are bound, and the `where` block uses them)
                let lhs = match &c.lhs {
                    ClauseLhs::Alias => Lhs::Alias,
                    ClauseLhs::Patterns { pats, head_parts } => Lhs::Patterns {
                        pats: (pats.iter())
                            .map(|p| re.arg_pat(gr, p, moved(c.span)))
                            .collect(),
                        head_parts: head_parts.iter().map(|at| moved(*at)).collect(),
                    },
                };
                let mut wheres = Vec::new();
                for w in &c.where_ {
                    let ScopedKind::Function { name, ty, .. } = &w.kind else {
                        panic!("a where-group is a function")
                    };
                    let wre = Re {
                        names,
                        src: &w.ast,
                        twin: re.twin,
                    };
                    let mut wg = b.group(&names_of(names, &w.levels), &[]);
                    group_into(b, names, w, &wre, &mut wg)?;
                    if w.sealing.instance {
                        wg.set_instance();
                    }
                    let ty = wre.tm(&mut wg, *ty);
                    wheres.push(wg.where_function(names.of_token(*name), ty)?);
                }
                let bodies_stay = TICKETS.with_borrow(|pool| {
                    (pool.as_ref()).is_some_and(|pool| pool.how == AtTickets::AllButBodies)
                });
                let body = kept_in_the_text(bodies_stay, || re.tm(gr, c.body));
                gr.clause(lhs, body, wheres, moved(c.span));
            }
        }
        ScopedKind::Data(d) => {
            for c in &d.cons {
                let ty = re.tm(gr, c.ty);
                gr.constructor_decl(&names_of(names, &c.names), ty);
            }
        }
        ScopedKind::Record(r) => {
            for (k, (f, ty)) in r.fields.iter().enumerate() {
                let ty = re.tm(gr, *ty);
                let x = re.var(r.field_binders[k]);
                gr.field_decl_as(re.name(*f), x, ty, r.field_fixities[k]);
                if !r.field_public[k] {
                    gr.last_field_is_private();
                }
                if let Some(line) = &r.field_opened[k] {
                    let name = |n: &crate::scope::OpenedName| build::Opened {
                        field: re.name(n.field),
                        name: re.name(n.name),
                    };
                    for n in &line.names {
                        let under: Vec<_> = n.under.iter().map(|field| re.name(*field)).collect();
                        gr.opens_under(&under, &[name(n)]);
                    }
                    gr.last_field_is_opened(line.public);
                    for (n, own) in line.names.iter().zip(&line.fixities) {
                        own.inspect(|own| gr.listed_name_has(re.name(n.name), *own));
                    }
                    // (a host asks nothing ahead, and has no former for the answer)
                    let rebuilt = gr.last_line();
                    rebuilt.ahead = line.ahead;
                    (rebuilt.names.iter_mut().zip(&line.names))
                        .for_each(|(n, its)| n.ahead = its.ahead);
                }
            }
        }
        ScopedKind::Open { .. } | ScopedKind::Ruleset { .. } | ScopedKind::Mutual(_) => {}
    }
    Ok(())
}

/// Whether the builder can say `g`.
pub(super) fn expressible(g: &Scoped) -> bool {
    match &g.kind {
        ScopedKind::Mutual(ms) => ms.iter().all(expressible),
        ScopedKind::Function { clauses, .. } => {
            // (a host has no former for an `open` line of a `where` block)
            let a_function = |w: &Scoped| !matches!(w.kind, ScopedKind::Open { .. });
            (clauses.iter().flat_map(|c| &c.where_)).all(|w| a_function(w) && expressible(w))
        }
        _ => true,
    }
}

fn close(
    names: &NameTable<'_, 'static>,
    g: &Scoped,
    re: &Re<'_, '_, '_>,
    mut gr: Group<'static>,
) -> Result<Built<'static>, Misuse> {
    if g.private {
        gr.set_private();
    }
    // (an axiom's closer says all of it, and so does a bundle's)
    if g.sealing.opaque && !g.sealing.axiom && !g.sealing.bundle {
        gr.set_abstract();
    }
    if g.sealing.unfoldable && !g.sealing.bundle {
        gr.set_unfoldable();
    }
    for (at, unfolded) in &g.sealing.unfolding {
        gr.unfold(*unfolded, *at);
    }
    if g.sealing.no_help {
        gr.no_unfolding_help();
    }
    if g.sealing.pattern {
        gr.set_pattern();
    }
    if g.sealing.instance && !matches!(g.kind, ScopedKind::Ruleset { .. }) {
        gr.set_instance();
    }
    match &g.kind {
        ScopedKind::Function { name, ty, .. } if g.sealing.axiom => {
            let ty = re.tm(&mut gr, *ty);
            gr.axiom(names.of_token(*name), ty)
        }
        ScopedKind::Function { name, ty, .. } if g.sealing.bundle => {
            gr.bundle(names.of_token(*name), moved(g.ast.span(*ty)))
        }
        ScopedKind::Function { name, ty, .. } => {
            let ty = re.tm(&mut gr, *ty);
            gr.function(names.of_token(*name), ty)
        }
        ScopedKind::Data(d) => {
            let params = re.binders(&mut gr, &d.params);
            let ty = re.tm(&mut gr, d.ty);
            gr.data(names.of_token(d.name), params, ty)
        }
        ScopedKind::Record(r) => {
            let params = re.binders(&mut gr, &r.params);
            let ty = re.tm(&mut gr, r.ty);
            gr.record(names.of_token(r.name), params, ty)
        }
        ScopedKind::Open {
            record,
            openee,
            names: opened,
            defines,
        } => {
            let openee = re.tm(&mut gr, *openee);
            for n in opened {
                let under: Vec<_> = n.under.iter().map(|f| names.of_token(*f)).collect();
                let (field, name) = (names.of_token(n.field), names.of_token(n.name));
                gr.opens_under(&under, &[build::Opened { field, name }]);
            }
            match defines {
                None => gr.open_record(*record, openee, &[]),
                Some(name) => {
                    let name = (names.generated_ref(*name))
                        .expect("the scope checker declares the value by a generated name");
                    match opened.is_empty() {
                        true => gr.arguments(openee, name),
                        false => gr.open_value(*record, openee, &[], name),
                    }
                }
            }
        }
        ScopedKind::Ruleset { name, list } => {
            let list = re.tm(&mut gr, *list);
            let built = gr.ruleset(names.of_token(*name), list)?;
            if !g.sealing.instance {
                return Ok(built);
            }
            // `set_instance` is for functions. Like the scope checker in scope/blocks.rs,
            // mark an `instances` set only after closing the list as a ruleset.
            let entry = built.entry().cloned();
            let mut set = built.into_scoped();
            set.sealing.instance = true;
            Ok(Built::from_builder(set, entry))
        }
        ScopedKind::Mutual(_) => unreachable!("taken apart above"),
    }
}

/// `g` with its arena in a fixed order (each root's nodes after their children, the roots in the
/// order the group lists them) and nodes no root reaches dropped: what two makers of the same tree
/// must agree on.
pub(super) fn canon(g: &Scoped) -> Scoped {
    fn go(old: &Ast, t: TmRef, new: &mut Ast, memo: &mut [Option<TmRef>]) -> TmRef {
        if let Some(r) = memo[t.0 as usize] {
            return r;
        }
        let mut tm = old.get(t).clone();
        tm.map_refs(&mut |r| *r = go(old, *r, new, memo));
        let r = new.push(old.span(t), tm);
        memo[t.0 as usize] = Some(r);
        r
    }
    let mut out = g.clone();
    let mut new = Ast::default();
    let mut memo = vec![None; g.ast.len()];
    {
        let mut fix = |r: &mut TmRef| *r = go(&g.ast, *r, &mut new, &mut memo);
        // (block numbers are compared: the builder numbers blocks by their headers, as the scope
        // checker does, and a key hashes the number)
        for (_, binders, _) in out.modules.iter_mut() {
            binders.iter_mut().for_each(|b| fix(&mut b.ty));
        }
        match &mut out.kind {
            ScopedKind::Function { ty, clauses, .. } => {
                fix(ty);
                for c in clauses {
                    fix(&mut c.body);
                    c.where_ = c.where_.iter().map(canon).collect();
                }
            }
            ScopedKind::Data(d) => {
                d.params.iter_mut().for_each(|b| fix(&mut b.ty));
                fix(&mut d.ty);
                d.cons.iter_mut().for_each(|c| fix(&mut c.ty));
            }
            ScopedKind::Record(r) => {
                r.params.iter_mut().for_each(|b| fix(&mut b.ty));
                fix(&mut r.ty);
                r.fields.iter_mut().for_each(|(_, t)| fix(t));
            }
            ScopedKind::Mutual(ms) => {
                *ms = ms.iter().map(canon).collect();
            }
            ScopedKind::Open { openee, .. } => fix(openee),
            ScopedKind::Ruleset { list, .. } => fix(list),
        }
    }
    out.ast = new;
    out
}

/// Every surface fixture and library module, scoped by antt's own scope checker and submitted
/// group by group to the session's entry, once as the scope checker made each group and once
/// built again through the builder: every rebuilt group is the same tree, and the two runs report
/// every declaration alike.
#[test]
#[ignore = "a minute or more: devloop.sh runs it without --landing"]
fn every_group_of_the_fixtures_and_the_library_is_rebuilt_the_same() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for dir in [
        "fixtures/surface/accept",
        "fixtures/surface/reject",
        "fixtures/surface/report",
        "lib/src",
    ] {
        let mut dirs = vec![root.join(dir)];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap_or_else(|e| panic!("{}: {e}", d.display())) {
                let p = e.expect("entry").path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "antt") {
                    files.push(p);
                }
            }
        }
    }
    let (groups, skipped, n) = replay_all(files, None);
    assert!(
        groups > 1_000,
        "only {groups} groups rebuilt over {n} files ({skipped} files could not be driven)"
    );
    // (a file that does not lex, lay out or parse has no groups to rebuild)
    assert!(
        skipped * 4 < n,
        "{skipped} of {n} files could not be driven"
    );
}

/// What a `mutual` block says of unfolding goes through the builder too (`build::mutual_with`): the two fixtures that hold
/// blocks of every kind, by name, so that this is seen whatever else the test above reads.
#[test]
fn what_a_block_says_of_unfolding_is_rebuilt_the_same() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/surface/accept/opaque");
    for name in [
        "AMutualBlockUnfoldsAsAWhole",
        "MutualBlocksInAModuleBlockAndWithHelpers",
    ] {
        let file = dir.join(format!("{name}.antt"));
        let text = std::fs::read_to_string(&file).expect("readable");
        let (groups, driven) = antt_terms::with_large_stack(move |stack| {
            super::entry::replayed_through_the_builder(&file, &text, stack, None)
        });
        assert!(
            driven && groups >= 10,
            "{name}: {groups} groups, driven: {driven}"
        );
    }
}

/// The same over the three ported libraries, the largest body of realistic antt there is. Their
/// modules import one another deeply, so the runs share a cache directory: a module's imports are
/// elaborated once and loaded from their checked form after that (the module driven is itself
/// never cached, so each is scoped, rebuilt and elaborated in full both times). 48 minutes: not part of every run; run it by name when `build.rs` or the scoped tree changes
/// (`cargo test -p antt-elab --lib -- --ignored every_group_of_the_ported`).
#[test]
#[ignore = "about 48 minutes: run by name when build.rs or the scoped tree changes"]
fn every_group_of_the_ported_libraries_is_rebuilt_the_same() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for dir in [
        "port/cubical/src",
        "port/collections/src",
        "port/seplogic/src",
    ] {
        let mut dirs = vec![root.join(dir)];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap_or_else(|e| panic!("{}: {e}", d.display())) {
                let p = e.expect("entry").path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "antt") {
                    files.push(p);
                }
            }
        }
    }
    let cache = std::env::temp_dir().join(format!("antt-builder-replay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    let (groups, skipped, n) = replay_all(files, Some(cache.clone()));
    let _ = std::fs::remove_dir_all(&cache);
    assert!(n > 300, "found only {n} files");
    assert_eq!(skipped, 0, "every port module can be driven");
    assert!(
        groups > 5_000,
        "only {groups} groups rebuilt over {n} files"
    );
}

/// Each file driven with and without the builder; how many groups were rebuilt, how many files
/// could not be driven, and how many files there were. Without a cache folder no file's run depends
/// on another's, so they are driven at most 16 at a time: one after another they took seven minutes,
/// four times as long as any other test of this crate that runs by default. With a cache folder they
/// go one after another, since there a file is meant to find its imports checked by the files before it.
fn replay_all(
    mut files: Vec<std::path::PathBuf>,
    cache: Option<std::path::PathBuf>,
) -> (usize, usize, usize) {
    files.sort();
    assert!(files.len() > 50, "found only {} files", files.len());
    let workers = match cache {
        Some(_) => 1,
        None => std::thread::available_parallelism().map_or(4, |n| n.get().min(16)),
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let counted = std::sync::Mutex::new((0usize, 0usize));
    // (a worker that panics fails the test: the scope panics once the others have ended)
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(f) =
                    files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let text = std::fs::read_to_string(f).expect("readable");
                    let (p, dir) = (f.clone(), cache.clone());
                    let (n, ok) = antt_terms::with_large_stack(move |stack| {
                        super::entry::replayed_through_the_builder(&p, &text, stack, dir)
                    });
                    let mut counted = counted.lock().unwrap();
                    counted.0 += n;
                    counted.1 += usize::from(!ok);
                }
            });
        }
    });
    let (groups, skipped) = counted.into_inner().unwrap();
    (groups, skipped, files.len())
}

fn tiny() -> (&'static str, NameTable<'static, 'static>) {
    let src = "x y z";
    (src, NameTable::unbranded(src))
}

#[test]
fn the_nodes_of_a_group_have_different_numbers() {
    let at = Span::new(0, 1);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut g = b.group(&[], &[]);
    let (one, other) = (g.interval(at), g.interval(at));
    let mut numbers = vec![one.number(), other.number()];
    numbers.push(g.app(one, Argument::Explicit(other), at).number());
    numbers.sort_unstable();
    numbers.dedup();
    assert_eq!(numbers.len(), 3);
}

/// What the builder refuses as nodes are made: the first misuse sticks, with the place in the
/// front end's text and the Rust call, and only the closer reports it.
#[test]
fn a_misuse_sticks_and_the_closer_reports_it() {
    let (_, mut names) = tiny();
    let x = names.name(&nm("x"), Span::new(0, 1)).expect("a name");
    let z = names.name(&nm("z"), Span::new(4, 5)).expect("a name");
    let at = Span::new(0, 5);
    let kind = |r: Result<Built<'static>, Misuse>| r.expect_err("refused").kind;

    // a node of another group
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let (mut g1, mut g2) = (b.group(&[], &[]), b.group(&[], &[]));
    let foreign = g2.placeholder(at);
    let ty = g1.interval(at);
    let body = g1.app(foreign, Argument::Explicit(ty), at);
    g1.clause(Lhs::Alias, body, Vec::new(), at);
    assert!(g1.misuse().is_some());
    let ty = g1.interval(at);
    assert_eq!(kind(g1.function(x, ty)), MisuseKind::OtherGroup);
    let _ = g2;

    // a node of another group given to a closer (its number is past this group's arena)
    let mut big = b.group(&[], &[]);
    let mut foreign_ty = big.interval(at);
    for _ in 0..8 {
        foreign_ty = big.in_s(foreign_ty, at);
    }
    let mut small = b.group(&[], &[]);
    let body = small.interval(at);
    small.clause(Lhs::Alias, body, Vec::new(), at);
    assert_eq!(kind(small.function(x, foreign_ty)), MisuseKind::OtherGroup);
    let _ = big;

    // a shape the tree does not have
    let mut g = b.group(&[], &[]);
    let a = g.interval(at);
    let one = g.times(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: a,
            marker: at,
        }],
        at,
    );
    g.clause(Lhs::Alias, one, Vec::new(), at);
    let ty = g.interval(at);
    assert!(matches!(kind(g.function(z, ty)), MisuseKind::WrongShape(_)));

    // a function with no clause
    let mut g = b.group(&[], &[]);
    let ty = g.interval(at);
    assert!(matches!(kind(g.function(z, ty)), MisuseKind::WrongShape(_)));

    // an axiom with a clause; one that is said to be abstract; one in a `mutual` block; a block that is said to be one
    let mut g = b.group(&[], &[]);
    let body = g.interval(at);
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let ty = g.interval(at);
    assert!(matches!(kind(g.axiom(z, ty)), MisuseKind::WrongShape(_)));
    let mut g = b.group(&[], &[]);
    g.set_abstract();
    let ty = g.interval(at);
    assert!(matches!(kind(g.axiom(z, ty)), MisuseKind::WrongShape(_)));
    let mut g = b.group(&[], &[]);
    let ty = g.interval(at);
    let axiom = g.axiom(z, ty).expect("an axiom closes");
    assert!(axiom.scoped().sealing.axiom && axiom.scoped().sealing.opaque);
    assert!(matches!(
        kind(build::mutual(&[], vec![axiom], false)),
        MisuseKind::WrongShape(_)
    ));
    let said = crate::scope::Sealing {
        axiom: true,
        ..Default::default()
    };
    assert!(matches!(
        kind(build::mutual_with(&[], Vec::new(), false, said)),
        MisuseKind::WrongShape(_)
    ));

    // no advice on unfolding: a function's group holds it, and an axiom has no line to advise on
    let mut unhelped = |axiom: bool| {
        let mut g = b.group(&[], &[]);
        g.no_unfolding_help();
        let ty = g.interval(at);
        if axiom {
            return g.axiom(z, ty);
        }
        let body = g.interval(at);
        g.clause(Lhs::Alias, body, Vec::new(), at);
        g.function(z, ty)
    };
    assert!(unhelped(false).is_ok_and(|f| f.scoped().sealing.no_help));
    assert!(matches!(kind(unhelped(true)), MisuseKind::WrongShape(_)));

    // clauses given to a group that is closed as a data declaration
    let mut g = b.group(&[], &[]);
    let body = g.interval(at);
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let ty = g.interval(at);
    assert!(matches!(
        kind(g.data(z, Vec::new(), ty)),
        MisuseKind::WrongShape(_)
    ));
}

/// An `open` is closed with its whole list, which has at least one name. The session holds the value's type to each listed field, so each enters the key,
/// with the groups that it stands in.
#[test]
fn an_open_holds_its_whole_list_and_its_key_each_field() {
    let (_, mut names) = tiny();
    let [x, y, z] = [("x", 0), ("y", 2), ("z", 4)].map(|(name, at)| {
        names
            .name(&nm(name), Span::new(at, at + 1))
            .expect("a name")
    });
    let at = Span::new(0, 5);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let declared = Some(ast::GlobalId(0));
    let mut open = |record, list: &[build::Opened<'static>], defines: Option<NameRef<'static>>| {
        let mut g = b.group(&[], &[]);
        let value = g.global(ast::GlobalId(1), at);
        match defines {
            None => g.open_record(record, value, list),
            Some(name) => g.open_value(record, value, list, name),
        }
    };
    let bare = |name| build::Opened { field: name, name };
    for defines in [None, Some(z)] {
        let none = open(declared, &[], defines).expect_err("refused").kind;
        assert!(matches!(none, MisuseKind::WrongShape(_)));
    }
    let renamed = build::Opened { field: y, name: z };
    let lists: [&[_]; 3] = [&[bare(x)], &[bare(x), renamed], &[bare(x), bare(z)]];
    let [one, two, _] = lists.map(|list| open(declared, list, None).expect("closes"));
    let with_no_name = lists.map(|list| open(None, list, None).expect("closes"));
    let ScopedKind::Open { names: held, .. } = &two.scoped().kind else {
        panic!("an `open` was closed");
    };
    let toks = |n: &crate::scope::OpenedName| (n.field, n.name);
    assert_eq!(
        held.iter().map(toks).collect::<Vec<_>>(),
        [(x.tok(), x.tok()), (y.tok(), z.tok())]
    );
    assert_ne!(one, two);
    let name_of = |_: ast::GlobalId| -> std::sync::Arc<str> { "".into() };
    let key = |group: &Built<'static>| {
        let unlimited = antt_terms::StackBudget::UNLIMITED;
        (GroupKey::begin(names.toks(), &name_of, b"", unlimited).finish(group.scoped())).0
    };
    assert_ne!(key(&one), key(&two));
    let [x_alone, x_and_y, x_and_z] = with_no_name.each_ref().map(key);
    assert_ne!(x_alone, key(&one));
    assert_ne!(x_alone, x_and_y);
    // (`y as z` against `z`: the field counts, and not the name that it gets)
    assert_ne!(x_and_y, x_and_z);
    let mut g = b.group(&[], &[]);
    let value = g.global(ast::GlobalId(1), at);
    g.opens_under(&[y], &[bare(x)]);
    let under_y = g.open_record(None, value, &[]).expect("closes");
    assert_ne!(x_alone, key(&under_y));
    // (no other closer takes such names)
    let mut g = b.group(&[], &[]);
    let list = g.global(ast::GlobalId(1), at);
    g.opens_under(&[y], &[bare(x)]);
    let stray = g.ruleset(z, list).expect_err("refused").kind;
    assert!(matches!(stray, MisuseKind::WrongShape(_)));
}

/// Three groups that differ only in which coercion they hold are three trees with three keys.
#[test]
fn which_coercion_a_group_holds_enters_its_key() {
    let (_, mut names) = tiny();
    let x = names.name(&nm("x"), Span::new(0, 1)).expect("a name");
    let y = Var::named(&mut names, &nm("y"), Span::new(2, 3)).expect("a name");
    let at = Span::new(0, 5);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    type Former = fn(&mut Group<'static>, Coe<'static>, Span) -> Node;
    let formers: [Former; 3] = [Group::coe, Group::fcoe, Group::tcoe];
    let built = formers.map(|former| {
        let mut g = b.group(&[], &[]);
        let [from, to, line, body] = [(); 4].map(|()| g.interval(at));
        let parts = Coe {
            from,
            to,
            dim: y,
            line,
            body,
        };
        let coercion = former(&mut g, parts, at);
        g.clause(Lhs::Alias, coercion, Vec::new(), at);
        let ty = g.interval(at);
        g.function(x, ty).expect("closes")
    });
    let name_of = |_: ast::GlobalId| -> std::sync::Arc<str> { "".into() };
    let keys = built.each_ref().map(|group| {
        let unlimited = antt_terms::StackBudget::UNLIMITED;
        (GroupKey::begin(names.toks(), &name_of, b"", unlimited).finish(group.scoped())).0
    });
    for (one, other) in [(0, 1), (0, 2), (1, 2)] {
        assert_ne!(built[one], built[other]);
        assert_ne!(keys[one], keys[other]);
    }
}

/// The labels of a record type with no name are a part of the type. So two groups that differ in a label alone have two keys, and two likenesses, where
/// a binder's name is left out. The name of a `×` type's component is a binder's and no label: two keys, one likeness.
#[test]
fn a_label_of_a_record_type_enters_the_key_and_the_likeness() {
    let (_, mut names) = tiny();
    let t = names.name(&nm("x"), Span::new(0, 1)).expect("a name");
    let labels = [
        Var::named(&mut names, &nm("x"), Span::new(0, 1)).expect("a name"),
        Var::named(&mut names, &nm("y"), Span::new(2, 3)).expect("a name"),
    ];
    let at = Span::new(0, 5);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut built = |label: Var<'static>, record: bool| {
        let mut g = b.group(&[], &[]);
        let (first, second) = (g.interval(at), g.local(label, at));
        let ty = match record {
            true => {
                let last = Var::named(&mut names, &nm("z"), Span::new(4, 5)).expect("a name");
                g.record_type(vec![(label, first), (last, second)], at)
            }
            false => {
                let kind = ast::BinderKind::Explicit;
                let (name, ty, marker) = (label, first, at);
                let last = Bind::Domain {
                    kind,
                    ty: second,
                    marker,
                };
                g.times(vec![Bind::Named { name, kind, ty }, last], at)
            }
        };
        g.clause(Lhs::Alias, ty, Vec::new(), at);
        let ty = g.interval(at);
        g.function(t, ty).expect("closes")
    };
    let records = labels.map(|label| built(label, true));
    let products = labels.map(|label| built(label, false));
    let name_of = |_: ast::GlobalId| -> std::sync::Arc<str> { "".into() };
    let unlimited = antt_terms::StackBudget::UNLIMITED;
    let key = |g: &Built<'static>| {
        (GroupKey::begin(names.toks(), &name_of, b"", unlimited).finish(g.scoped())).0
    };
    let likeness = |g: &Built<'static>| {
        GroupKey::likeness(names.toks(), &name_of, g.scoped(), unlimited)
            .expect("a likeness")
            .0
    };
    assert_ne!(key(&records[0]), key(&records[1]));
    assert_ne!(likeness(&records[0]), likeness(&records[1]));
    assert_ne!(key(&products[0]), key(&products[1]));
    assert_eq!(likeness(&products[0]), likeness(&products[1]));
}

/// The labels of a record's pattern say which field each part is. So two groups that differ in a pattern's label alone have two keys and two likenesses.
#[test]
fn a_label_of_a_records_pattern_enters_the_key_and_the_likeness() {
    // (the names are the tokens of a text that antt's lexer read, as the scope checker's are)
    let src = "t x y z";
    let toks = crate::token::lex(src).expect("lexes");
    let names: NameTable<'_, 'static> = NameTable::from_toks(crate::scope::Toks::new(src, &toks));
    let [t, x, y, z] = [0, 1, 2, 3].map(|tok| names.of_token(TokIx(tok)));
    let (labels, bound) = ([x, y], Var::of(&names, z));
    let at = Span::new(0, 7);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut built = |label: NameRef<'static>, nested: bool, in_a_let: bool| {
        let mut g = b.group(&[], &[]);
        // (both: on the left of the clause)
        if nested && in_a_let {
            let whole = g.pat_record(vec![(label, Pat::var(bound))].into(), at);
            let (pats, head_parts) = (vec![ArgPat::explicit(whole)], vec![at]);
            let (body, ty) = (g.local(bound, at), g.interval(at));
            g.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
            return g.function(t, ty).expect("closes");
        }
        let mut fields = vec![(label, TuplePattern::name(bound))];
        if nested {
            fields = vec![(labels[0], g.tuple_record(fields.into(), at))];
        }
        let body = g.local(bound, at);
        let term = match in_a_let {
            true => {
                let (pat, ty, value) = (LetBind::Record(fields.into()), None, g.interval(at));
                g.let_(
                    Let {
                        pat,
                        ty,
                        value,
                        body,
                    },
                    at,
                )
            }
            false => g.lam(vec![LamBind::Record(fields.into())], body, at),
        };
        g.clause(Lhs::Alias, term, Vec::new(), at);
        let ty = g.interval(at);
        g.function(t, ty).expect("closes")
    };
    let name_of = |_: ast::GlobalId| -> std::sync::Arc<str> { "".into() };
    let unlimited = antt_terms::StackBudget::UNLIMITED;
    for (nested, in_a_let) in [(false, false), (true, false), (false, true), (true, true)] {
        let [one, other] = labels.map(|label| built(label, nested, in_a_let));
        let key = |g: &Built<'static>| {
            (GroupKey::begin(names.toks(), &name_of, b"", unlimited).finish(g.scoped())).0
        };
        let likeness = |g: &Built<'static>| {
            (GroupKey::likeness(names.toks(), &name_of, g.scoped(), unlimited).expect("a likeness"))
                .0
        };
        assert_ne!(key(&one), key(&other), "{nested} {in_a_let}");
        assert_ne!(likeness(&one), likeness(&other), "{nested} {in_a_let}");
    }
}

/// The type of an annotated pattern after a λ is held to the function's domain. So two groups that differ in that type alone, or in whether
/// it is written at all, have two keys and two likenesses.
#[test]
fn the_type_of_an_annotated_pattern_enters_the_key_and_the_likeness() {
    let src = "t x y";
    let toks = crate::token::lex(src).expect("lexes");
    let names: NameTable<'_, 'static> = NameTable::from_toks(crate::scope::Toks::new(src, &toks));
    let [t, x, y] = [0, 1, 2].map(|tok| names.of_token(TokIx(tok)));
    let (x, y) = (Var::of(&names, x), Var::of(&names, y));
    let at = Span::new(0, 5);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut built = |which: u8| {
        let mut g = b.group(&[], &[]);
        let parts = vec![TuplePattern::name(x), TuplePattern::name(y)];
        let binder = match which {
            0 => LamBind::Tuple(parts),
            1 => LamBind::AnnotatedTuple(parts, g.interval(at)),
            _ => LamBind::AnnotatedTuple(parts, g.cofibrations(at)),
        };
        let body = g.local(x, at);
        let term = g.lam(vec![binder], body, at);
        g.clause(Lhs::Alias, term, Vec::new(), at);
        let ty = g.interval(at);
        g.function(t, ty).expect("closes")
    };
    let name_of = |_: ast::GlobalId| -> std::sync::Arc<str> { "".into() };
    let unlimited = antt_terms::StackBudget::UNLIMITED;
    let all = [0, 1, 2].map(&mut built);
    let key = |g: &Built<'static>| {
        (GroupKey::begin(names.toks(), &name_of, b"", unlimited).finish(g.scoped())).0
    };
    let likeness = |g: &Built<'static>| {
        (GroupKey::likeness(names.toks(), &name_of, g.scoped(), unlimited).expect("a likeness")).0
    };
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        assert_ne!(key(&all[i]), key(&all[j]), "{i} {j}");
        assert_ne!(likeness(&all[i]), likeness(&all[j]), "{i} {j}");
    }
}

/// So do the labels of an annotated record's pattern, and whether it is a record's or a tuple's. Five binders with one type: two records that differ in a label alone,
/// a record of two fields, a tuple with the same two parts, and a record with no field. No two have one key or one likeness.
#[test]
fn the_labels_of_an_annotated_pattern_enter_the_key_and_the_likeness() {
    let src = "t x y z w";
    let toks = crate::token::lex(src).expect("lexes");
    let names: NameTable<'_, 'static> = NameTable::from_toks(crate::scope::Toks::new(src, &toks));
    let [t, x, y, z, w] = [0, 1, 2, 3, 4].map(|tok| names.of_token(TokIx(tok)));
    let (labels, bound, other) = ([x, y], Var::of(&names, z), Var::of(&names, w));
    let at = Span::new(0, 9);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut built = |which: u8| {
        let mut g = b.group(&[], &[]);
        let ty = g.interval(at);
        let binder = match which {
            0 => LamBind::AnnotatedRecord(vec![(labels[0], TuplePattern::name(bound))].into(), ty),
            1 => LamBind::AnnotatedRecord(vec![(labels[1], TuplePattern::name(bound))].into(), ty),
            2 => {
                let parts = [bound, other].map(TuplePattern::name);
                LamBind::AnnotatedRecord(Vec::from_iter(labels.into_iter().zip(parts)).into(), ty)
            }
            3 => LamBind::AnnotatedTuple([bound, other].map(TuplePattern::name).into(), ty),
            _ => LamBind::AnnotatedRecord(vec![].into(), ty),
        };
        let body = g.interval(at);
        let term = g.lam(vec![binder], body, at);
        g.clause(Lhs::Alias, term, Vec::new(), at);
        let ty = g.interval(at);
        g.function(t, ty).expect("closes")
    };
    let name_of = |_: ast::GlobalId| -> std::sync::Arc<str> { "".into() };
    let unlimited = antt_terms::StackBudget::UNLIMITED;
    let all = [0, 1, 2, 3, 4].map(&mut built);
    let key = |g: &Built<'static>| {
        (GroupKey::begin(names.toks(), &name_of, b"", unlimited).finish(g.scoped())).0
    };
    let likeness = |g: &Built<'static>| {
        (GroupKey::likeness(names.toks(), &name_of, g.scoped(), unlimited).expect("a likeness")).0
    };
    for i in 0..5 {
        for j in 0..i {
            assert_ne!(key(&all[i]), key(&all[j]), "{i} {j}");
            assert_ne!(likeness(&all[i]), likeness(&all[j]), "{i} {j}");
        }
    }
}

/// Nesting past what the checking thread's stack can follow is refused where the node is made,
/// and what stays within it is not: a front end has descended nothing, and the walkers over a
/// scoped tree do not probe.
#[test]
fn nesting_deeper_than_the_stack_allows_is_refused() {
    let (_, mut names) = tiny();
    let x = names.name(&nm("x"), Span::new(0, 1)).expect("a name");
    let at = Span::new(0, 1);
    antt_terms::with_large_stack(move |stack| {
        let limit = (stack.bytes() - antt_terms::StackBudget::MARGIN) / build::DEPTH_BYTES;
        let mut b = Builder::alone(stack);
        for (extra, refused) in [(0usize, false), (1, true)] {
            let mut g = b.group(&[], &[]);
            let mut t = g.interval(at);
            // (a leaf is at depth 1: `limit + extra` levels in all)
            for _ in 1..limit + extra {
                t = g.in_s(t, at);
            }
            g.clause(Lhs::Alias, t, Vec::new(), at);
            let ty = g.interval(at);
            match g.function(x, ty) {
                Ok(_) => assert!(!refused, "{} levels were let through", limit + extra),
                Err(m) => {
                    assert!(refused, "{m}");
                    assert!(matches!(m.kind, MisuseKind::TooDeep { .. }), "{m}");
                    assert!(m.to_string().contains("nested deeper"), "{m}");
                }
            }
        }
    });
}

/// What a front end holds outside a group's arena is freed in constant stack: a pattern, a tuple pattern,
/// a level, a cofibration and `where` blocks in one another, each nested far deeper than the thread
/// has frames for, and a closed group that holds such a pattern. (The drop that the compiler writes
/// for any of the five overflows this thread, which ends the test run.)
#[test]
fn what_nests_deep_is_freed_on_a_small_stack() {
    const DEEP: usize = 200_000;
    let on_a_small_stack = std::thread::Builder::new().stack_size(256 << 10);
    let freed = on_a_small_stack.spawn(|| {
        let (_, mut names) = tiny();
        let x = Var::named(&mut names, &nm("x"), Span::new(0, 1)).expect("a name");
        let y = Var::named(&mut names, &nm("y"), Span::new(2, 3)).expect("a name");
        let z = names.name(&nm("z"), Span::new(4, 5)).expect("a name");
        let at = Span::new(0, 5);
        let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
        let mut g = b.group(&[], &[]);
        let deep_pattern = |g: &mut Group<'static>, x: Var<'static>| {
            let mut p = Pat::var(x);
            for k in 0..DEEP {
                p = match k % 2 {
                    0 => g.pat_con(PatHead::Con(Vec::new()), vec![ArgPat::explicit(p)], at),
                    _ => {
                        let beside = g.pat_con(PatHead::Con(Vec::new()), Vec::new(), at);
                        g.pat_tuple(vec![p, beside], at)
                    }
                };
            }
            p
        };
        drop(deep_pattern(&mut g, x));
        let mut t = TuplePattern::name(x);
        let mut l = build::Level::num(0);
        let mut c = build::Cof::eq(build::Dim::ZERO, build::Dim::ONE);
        for k in 0..DEEP {
            let beside = g.tuple_record(Vec::new().into(), at);
            t = g.tuple_tuple(vec![t, beside], at);
            l = match k % 3 {
                0 => g.level_max(build::Level::num(0), l, at),
                1 => g.level_max(l, build::Level::num(0), at),
                _ => g.level_plus(l, 1, at),
            };
            c = match k % 3 {
                0 => g.cof_and(c, build::Cof::eq(build::Dim::ZERO, build::Dim::ONE), at),
                1 => g.cof_or(build::Cof::eq(build::Dim::ZERO, build::Dim::ONE), c, at),
                _ => g.cof_forall(x, c, at),
            };
        }
        drop((t, l, c));
        let mut inner: Vec<build::WhereFunction<'static>> = Vec::new();
        for _ in 0..DEEP / 10 {
            let mut w = b.group(&[], &[]);
            let body = w.interval(at);
            w.clause(Lhs::Alias, body, std::mem::take(&mut inner), at);
            let ty = w.interval(at);
            inner.push(w.where_function(z, ty).expect("no misuse"));
        }
        drop(inner);
        drop(wheres(DEEP / 10, TmRef(0)));
        let pats = vec![ArgPat::explicit(deep_pattern(&mut g, y))];
        let body = g.interval(at);
        let head_parts = vec![at];
        g.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
        let ty = g.interval(at);
        // (no former met a misuse, so each gave what it was asked for and no placeholder)
        drop(g.function(z, ty).expect("no misuse"));
    });
    freed.expect("a thread").join().expect("no panic");
}

/// A group with an empty arena.
fn scoped(kind: ScopedKind) -> Scoped {
    Scoped {
        ast: Ast::default(),
        kind,
        private: false,
        sealing: crate::scope::Sealing::default(),
        levels: Vec::new(),
        modules: Vec::new(),
        fixities: Vec::new(),
        opened: Vec::new(),
    }
}

/// A clause `f = body` under `deep` levels, each a `where` block that holds a `mutual` block that holds a function.
/// (No builder puts a `mutual` block in a `where` block: put together by hand.)
fn wheres(deep: usize, body: TmRef) -> Clause {
    let clause = |body, where_| Clause {
        span: Span::new(0, 5),
        lhs: ClauseLhs::Alias,
        body,
        where_,
    };
    (0..deep).fold(clause(body, Vec::new()), |inner, _| {
        let f = scoped(ScopedKind::Function {
            name: TokIx(0),
            ty: TmRef(0),
            clauses: vec![inner],
        });
        clause(TmRef(0), vec![scoped(ScopedKind::Mutual(vec![f]))])
    })
}

type Trees = (ast::Pat, ast::TuplePat, ast::Level, ast::Cof);

/// A pattern, a tuple pattern, a level and a cofibration `deep` levels deep, every variant among
/// them, each level now in a first place of the next, now in a last.
fn trees(deep: usize) -> Trees {
    let at = ast::BinderId::at(Span::new(0, 5));
    let p = ast::Pat::Hyp(TokIx(0), TokIx(1));
    let t = ast::TuplePat::Name(TokIx(0));
    trees_over((p, t, ast::Level::Param(1), ast::Cof::Var(at)), deep)
}

/// [`trees`] with these four at the bottom.
fn trees_over((mut p, mut t, mut l, mut c): Trees, deep: usize) -> Trees {
    use ast::{ArgPat, Cof, Dim, Level, Pat, TuplePat};
    let (at, tok) = (Span::new(0, 5), TokIx);
    let leaf = || Box::new(Cof::Eq(Dim::Zero, Dim::One));
    for k in 0..deep {
        p = match k % 3 {
            0 => Pat::Tuple(vec![p, Pat::Var(tok(2))]),
            1 => Pat::Tuple(vec![Pat::Anon(tok(3)), p]),
            _ => Pat::Con {
                con: ast::PatHead::Sibling(tok(4)),
                span: at,
                pats: vec![
                    ArgPat::Named(braces(tok(5)), p),
                    ArgPat::Explicit(Pat::Var(tok(6))),
                ],
            },
        };
        t = match k % 2 {
            0 => TuplePat::Tuple(vec![t, TuplePat::Anon(tok(1))]),
            _ => TuplePat::Tuple(vec![TuplePat::Name(tok(2)), t]),
        };
        l = match k % 3 {
            0 => Level::Max(Box::new(Level::Num(7)), Box::new(l)),
            1 => Level::Max(Box::new(l), Box::new(Level::Num(8))),
            _ => Level::Plus(Box::new(l), 9),
        };
        c = match k % 4 {
            0 => Cof::And(Box::new(c), leaf()),
            1 => Cof::Or(leaf(), Box::new(c)),
            2 => Cof::And(leaf(), Box::new(c)),
            _ => Cof::Forall(tok(1), Box::new(c)),
        };
    }
    (p, t, l, c)
}

/// The four are copied by loops: a copy is equal to what it was made from.
#[test]
fn a_copy_of_what_nests_is_equal_to_it() {
    for deep in [0, 1, 2, 3, 4, 5, 40] {
        let made = trees(deep);
        assert_eq!(made.clone(), made, "{deep}");
    }
    let con = ast::PatHead::Con(Vec::new());
    let (span, pats) = (Span::new(0, 5), Vec::new());
    let empty = vec![
        ast::Pat::Tuple(Vec::new()),
        ast::Pat::Con { con, span, pats },
    ];
    let made = (
        ast::Pat::Tuple(empty),
        ast::TuplePat::Tuple(vec![ast::TuplePat::Tuple(Vec::new())]),
    );
    assert_eq!(made.clone(), made);
}

/// A copy of each, 200,000 deep, is made on a 256 KiB thread. (The derived `Clone` of any of the
/// four overflows this thread, which aborts the test run.)
#[test]
fn what_nests_deep_is_copied_on_a_small_stack() {
    let on_a_small_stack = std::thread::Builder::new().stack_size(256 << 10);
    let copied = on_a_small_stack.spawn(|| drop(trees(200_000).clone()));
    copied.expect("a thread").join().expect("no panic");
}

/// Groups in one another, `deep` levels deep, put together by hand (no builder puts a `mutual` block in
/// a `where` block): functions with several clauses and `mutual` blocks, the deep group now first among
/// its neighbors, now last, now between two.
fn groups(deep: usize) -> Scoped {
    // (every field is filled and changes from level to level, so that a copy which drops one differs)
    let scoped = |k: usize, kind: ScopedKind| {
        let mut ast = Ast::default();
        let projected = Tm::ProjN(TmRef(0), k as u32, crate::ast::Label::default());
        ast.push(Span::new(k, k + 1), projected);
        let (assoc, level) = (crate::cst::Assoc::Left, k as u32);
        Scoped {
            ast,
            kind,
            private: k.is_multiple_of(2),
            sealing: crate::scope::Sealing {
                opaque: k.is_multiple_of(3),
                unfoldable: k.is_multiple_of(5),
                unfolding: vec![(Span::new(k, k + 1), ast::GlobalId(k as u32))],
                axiom: k.is_multiple_of(7),
                no_help: k.is_multiple_of(2),
                pattern: false,
                instance: false,
                bundle: false,
            },
            levels: vec![TokIx(k as u32)],
            modules: vec![(crate::scope::ModuleId(k as u32), Vec::new(), k as u32)],
            fixities: vec![(TokIx(k as u32), ast::Fixity { assoc, level })],
            opened: vec![crate::scope::OpenedHere {
                name: k.to_string(),
                head: crate::scope::OpenedFrom::Parameter(k as u32),
                labels: vec![k.to_string()],
                field: Some(ast::GlobalId(k as u32)),
                operator: k.is_multiple_of(2),
                fixity: None,
                through: None,
                bound_in_the_group: false,
                lent: false,
                under: 0,
            }],
        }
    };
    let leaf = |k: usize| {
        let (name, list) = (TokIx(k as u32), TmRef(0));
        scoped(k, ScopedKind::Ruleset { name, list })
    };
    let clause = |k: usize, where_: Vec<Scoped>| crate::scope::Clause {
        span: Span::new(k, k + 5),
        lhs: match k % 2 {
            0 => ClauseLhs::Alias,
            _ => ClauseLhs::Patterns {
                pats: Vec::new(),
                head_parts: vec![Span::new(k, k + 1)],
            },
        },
        body: TmRef(k as u32),
        where_,
    };
    let mut g = leaf(0);
    for k in 1..=deep {
        let clauses = match k % 3 {
            0 => {
                g = scoped(k, ScopedKind::Mutual(vec![leaf(k), g, leaf(k + 1)]));
                continue;
            }
            1 => vec![clause(k, vec![g, leaf(k)]), clause(k + 1, Vec::new())],
            _ => vec![
                clause(k, Vec::new()),
                clause(k + 1, vec![leaf(k)]),
                clause(k + 2, vec![leaf(k + 1), g]),
            ],
        };
        let (name, ty) = (TokIx(k as u32), TmRef(k as u32));
        g = scoped(k, ScopedKind::Function { name, ty, clauses });
    }
    g
}

/// A group is copied by a loop too: a copy is equal to what it was made from.
#[test]
fn a_copy_of_groups_in_one_another_is_equal_to_them() {
    for deep in [0, 1, 2, 3, 4, 5, 6, 40] {
        let made = groups(deep);
        assert_eq!(made.clone(), made, "{deep}");
    }
}

/// A copy of groups 20,000 deep is made on a 256 KiB thread. (The derived `Clone` overflows this
/// thread, which aborts the test run.)
#[test]
fn groups_in_one_another_are_copied_on_a_small_stack() {
    let on_a_small_stack = std::thread::Builder::new().stack_size(256 << 10);
    let copied = on_a_small_stack.spawn(|| drop(groups(20_000).clone()));
    copied.expect("a thread").join().expect("no panic");
}

/// Each of `all` is equal to its own copy and to the copy of no other.
fn each_differs<T: Clone + PartialEq + std::fmt::Debug>(all: &[T]) {
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate() {
            assert_eq!(*a == b.clone(), i == j, "{a:?} and {b:?}");
        }
    }
}

/// The four are compared by loops: two that differ in a variant, a field or a length are not equal.
#[test]
fn what_nests_differs_from_what_differs_from_it_in_one_place() {
    use ast::{ArgPat, Cof, Dim, Level, Pat, PatHead, TuplePat};
    let (tok, at) = (TokIx, Span::new(0, 5));
    let num = |n| Box::new(Level::Num(n));
    each_differs(&[
        Level::Num(0),
        Level::Num(1),
        Level::Param(0),
        Level::Param(1),
        Level::Plus(num(0), 1),
        Level::Plus(num(0), 2),
        Level::Plus(num(1), 1),
        Level::Max(num(0), num(0)),
        Level::Max(num(0), num(1)),
        Level::Max(num(1), num(0)),
    ]);
    let var = |k| Box::new(Cof::Var(ast::BinderId::at(Span::new(k, k + 1))));
    each_differs(&[
        Cof::Eq(Dim::Zero, Dim::Zero),
        Cof::Eq(Dim::Zero, Dim::One),
        Cof::Eq(Dim::One, Dim::Zero),
        *var(0),
        *var(1),
        Cof::And(var(0), var(0)),
        Cof::And(var(0), var(1)),
        Cof::And(var(1), var(0)),
        Cof::Or(var(0), var(0)),
        Cof::Or(var(0), var(1)),
        Cof::Or(var(1), var(0)),
        Cof::Forall(tok(0), var(0)),
        Cof::Forall(tok(0), var(1)),
        Cof::Forall(tok(1), var(0)),
    ]);
    let name = |k| TuplePat::Name(tok(k));
    each_differs(&[
        name(0),
        name(1),
        TuplePat::Anon(tok(0)),
        TuplePat::Anon(tok(1)),
        TuplePat::Tuple(vec![]),
        TuplePat::Tuple(vec![name(0)]),
        TuplePat::Tuple(vec![name(1)]),
        TuplePat::Tuple(vec![name(0), name(0)]),
        TuplePat::Tuple(vec![TuplePat::Tuple(vec![])]),
    ]);
    let x = |k| Pat::Var(tok(k));
    let con = |con, span, pats| Pat::Con { con, span, pats };
    let c0 = |pats| con(PatHead::Sibling(tok(0)), at, pats);
    each_differs(&[
        x(0),
        x(1),
        Pat::Anon(tok(0)),
        Pat::Anon(tok(1)),
        Pat::Hyp(tok(0), tok(0)),
        Pat::Hyp(tok(0), tok(1)),
        Pat::Hyp(tok(1), tok(0)),
        Pat::Tuple(vec![]),
        Pat::Tuple(vec![x(0)]),
        Pat::Tuple(vec![x(1)]),
        Pat::Tuple(vec![x(0), x(0)]),
        c0(vec![]),
        con(PatHead::Sibling(tok(1)), at, vec![]),
        con(PatHead::Con(vec![]), at, vec![]),
        con(PatHead::Sibling(tok(0)), Span::new(0, 4), vec![]),
        c0(vec![ArgPat::Explicit(x(0))]),
        c0(vec![ArgPat::Explicit(x(1))]),
        c0(vec![ArgPat::Named(braces(tok(0)), x(0))]),
        c0(vec![ArgPat::Named(braces(tok(0)), x(1))]),
        c0(vec![ArgPat::Named(braces(tok(1)), x(0))]),
        c0(vec![ArgPat::Named(
            ast::ArgLabel {
                tok: tok(0),
                instance: true,
            },
            x(0),
        )]),
        c0(vec![ArgPat::Explicit(x(0)), ArgPat::Explicit(x(0))]),
    ]);
}

fn data(name: TokIx) -> DataDecl {
    DataDecl {
        name,
        params: Vec::new(),
        ty: TmRef(0),
        cons: Vec::new(),
    }
}

fn record(name: TokIx) -> RecordDecl {
    RecordDecl {
        name,
        params: Vec::new(),
        ty: TmRef(0),
        fields: Vec::new(),
        field_fixities: Vec::new(),
        field_public: Vec::new(),
        field_opened: Vec::new(),
        field_binders: Vec::new(),
    }
}

/// So are a group, its kind and a clause.
#[test]
fn a_group_differs_from_what_differs_from_it_in_one_place() {
    let (tok, at) = (TokIx, Span::new(0, 5));
    let ruleset = |name, list| ScopedKind::Ruleset { name, list };
    let group = |k| scoped(ruleset(tok(k), TmRef(0)));
    let clause = |span, lhs, body, where_| Clause {
        span,
        lhs,
        body,
        where_,
    };
    let alias = |where_| clause(at, ClauseLhs::Alias, TmRef(0), where_);
    let function = |name, ty, clauses| ScopedKind::Function { name, ty, clauses };
    let named = |(field, name)| crate::scope::OpenedName {
        under: [].into(),
        field: tok(field),
        name: tok(name),
        ahead: None,
    };
    let opening = |record, openee, names: &[(u32, u32)], defines| ScopedKind::Open {
        record: Some(ast::GlobalId(record)),
        openee: TmRef(openee),
        names: names.iter().copied().map(named).collect(),
        defines,
    };
    let open = |record, openee, name| opening(record, openee, &[(name, name)], None);
    each_differs(&[
        function(tok(0), TmRef(0), vec![]),
        function(tok(1), TmRef(0), vec![]),
        function(tok(0), TmRef(1), vec![]),
        function(tok(0), TmRef(0), vec![alias(vec![])]),
        function(tok(0), TmRef(0), vec![alias(vec![group(0)])]),
        function(tok(0), TmRef(0), vec![alias(vec![]), alias(vec![])]),
        ScopedKind::Data(data(tok(0))),
        ScopedKind::Data(data(tok(1))),
        ScopedKind::Record(record(tok(0))),
        ScopedKind::Record(record(tok(1))),
        ScopedKind::Mutual(vec![]),
        ScopedKind::Mutual(vec![group(0)]),
        ScopedKind::Mutual(vec![group(1)]),
        ScopedKind::Mutual(vec![group(0), group(0)]),
        open(0, 0, 0),
        open(1, 0, 0),
        open(0, 1, 0),
        open(0, 0, 1),
        opening(0, 0, &[(1, 0)], None),
        opening(0, 0, &[(0, 0), (1, 1)], None),
        opening(0, 0, &[(0, 0)], Some(tok(0))),
        opening(0, 0, &[(0, 0)], Some(tok(1))),
        ruleset(tok(0), TmRef(0)),
        ruleset(tok(1), TmRef(0)),
        ruleset(tok(0), TmRef(1)),
    ]);
    let patterns = ClauseLhs::Patterns {
        pats: Vec::new(),
        head_parts: Vec::new(),
    };
    each_differs(&[
        alias(vec![]),
        clause(Span::new(0, 4), ClauseLhs::Alias, TmRef(0), vec![]),
        clause(at, patterns, TmRef(0), vec![]),
        clause(at, ClauseLhs::Alias, TmRef(1), vec![]),
        alias(vec![group(0)]),
        alias(vec![group(1)]),
        alias(vec![group(0), group(0)]),
    ]);
    let mut ast = Ast::default();
    ast.push(at, Tm::I);
    let (assoc, level) = (crate::cst::Assoc::Non, 0);
    each_differs(&[
        group(0),
        group(1),
        Scoped { ast, ..group(0) },
        Scoped {
            private: true,
            ..group(0)
        },
        Scoped {
            sealing: crate::scope::Sealing {
                opaque: true,
                unfoldable: false,
                unfolding: Vec::new(),
                axiom: false,
                pattern: false,
                instance: false,
                bundle: false,
                no_help: false,
            },
            ..group(0)
        },
        Scoped {
            levels: vec![tok(0)],
            ..group(0)
        },
        Scoped {
            modules: vec![(ModuleId(0), Vec::new(), 0)],
            ..group(0)
        },
        Scoped {
            fixities: vec![(tok(0), ast::Fixity { assoc, level })],
            ..group(0)
        },
    ]);
}

/// The loops print what the derived `Debug` prints for `{:?}`, and `{:#?}` prints the same one line.
#[test]
fn what_nests_is_printed_as_the_derived_debug_prints_it() {
    use ast::{ArgPat, Cof, Dim, Level, Pat, PatHead, TuplePat};
    let (tok, at) = (TokIx, Span::new(0, 5));
    let l = Level::Max(
        Box::new(Level::Plus(Box::new(Level::Param(1)), 9)),
        Box::new(Level::Num(7)),
    );
    assert_eq!(format!("{l:?}"), "Max(Plus(Param(1), 9), Num(7))");
    let x = ast::BinderId::at(at);
    let c = Cof::And(
        Box::new(Cof::Or(
            Box::new(Cof::Eq(Dim::Zero, Dim::One)),
            Box::new(Cof::Var(x)),
        )),
        Box::new(Cof::Forall(
            tok(1),
            Box::new(Cof::Eq(Dim::One, Dim::Var(x))),
        )),
    );
    assert_eq!(
        format!("{c:?}"),
        format!("And(Or(Eq(Zero, One), Var({x:?})), Forall(TokIx(1), Eq(One, Var({x:?}))))")
    );
    let t = TuplePat::Tuple(vec![
        TuplePat::Name(tok(0)),
        TuplePat::Tuple(Vec::new()),
        TuplePat::Anon(tok(1)),
    ]);
    assert_eq!(
        format!("{t:?}"),
        "Tuple([Name(TokIx(0)), Tuple([]), Anon(TokIx(1))])"
    );
    let p = Pat::Con {
        con: PatHead::Sibling(tok(4)),
        span: at,
        pats: vec![
            ArgPat::Named(
                braces(tok(5)),
                Pat::Tuple(vec![Pat::Var(tok(2)), Pat::Anon(tok(3))]),
            ),
            ArgPat::Explicit(Pat::Hyp(tok(0), tok(1))),
        ],
    };
    assert_eq!(
        format!("{p:?}"),
        format!(
            "Con {{ con: Sibling(TokIx(4)), span: {at:?}, pats: [Named(ArgLabel {{ tok: TokIx(5), instance: false }}, Tuple([Var(TokIx(2)), \
             Anon(TokIx(3))])), Explicit(Hyp(TokIx(0), TokIx(1)))] }}"
        )
    );
    assert_eq!(format!("{p:#?}"), format!("{p:?}"));

    let group = |kind: &str| {
        let (ast, sealing) = (Ast::default(), crate::scope::Sealing::default());
        format!(
            "Scoped {{ ast: {ast:?}, kind: {kind}, private: false, sealing: {sealing:?}, levels: [], \
             modules: [], fixities: [], opened: [] }}"
        )
    };
    let inner = scoped(ScopedKind::Ruleset {
        name: tok(1),
        list: TmRef(2),
    });
    let inner_text = group("Ruleset { name: TokIx(1), list: TmRef(2) }");
    assert_eq!(format!("{inner:?}"), inner_text);
    let clause = Clause {
        span: at,
        lhs: ClauseLhs::Alias,
        body: TmRef(3),
        where_: vec![inner.clone(), inner],
    };
    let clause_text = format!(
        "Clause {{ span: {at:?}, lhs: Alias, body: TmRef(3), where_: [{inner_text}, {inner_text}] }}"
    );
    assert_eq!(format!("{clause:?}"), clause_text);
    let function = ScopedKind::Function {
        name: tok(0),
        ty: TmRef(1),
        clauses: vec![clause],
    };
    let function_text =
        format!("Function {{ name: TokIx(0), ty: TmRef(1), clauses: [{clause_text}] }}");
    assert_eq!(format!("{function:?}"), function_text);
    let block = ScopedKind::Mutual(vec![scoped(function)]);
    assert_eq!(
        format!("{block:?}"),
        format!("Mutual([{}])", group(&function_text))
    );
    assert_eq!(format!("{block:#?}"), format!("{block:?}"));
    let (d, r) = (data(tok(0)), record(tok(0)));
    assert_eq!(
        format!("{:?}", ScopedKind::Data(d.clone())),
        format!("Data({d:?})")
    );
    assert_eq!(
        format!("{:?}", ScopedKind::Record(r.clone())),
        format!("Record({r:?})")
    );
    let open = ScopedKind::Open {
        record: Some(ast::GlobalId(1)),
        openee: TmRef(2),
        names: vec![crate::scope::OpenedName {
            under: [].into(),
            field: tok(3),
            name: tok(4),
            ahead: None,
        }],
        defines: None,
    };
    assert_eq!(
        format!("{open:?}"),
        "Open { record: Some(GlobalId(1)), openee: TmRef(2), names: [OpenedName { under: [], field: TokIx(3), name: TokIx(4), ahead: None }], defines: None }"
    );
}

/// The four, 200,000 deep, and `where` blocks 20,000 deep in one another are compared and printed on a 256 KiB
/// thread. (The derived `==` and `Debug` of any of the five overflow this thread, which aborts the test run.)
#[test]
fn what_nests_deep_is_compared_and_printed_on_a_small_stack() {
    const DEEP: usize = 200_000;
    let on_a_small_stack = std::thread::Builder::new().stack_size(256 << 10);
    let held = on_a_small_stack.spawn(|| {
        let made = trees(DEEP);
        assert!(made == trees(DEEP));
        let bottom = (
            ast::Pat::Hyp(TokIx(0), TokIx(2)),
            ast::TuplePat::Name(TokIx(1)),
            ast::Level::Param(2),
            ast::Cof::Var(ast::BinderId::at(Span::new(1, 5))),
        );
        let other = trees_over(bottom, DEEP);
        assert!(made.0 != other.0 && made.1 != other.1 && made.2 != other.2 && made.3 != other.3);
        let (p, t, l, c) = &made;
        for text in [
            format!("{p:?}"),
            format!("{t:?}"),
            format!("{l:?}"),
            format!("{c:?}"),
        ] {
            assert!(text.matches('(').count() > DEEP);
        }
        let blocks = wheres(DEEP / 10, TmRef(0));
        assert!(blocks == wheres(DEEP / 10, TmRef(0)));
        assert!(blocks != wheres(DEEP / 10, TmRef(1)));
        assert_eq!(format!("{blocks:?}").matches("Mutual(").count(), DEEP / 10);
    });
    held.expect("a thread").join().expect("no panic");
}

/// A level and a cofibration of the parser's, `deep` levels deep, every variant that nests among them.
fn parsers_trees(deep: usize) -> (crate::cst::Level, crate::cst::Cof) {
    use crate::cst::{Cof, Level};
    let t = TokIx(0);
    let (mut l, mut c) = (Level::Num(t), Cof::Var(t));
    for k in 0..deep {
        let (inner, formula) = (Box::new(l), Box::new(c));
        l = match k % 4 {
            0 => Level::Plus(inner, t, t),
            1 => Level::Max(inner, t, Box::new(Level::Var(t))),
            2 => Level::Max(Box::new(Level::Var(t)), t, inner),
            _ => Level::Paren {
                open: t,
                inner,
                close: t,
            },
        };
        c = match k % 4 {
            0 => Cof::Joined(formula, t, Box::new(Cof::Var(t))),
            1 => Cof::Joined(Box::new(Cof::Var(t)), t, formula),
            2 => Cof::Forall {
                kw: t,
                name: t,
                dot: t,
                body: formula,
            },
            _ => Cof::Paren {
                open: t,
                inner: formula,
                close: t,
            },
        };
    }
    (l, c)
}

/// The parser's own trees of levels and cofibrations are freed by loops too.
#[test]
fn the_parsers_trees_are_freed_on_a_small_stack() {
    let on_a_small_stack = std::thread::Builder::new().stack_size(256 << 10);
    let freed = on_a_small_stack.spawn(|| drop(parsers_trees(200_000)));
    freed.expect("a thread").join().expect("no panic");
}

/// They are copied and printed by loops. (The derived `Clone` and `Debug` of either overflow this thread, which
/// aborts the test run.)
#[test]
fn the_parsers_trees_are_copied_and_printed_on_a_small_stack() {
    let on_a_small_stack = std::thread::Builder::new().stack_size(256 << 10);
    let held = on_a_small_stack.spawn(|| {
        let (l, c) = parsers_trees(200_000);
        assert!(format!("{:?}", l.clone()) == format!("{l:?}"));
        assert!(format!("{:?}", c.clone()) == format!("{c:?}"));
    });
    held.expect("a thread").join().expect("no panic");
}

/// The loops print what the derived `Debug` prints, and a copy has every token in its place.
#[test]
fn the_parsers_trees_are_printed_as_the_derived_debug_prints_them() {
    use crate::cst::{Cof, Dim, Level};
    let t = TokIx;
    let l = Level::Max(
        Box::new(Level::Plus(Box::new(Level::Var(t(0))), t(1), t(2))),
        t(3),
        Box::new(Level::Paren {
            open: t(4),
            inner: Box::new(Level::Num(t(5))),
            close: t(6),
        }),
    );
    let text = "Max(Plus(Var(TokIx(0)), TokIx(1), TokIx(2)), TokIx(3), \
                Paren { open: TokIx(4), inner: Num(TokIx(5)), close: TokIx(6) })";
    assert_eq!(format!("{l:?}"), text);
    assert_eq!(format!("{:?}", l.clone()), text);
    let c = Cof::Joined(
        Box::new(Cof::Joined(
            Box::new(Cof::Eq(Dim::End(t(0)), t(1), Dim::Var(t(2)))),
            t(3),
            Box::new(Cof::Var(t(4))),
        )),
        t(5),
        Box::new(Cof::Forall {
            kw: t(6),
            name: t(7),
            dot: t(8),
            body: Box::new(Cof::Paren {
                open: t(9),
                inner: Box::new(Cof::Var(t(10))),
                close: t(11),
            }),
        }),
    );
    let text = "Joined(Joined(Eq(End(TokIx(0)), TokIx(1), Var(TokIx(2))), TokIx(3), Var(TokIx(4))), TokIx(5), \
                Forall { kw: TokIx(6), name: TokIx(7), dot: TokIx(8), \
                body: Paren { open: TokIx(9), inner: Var(TokIx(10)), close: TokIx(11) } })";
    assert_eq!(format!("{c:?}"), text);
    assert_eq!(format!("{:?}", c.clone()), text);
}

/// A `mutual` block is no member of a `mutual` block: refused where it is made, since nothing counts
/// how deep blocks nest in one another.
#[test]
fn a_mutual_block_in_a_mutual_block_is_refused_where_it_is_made() {
    let (_, mut names) = tiny();
    let z = names.name(&nm("z"), Span::new(4, 5)).expect("a name");
    let at = Span::new(0, 5);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut g = b.group(&[], &[]);
    let body = g.interval(at);
    g.clause(Lhs::Alias, body, Vec::new(), at);
    let ty = g.interval(at);
    let member = g.function(z, ty).expect("no misuse");
    let block = build::mutual(&[], vec![member], false).expect("a block of one function");
    let m = build::mutual(&[], vec![block], false).expect_err("a block in a block");
    assert!(matches!(m.kind, MisuseKind::WrongShape(_)), "{m}");
    assert!(m.to_string().contains("blocks do not nest"), "{m}");
}

#[test]
fn that_nothing_is_derived_is_said_of_a_block() {
    let (_, mut names) = tiny();
    let z = names.name(&nm("z"), Span::new(4, 5)).expect("a name");
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut data = || {
        let mut g = b.group(&[], &[]);
        let ty = g.universe(build::Level::num(0), Span::new(0, 5));
        g.data(z, Vec::new(), ty).expect("no misuse")
    };
    let block = build::mutual(&[], vec![data()], false).expect("a block");
    assert!(block.derives_nothing().scoped().ast.derives_nothing());
    let m = build::mutual(&[], vec![data().derives_nothing()], false).expect_err("of a member");
    assert!(m.to_string().contains("say it of the block"), "{m}");
}

/// `where` blocks nested in one another have a flat cap of their own under a limited stack budget
/// (refused past it and not at it), and none under an unlimited one, which bounds nothing (antt's
/// own front end, which probes the stack as it goes, has no such cap); and a nest made under an
/// unlimited builder is refused by a limited builder's group that is given it, also while that group is
/// lent to antt's scope checker.
#[test]
fn where_blocks_nest_to_a_cap_under_a_limited_budget_only() {
    let (_, mut names) = tiny();
    let z = names.name(&nm("z"), Span::new(4, 5)).expect("a name");
    let at = Span::new(0, 5);
    let nest = move |b: &mut Builder<'static>, levels: u32| -> Result<(), Misuse> {
        let mut inner: Vec<build::WhereFunction<'static>> = Vec::new();
        for _ in 0..levels {
            let mut w = b.group(&[], &[]);
            let body = w.interval(at);
            w.clause(Lhs::Alias, body, std::mem::take(&mut inner), at);
            let ty = w.interval(at);
            inner.push(w.where_function(z, ty)?);
        }
        Ok(())
    };
    let mut unlimited = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    nest(&mut unlimited, build::WHERE_DEPTH_LIMIT + 1).expect("an unlimited budget bounds nothing");
    antt_terms::with_large_stack(move |stack| {
        // a nest made under an unlimited builder, given to a limited builder's group. (They are one
        // entry's, as two builders of a recording session can be.)
        let entry = build::Identity::new();
        let mut b = Builder::nth(stack, 0, entry.clone());
        let mut deep = Builder::nth(antt_terms::StackBudget::UNLIMITED, 1, entry);
        for lent in [false, true] {
            let mut inner: Vec<build::WhereFunction<'static>> = Vec::new();
            for _ in 0..build::WHERE_DEPTH_LIMIT + 1 {
                let mut w = deep.group(&[], &[]);
                let body = w.interval(at);
                w.clause(Lhs::Alias, body, std::mem::take(&mut inner), at);
                let ty = w.interval(at);
                inner.push(w.where_function(z, ty).expect("unlimited"));
            }
            let mut g = b.group(&[], &[]);
            if lent {
                g = g.lent();
            }
            let body = g.interval(at);
            g.clause(Lhs::Alias, body, inner, at);
            let ty = g.interval(at);
            let m = g.function(z, ty).expect_err("a foreign nest past the cap");
            assert!(
                matches!(
                    m.kind,
                    MisuseKind::TooDeep {
                        of: build::Nested::WhereBlocks,
                        ..
                    }
                ),
                "{m}"
            );
        }
        nest(&mut b, build::WHERE_DEPTH_LIMIT).expect("at the cap");
        let m = nest(&mut b, build::WHERE_DEPTH_LIMIT + 1).expect_err("past the cap");
        assert_eq!(
            m.kind,
            MisuseKind::TooDeep {
                limit: build::WHERE_DEPTH_LIMIT,
                of: build::Nested::WhereBlocks
            },
            "{m}"
        );
    });
}

/// The builder used as a front end uses it, bottom-up: the polymorphic identity's signature is
/// made from its codomain outward and its clause's body before its patterns, the group is
/// closed, submitted to the session's entry and admitted; a use made before its binder exists
/// anywhere is fine, and a use of a variable that nothing binds is what the session refuses.
#[test]
fn a_function_built_bottom_up_is_admitted() {
    use crate::session::entry::Entry;
    use crate::session::{CheckOptions, NoModules, Status};
    let src = "abbrev id : (A : Type 0) → A → A\nid A x = x\n";
    let nth = |pat: &str, n: usize| -> Span {
        let (at, _) = src.match_indices(pat).nth(n).expect("the text has it");
        Span::new(at, at + pat.len())
    };
    let whole = Span::new(0, src.len());
    for unbound in [false, true] {
        let mut names = NameTable::unbranded(src);
        let mut entry = Entry::open(
            "M",
            &[],
            &mut NoModules,
            CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
        )
        .expect("opens");
        let mut g = entry.builder().group(&[], &[]);
        let id = names.name(&nm("id"), nth("id", 0)).expect("a name");
        // the signature, from the inside out
        let a = Var::named(&mut names, &nm("A"), nth("A", 0)).expect("a name");
        let cod = g.local(a, nth("A", 2));
        let dom = g.local(a, nth("A", 1));
        let arrow = g.pi(
            vec![Bind::Domain {
                kind: ast::BinderKind::Explicit,
                ty: dom,
                marker: nth("→", 1),
            }],
            cod,
            Span::new(nth("A", 1).start as usize, nth("A", 2).end as usize),
        );
        let zero = build::Level::num(0);
        let type0 = g.universe(zero, nth("Type 0", 0));
        let ty = g.pi(
            vec![Bind::Named {
                name: a,
                kind: ast::BinderKind::Explicit,
                ty: type0,
            }],
            arrow,
            Span::new(nth("(A", 0).start as usize, nth("A", 2).end as usize),
        );
        // the clause: its body first, then the patterns that bind what it uses
        let a2 = Var::named(&mut names, &nm("A"), nth("A", 3)).expect("a name");
        let x = Var::named(&mut names, &nm("x"), nth("x", 0)).expect("a name");
        // (the unbound twin uses the SIGNATURE's A in the body, which the clause does not bind)
        let body = if unbound {
            g.local(a, nth("x", 1))
        } else {
            g.local(x, nth("x", 1))
        };
        let pats = vec![
            ArgPat::explicit(Pat::var(a2)),
            ArgPat::explicit(Pat::var(x)),
        ];
        g.clause(
            Lhs::Patterns {
                pats,
                head_parts: vec![nth("id", 1)],
            },
            body,
            Vec::new(),
            Span::new(nth("id", 1).start as usize, src.len() - 1),
        );
        let built = g.function(id, ty).expect("no misuse");
        let out = entry.submit(&names, &built);
        let fin = entry.finish(&names);
        let d = &fin.report.decls[0];
        if unbound {
            assert!(
                out.refused.is_some(),
                "the session refuses the group as malformed"
            );
            assert_eq!(d.status, Status::Rejected);
            assert!(
                d.errors[0]
                    .message
                    .finding()
                    .contains("is not among the binders around that use"),
                "{:?}",
                d.errors
            );
        } else {
            assert!(out.refused.is_none(), "{:?}", out.refused);
            assert_eq!(
                (d.name.as_str(), d.status),
                ("id", Status::Admitted),
                "{:?}",
                d.errors
            );
        }
        let _ = whole;
    }
}

/// `Entry::submit` checks a group by recursion on its caller's stack. Called with little of the
/// budget left, it refuses a deep group whole, as a resource limit and not as the front end's bug.
/// Called near the top of the same stack, it takes the same group. With the budget spent it refuses in the
/// same words even a group whose name another table made: it indexes no token that it has not checked.
#[test]
fn a_group_submitted_with_little_stack_left_is_refused_for_its_depth() {
    use crate::session::entry::{Entry, Submitted};
    use crate::session::{CheckOptions, NoModules};
    use antt_terms::StackBudget;
    const STACK: usize = 64 << 20;
    /// Runs `f` `up` + 1 frames, of 1 KiB or more each, above the frame of this recursion at which the
    /// budget is exhausted. Returns how many frames are below its own.
    fn with_little_left(budget: StackBudget, up: usize, f: &mut dyn FnMut()) -> usize {
        let pad = std::hint::black_box([0u8; 1024]);
        if budget.exhausted() {
            return 0;
        }
        let below = with_little_left(budget, up, f);
        if below == up {
            f();
        }
        std::hint::black_box(&pad);
        below + 1
    }
    let on_this_stack = std::thread::Builder::new().stack_size(STACK);
    let run = on_this_stack.spawn(|| {
        let budget = StackBudget::at_thread_entry(STACK);
        // `f : Type 1`, `f = Type 0 → Type 0 → …`, 10,000 arrows deep
        let src = "abbrev f : Type 1\nf = Type 0 → Type 0\n";
        let nth = |pat: &str, n: usize| -> Span {
            let (at, _) = src.match_indices(pat).nth(n).expect("the text has it");
            Span::new(at, at + pat.len())
        };
        let mut names = NameTable::unbranded(src);
        let mut b = Builder::alone(budget);
        let mut g = b.group(&[], &[]);
        // (three names first, so that `f`'s number is past the end of an empty table)
        for _ in 0..3 {
            names.name(&nm("f"), nth("f", 0)).expect("a name");
        }
        let f = names.name(&nm("f"), nth("f", 0)).expect("a name");
        let ty = g.universe(build::Level::num(1), nth("Type 1", 0));
        let mut body = g.universe(build::Level::num(0), nth("Type 0", 1));
        for _ in 0..10_000 {
            let dom = g.universe(build::Level::num(0), nth("Type 0", 0));
            let bind = Bind::Domain {
                kind: ast::BinderKind::Explicit,
                ty: dom,
                marker: nth("→", 0),
            };
            body = g.pi(vec![bind], body, nth("Type 0 → Type 0", 0));
        }
        let lhs = Lhs::Patterns {
            pats: Vec::new(),
            head_parts: vec![nth("f", 1)],
        };
        g.clause(lhs, body, Vec::new(), nth("f = Type 0 → Type 0", 0));
        let built = g.function(f, ty).expect("no misuse");
        let open = || {
            let opts = CheckOptions::on(budget);
            Entry::open("M", &[], &mut NoModules, opts).expect("opens")
        };
        // (an entry takes what its own builder made: the one tree is made each entry's in turn)
        let for_entry = |e: &Entry<'static>| Built::from_scoper(built.scoped().clone(), e.identity());
        let mut entry = open();
        let near_the_top = entry.submit(&names, &for_entry(&entry));
        assert!(near_the_top.refused.is_none(), "{:?}", near_the_top.refused);
        // 65 frames up there is room for `submit` itself, not for 10,000 levels; one frame up, for nothing
        let foreign = NameTable::unbranded("");
        for (up, names) in [(64, &names), (0, &foreign)] {
            let (mut entry, mut out): (_, Option<Submitted<'static>>) = (open(), None);
            let built = for_entry(&entry);
            with_little_left(budget, up, &mut || out = Some(entry.submit(names, &built)));
            let refused = out.expect("it ran").refused.expect("refused");
            assert!(
                matches!(refused.kind, crate::scope::ScopeErrorKind::ResourceLimit),
                "{refused:?}"
            );
            assert!(
                refused.message.finding().starts_with(
                    "deep nesting: checking this declaration's structure needs more stack than is left"
                ),
                "{refused:?}"
            );
        }
    });
    run.expect("a thread").join().expect("no panic");
}

/// A front end may number a clause's binders as it likes. `pr _ (suc n) = n` is built with the variable `n`,
/// which stands later in the patterns, made BEFORE the clause's blank, so the blank has the greater token.
/// The function's clauses need a split, so they go through the clause compiler, whose check that every
/// binder denotes something once must take the binders in the patterns' order and not in token order. (One
/// clause whose patterns are all variables is elaborated without the clause compiler and would show nothing.)
#[test]
fn a_clauses_binders_may_be_numbered_in_any_order() {
    let (_, pr) = pr_is_built("n", Made::Named);
    assert_eq!(
        pr.status,
        crate::session::Status::Admitted,
        "{:?}",
        pr.errors
    );
}

/// How [`pr_is_built`] makes the second clause's variable.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Made {
    /// [`Var::named`]
    Named,
    /// [`Var::given`]: it stands in no text, and text may cite it by its spelling
    Given,
    /// [`Var::generated`]: no text names it, and what it shows is a hint
    Generated,
}

/// A front end's clause binds what it says that it binds: no scope checker reads its names. Where it calls a variable as a constructor of the type
/// that the variable is matched at, `pr _ (suc zero) = zero`, the clause is admitted, and the warning stands at the variable.
/// So for a name that it gives. Not for a binder that it generates: no text names that, and nobody chose its hint as a name.
#[test]
fn a_built_clauses_variable_that_is_spelled_like_a_constructor_draws_the_warning() {
    for made in [Made::Named, Made::Given] {
        let (src, pr) = pr_is_built("zero", made);
        assert_eq!(
            pr.status,
            crate::session::Status::Admitted,
            "{made:?}: {:?}",
            pr.errors
        );
        let [(at, said)] = &pr.notes[..] else {
            panic!("{made:?}: {:?}", pr.notes)
        };
        assert!(
            crate::report::is_a_warning(said) && said.contains("`zero` matches every `N` here"),
            "{made:?}: {said}"
        );
        let within = src.find("(suc zero)").expect("the text has it") + "(suc ".len();
        assert_eq!(*at, Span::new(within, within + "zero".len()), "{made:?}");
    }
    let (_, pr) = pr_is_built("zero", Made::Generated);
    assert_eq!(
        pr.status,
        crate::session::Status::Admitted,
        "{:?}",
        pr.errors
    );
    assert!(pr.notes.is_empty(), "{:?}", pr.notes);
}

/// `data N`, and `pr : N → N → N` by the clauses `pr _ zero = zero` and `pr _ (suc v) = v`, handed over through the builder, with `v` the name of
/// the second clause's variable, or its hint. Returns the text that the places are of, and the report of `pr`.
fn pr_is_built(v: &str, made: Made) -> (String, crate::session::DeclReport) {
    use crate::session::entry::Entry;
    use crate::session::{CheckOptions, NoModules};
    let text = format!(
        "data N : Type 0 where\n  zero : N\n  suc : N → N\nabbrev pr : N → N → N\npr _ zero = zero\npr _ (suc {v}) = {v}\n"
    );
    let src = text.as_str();
    let nth = |pat: &str, n: usize| -> Span {
        let (at, _) = src.match_indices(pat).nth(n).expect("the text has it");
        Span::new(at, at + pat.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let mut b = entry.builder();
    // data N : Type 0 where zero : N; suc : N → N
    let mut g = b.group(&[], &[]);
    let nn = names.name(&nm("N"), nth("N", 0)).expect("a name");
    let zero_n = names.name(&nm("zero"), nth("zero", 0)).expect("a name");
    let suc_n = names.name(&nm("suc"), nth("suc", 0)).expect("a name");
    let t0 = g.sibling(nn, nth("N", 1));
    g.constructor_decl(&[zero_n], t0);
    let dom = g.sibling(nn, nth("N", 2));
    let cod = g.sibling(nn, nth("N", 3));
    let arrow = g.pi(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: dom,
            marker: nth("→", 0),
        }],
        cod,
        Span::new(nth("N", 2).start as usize, nth("N", 3).end as usize),
    );
    g.constructor_decl(&[suc_n], arrow);
    let type0 = g.universe(build::Level::num(0), nth("Type 0", 0));
    let data = g.data(nn, Vec::new(), type0).expect("no misuse");
    let out = entry.submit(&names, &data);
    assert!(out.refused.is_none(), "{:?}", out.refused);
    let id_of = |n: crate::names::NameRef<'static>| {
        (out.minted.iter())
            .find(|(m, _)| *m == n)
            .map(|(_, id)| *id)
            .expect("declared")
    };
    let (n_id, zero_id, suc_id) = (id_of(nn), id_of(zero_n), id_of(suc_n));
    // pr : N → N → N
    let mut g = b.group(&[], &[]);
    let pr = names.name(&nm("pr"), nth("pr", 0)).expect("a name");
    let r = g.global(n_id, nth("N", 6));
    let d2 = g.global(n_id, nth("N", 5));
    let a2 = g.pi(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: d2,
            marker: nth("→", 2),
        }],
        r,
        Span::new(nth("N", 5).start as usize, nth("N", 6).end as usize),
    );
    let d1 = g.global(n_id, nth("N", 4));
    let ty = g.pi(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: d1,
            marker: nth("→", 1),
        }],
        a2,
        Span::new(nth("N", 4).start as usize, nth("N", 6).end as usize),
    );
    // pr _ zero = zero
    let blank1 = build::Blank::at(&mut names, nth("_", 0)).expect("a blank");
    let zero_pat = g.pat_con(PatHead::Con(vec![zero_id]), Vec::new(), nth("zero", 1));
    let body1 = g.constructor_ref(vec![zero_id], nth("zero", 2));
    g.clause(
        Lhs::Patterns {
            pats: vec![
                ArgPat::explicit(Pat::anon(blank1)),
                ArgPat::explicit(zero_pat),
            ],
            head_parts: vec![nth("pr", 1)],
        },
        body1,
        Vec::new(),
        Span::new(nth("pr", 1).start as usize, nth("zero", 2).end as usize),
    );
    // pr _ (suc n) = n: the VARIABLE first, the blank after it
    let n_at = nth(&format!("{v})"), 0);
    let n_at = Span::new(n_at.start as usize, n_at.start as usize + v.len());
    let n = match made {
        Made::Named => Var::named(&mut names, &nm(v), n_at),
        Made::Given => Var::given(&mut names, &nm(v), "this test", n_at),
        Made::Generated => Var::generated(&mut names, &nm(v), "this test", n_at),
    }
    .expect("a name");
    let blank2 = build::Blank::at(&mut names, nth("_", 1)).expect("a blank");
    let suc_pat = g.pat_con(
        PatHead::Con(vec![suc_id]),
        vec![ArgPat::explicit(Pat::var(n))],
        nth(&format!("(suc {v})"), 0),
    );
    let body2 = g.local(n, Span::new(src.len() - 1 - v.len(), src.len() - 1));
    g.clause(
        Lhs::Patterns {
            pats: vec![
                ArgPat::explicit(Pat::anon(blank2)),
                ArgPat::explicit(suc_pat),
            ],
            head_parts: vec![nth("pr", 2)],
        },
        body2,
        Vec::new(),
        Span::new(nth("pr", 2).start as usize, src.len() - 1),
    );
    let built = g.function(pr, ty).expect("no misuse");
    let out = entry.submit(&names, &built);
    let fin = entry.finish(&names);
    assert!(out.refused.is_none(), "{:?}", out.refused);
    let d = (fin.report.decls.iter())
        .find(|d| d.name == "pr")
        .expect("pr is reported")
        .clone();
    (text, d)
}

/// Names with a part that is a numeral or a reserved word, handed over by a front end: a data type
/// so named, with such constructors and a named field, and a function by clauses, all admitted under
/// the names as spelled.
#[test]
fn names_with_parts_that_are_not_names_go_through_the_builder() {
    use crate::session::entry::Entry;
    use crate::session::{CheckOptions, NoModules, Status};
    let src = "data in_0_t : Type 0 where\n  n_0 : in_0_t\n  up_in_1 : (x_0 : in_0_t) → in_0_t\nabbrev pr_1 : in_0_t → in_0_t → in_0_t\npr_1 _ n_0 = n_0\npr_1 _ (up_in_1 x_2) = x_2\n";
    let word = |w: &str, n: usize| -> Span {
        let ok = |c: Option<char>| c.is_none_or(|c| matches!(c, ' ' | '\n' | '(' | ')'));
        let (at, _) = src
            .match_indices(w)
            .filter(|(i, _)| {
                ok(src[..*i].chars().next_back()) && ok(src[*i + w.len()..].chars().next())
            })
            .nth(n)
            .expect("the text has it");
        Span::new(at, at + w.len())
    };
    let raw = |w: &str| -> Span {
        let at = src.find(w).expect("the text has it");
        Span::new(at, at + w.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let mut b = entry.builder();
    let mut g = b.group(&[], &[]);
    let nn = names
        .name(&nm("in_0_t"), word("in_0_t", 0))
        .expect("a name");
    let zero_n = names.name(&nm("n_0"), word("n_0", 0)).expect("a name");
    let suc_n = names
        .name(&nm("up_in_1"), word("up_in_1", 0))
        .expect("a name");
    let t0 = g.sibling(nn, word("in_0_t", 1));
    g.constructor_decl(&[zero_n], t0);
    let dom = g.sibling(nn, word("in_0_t", 2));
    let cod = g.sibling(nn, word("in_0_t", 3));
    let field = Var::named(&mut names, &nm("x_0"), word("x_0", 0)).expect("a name");
    let arrow = g.pi(
        vec![Bind::Named {
            name: field,
            kind: ast::BinderKind::Explicit,
            ty: dom,
        }],
        cod,
        raw("(x_0 : in_0_t) → in_0_t"),
    );
    g.constructor_decl(&[suc_n], arrow);
    let type0 = g.universe(build::Level::num(0), raw("Type 0"));
    let data = g.data(nn, Vec::new(), type0).expect("no misuse");
    let out = entry.submit(&names, &data);
    assert!(out.refused.is_none(), "{:?}", out.refused);
    let id_of = |n: crate::names::NameRef<'static>| {
        (out.minted.iter())
            .find(|(m, _)| *m == n)
            .map(|(_, id)| *id)
            .expect("declared")
    };
    let (n_id, zero_id, suc_id) = (id_of(nn), id_of(zero_n), id_of(suc_n));
    let mut g = b.group(&[], &[]);
    let pr = names.name(&nm("pr_1"), word("pr_1", 0)).expect("a name");
    let r = g.global(n_id, word("in_0_t", 6));
    let d2 = g.global(n_id, word("in_0_t", 5));
    let a2 = g.pi(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: d2,
            marker: word("→", 2),
        }],
        r,
        Span::new(
            word("in_0_t", 5).start as usize,
            word("in_0_t", 6).end as usize,
        ),
    );
    let d1 = g.global(n_id, word("in_0_t", 4));
    let ty = g.pi(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: d1,
            marker: word("→", 1),
        }],
        a2,
        Span::new(
            word("in_0_t", 4).start as usize,
            word("in_0_t", 6).end as usize,
        ),
    );
    let blank1 = build::Blank::at(&mut names, word("_", 0)).expect("a blank");
    let zero_pat = g.pat_con(PatHead::Con(vec![zero_id]), Vec::new(), word("n_0", 1));
    let body1 = g.constructor_ref(vec![zero_id], word("n_0", 2));
    g.clause(
        Lhs::Patterns {
            pats: vec![
                ArgPat::explicit(Pat::anon(blank1)),
                ArgPat::explicit(zero_pat),
            ],
            head_parts: vec![word("pr_1", 1)],
        },
        body1,
        Vec::new(),
        Span::new(word("pr_1", 1).start as usize, word("n_0", 2).end as usize),
    );
    let blank2 = build::Blank::at(&mut names, word("_", 1)).expect("a blank");
    let x = Var::named(&mut names, &nm("x_2"), word("x_2", 0)).expect("a name");
    let suc_pat = g.pat_con(
        PatHead::Con(vec![suc_id]),
        vec![ArgPat::explicit(Pat::var(x))],
        raw("(up_in_1 x_2)"),
    );
    let body2 = g.local(x, word("x_2", 1));
    g.clause(
        Lhs::Patterns {
            pats: vec![
                ArgPat::explicit(Pat::anon(blank2)),
                ArgPat::explicit(suc_pat),
            ],
            head_parts: vec![word("pr_1", 2)],
        },
        body2,
        Vec::new(),
        Span::new(word("pr_1", 2).start as usize, src.len() - 1),
    );
    let built = g.function(pr, ty).expect("no misuse");
    let out = entry.submit(&names, &built);
    assert!(out.refused.is_none(), "{:?}", out.refused);
    let fin = entry.finish(&names);
    // (each is the atom of its characters)
    for want in ["in_0_t", "pr_1"] {
        let d = (fin.report.decls.iter())
            .find(|d| d.name == want)
            .unwrap_or_else(|| panic!("{want} is reported"));
        assert_eq!(d.status, Status::Admitted, "{want}: {:?}", d.errors);
    }
}

/// `+` and `⊔` are the signs of level expressions: a group with a level parameter so named is rejected,
/// as the text's mistake (`refused` stays `None`), in the words antt's own scope checker has for it.
#[test]
fn a_level_parameter_is_not_named_like_a_sign_of_level_expressions() {
    use crate::session::entry::Entry;
    use crate::session::{CheckOptions, NoModules, Status};
    for (sign, in_a_mutual_block) in [("+", false), ("⊔", false), ("+", true)] {
        let src = format!("def u<{sign}> = Type");
        let at = |w: &str| {
            let i = src.find(w).expect("the text has it");
            Span::new(i, i + w.len())
        };
        let mut names = NameTable::unbranded(&src);
        let mut entry = Entry::open(
            "M",
            &[],
            &mut NoModules,
            CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
        )
        .expect("opens");
        let mut b = entry.builder();
        let level = names
            .name(&nm(sign), at(sign))
            .expect("a name like any other");
        let u = names.name(&nm("u"), at("u")).expect("a name");
        let mut g = b.group(&[level], &[]);
        let ty = g.universe(build::Level::num(1), at("Type"));
        let body = g.universe(build::Level::num(0), at("Type"));
        g.clause(build::Lhs::Alias, body, Vec::new(), at("def"));
        let f = g.function(u, ty).expect("no misuse");
        // (a block's wrapper lists only the enclosing modules' level names: the members' are their own)
        let f = match in_a_mutual_block {
            true => build::mutual(&[], vec![f], false).expect("no misuse"),
            false => f,
        };
        let out = entry.submit(&names, &f);
        assert!(out.refused.is_none(), "{:?}", out.refused);
        assert_eq!(out.reports[0].status, Status::Rejected);
        assert!(
            out.reports[0].errors[0]
                .message
                .finding()
                .contains("cannot be the name of a level parameter, escaped or not"),
            "{}",
            out.reports[0].errors[0].message.finding()
        );
        // (and as data)
        let Some(crate::matter::Matter::Scope(found)) = out.reports[0].errors[0].message.matter()
        else {
            panic!("no matter: {:?}", out.reports[0].errors[0])
        };
        let crate::matter::scope::Finding::SignOfLevelsAsALevelParameter { name } = &**found else {
            panic!("another finding: {found:?}")
        };
        assert_eq!(name.text(), Some(sign));
    }
}

/// A front end's names that antt's own text writes escaped, or reads as an operator's: `in` and `let`
/// are reserved words of antt's, `count_plus` is spelled like a closed operator. They are names like
/// any other here, and reported as they are; in what antt PRINTS the first two are written escaped,
/// and the third is applied by prefix: this program has no operator notation.
#[test]
fn a_front_ends_reserved_words_and_operator_spellings_are_plain_names() {
    use crate::session::entry::Entry;
    use crate::session::{CheckOptions, NoModules, Status};
    let src = "enum in { let, count_plus(in) }\nfn f(x: in) -> in { match x { let => let } }\n";
    let word = |w: &str, n: usize| -> Span {
        let ok = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
        let (at, _) = src
            .match_indices(w)
            .filter(|(i, _)| {
                ok(src[..*i].chars().next_back()) && ok(src[*i + w.len()..].chars().next())
            })
            .nth(n)
            .expect("the text has it");
        Span::new(at, at + w.len())
    };
    let mut names = NameTable::unbranded(src);
    let mut entry = Entry::open(
        "M",
        &[],
        &mut NoModules,
        CheckOptions::on(antt_terms::StackBudget::UNLIMITED),
    )
    .expect("opens");
    let mut b = entry.builder();
    let mut g = b.group(&[], &[]);
    let ty_n = names.name(&nm("in"), word("in", 0)).expect("a name");
    let let_n = names.name(&nm("let"), word("let", 0)).expect("a name");
    let plus_n = names
        .name(&nm("count_plus"), word("count_plus", 0))
        .expect("a name");
    let t0 = g.sibling(ty_n, word("let", 0));
    g.constructor_decl(&[let_n], t0);
    let dom = g.sibling(ty_n, word("in", 1));
    let cod = g.sibling(ty_n, word("count_plus", 0));
    let arrow = g.pi(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: dom,
            marker: word("in", 1),
        }],
        cod,
        word("count_plus", 0),
    );
    g.constructor_decl(&[plus_n], arrow);
    let type0 = g.universe(build::Level::num(0), word("enum", 0));
    let data = g.data(ty_n, Vec::new(), type0).expect("no misuse");
    let out = entry.submit(&names, &data);
    assert!(out.refused.is_none(), "{:?}", out.refused);
    let id_of = |n: crate::names::NameRef<'static>| {
        (out.minted.iter())
            .find(|(m, _)| *m == n)
            .map(|(_, id)| *id)
            .expect("declared")
    };
    let (ty_id, let_id) = (id_of(ty_n), id_of(let_n));
    // f : in → in, with the one clause `f let = let`: the case of `count_plus` is missing
    let mut g = b.group(&[], &[]);
    let f = names.name(&nm("f"), word("f", 0)).expect("a name");
    let d = g.global(ty_id, word("in", 2));
    let r = g.global(ty_id, word("in", 3));
    let ty = g.pi(
        vec![Bind::Domain {
            kind: ast::BinderKind::Explicit,
            ty: d,
            marker: word("x", 0),
        }],
        r,
        Span::new(word("in", 2).start as usize, word("in", 3).end as usize),
    );
    let pat = g.pat_con(PatHead::Con(vec![let_id]), Vec::new(), word("let", 1));
    let body = g.constructor_ref(vec![let_id], word("let", 2));
    g.clause(
        Lhs::Patterns {
            pats: vec![ArgPat::explicit(pat)],
            head_parts: vec![word("match", 0)],
        },
        body,
        Vec::new(),
        Span::new(word("let", 1).start as usize, word("let", 2).end as usize),
    );
    let built = g.function(f, ty).expect("no misuse");
    let out = entry.submit(&names, &built);
    assert!(out.refused.is_none(), "{:?}", out.refused);
    let fin = entry.finish(&names);
    let decl = |n: &str| {
        (fin.report.decls.iter())
            .find(|d| d.name == n)
            .unwrap_or_else(|| panic!("{n} is reported"))
    };
    assert_eq!(
        decl("in").status,
        Status::Admitted,
        "{:?}",
        decl("in").errors
    );
    let said: Vec<String> = (decl("f").errors.iter())
        .map(|e| e.message.finding())
        .collect();
    let said = said.join("\n");
    assert!(said.contains("f (count_plus "), "{said}");
    assert!(!said.contains(" plus"), "{said}");
}

/// A named block takes the first number and a refused header still takes the second.
/// Replay must leave that gap for `kept`, then compare both block numbers without
/// the name bit to give `Tail` the fourth.
#[test]
fn a_refused_header_after_a_named_block_leaves_a_gap() {
    let src = "data ℕ : Type 0 where
  zero : ℕ

mod Plain where
  abbrev shown : ℕ
  shown = zero

mod _ (x : Missing) where
  abbrev skipped : ℕ
  skipped = zero

mod _ (n : ℕ) where
  abbrev kept : ℕ
  kept = n

mod Tail where
  abbrev finalValue : ℕ
  finalValue = zero
";
    assert_eq!(super::entry::replayed_text(src), 4);
}

/// What no fixture or library module writes, replayed from a text of its own: a `∀` in a
/// cofibration (two shapes, one under a disjunction with an outer variable used beneath it), so
/// that `cof_forall` and the registration of its binder where the cofibration is placed run.
#[test]
fn a_forall_in_a_cofibration_is_rebuilt_the_same() {
    let src = "data ℕ : Type 0 where\n  zero : ℕ\n\n\
abbrev allFace : (i : 𝕀) → [ ∀ j. (i = 0 ∨ j = 1) ] → ℕ\nallFace i = zero\n\n\
abbrev allFace2 : (i : 𝕀) (k : 𝕀) → [ (k = 0) ∨ (∀ j. (i = j ∨ k = 1)) ] → ℕ\nallFace2 i k = zero\n";
    assert_eq!(super::entry::replayed_text(src), 3);
}

/// More of the builder's refusals. A comment in the body says what each is.
#[test]
fn more_misuses_are_refused() {
    let src = "i j x _";
    let mut names = NameTable::unbranded(src);
    let at = Span::new(0, 7);
    let i = Var::named(&mut names, &nm("i"), Span::new(0, 1)).expect("a name");
    let x = names.name(&nm("x"), Span::new(4, 5)).expect("a name");
    let blank = build::Blank::at(&mut names, Span::new(6, 7)).expect("a blank");
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let refused = |g: Group<'static>, ty: Node| g.function(x, ty).expect_err("refused");

    // Bind::Again first in a telescope; LamBind::TypedAgain first in a λ
    let mut g = b.group(&[], &[]);
    let cod = g.interval(at);
    let t = g.pi(vec![Bind::Again { name: i }], cod, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    assert!(matches!(refused(g, ty).kind, MisuseKind::WrongShape(_)));
    let mut g = b.group(&[], &[]);
    let body = g.interval(at);
    let t = g.lam(vec![LamBind::TypedAgain { name: i }], body, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    assert!(matches!(refused(g, ty).kind, MisuseKind::WrongShape(_)));

    // an implicit binder with no name, wherever it stands; an implicit component of a product (in a
    // signature's telescope, and in any product, the elaborator would take it for an explicit one
    // without a word)
    let mut g = b.group(&[], &[]);
    let (dom, cod) = (g.interval(at), g.interval(at));
    let nameless = Bind::Domain {
        kind: crate::ast::BinderKind::Implicit,
        ty: dom,
        marker: at,
    };
    let t = g.pi(vec![nameless], cod, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    let m = refused(g, ty);
    assert!(
        m.to_string().contains("an implicit binder with no name"),
        "{m}"
    );
    let mut g = b.group(&[], &[]);
    let (first, second) = (g.interval(at), g.interval(at));
    let components = vec![
        Bind::Named {
            name: i,
            kind: crate::ast::BinderKind::Implicit,
            ty: first,
        },
        Bind::Domain {
            kind: crate::ast::BinderKind::Explicit,
            ty: second,
            marker: at,
        },
    ];
    let t = g.times(components, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    let m = refused(g, ty);
    assert!(
        m.to_string().contains("an implicit component of a product"),
        "{m}"
    );

    // an instance binder that is a `_`
    let mut g = b.group(&[], &[]);
    let (ty, cod) = (g.interval(at), g.interval(at));
    let (name, kind) = (blank.var(), crate::ast::BinderKind::Instance);
    let t = g.pi(vec![Bind::Named { name, kind, ty }], cod, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    let m = refused(g, ty).to_string();
    assert!(
        m.contains("a written `_` where a named binder is said"),
        "{m}"
    );

    // a binder of kind `Cof` at what is no `[φ]`, and one with a name (the elaborator would take the first, and the
    // second at no `[φ]`, for an ordinary binder without a word); at a `[φ]` and with no name it is accepted. A `[φ]` of
    // another group is still told that it is another group's
    let cof = crate::ast::BinderKind::Cof;
    const NO_PROOF: &str = "a binder of kind `Cof` whose type is no `[φ]`";
    const NAMED: &str = "a named binder of kind `Cof`";
    for (named, ty, said) in [
        (false, "𝕀", Some(NO_PROOF)),
        (false, "𝔽", Some(NO_PROOF)),
        (false, "𝕀 → 𝕀", Some(NO_PROOF)),
        (false, "another group's [φ]", Some("another group")),
        (true, "𝕀", Some(NAMED)),
        (true, "[φ]", Some(NAMED)),
        (false, "[φ]", None),
    ] {
        let holds = || build::Cof::eq(build::Dim::ZERO, build::Dim::ZERO);
        let foreign = b.group(&[], &[]).prf(holds(), at);
        let mut g = b.group(&[], &[]);
        let ty = match ty {
            "𝕀" => g.interval(at),
            "𝔽" => g.cofibrations(at),
            "𝕀 → 𝕀" => {
                let (ty, cod) = (g.interval(at), g.interval(at));
                let kind = crate::ast::BinderKind::Explicit;
                g.pi(
                    vec![Bind::Domain {
                        kind,
                        ty,
                        marker: at,
                    }],
                    cod,
                    at,
                )
            }
            "[φ]" => g.prf(holds(), at),
            _ => foreign,
        };
        let bind = match named {
            true => Bind::Named {
                name: i,
                kind: cof,
                ty,
            },
            false => Bind::Domain {
                kind: cof,
                ty,
                marker: at,
            },
        };
        let cod = g.interval(at);
        let t = g.pi(vec![bind], cod, at);
        g.clause(Lhs::Alias, t, Vec::new(), at);
        let result = g.interval(at);
        match (g.function(x, result), said) {
            (Ok(_), None) => {}
            (Err(m), Some(said)) => assert!(m.to_string().contains(said), "{m}"),
            (made, _) => panic!("named {named}: {:?}", made.err()),
        }
    }

    // a where-function's group made with other level names than its clause's group: none, or the
    // same spelling at the same place made a name a second time; with the very same, accepted
    let level = names.name(&nm("j"), Span::new(2, 3)).expect("a name");
    let again = names.name(&nm("j"), Span::new(2, 3)).expect("a name");
    for (theirs, accepted) in [(vec![], false), (vec![again], false), (vec![level], true)] {
        let mut helper = b.group(&theirs, &[]);
        let body = helper.interval(at);
        helper.clause(Lhs::Alias, body, Vec::new(), at);
        let ty = helper.interval(at);
        let helper = helper.where_function(x, ty).expect("a where-function");
        let mut g = b.group(&[level], &[]);
        let body = g.interval(at);
        g.clause(Lhs::Alias, body, vec![helper], at);
        let ty = g.interval(at);
        match g.function(x, ty) {
            Ok(_) => assert!(accepted, "{theirs:?}"),
            Err(m) => assert!(
                !accepted
                    && m.to_string()
                        .contains("was not made with the same `NameRef`s"),
                "{m}"
            ),
        }
    }

    // a numeral that is not decimal digits
    for digits in ["", "1x", "-1", "١"] {
        let mut g = b.group(&[], &[]);
        let t = g.numeral(digits, at);
        g.clause(Lhs::Alias, t, Vec::new(), at);
        let ty = g.interval(at);
        assert!(
            matches!(refused(g, ty).kind, MisuseKind::WrongShape(_)),
            "{digits:?}"
        );
    }

    // a written `_` where a name is said
    let mut g = b.group(&[], &[]);
    let body = g.interval(at);
    let t = g.lam(vec![LamBind::Name(blank.var())], body, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    assert!(matches!(refused(g, ty).kind, MisuseKind::WrongShape(_)));
    // (so too in `λ {x = _}` and `∀ _. φ`, which no text can write)
    const NO_NAME: &str = "a written `_` where a named binder is said";
    let mut g = b.group(&[], &[]);
    let body = g.interval(at);
    let implicit = LamBind::Implicit {
        field: x,
        name: blank.var(),
    };
    let t = g.lam(vec![implicit], body, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    let m = refused(g, ty);
    assert!(m.to_string().contains(NO_NAME), "{m}");
    let mut g = b.group(&[], &[]);
    let all = g.cof_forall(blank.var(), build::Cof::var(i), at);
    let t = g.cof(all, at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    let m = refused(g, ty);
    assert!(m.to_string().contains(NO_NAME), "{m}");
    // as a pattern, the variable of a `_` is the `_` pattern
    assert_eq!(Pat::var(blank.var()), Pat::anon(blank));
    assert_eq!(TuplePattern::name(blank.var()), TuplePattern::anon(blank));
}

/// What the session's walk says of a finished group (`check_group` asks it of every group
/// submitted). The walk that takes a group's cache key also reads a repeated binder's shared type
/// again, and must say the same.
fn scoping_fault(names: &NameTable<'_, 'static>, group: &Built<'static>) -> Option<NoKey> {
    let name_of = |_: ast::GlobalId| -> std::sync::Arc<str> { "".into() };
    let unlimited = antt_terms::StackBudget::UNLIMITED;
    let fault = GroupKey::scoping_fault(names.toks(), &name_of, group.scoped(), unlimited);
    let key = GroupKey::begin(names.toks(), &name_of, b"", unlimited);
    assert_eq!(fault, key.finish_checked(group.scoped()).err());
    fault
}

/// `λ x. 𝕀`
fn lam_over(g: &mut Group<'static>, x: Var<'static>, at: Span) -> Node {
    let body = g.interval(at);
    g.lam(vec![LamBind::Name(x)], body, at)
}

fn explicit(g: &mut Group<'static>, name: Var<'static>, at: Span) -> Bind<'static> {
    Bind::Named {
        name,
        kind: ast::BinderKind::Explicit,
        ty: g.interval(at),
    }
}

/// The names of the tests below: `x` at byte 0, which is bound again, and others.
struct Names<'s> {
    table: NameTable<'s, 'static>,
    at: Span,
    x: Var<'static>,
    y: Var<'static>,
    w: Var<'static>,
    f: NameRef<'static>,
    h: NameRef<'static>,
    k: NameRef<'static>,
}

impl Names<'_> {
    fn new() -> Names<'static> {
        let src = "x y w f h k";
        let mut table = NameTable::unbranded(src);
        let mut name = |k: usize| {
            table
                .name(&nm(&src[k..k + 1]), Span::new(k, k + 1))
                .expect("a name")
        };
        let [x, y, w, f, h, k] = [0, 2, 4, 6, 8, 10].map(&mut name);
        let [x, y, w] = [x, y, w].map(|n| Var::of(&table, n));
        let at = Span::new(0, src.len());
        Names {
            table,
            at,
            x,
            y,
            w,
            f,
            h,
            k,
        }
    }

    /// The fault of `f : 𝕀` with the clauses that `clauses` files.
    fn of_function(
        &self,
        clauses: impl FnOnce(&mut Builder<'static>, &mut Group<'static>),
    ) -> Option<NoKey> {
        let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
        let mut g = b.group(&[], &[]);
        clauses(&mut b, &mut g);
        let ty = g.interval(self.at);
        let built = g.function(self.f, ty).expect("the builder takes it");
        scoping_fault(&self.table, &built)
    }

    /// The where-function `name = t`.
    fn helper(
        &self,
        b: &mut Builder<'static>,
        name: NameRef<'static>,
        wheres: Vec<build::WhereFunction<'static>>,
        t: impl FnOnce(&mut Group<'static>) -> Node,
    ) -> build::WhereFunction<'static> {
        let mut h = b.group(&[], &[]);
        let t = t(&mut h);
        h.clause(Lhs::Alias, t, wheres, self.at);
        let ty = h.interval(self.at);
        h.where_function(name, ty).expect("a where-function")
    }

    fn patterns(&self, xs: &[Var<'static>]) -> Lhs<'static> {
        Lhs::Patterns {
            pats: xs.iter().map(|x| ArgPat::explicit(Pat::var(*x))).collect(),
            head_parts: vec![self.at],
        }
    }
}

const UNDER_ITSELF: Option<NoKey> = Some(NoKey::BoundUnderItself(Span { start: 0, end: 1 }));

/// A written `_` takes a slot, and nothing can mention it. The builder hands out its variable, for a telescope ([`build::Blank::var`]): each way to use a variable is a
/// scoping fault at that one, though its binder is in force.
#[test]
fn no_use_of_a_variable_may_be_of_a_written_underscore() {
    let src = "_x f";
    let mut names = NameTable::unbranded(src);
    let (at, here) = (Span::new(0, src.len()), Span::new(0, 1));
    let blank = build::Blank::at(&mut names, here).expect("a blank");
    let f = names.name(&nm("f"), Span::new(3, 4)).expect("a name");
    let fault = |names: &NameTable<'_, 'static>, t: &dyn Fn(&mut Group<'static>) -> Node| {
        let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
        let mut g = b.group(&[], &[]);
        let t = t(&mut g);
        g.clause(Lhs::Alias, t, Vec::new(), at);
        let ty = g.interval(at);
        let built = g.function(f, ty).expect("the builder takes it");
        scoping_fault(names, &built)
    };
    type Use = fn(&mut Group<'static>, Var<'static>, Span) -> Node;
    let uses: [(&str, Use); 4] = [
        ("a term", |g, x, at| g.local(x, at)),
        ("an operator's head", |g, x, at| {
            let operand = g.interval(at);
            g.op_app(OpHead::Local(x), vec![at], vec![Some(operand)], at)
        }),
        ("a dimension", |g, x, at| g.dim(build::Dim::var(x), at)),
        ("a cofibration", |g, x, at| g.cof(build::Cof::var(x), at)),
    ];
    for (what, used) in uses {
        let under_it = |g: &mut Group<'static>| {
            let body = used(g, blank.var(), here);
            g.lam(vec![LamBind::Anon(blank)], body, at)
        };
        let found = fault(&names, &under_it);
        assert_eq!(found, Some(NoKey::UsesABlank(here)), "{what}");
    }
    // (An id is a place's first byte. So a name that a host puts where a `_` of its own begins has that `_`'s id, and is no `_`: `(λ _. 𝕀, λ _x. _x)`)
    let x = Var::named(&mut names, &nm("_x"), Span::new(0, 2)).expect("a name");
    let side_by_side = |g: &mut Group<'static>| {
        let body = g.interval(at);
        let first = g.lam(vec![LamBind::Anon(blank)], body, at);
        let body = g.local(x, at);
        let second = g.lam(vec![LamBind::Name(x)], body, at);
        g.tuple(vec![first, second], at)
    };
    assert_eq!(fault(&names, &side_by_side), None);
}

/// For each form of a term that binds `x`: a λ in `x`'s scope may bind another occurrence, `y`, and
/// may not bind `x` again.
#[test]
fn no_form_of_a_term_binds_an_occurrence_again_in_its_own_scope() {
    // from the term that is to stand in `x`'s scope, the term that binds `x` around it
    type Form = fn(&mut Group<'static>, Var<'static>, Var<'static>, Node, Span) -> Node;
    let forms: [(&str, Form); 15] = [
        ("λ x", |g, x, _, t, at| {
            g.lam(vec![LamBind::Name(x)], t, at)
        }),
        ("λ {x}", |g, x, _, t, at| {
            let field = x.name().expect("a written name");
            g.lam(vec![LamBind::Implicit { field, name: x }], t, at)
        }),
        ("λ (x : 𝕀)", |g, x, _, t, at| {
            let ty = g.interval(at);
            g.lam(vec![LamBind::Typed { name: x, ty }], t, at)
        }),
        ("λ (w x : 𝕀)", |g, x, w, t, at| {
            let ty = g.interval(at);
            let binds = vec![
                LamBind::Typed { name: w, ty },
                LamBind::TypedAgain { name: x },
            ];
            g.lam(binds, t, at)
        }),
        ("λ (x , w)", |g, x, w, t, at| {
            let parts = vec![TuplePattern::name(x), TuplePattern::name(w)];
            g.lam(vec![LamBind::Tuple(parts)], t, at)
        }),
        ("(x : 𝕀) →", |g, x, _, t, at| {
            let bind = explicit(g, x, at);
            g.pi(vec![bind], t, at)
        }),
        ("(w x : 𝕀) →", |g, x, w, t, at| {
            let bind = explicit(g, w, at);
            g.pi(vec![bind, Bind::Again { name: x }], t, at)
        }),
        ("(x : 𝕀) ×", |g, x, _, t, at| {
            let (kind, marker) = (ast::BinderKind::Explicit, at);
            let binds = vec![
                explicit(g, x, at),
                Bind::Domain {
                    kind,
                    ty: t,
                    marker,
                },
            ];
            g.times(binds, at)
        }),
        ("an extension type's dimension", |g, x, _, t, at| {
            g.ext(vec![x], t, Vec::new(), at)
        }),
        ("let x", |g, x, _, t, at| {
            let (pat, value) = (LetBind::Name(x), g.interval(at));
            g.let_(
                Let {
                    pat,
                    ty: None,
                    value,
                    body: t,
                },
                at,
            )
        }),
        ("let (x , w)", |g, x, w, t, at| {
            let pat = LetBind::Tuple(vec![TuplePattern::name(x), TuplePattern::name(w)]);
            let value = g.interval(at);
            g.let_(
                Let {
                    pat,
                    ty: None,
                    value,
                    body: t,
                },
                at,
            )
        }),
        ("the line of a coe", |g, x, _, t, at| {
            let (from, to, body) = (g.interval(at), g.interval(at), g.interval(at));
            g.coe(
                Coe {
                    from,
                    to,
                    dim: x,
                    line: t,
                    body,
                },
                at,
            )
        }),
        ("the line of a com", |g, x, _, t, at| {
            let (from, to, cap) = (g.interval(at), g.interval(at), g.interval(at));
            g.com(
                Com {
                    from,
                    to,
                    dim: x,
                    line: t,
                    cap,
                    tubes: Vec::new(),
                },
                at,
            )
        }),
        ("a tube", |g, x, _, t, at| {
            let (from, to, cap) = (g.interval(at), g.interval(at), g.interval(at));
            let cof = build::Cof::eq(build::Dim::ZERO, build::Dim::ZERO);
            let tubes = vec![Tube {
                cof,
                at,
                dim: x,
                body: t,
            }];
            g.hcom(
                Hcom {
                    from,
                    to,
                    cap,
                    tubes,
                },
                at,
            )
        }),
        ("a case of an elim", |g, x, _, t, at| {
            let con = PatHead::Con(vec![ast::GlobalId(0)]);
            let pats = vec![ArgPat::explicit(Pat::var(x))];
            g.elim(
                None,
                Vec::new(),
                vec![Case {
                    con,
                    at,
                    pats,
                    body: t,
                }],
                at,
            )
        }),
    ];
    let n = Names::new();
    for (what, form) in forms {
        for (inner, fault) in [(n.x, UNDER_ITSELF), (n.y, None)] {
            let found = n.of_function(|_, g| {
                let under = lam_over(g, inner, n.at);
                let t = form(g, n.x, n.w, under, n.at);
                g.clause(Lhs::Alias, t, Vec::new(), n.at);
            });
            assert_eq!(found, fault, "{what}");
        }
    }
    // ∀ x. ∀ x. x = 0
    let found = n.of_function(|_, g| {
        let eq = build::Cof::eq(build::Dim::var(n.x), build::Dim::ZERO);
        let inner = g.cof_forall(n.x, eq, n.at);
        let outer = g.cof_forall(n.x, inner, n.at);
        let t = g.prf(outer, n.at);
        g.clause(Lhs::Alias, t, Vec::new(), n.at);
    });
    assert_eq!(found, UNDER_ITSELF, "∀");
}

/// What a declaration binds has its scope too: a clause's patterns over the body and the
/// where-functions, a field over the later fields, parameters and enclosing blocks over all.
#[test]
fn no_part_of_a_declaration_binds_an_occurrence_again_in_its_own_scope() {
    let n = Names::new();
    let (x, at) = (n.x, n.at);
    let cases: [(&str, Option<NoKey>); 9] = [
        (
            "(x x : 𝕀) →",
            n.of_function(|_, g| {
                let (bind, cod) = (explicit(g, x, at), g.interval(at));
                let t = g.pi(vec![bind, Bind::Again { name: x }], cod, at);
                g.clause(Lhs::Alias, t, Vec::new(), at);
            }),
        ),
        (
            "a recursive field and its hypothesis",
            n.of_function(|_, g| {
                let (pats, head_parts) = (vec![ArgPat::explicit(Pat::hyp(x, x))], vec![at]);
                let body = g.interval(at);
                g.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
            }),
        ),
        (
            "a variable under a constructor's pattern, and a λ of the body",
            n.of_function(|_, g| {
                let con = PatHead::Con(vec![ast::GlobalId(0)]);
                let under = g.pat_con(con, vec![ArgPat::explicit(Pat::var(x))], at);
                let (pats, head_parts) = (vec![ArgPat::explicit(under)], vec![at]);
                let body = lam_over(g, x, at);
                g.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
            }),
        ),
        ("two fields", {
            let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
            let mut g = b.group(&[], &[]);
            for _ in 0..2 {
                let ty = g.interval(at);
                g.field_decl(x, ty, None);
            }
            let ty = g.interval(at);
            scoping_fault(&n.table, &g.record(n.f, Vec::new(), ty).expect("a record"))
        }),
        (
            "a pattern, and a λ of the body",
            n.of_function(|_, g| {
                let body = lam_over(g, x, at);
                g.clause(n.patterns(&[x]), body, Vec::new(), at);
            }),
        ),
        (
            "two patterns of one clause",
            n.of_function(|_, g| {
                let body = g.interval(at);
                g.clause(n.patterns(&[x, x]), body, Vec::new(), at);
            }),
        ),
        (
            "a pattern, and a λ of the clause's where-function",
            n.of_function(|b, g| {
                let h = n.helper(b, n.h, Vec::new(), |h| lam_over(h, x, at));
                let body = g.interval(at);
                g.clause(n.patterns(&[x]), body, vec![h], at);
            }),
        ),
        (
            "a pattern, and a λ of the where-function's own where-function",
            n.of_function(|b, g| {
                let inner = n.helper(b, n.k, Vec::new(), |h| lam_over(h, x, at));
                let outer = n.helper(b, n.h, vec![inner], |h| h.interval(at));
                let body = g.interval(at);
                g.clause(n.patterns(&[x]), body, vec![outer], at);
            }),
        ),
        ("a field, and a λ in a later field's type", {
            let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
            let mut g = b.group(&[], &[]);
            let first = g.interval(at);
            g.field_decl(x, first, None);
            let second = lam_over(&mut g, x, at);
            g.field_decl(n.y, second, None);
            let ty = g.interval(at);
            scoping_fault(&n.table, &g.record(n.f, Vec::new(), ty).expect("a record"))
        }),
    ];
    for (what, found) in cases {
        assert_eq!(found, UNDER_ITSELF, "{what}");
    }
    // a parameter of a data type or a record, and a λ in a constructor's or a field's type
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let mut g = b.group(&[], &[]);
    let con = lam_over(&mut g, x, at);
    g.constructor_decl(&[n.h], con);
    let (param, ty) = (explicit(&mut g, x, at), g.interval(at));
    let data = g.data(n.f, vec![param], ty).expect("a data type");
    assert_eq!(scoping_fault(&n.table, &data), UNDER_ITSELF);
    let mut g = b.group(&[], &[]);
    let field = lam_over(&mut g, x, at);
    g.field_decl(n.y, field, None);
    let (param, ty) = (explicit(&mut g, x, at), g.interval(at));
    let record = g.record(n.f, vec![param], ty).expect("a record");
    assert_eq!(scoping_fault(&n.table, &record), UNDER_ITSELF);
    // a parameter of an enclosing block, bound again by a λ in a group of its body, then by a
    // parameter of a block within it
    let header = |b: &mut Builder<'static>| {
        let mut h = b.module_group(&[]);
        let param = explicit(&mut h, x, at);
        h.module_header(vec![param], at).expect("a header")
    };
    let (outer, inner) = (header(&mut b), header(&mut b));
    for (blocks, body_binds) in [(vec![&outer], x), (vec![&outer, &inner], n.y)] {
        let mut g = b.group(&[], &blocks);
        let t = lam_over(&mut g, body_binds, at);
        g.clause(Lhs::Alias, t, Vec::new(), at);
        let ty = g.interval(at);
        let built = g.function(n.f, ty).expect("the builder takes it");
        assert_eq!(scoping_fault(&n.table, &built), UNDER_ITSELF);
    }
}

/// One occurrence binds as often as a front end likes where no binder stands in another's scope.
#[test]
fn an_occurrence_binds_again_outside_its_own_scope() {
    let n = Names::new();
    let (x, at) = (n.x, n.at);
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    // f : (x : 𝕀) → 𝕀 with two clauses `f x`, and with `f = λ x. 𝕀`
    for by_patterns in [true, false] {
        let mut g = b.group(&[], &[]);
        if by_patterns {
            for _ in 0..2 {
                let body = g.local(x, at);
                g.clause(n.patterns(&[x]), body, Vec::new(), at);
            }
        } else {
            let t = lam_over(&mut g, x, at);
            g.clause(Lhs::Alias, t, Vec::new(), at);
        }
        let (param, cod) = (explicit(&mut g, x, at), g.interval(at));
        let ty = g.pi(vec![param], cod, at);
        let built = g.function(n.f, ty).expect("the builder takes it");
        assert_eq!(scoping_fault(&n.table, &built), None);
    }
    // data f (y : 𝕀) : (x : 𝕀) → 𝕀 with two constructors `(x : 𝕀) → 𝕀`
    let mut g = b.group(&[], &[]);
    for con in [n.h, n.k] {
        let (field, cod) = (explicit(&mut g, x, at), g.interval(at));
        let ty = g.pi(vec![field], cod, at);
        g.constructor_decl(&[con], ty);
    }
    let (param, index, cod) = (
        explicit(&mut g, n.y, at),
        explicit(&mut g, x, at),
        g.interval(at),
    );
    let ty = g.pi(vec![index], cod, at);
    let data = g.data(n.f, vec![param], ty).expect("a data type");
    assert_eq!(scoping_fault(&n.table, &data), None);
    let side_by_side: [(&str, Option<NoKey>); 5] = [
        (
            "λ (x y : (x : 𝕀) → 𝕀): the type stands outside x's scope",
            n.of_function(|_, g| {
                let (inner, cod) = (explicit(g, x, at), g.interval(at));
                let ty = g.pi(vec![inner], cod, at);
                let binds = vec![
                    LamBind::Typed { name: x, ty },
                    LamBind::TypedAgain { name: n.y },
                ];
                let body = g.interval(at);
                let t = g.lam(binds, body, at);
                g.clause(Lhs::Alias, t, Vec::new(), at);
            }),
        ),
        (
            "(x y : (x : 𝕀) → 𝕀) →: the type stands outside x's scope, and a key's walk reads it again for y",
            n.of_function(|_, g| {
                let (inner, cod) = (explicit(g, x, at), g.interval(at));
                let (kind, ty) = (ast::BinderKind::Explicit, g.pi(vec![inner], cod, at));
                let binds = vec![Bind::Named { name: x, kind, ty }, Bind::Again { name: n.y }];
                let cod = g.interval(at);
                let t = g.pi(binds, cod, at);
                g.clause(Lhs::Alias, t, Vec::new(), at);
            }),
        ),
        (
            "a λ of the body, and of each of the clause's two where-functions",
            n.of_function(|b, g| {
                let wheres =
                    [n.h, n.k].map(|name| n.helper(b, name, Vec::new(), |h| lam_over(h, x, at)));
                let body = lam_over(g, x, at);
                g.clause(Lhs::Alias, body, wheres.into(), at);
            }),
        ),
        (
            "a cofibration with a ∀, placed twice",
            n.of_function(|_, g| {
                let eq = build::Cof::eq(build::Dim::var(x), build::Dim::ZERO);
                let all = g.cof_forall(x, eq, at);
                let parts = vec![g.prf(all.clone(), at), g.prf(all, at)];
                let t = g.tuple(parts, at);
                g.clause(Lhs::Alias, t, Vec::new(), at);
            }),
        ),
        (
            "the two components of a tuple",
            n.of_function(|_, g| {
                let parts = vec![lam_over(g, x, at), lam_over(g, x, at)];
                let t = g.tuple(parts, at);
                g.clause(Lhs::Alias, t, Vec::new(), at);
            }),
        ),
    ];
    for (what, found) in side_by_side {
        assert_eq!(found, None, "{what}");
    }
}

/// `mod _` blocks are numbered 0, 1, 2 … in the order their header groups are BEGUN, whatever
/// other groups are made between and whether or not a header is then closed (the number goes into
/// cache keys, and antt's own scope checker numbers blocks so); and a header is closed only on a
/// group begun as one.
#[test]
fn module_blocks_are_numbered_in_the_order_their_headers_are_begun() {
    let src = "i j f";
    let mut names = NameTable::unbranded(src);
    let at = Span::new(0, 5);
    let i = Var::named(&mut names, &nm("i"), Span::new(0, 1)).expect("a name");
    let j = Var::named(&mut names, &nm("j"), Span::new(2, 3)).expect("a name");
    let f = names.name(&nm("f"), Span::new(4, 5)).expect("a name");
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);
    let header = |b: &mut Builder<'static>, name: Var<'static>| {
        let mut h = b.module_group(&[]);
        let ity = h.interval(at);
        h.module_header(
            vec![Bind::Named {
                name,
                kind: ast::BinderKind::Explicit,
                ty: ity,
            }],
            at,
        )
        .expect("a header")
    };
    let first = header(&mut b, i);
    // (groups made between take no number)
    drop((b.group(&[], &[]), b.group(&[], &[&first])));
    // (a header begun and dropped, as a front end does with one it refuses, keeps its number)
    drop(b.module_group(&[]));
    let third = header(&mut b, j);
    let mut g = b.group(&[], &[&first, &third]);
    let ty = g.interval(at);
    let built = g
        .data(f, Vec::new(), ty)
        .expect("a data type with no constructor");
    let ids: Vec<u32> = (built.scoped().modules.iter())
        .map(|(id, _, _)| id.0)
        .collect();
    assert_eq!(ids, [0, 2]);

    // a header closed on a group that was not begun as one
    let plain = b.group(&[], &[]);
    let m = plain
        .module_header(Vec::new(), at)
        .expect_err("not begun as a header");
    assert!(m.to_string().contains("Builder::module_group"), "{m}");
}

/// An identity is equal to its shares and to nothing else, and while a share lives no new owner is
/// given the same one, though the first owner is gone and its memory could be given out again.
#[test]
fn an_identity_is_no_later_owners() {
    let owner = build::Identity::new();
    let share = owner.clone();
    assert!(owner == share);
    drop(owner);
    for _ in 0..10_000 {
        assert!(build::Identity::new() != share);
    }
}

/// What a call is refused for does not stay in the group, and a group that holds a misuse takes nothing
/// more. antt takes a plug-in's misuse off a host's group, and the host goes on with the group. So here
/// the misuse is taken off after each refused call, and the group then closes as one on which neither
/// that call nor any after it was made.
#[test]
fn what_a_call_is_refused_for_does_not_stay_in_the_group() {
    let src = "f go l x";
    let mut names = NameTable::unbranded(src);
    let [f, go, l] = [("f", 0), ("go", 2), ("l", 5)].map(|(word, at)| {
        let at = Span::new(at, at + word.len());
        names.name(&nm(word), at).expect("a name")
    });
    let made_up =
        Var::generated(&mut names, &nm("x"), "this test", Span::new(7, 8)).expect("a name");
    let at = Span::new(0, src.len());
    antt_terms::with_large_stack(move |stack| {
        // the builder under test, one of the same entry that bounds no nesting, and one of another entry
        let entry = build::Identity::new();
        let mut b = Builder::nth(stack, 0, entry.clone());
        let mut unbounded = Builder::nth(antt_terms::StackBudget::UNLIMITED, 1, entry);
        let mut other = Builder::alone(stack);
        // `go : 𝕀 ; go = 𝕀`, over the `where`-functions `inner`
        let helper = |b: &mut Builder<'static>,
                      levels: &[NameRef<'static>],
                      inner: Vec<build::WhereFunction<'static>>| {
            let mut w = b.group(levels, &[]);
            let body = w.interval(at);
            w.clause(Lhs::Alias, body, inner, at);
            let ty = w.interval(at);
            w.where_function(go, ty).expect("closes")
        };
        let mut past_the_cap = || {
            let mut nest = Vec::new();
            for _ in 0..build::WHERE_DEPTH_LIMIT + 1 {
                nest = vec![helper(&mut unbounded, &[], nest)];
            }
            nest
        };
        // the misuse is taken off, and is the one whose words hold `why`
        let taken = |g: &mut Group<'static>, why: &str| {
            let m = g.take_misuse().expect("refused");
            assert!(m.to_string().contains(why), "{why}: {m}");
        };
        // a clause, for each reason for which one of its `where`-functions is refused
        for (why, helpers) in [
            (
                "a builder of another entry",
                vec![helper(&mut other, &[], Vec::new())],
            ),
            ("`where` blocks nest deeper", past_the_cap()),
            (
                "for its level names",
                vec![helper(&mut b, &[l], Vec::new())],
            ),
        ] {
            let mut g = b.group(&[], &[]);
            let body = g.where_ref(go, at);
            g.clause(Lhs::Alias, body, helpers, at);
            taken(&mut g, why);
            let ty = g.interval(at);
            let m = g.function(f, ty).expect_err("no clause is left");
            assert!(
                m.to_string().contains("a function with no clause"),
                "{why}: {m}"
            );
        }
        // nor does a nest that was refused count toward the cap
        let mut g = b.group(&[], &[]);
        let body = g.where_ref(go, at);
        g.clause(Lhs::Alias, body, past_the_cap(), at);
        taken(&mut g, "`where` blocks nest deeper");
        let body = g.interval(at);
        g.clause(Lhs::Alias, body, Vec::new(), at);
        let ty = g.interval(at);
        let _ = g.where_function(go, ty).expect("one level");
        // a constructor line with no name
        let mut g = b.group(&[], &[]);
        let ty = g.interval(at);
        g.constructor_decl(&[], ty);
        taken(&mut g, "a constructor line with no name");
        let ty = g.interval(at);
        let built = g.data(f, Vec::new(), ty).expect("closes");
        let ScopedKind::Data(data) = &built.scoped().kind else {
            panic!("closed as a data declaration")
        };
        assert!(data.cons.is_empty(), "{data:?}");
        // a field whose name is generated
        let mut g = b.group(&[], &[]);
        let ty = g.interval(at);
        g.field_decl(made_up, ty, None);
        taken(&mut g, "needs a written or a given name");
        let ty = g.interval(at);
        let built = g.record(f, Vec::new(), ty).expect("closes");
        let ScopedKind::Record(record) = &built.scoped().kind else {
            panic!("closed as a record declaration")
        };
        assert!(
            record.fields.is_empty()
                && record.field_fixities.is_empty()
                && record.field_public.is_empty(),
            "{record:?}"
        );
        // what refuses nothing itself, called after a refused call: a fixity, and that the group is private
        let mut g = b.group(&[], &[]);
        let ty = g.interval(at);
        g.constructor_decl(&[], ty);
        let fixity = ast::Fixity {
            assoc: crate::cst::Assoc::Left,
            level: 6,
        };
        g.fixity(f, fixity);
        g.set_private();
        taken(&mut g, "a constructor line with no name");
        let ty = g.interval(at);
        let built = g.data(f, Vec::new(), ty).expect("closes");
        let closed = built.scoped();
        assert!(
            closed.fixities.is_empty() && !closed.private,
            "{:?}, private: {}",
            closed.fixities,
            closed.private
        );
    });
}

/// What stands outside any one group: a cofibration, level or pattern made by a group that already
/// held a misuse stands for nothing, and placing it in a CLEAN group is refused there too; a node
/// of another builder's first group is refused by this builder's first group, whether its place is
/// past this group's nodes or among them; and the Rust call a misuse records is the front end's,
/// through `v`/`vin`/`vproj` too.
#[test]
fn what_belongs_to_no_group_cannot_carry_a_misuse_into_a_clean_one() {
    let src = "i j x _";
    let mut names = NameTable::unbranded(src);
    let at = Span::new(0, 7);
    let i = Var::named(&mut names, &nm("i"), Span::new(0, 1)).expect("a name");
    let x = names.name(&nm("x"), Span::new(4, 5)).expect("a name");
    let mut b = Builder::alone(antt_terms::StackBudget::UNLIMITED);

    // a cofibration nested by a group that holds a misuse, placed in a clean group
    let mut dirty = b.group(&[], &[]);
    let mut other = b.group(&[], &[]);
    let foreign = other.interval(at);
    let _ = dirty.in_s(foreign, at);
    assert!(dirty.misuse().is_some());
    let (p, q) = (
        build::Cof::eq(build::Dim::var(i), build::Dim::ZERO),
        build::Cof::eq(build::Dim::var(i), build::Dim::ONE),
    );
    let nothing = dirty.cof_or(p, q, at);
    let mut clean = b.group(&[], &[]);
    let t = clean.prf(nothing, at);
    clean.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = clean.interval(at);
    let m = clean.function(x, ty).expect_err("refused");
    assert!(matches!(m.kind, MisuseKind::WrongShape(_)), "{m}");
    assert!(m.to_string().contains("already held a misuse"), "{m}");
    let _ = other;

    // a node of ANOTHER builder's first group, given to this builder's first group, which has so
    // many nodes of its own
    for own in [0, 16] {
        let mut b2 = Builder::alone(antt_terms::StackBudget::UNLIMITED);
        let mut far = b2.group(&[], &[]);
        let mut deep = far.interval(at);
        for _ in 0..8 {
            deep = far.in_s(deep, at);
        }
        let mut b3 = Builder::alone(antt_terms::StackBudget::UNLIMITED);
        let mut near = b3.group(&[], &[]);
        for _ in 0..own {
            let _ = near.interval(at);
        }
        let body = near.in_s(deep, at);
        near.clause(Lhs::Alias, body, Vec::new(), at);
        let ty = near.interval(at);
        assert_eq!(
            near.function(x, ty).expect_err("refused").kind,
            MisuseKind::OtherGroup,
            "{own}"
        );
        let _ = far;
    }

    // the recorded call is the front end's own line, through the array formers too
    let mut g = b.group(&[], &[]);
    let mut elsewhere = b.group(&[], &[]);
    let (r, a2, stray) = (g.interval(at), g.interval(at), elsewhere.interval(at));
    let line = line!() + 1;
    let t = g.vin([r, a2, stray], at);
    g.clause(Lhs::Alias, t, Vec::new(), at);
    let ty = g.interval(at);
    let m = g.function(x, ty).expect_err("refused");
    assert_eq!(m.kind, MisuseKind::OtherGroup);
    assert!(
        crate::tests::slashed(m.caller.file()).ends_with("tests/build.rs"),
        "{}",
        m.caller
    );
    assert_eq!(m.caller.line(), line, "{}", m.caller);
    let _ = elsewhere;
}

/// antt's own scope checker and operator resolver are being moved onto the surface builder in steps:
/// these are the main
/// spellings by which the two still construct a piece of a scoped tree directly, each with
/// the number of source lines that hold it today (whole-line comments aside; a line that merely
/// holds the spelling, such as the `struct`'s own declaration, counts too, so not every row can
/// reach zero). The scope checker owns a builder, and the rows that name the builder's
/// crate-private raw doors (every `raw_` row,
/// `placed(`) say what it still writes directly, or hands on as a raw reference (`close_group(` is kept at 0: nothing closes raw). The numbers are EXACT: a step of the move lowers them in the same change, and a
/// new direct construction shows as a rise. A change detector over source text, by design: delete
/// it when the move is done.
#[test]
fn direct_constructions_in_the_scope_checker_are_counted() {
    let count = |text: &str, spelling: &str| -> usize {
        (text.lines())
            .filter(|l| !l.trim_start().starts_with("//") && l.contains(spelling))
            .count()
    };
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = |file: std::path::PathBuf| std::fs::read_to_string(file).expect("a source file");
    let mut scope = read(src.join("scope.rs"));
    for folder in ["scope", "scope/named"] {
        let files = std::fs::read_dir(src.join(folder)).expect("a folder");
        for file in (files.map(|it| it.expect("an entry").path())).filter(|it| it.is_file()) {
            scope += &read(file);
        }
    }
    let scope = &*scope;
    let fixity = include_str!("../fixity.rs");
    // (file, its text, spelling, lines today)
    let pinned: &[(&str, &str, &str, usize)] = &[
        ("scope.rs and scope/", scope, ".node(", 8),
        ("scope.rs and scope/", scope, "ast.push(", 0),
        ("scope.rs and scope/", scope, "raw_push(", 1),
        ("scope.rs and scope/", scope, "raw_take(", 2),
        ("scope.rs and scope/", scope, "placed(", 16),
        ("scope.rs and scope/", scope, "raw_take_here(", 2),
        ("scope.rs and scope/", scope, "raw_node(", 24),
        ("scope.rs and scope/", scope, "raw_faces(", 1),
        ("scope.rs and scope/", scope, "raw_level(", 1),
        ("scope.rs and scope/", scope, "raw_ast()", 6),
        ("scope.rs and scope/", scope, "ast.replace(", 0),
        ("scope.rs and scope/", scope, "ast.graft(", 0),
        ("scope.rs and scope/", scope, "Ast::default()", 0),
        // (Here, and of `Case {` and `Clause {`, one builds nothing: `shared_names` takes it apart. Nor do the five `Scoped {` and five `Clause {` of scope/nested.rs, which compares and shows groups and clauses.)
        ("scope.rs and scope/", scope, "Scoped {", 12),
        ("scope.rs and scope/", scope, "close_group(", 0),
        // (all but one build nothing: they match on `Item::SigmaBinder`)
        ("scope.rs and scope/", scope, "Binder {", 6),
        ("scope.rs and scope/", scope, "Face {", 1),
        ("scope.rs and scope/", scope, "Tube {", 1),
        ("scope.rs and scope/", scope, "Case {", 3),
        ("scope.rs and scope/", scope, "Clause {", 9),
        ("scope.rs and scope/", scope, "ConDecl {", 1),
        ("scope.rs and scope/", scope, "DataDecl {", 1),
        // (the type and its `impl`)
        ("scope.rs and scope/", scope, "RecordDecl {", 2),
        ("scope.rs and scope/", scope, "mem::take(&mut self.ast)", 0),
        (
            "scope.rs and scope/",
            scope,
            "mem::replace(&mut self.ast",
            0,
        ),
        ("fixity.rs", fixity, "ast.push(", 5),
        ("fixity.rs", fixity, "ast.replace(", 1),
        ("fixity.rs", fixity, "Binder {", 1),
    ];
    let off: Vec<String> = (pinned.iter())
        .filter_map(|(file, text, spelling, most)| {
            let n = count(text, spelling);
            (n != *most).then(|| {
                if n > *most {
                    format!(
                        "{file}: `{spelling}` is on {n} lines, pinned at {most}: make the new node through a method of `Group` in crates/antt-elab/src/build.rs; if the line builds nothing, or cannot go through the builder yet, change the number in this test and say why in the change"
                    )
                } else {
                    format!("{file}: `{spelling}` is on {n} lines, pinned at {most}: lower the number in this test to {n} in this change")
                }
            })
        })
        .collect();
    assert!(
        off.is_empty(),
        "the scope checker and fixity.rs are being moved onto the surface builder, and the lines that build a scoped tree directly are counted: {off:#?}"
    );
}

/// A group that a front end builds does not stand in by its signature where its body is refused.
#[test]
fn a_built_group_that_is_refused_does_not_stand_in() {
    use crate::session::{CheckOptions, NoModules, Status, entry::Entry};
    let at = Span::default();
    let mut names = NameTable::unbranded("");
    let mut opts = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
    opts.allow_holes = true;
    let mut entry = Entry::open("M", &[], &mut NoModules, opts).expect("opens");
    let mut b = entry.builder();
    let mut g = b.group(&[], &[]);
    let [ty, body] = [0, 0].map(|level| g.universe(build::Level::num(level), at));
    g.clause(build::Lhs::Alias, body, Vec::new(), at);
    let f = names.given(&nm("f"), "this test", at).expect("a name");
    let built = g.function(f, ty).expect("closes");
    let out = entry.submit(&names, &built);
    assert!(matches!(&out.reports[..], [d] if d.status == Status::Rejected && !d.assumed));
}

/// The session holds the list of an `open` to what `Entry::term` holds a `GuestOpen`'s to: each entry names a field of the record, and
/// no name is brought twice.
#[test]
fn the_list_of_an_open_is_checked_at_submit() {
    use crate::session::entry::Entry;
    use crate::session::{CheckOptions, NoModules};
    let at = Span::default();
    let mut names = NameTable::unbranded("");
    let opts = CheckOptions::on(antt_terms::StackBudget::UNLIMITED);
    let mut entry = Entry::open("M", &[], &mut NoModules, opts).expect("opens");
    let mut b = entry.builder();
    // record R : Type 1 where f : Type 0
    let mut g = b.group(&[], &[]);
    let [r, f] = ["R", "f"].map(|name| names.given(&nm(name), "this test", at).expect("a name"));
    let ty = g.universe(build::Level::num(0), at);
    g.field_decl(Var::of(&names, f), ty, None);
    let ty = g.universe(build::Level::num(1), at);
    let built = g.record(r, Vec::new(), ty).expect("closes");
    let record = entry.submit(&names, &built).minted[0].1;
    for (list, refusal) in [
        (&[("g", "g")][..], "has no field `g`"),
        (&[("f", "a"), ("f", "a")][..], "brings the name `a` twice"),
    ] {
        let mut g = b.group(&[], &[]);
        let openee = g.global(record, at);
        let opened: Vec<build::Opened<'_>> = (list.iter())
            .map(|(field, name)| build::Opened {
                field: names.given(&nm(field), "this test", at).expect("a name"),
                name: names.given(&nm(name), "this test", at).expect("a name"),
            })
            .collect();
        let built = g.open_record(record, openee, &opened).expect("closes");
        let refused = entry.submit(&names, &built).refused.expect("malformed");
        let told = refused.message.finding();
        assert!(told.contains(refusal), "{told}");
    }
    // a record that the front end has refused has no fields: its `open` is well formed, and skipped
    let [bad, m] = ["Bad", "m"].map(|it| names.given(&nm(it), "this test", at).expect("a name"));
    let declared = crate::session::entry::Declared {
        name: bad,
        kind: crate::session::entry::DeclaredKind::Record,
        private: false,
        fixity: None,
    };
    let why = crate::scope::ScopeError {
        span: at,
        message: "refused".into(),
        kind: Default::default(),
    };
    let bad = entry.submit_refused(&names, &[declared], why).minted[0].1;
    let mut g = b.group(&[], &[]);
    let openee = g.global(record, at);
    let built = g.open_record(bad, openee, &[m.into()]).expect("closes");
    let out = entry.submit(&names, &built);
    let said: Vec<_> = out.reports.iter().map(|d| d.status).collect();
    assert!(out.refused.is_none(), "{:?}", out.refused);
    assert_eq!(said, [crate::session::Status::Skipped]);
    assert_eq!(
        out.reports[0].errors[0].message.finding(),
        "record `Bad` was not admitted, so what opens one of its values cannot be checked"
    );
    // a value that is not of the record which the front end names
    let mut g = b.group(&[], &[]);
    let openee = g.global(record, at);
    let f = names.given(&nm("f"), "this test", at).expect("a name");
    let built = g.open_record(record, openee, &[f.into()]).expect("closes");
    assert_eq!(
        entry.submit(&names, &built).reports[0].errors[0]
            .message
            .finding(),
        "this `open` takes a value of the record `R`, but this has type `Type 1`"
    );
}

/// A builder with no number left for a block has met a limit, and is told so.
#[test]
fn a_builder_with_no_number_for_a_block_has_met_a_limit() {
    let entry = build::Identity::new();
    let header = |nth| {
        let mut b = Builder::nth(antt_terms::StackBudget::UNLIMITED, nth, entry.clone());
        b.module_group(&[]).misuse().cloned()
    };
    assert!(header(127).is_none());
    let m = header(128).expect("no number");
    assert_eq!(m.kind, MisuseKind::NoNumberLeft);
    let refused = crate::scope::ScopeError::from(crate::plugin::Refusal::from(m));
    let refused = crate::elab::error::ElabError::from(refused);
    assert_eq!(refused.limit, Some(crate::elab::error::Limit::Ids));
    assert!(refused.at_a_limit());
}
