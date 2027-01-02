// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What tactics have said: a refusal is made of its parts as the finding of its code, and a note by its sentence.

use super::{Teller, span, words};
use crate::ast::{GlobalId, Tm as A, TmRef};
use crate::elab::shows::error::{ElabError, Related};
use crate::elab::shows::forms::{self, cc, grind, grw, omega, rw};
use crate::elab::shows::kcx::*;
use crate::elab::shows::{Asker, Cx, Denied, Few, NotInScope, Printed};
use crate::hash::Set;
use crate::matter::clauses::{KernelsRefusal, Undetermined};
use crate::matter::{
    self, HeldMessage, Makes, NamedItem, NotYet, Outstanding, Part, Quoted, ShownTerm, of_code,
};
use crate::message::{Import, Part as Said, Parts};
use crate::report::{Note, NoteKind};
use crate::span::Span;
use crate::tactic::At;
use antt_terms::syntax::{DataId, DefId, RecordId, TmId};
use antt_text::show::items_shown;
use antt_tree::call::Remark;
use antt_tree::finding::Shown;
use antt_tree::made::OfACall;
use std::any::{Any, TypeId};

pub(super) mod grind_cc;
mod of_omega;
mod rewriting;
mod search;
mod sentences;
mod simp;
mod writable;

type Fields = [(String, Part)];

#[derive(Debug)]
pub(crate) struct Doing(pub [String; 2]);

impl crate::tactic::Doing for Doing {
    fn what(&self) -> String {
        self.0[0].clone()
    }
    fn about(&self) -> String {
        self.0[1].clone()
    }
}

fn definitions(all: Option<&Part>) -> Vec<DefId> {
    let def = |it: &Part| {
        if let Part::Ref(0, d) = it {
            Some(DefId(*d))
        } else {
            None
        }
    };
    if let Some(Part::List(all)) = all {
        all.iter().filter_map(def).collect()
    } else {
        Vec::new()
    }
}

fn field<'f>(fields: &'f Fields, name: &str) -> Option<&'f Part> {
    fields.iter().find(|it| it.0 == name).map(|it| &it.1)
}

struct Maker<'x, 't, 'a, 'g, 'v> {
    t: &'x mut Teller<'t, 'a, 'g, 'v>,
    /// where the call stands
    cx: Cx,
    call: TmRef,
    tactic: std::rc::Rc<str>,
    code: std::sync::Arc<dyn crate::tactic::Tactic>,
    at: Span,
    unnamed: Few<NotInScope>,
    printed: Few<Printed>,
    lacks: Vec<&'static str>,
    /// the places that a held refusal on something open names
    related: Vec<crate::elab::shows::error::Related>,
    /// the blank that the refusal is about
    open: Option<antt_terms::syntax::MetaId>,
    /// what was open when the call was made
    about: Option<crate::elab::shows::meta::Undetermined>,
}

impl<'x, 't, 'a, 'g, 'v> Maker<'x, 't, 'a, 'g, 'v> {
    fn of(t: &'x mut Teller<'t, 'a, 'g, 'v>, at: Span, fields: &Fields) -> Option<Self> {
        let (Part::Text(call), Part::Term(here, _)) =
            (field(fields, "@call")?, field(fields, "@here")?)
        else {
            return None;
        };
        let (arena, call) = t.back.nodes[call.ix()];
        t.el.in_arena(t.arena(arena));
        let A::Tactic { tactic, shape, .. } = t.el.ast.get(call) else {
            return None;
        };
        let (code, tactic, _) = t.el.tactic_of(*tactic, *shape);
        let cx = t.cx(Shown(*here));
        if let Some(Part::List(read)) = field(fields, "@read") {
            t.el.signature_state =
                (read[0] == Part::Flag(false)).then_some(crate::report::Signature::Admitted);
            t.el.of_an_abbrev = read[1] == Part::Flag(true);
        }
        if let Some(Part::List(all)) = field(fields, "@in-part") {
            let node = |it: &Part| {
                if let Part::Text(it) = it {
                    Some(t.back.nodes[it.ix()])
                } else {
                    None
                }
            };
            t.el.leave_fields_open.extend(all.iter().filter_map(node));
        }
        let (unnamed, printed, lacks, related, open, about) = Default::default();
        Some(Maker {
            t,
            cx,
            call,
            tactic,
            code,
            at,
            unnamed,
            printed,
            lacks,
            related,
            open,
            about,
        })
    }

    fn placed(&mut self, part: &Part) -> Option<(Cx, TmId)> {
        let (Part::Term(it, _) | Part::Written(it, _)) = part else {
            return None;
        };
        Some((self.t.cx(Shown(*it)), self.t.tm(Shown(*it))))
    }

    fn term(&mut self, part: &Part) -> Option<ShownTerm> {
        self.t.st.m.meter.probe();
        if let Part::Clipped(it, most) = part {
            let _begun = (*most <= 60).then(|| {
                self.t
                    .el
                    .printing_beginnings(crate::tactic::A_BEGINNING.max(10 * *most as usize))
            });
            return Some(self.term(it)?.clipped(*most));
        }
        let (shown, unnamed, print) = match part {
            Part::Form(how, it) if how == "@plain" => {
                return Some(self.term(&it.first()?.1)?.plain());
            }
            Part::Form(how, it) if how == "@computed" || how == "@written" => {
                let (cx, t) = self.placed(&it.first()?.1)?;
                let (shown, unnamed, print) = self.t.el.shown_tm(&cx, self.t.st, t);
                (
                    shown,
                    unnamed,
                    Some(Printed {
                        told_computed: how == "@computed",
                        ..print
                    }),
                )
            }
            Part::Form(how, it) => {
                let (cx, t) = self.placed(&it.first()?.1)?;
                let v = cx.k.eval(self.t.st, t);
                let v = if how == "@head" {
                    self.t.st.head_in_a_share(v)
                } else {
                    v
                };
                self.t.el.shown_val(&cx, self.t.st, &v, true)
            }
            Part::Term(it, _) => {
                let (cx, v) = (self.t.cx(Shown(*it)), self.t.val(Shown(*it)));
                let (shown, unnamed, _) = self.t.el.shown_val(&cx, self.t.st, &v, false);
                (shown, unnamed, None)
            }
            _ => {
                let (cx, t) = self.placed(part)?;
                let (shown, unnamed, print) = self.t.el.shown_tm(&cx, self.t.st, t);
                (shown, unnamed, Some(print))
            }
        };
        // nothing is said of names beneath a binder of the tactic's own
        let inner = if let Part::Form(_, it) = part {
            &it.first()?.1
        } else {
            part
        };
        if self.placed(inner)?.0.k.lvl() == self.cx.k.lvl() {
            self.unnamed.extend(unnamed);
        }
        print.into_iter().for_each(|it| self.printed.push(it));
        Some(ShownTerm::of(&shown))
    }

    fn whole(&self, table: u8, id: u32) -> Option<String> {
        let el = &*self.t.el;
        Some(match table {
            0 => el.def_read(DefId(id))?.name.to_string(),
            1 => el.data_read(DataId(id))?.sorts[0].name.to_string(),
            _ => el.record_read(RecordId(id))?.name.to_string(),
        })
    }

    fn as_written(&self, whole: &str) -> NamedItem {
        let el = &*self.t.el;
        match el.can_write(&self.cx, whole) {
            Some(written) => el.named_so(written, Some(whole)),
            None => el.named_as_said(whole),
        }
    }

    fn name(&mut self, part: &Part) -> Option<NamedItem> {
        let el = &*self.t.el;
        Some(match part {
            Part::Word(it) => el.named_bare(it, None),
            Part::Form(_, label) if let [(_, Part::Word(it))] = &label[..] => el.label_named(it),
            Part::Item(it) => el.named_by_its_row(GlobalId(it.0)),
            Part::Ref(table, id) => el.named_as_said(&self.whole(*table, *id)?),
            Part::Writable(table, id) => self.as_written(&self.whole(*table, *id)?),
            Part::Form(form, it)
                if let ("sort", Some(&Part::Ref(_, d)), Some(&Part::Number(_, at))) =
                    (&**form, field(it, "of"), field(it, "at")) =>
            {
                self.as_written(&el.data_read(DataId(d))?.sorts.get(at as usize)?.name)
            }
            _ => {
                let shown = self.term(part)?.part().print().into_text();
                self.t.el.named_as_shown(&shown)
            }
        })
    }

    fn quoted(&mut self, part: &Part, most: u32) -> Option<Quoted> {
        self.t.st.m.meter.probe();
        let text = match part {
            Part::Text(t) => self
                .t
                .el
                .as_a_call_writes(&self.cx, self.t.back.nodes[t.ix()].1),
            Part::Clipped(it, most) => return self.quoted(it, *most),
            Part::Word(it) => it.clone(),
            Part::Writable(..) => self.name(part)?.spelled().into(),
            Part::Form(form, _) if form == "sort" => self.name(part)?.spelled().into(),
            Part::Form(form, it)
                if let ("@field", Some(Part::List(path))) = (&**form, field(it, "path")) =>
            {
                let label = |it: &Part| match it {
                    Part::Word(it) if it.parse::<u32>().is_ok() => format!(".{it}"),
                    Part::Word(it) => format!(".{}", crate::names::written(it)),
                    _ => String::new(),
                };
                self.term(field(it, "of")?)?.part().in_a_note()
                    + &String::from_iter(path.iter().map(label))
            }
            _ => self.term(part)?.part().in_a_note(),
        };
        Some(
            self.t
                .el
                .quoted_as_kept(&crate::message::antt_syntax::clipped(&text, most as usize)),
        )
    }

    /// As a sentence writes it between backticks.
    fn said(&mut self, part: &Part) -> String {
        self.t.st.m.meter.probe();
        match part {
            Part::Number(below, n) => format!("{}{n}", if *below { "-" } else { "" }),
            Part::Wide(n) => n.to_string(),
            Part::Word(it) => it.clone(),
            Part::List(all) => {
                Vec::from_iter(all.iter().map(|it| format!("`{}`", self.said(it)))).join(", ")
            }
            Part::Item(_) | Part::Ref(..) | Part::Writable(..) => {
                self.name(part).map_or("…".into(), |it| it.spelled().into())
            }
            _ => (self
                .quoted(part, u32::MAX)
                .and_then(|it| it.text().map(String::from)))
            .unwrap_or("…".into()),
        }
    }

    fn note(&mut self, kind: NoteKind, text: String) {
        self.t.el.note_once(Note::new(self.at, kind, text));
    }

    fn refusal(&mut self, code: &str, at: Span, fields: &Fields) -> Option<ElabError> {
        self.t.st.m.meter.probe();
        if let ("derived-definitions-were-refused", Some(&Part::Ref(_, d))) =
            (code, field(fields, "sort"))
        {
            let sort = if let Some(&Part::Number(_, n)) = field(fields, "which") {
                n as u32
            } else {
                0
            };
            let (el, s) = (
                &*self.t.el,
                antt_terms::syntax::SortRef {
                    data: DataId(d),
                    sort,
                },
            );
            let name = el
                .seen
                .row_of_kernel(&[crate::elab::KernelRef::Sort(s)])?
                .name;
            let why = NotYet::of(Outstanding::WhyNothingIsDerived, el.underived(s).1.into());
            let finding = matter::depends_on_unadmitted::Finding::DerivedDefinitionsWereRefused {
                sort: el.named_bare(name, None),
                why,
            };
            return Some(el.finds_to_rest_on(at, name, || finding));
        }
        if let Some(it) = field(fields, "@is") {
            return self.held(it);
        }
        let read = (code == "omega-goal-is-not-read").then(|| of_omega::as_it_reads(self, fields));
        let fields = read.as_deref().unwrap_or(fields);
        macro_rules! of {
            ($($home:ty),+; $made:expr) => { None$(.or_else(|| Some($made(of_code::<$home>(<$home>::VARIANTS, code, fields, self)?))))+ };
        }
        if code == "omega-built-what-the-kernel-refuses" {
            let no = self.held(field(fields, "refusal")?)?.plain_words();
            return Some(ElabError::internal(
                at,
                format!(
                    "the kernel refuses a proof that `omega` has built ({no}). That is a bug in antt: please report it with the file, and prove this goal in another way"
                ),
            ));
        }
        let plugged = self
            .code
            .clone()
            .finding(code, fields, self, At(at))
            .map(|it| match (&it.kind, &it.limit) {
                (crate::elab::error::ElabErrorKind::ResourceLimit, None) => {
                    ElabError::internal(at, "a tactic's refusal does not say which limit was met")
                }
                _ => it,
            });
        let mut it = plugged
            .or_else(|| rewriting::refusal(self, code, at, fields))
            .or_else(|| {
                of!(forms::Finding, cc::Finding, grind::told::Finding, grw::Finding, omega::Finding, rw::Finding, forms::simp::Finding,
                    matter::any_tactic::Finding; |it| At(at).found(it))
            })
            .or_else(|| {
                of!(matter::rewrite_no_occurrence::Finding, matter::rewrite_needs_path::Finding, matter::cannot_infer::Finding;
                    |it| ElabError::of(at, it))
            })?;
        it.related.append(&mut self.related);
        if let Some(open) = self.open.take() {
            it = it.about(open);
        }
        let [expected, actual] =
            ["@expected", "@actual"].map(|side| Some(self.term(field(fields, side)?)?.part()));
        if expected.is_some() || actual.is_some() {
            it = it.with_sides(expected, actual);
        }
        if let Some(vain @ (Part::Term(v, _) | Part::Written(v, _))) = field(fields, "@vain")
            && let (v, Some((cx, t))) = (self.t.val(Shown(*v)), self.placed(vain))
        {
            let shown = self.t.el.shown_val(&cx, self.t.st, &v, false).0.print();
            self.t
                .el
                .look_later_for_what_it_is_stuck_on(&cx, self.t.st, at, &shown, (v, t));
        }
        for (_, more) in fields.iter().filter(|it| it.0 == "@more") {
            if let Some((code, fields)) = matter::form_of(more) {
                it = sentences::added(self, it, code, fields);
            }
        }
        search::besides(self, fields);
        field(fields, "@vain-at").inspect(|it| self.searched_in_vain(it));
        if let Some(Part::Ref(table, d)) = field(fields, "@abstract") {
            (it.related).extend(
                self.whole(*table, *d)
                    .map(|definition| Related::Abstract { definition }),
            );
        }
        if let all @ Some(_) = field(fields, "@unfold") {
            it = (self.t.el).asking_to_unfold(&self.cx, it, &definitions(all));
        }
        Some(self.guessing(it, fields))
    }

    /// Guesses what a line would open: the first of the goal's head form, the words, the call's terms and types, and what it has read.
    fn guessing(&mut self, mut it: ElabError, fields: &Fields) -> ElabError {
        let named @ Some(_) = field(fields, "@named") else {
            return it;
        };
        let goal = field(fields, "@goal").and_then(|it| self.placed(it));
        let head = goal.and_then(|(cx, t)| {
            self.t.st.within(1 << 14, |st| {
                let goal = cx.k.eval(st, t);
                let head = st.head_form(goal);
                crate::elab::shows::read_back_to_show_in(&cx.k, st, None, head, &[])
            })?
        });
        let (el, cx, mut had) = (&*self.t.el, &self.cx, Set::new());
        let shown = (it.message.found().iter()).filter_map(|it| match it {
            Said::Term(it) | Said::Clipped(it, _) => Some(items_shown(it)),
            _ => None,
        });
        let mut all = el.shut_in_terms(cx.k.theory(), head.as_slice(), |_| true);
        all.extend(shown.flatten().filter_map(|it| el.seen.definition_met(it)));
        all.extend(definitions(named));
        all.extend(definitions(field(fields, "@met")));
        // (the row first: to look at a body that is a hole would cost the refusal its record)
        let all = (all.into_iter()).filter(|&d| had.insert(d) && el.sealed_as(d).is_some());
        let all = all.filter(|&d| el.computes_under_a_line(cx, d) == Some(true));
        let all = all.filter(|&d| !el.seen.is_written_nowhere_here(d));
        let all = all.filter_map(|d| self.whole(0, d.0));
        let all = all.map(|definition| Related::Guessed { definition });
        it.related.extend(all.take(crate::elab::TRIED_AT_MOST));
        it
    }

    /// The term; if it shows nothing that is open, with the values of the lets that it names.
    fn through_lets(&mut self, part: &Part) -> Option<TmId> {
        let (cx, t) = self.placed(part)?;
        if self.t.el.holds_something_open(t) {
            return Some(t);
        }
        let v = cx.k.eval(self.t.st, t);
        Some(cx.k.quote(self.t.st, v))
    }

    fn held(&mut self, part: &Part) -> Option<ElabError> {
        match part {
            Part::No(code, at, fields) => self.refusal(code, span(*at), fields),
            Part::Open(t, what) => {
                let t = self.through_lets(t)?;
                let el = &*self.t.el;
                // (an instance is looked up once its type is known)
                use crate::elab::shows::meta::{
                    Origin,
                    Undetermined::{Level, Meta},
                };
                let waits = |it: &_| matches!(*it, Meta(m) if matches!(&el.metas.entry(m).origin, Origin::Implicit { binder, .. } if binder.instance));
                let first = el.metas.first_undetermined_in(el.terms(), t, true);
                // (a level of the entry's own text is given up with a call that a row goes past)
                let own = || {
                    let k = (self.t.made.told.level_blanks.iter())
                        .position(|it| self.at.covers(span(it.0)))?;
                    Some(Level(self.t.level_meta(k as u32)))
                };
                let open = first
                    .filter(|it| !waits(it))
                    .or(self.about)
                    .or(first)
                    .or_else(own)?;
                if let Meta(m) = open
                    && let its = self.t.as_it_waits(m)
                    && its != m
                {
                    self.t.el.metas.came_through.set(Some(its));
                }
                let refusal = self.t.el.not_fit_for_the_kernel(open, self.at, what);
                self.about = Some(open);
                Some(refusal)
            }
            _ => {
                let (cx, no) = self.denied(part)?;
                Some(self.t.el.kernel_error_in(&cx, self.t.st, no, self.at))
            }
        }
    }

    fn denied(&mut self, part: &Part) -> Option<(Cx, Denied)> {
        let Part::Kernel(t, ty) = part else {
            return None;
        };
        let ((cx, t), ty) = (self.placed(t)?, ty.map(|ty| self.t.val(Shown(ty))));
        let no = self.t.el.denied(self.t.st, &cx.k, t, ty);
        Some((cx, no))
    }

    /// Of a line or a map under its variable: the kernel's sentence, and the term, by one choice of names.
    fn of_a_line(
        &mut self,
        part: &Part,
    ) -> Option<(
        (Parts, crate::elab::error::Legend),
        forms::simp::RefusedLine,
    )> {
        let Part::Kernel(t, ty) = part else {
            return None;
        };
        let ((cx, t), ty) = (self.placed(t)?, ty.map(|ty| self.t.tm(Shown(ty))));
        (cx.k.lvl().0 == self.cx.k.lvl().0 + 1).then_some(())?;
        let of = cx.k.lookup(self.t.st, 0)?.ty;
        let a_dimension = of == Val::INTERVAL;
        let name = self.t.el.terms().name(if a_dimension { "i" } else { "r" });
        let under = self.cx.k.bind(self.t.st, name, of);
        let ty = ty.map(|ty| under.eval(self.t.st, ty));
        let no = self.t.el.denied(self.t.st, &under, t, ty);
        let asker = Asker {
            bound: &[(name, a_dimension)],
            beside: &[(1, self.t.el.as_shown(self.t.st, t))],
        };
        let (_, said, beside, bound, whose) = self
            .t
            .el
            .said_by_the_kernel_in(&self.cx, self.t.st, &no, self.at, asker);
        let beneath = Some(forms::simp::BinderOfALine {
            name: self.t.el.named_bare(bound.first()?, None),
            a_dimension,
        });
        Some((
            (said, whose),
            forms::simp::RefusedLine {
                beneath,
                shown: ShownTerm::of(beside.first()?).plain().clipped(4_000),
            },
        ))
    }

    /// Of `omega`, `grind` and `cc`, where they go by the hypotheses in reach: those that are bound as `_` are out of it.
    fn tells_of_blanks(&self, refusal: &ElabError) -> Option<matter::Added> {
        let (matter, el) = (refusal.message.matter()?, &*self.t.el);
        let by = matter.by_a_tactic().filter(|by| by.tactic().is_none())?;
        // (not where the goal's form is at fault)
        let reads_them = (by.as_a())
            .is_some_and(|it| !matches!(it, omega::Finding::GoalHasTooManyParts { .. }))
            || (by.as_a())
                .is_some_and(|it| !matches!(it, grind::told::Finding::OutsideTheFragment { .. }))
            || (by.as_a()).is_some_and(|it| !matches!(it, cc::Finding::GoalIsNoEquation { .. }));
        let call = el.call_as_written(self.call)?;
        let only = el.tactic_of(call.tactic, call.shape).2.places.first();
        (reads_them && only != Some(&crate::tactic::ONLY) && refusal.is_a_tactics_plain_no())
            .then_some(())?;
        (el.binds_a_blank(&self.cx)).then_some(matter::Added::AnArgumentIsBoundAsABlank)
    }

    /// With what is said of any call.
    fn of_the_call(self, mut refusal: ElabError, fields: &Fields) -> ElabError {
        let by = refusal.message.matter().and_then(|it| it.by_a_tactic());
        if let Some(
            matter::any_tactic::Finding::BrokeOffAtItsCeiling { .. }
            | matter::any_tactic::Finding::NestedTooDeep { .. },
        ) = by.and_then(|it| it.as_a())
        {
            refusal.in_the_call_of(|| self.t.el.named_bare(&self.tactic, None));
            return refusal;
        }
        let Some(call) = self.t.el.call_as_written(self.call) else {
            return refusal;
        };
        // (a host need not lend its term the names that its own text binds)
        let not_taken = not_taken(&refusal).filter(|_| !self.t.el.toks.minted);
        let remarks = [not_taken, self.tells_of_blanks(&refusal)];
        let (wanting, in_a_trial) = (definitions(field(fields, "@wanting")), self.t.el.in_a_trial);
        let mut refusal = (self.t.el).told_of_a_call(
            &self.cx,
            self.t.st,
            (&call, wanting),
            (refusal, self.unnamed, self.printed),
        );
        for added in remarks.into_iter().flatten().filter(|_| !in_a_trial) {
            (refusal.message).adding(|| Some(added.clone()), |message| added.apply(message));
        }
        refusal
    }
}

fn not_taken(refusal: &ElabError) -> Option<matter::Added> {
    // (one that met a count names them itself)
    let grind::told::Finding::NotLookedInto { not_taken, .. } =
        refusal.message.matter()?.by_a_tactic()?.as_a()?
    else {
        return None;
    };
    let hypotheses = Some(not_taken.hypotheses.clone()).filter(|it| !it.is_empty())?;
    Some(matter::Added::HypothesesHadNoInstance { hypotheses })
}

impl Makes for Maker<'_, '_, '_, '_, '_> {
    fn made(&mut self, part: &Part, wanted: TypeId) -> Option<Box<dyn Any>> {
        self.t.st.m.meter.probe();
        let is = |it| wanted == it;
        Some(match () {
            _ if is(TypeId::of::<ShownTerm>()) => Box::new(self.term(part)?),
            _ if is(TypeId::of::<NamedItem>()) => Box::new(self.name(part)?),
            _ if is(TypeId::of::<Quoted>()) => Box::new(self.quoted(part, u32::MAX)?),
            _ if is(TypeId::of::<HeldMessage>()) => {
                let held = self.held(part)?;
                if let Part::Open(..) = part {
                    self.related.extend(held.related.iter().cloned());
                    self.open = held.undetermined();
                }
                Box::new(held.held())
            }
            _ if is(TypeId::of::<Import>()) => forms::the_kits_line(),
            _ if is(TypeId::of::<grind::told::FailsAt>()) => Box::new(self.fails_at(part)?),
            _ if is(TypeId::of::<grind::told::TermAt>()) => Box::new(self.pair(part)?),
            _ if is(TypeId::of::<cc::ShownSides>()) => Box::new(self.sides(part)?),
            _ if is(TypeId::of::<cc::SidesApart>()) => Box::new(self.sides_apart(part)?),
            _ if is(TypeId::of::<NotYet>())
                && matches!(part, Part::Form(form, _) if form == "went-by") =>
            {
                Box::new(NotYet::of_our_tactics(
                    Outstanding::HowAProofOfCcWent,
                    self.went_by(part),
                ))
            }
            _ if is(TypeId::of::<KernelsRefusal>()) => {
                let ((cx, no), asker) = (
                    self.denied(part)?,
                    Asker {
                        bound: &[],
                        beside: &[],
                    },
                );
                let line = self.of_a_line(part).map(|it| it.0);
                let (said, whose) = line.unwrap_or_else(|| {
                    let (_, said, .., whose) = self
                        .t
                        .el
                        .said_by_the_kernel_in(&cx, self.t.st, &no, self.at, asker);
                    (said, whose)
                });
                let (sentence, (whose, places)) = (
                    NotYet::of(Outstanding::SentenceOfTheKernel, said),
                    whose.into_its_clauses(),
                );
                self.related.extend(places);
                Box::new(KernelsRefusal { sentence, whose })
            }
            _ if is(TypeId::of::<forms::simp::Searched>()) => {
                let fields = matter::form_of(part)?.1;
                let mut it: forms::simp::Searched =
                    matter::Datum::of_part(&Part::Row(fields.to_vec()), self)?;
                it.sought_what_fits = field(fields, "fitting").is_some();
                it.shows_a_call_that_was_read = it.goal.part().shows_a_call_that_was_read();
                Box::new(it)
            }
            _ if is(TypeId::of::<forms::simp::RefusedLine>()) => {
                Box::new(match (self.of_a_line(part), part) {
                    (Some(it), _) => it.1,
                    (None, Part::Kernel(t, _)) => forms::simp::RefusedLine {
                        beneath: None,
                        shown: self.term(t)?.plain().clipped(4_000),
                    },
                    _ => return None,
                })
            }
            _ if is(TypeId::of::<matter::reason::Reason>()) => {
                let (Part::Term(it, _) | Part::Written(it, _)) = part else {
                    return None;
                };
                let (cx, v) = (self.t.cx(Shown(*it)), self.t.val(Shown(*it)));
                let metas = self.t.el.shown_with_its_term(&cx, self.t.st, &v, false).1;
                let (whose, places) = self.t.el.whose(&metas).into_reason();
                self.related.extend(places);
                Box::new(whose)
            }
            _ if is(TypeId::of::<Undetermined>()) => {
                let (t, mut open) = (self.through_lets(part)?, Vec::new());
                self.t.el.metas.unsolved_in(self.t.el.terms(), t, &mut open);
                self.related.push(self.t.el.place_of(*open.first()?));
                self.open = Some(open[0]);
                Box::new(self.t.el.undetermined_as_data(open[0]))
            }
            _ if is(TypeId::of::<NotYet>()) => {
                let (code, fields) = matter::form_of(part)?;
                let (what, said) = sentences::not_yet(self, code, fields)?;
                Box::new(NotYet::of(what, Parts::from(said)))
            }
            _ if is(TypeId::of::<forms::fields::NotLookedInto>()) && *part == Part::Absent => {
                let nothing: Option<forms::fields::NotLookedInto> =
                    matter::Datum::of_part(&Part::Row(Vec::new()), self);
                Box::new(nothing?)
            }
            _ => return None,
        })
    }

    fn lacks(&mut self, field: &'static str) {
        self.lacks.push(field);
    }

    fn can_write(&self, name: &str) -> Option<String> {
        self.t.el.can_write(&self.cx, name).map(str::to_owned)
    }
}

/// The kind of the note.
pub(crate) fn kind_of_a_remark(it: &antt_tree::call::Note) -> NoteKind {
    match &*it.code {
        "chose-data" => NoteKind::TacticChoseData,
        "assumption-is-read-by-others"
        | "cc-others-read-the-proof"
        | "hlevel-is-read-by-others"
        | "reify-others-read-the-term"
        | "search-proof-is-read-by-others"
        | "stands-where-others-read"
        | "stands-where-others-may-unfold" => NoteKind::TacticReadByOthers,
        "cc-took-no-step-by"
        | "idle-entry"
        | "omega-does-not-read-this-entry"
        | "rw-made-no-use-of"
        | "rw-takes-no-iff"
        | "shut-and-idle"
        | "simp-made-no-use-of"
        | "simp-never-applied"
        | "simp-used-no-entry" => NoteKind::TacticIdleEntry,
        _ => match field(&it.parts.fields, "@kind") {
            Some(Part::Word(kind)) if kind == "read-by-others" => NoteKind::TacticReadByOthers,
            Some(Part::Word(_)) => NoteKind::TacticIdleEntry,
            _ => NoteKind::Tactic,
        },
    }
}

impl Teller<'_, '_, '_, '_> {
    pub(super) fn by_a_tactic(
        &mut self,
        answer: u32,
        open: Option<antt_tree::finding::Meta>,
    ) -> ElabError {
        use crate::elab::shows::meta::Undetermined;
        let about = open.map(|it| match it {
            antt_tree::finding::Meta::Blank(b) => Undetermined::Meta(self.meta(b)),
            antt_tree::finding::Meta::Level(k) => Undetermined::Level(self.level_meta(k)),
        });
        let (no, _) = &self.made.nos[answer as usize];
        let (at, fields, mut lacks) = (span(no.at), &no.parts.fields, Vec::new());
        let worded = Maker::of(self, at, fields).and_then(|mut by| {
            by.about = about.filter(|_| no.open.is_some());
            let refusal = by.refusal(&no.code, at, fields);
            lacks = std::mem::take(&mut by.lacks);
            let (call, named) = (by.t.el.span(by.call), by.about);
            let beside = fields.iter().filter(|it| it.0 == "@beside");
            let beside = beside.filter_map(|it| matter::Datum::of_part(&it.1, &mut by));
            let beside: Vec<matter::Added> = beside.collect();
            let mut refusal = by.of_the_call(refusal?, fields);
            for (_, added) in (0..)
                .zip(&beside)
                .filter(|(k, it)| !beside[..*k].contains(it))
            {
                (refusal.message).adding(|| Some(added.clone()), |message| added.apply(message));
            }
            Some((refusal, call, named))
        });
        let worded = worded.map(|(mut refusal, call, named)| {
            use crate::elab::error::ElabErrorKind::{RewriteNeedsPath, TacticRefused};
            let of_the_text = matches!(refusal.kind, TacticRefused | RewriteNeedsPath)
                && (no.open.is_some() || !self.made.holes.is_empty());
            if let Some(open) = about.filter(|_| !of_the_text) {
                let open = named.filter(|_| no.open.is_some()).unwrap_or(open);
                self.el
                    .asks_first_for((open, no.open.is_some()), call, &mut refusal);
                if no.open.is_none() {
                    super::said::open_too(self, &mut refusal);
                }
            }
            refusal
        });
        worded.unwrap_or_else(|| {
            let said = match field(fields, "@untold") {
                Some(_) => format!("this call gives no proof ({}). Writing out what it found met a limit: state a smaller goal, or bind what computes long as `_`", no.code),
                None => {
                    let lacks = if lacks.is_empty() { String::new() } else { format!(" (not told: {})", lacks.join(", ")) };
                    format!("this call is refused. antt could not word why, so only its code is shown: {}{lacks}", no.code)
                }
            };
            ElabError::new(words::kind(no.kind()), at, said)
        })
    }

    /// The refusal of a set's member as an entry says what the set stands for.
    pub(super) fn of_a_member(
        &mut self,
        text: antt_tree::syntax::TmId,
        mut refusal: ElabError,
    ) -> ElabError {
        use antt_tree::syntax::{Marks, Tm, TmId};
        let (tree, cx) = (self.tree, self.root());
        let member = tree.marks(text).has(Marks::BROUGHT);
        let all = (0..tree.tms()).map(TmId::new).filter(|_| member);
        for e in all.filter(|&e| matches!(tree[e], Tm::Call(_))) {
            let (arena, call) = self.back.nodes[e.ix()];
            let around = self.el.in_arena(self.arena(arena));
            if let Some(call) = self.el.call_as_written(call) {
                refusal = self.el.with_what_its_set_stands_for(&cx, &call, refusal);
            }
            self.el.back_to(around);
        }
        refusal
    }

    pub(super) fn of_a_call(&mut self, it: &antt_tree::made::Note, what: OfACall) -> Note {
        let name = |t: &Self, k: usize| crate::names::shown(&t.text(it.of[k])).into_owned();
        let said = match what {
            OfACall::Left(left) => {
                let (cx, left) = (self.cx(left), self.val(left));
                let shown = self.el.shown_val(&cx, self.st, &left, false).0;
                let whole = shown.in_a_note();
                let what = match whole.len() <= 4_000 {
                    true => format!("`{whole}`"),
                    false => format!(
                        "`{}` (cut; with `?` as that argument antt shows it as a goal, computed)",
                        shown.clipped(300).in_a_note()
                    ),
                };
                format!("`{}` rewrote the goal; its last argument is checked against what is left: {what}", name(self, 0))
            }
            OfACall::Decided(blank) => {
                let m = self.meta(blank);
                let what = self.el.describes(&self.el.metas.entry(m).origin);
                format!(
                    "a call of `{}` has fixed {what} by what it chose for its own list. Unless other text fixes it too, write it out: another choice would mean something else",
                    name(self, 0)
                )
            }
            OfACall::PassedOver => {
                "`first_of` passed over this call, which could not use its list or its goal. Write it alone to see why".into()
            }
            OfACall::NotRead => "this call is refused, so the rest of the list entry that holds it was not checked".into(),
            OfACall::BoundToAHole => format!(
                "`{}` is bound to a hole, so the call knows its type alone: if it needs the value, fill that hole first",
                name(self, 1)
            ),
        };
        Note::new(span(it.place), NoteKind::Tactic, said)
    }

    /// What an editor shows at a tactic's name.
    pub(super) fn account(&mut self, number: u32) -> Option<(String, crate::elab::Run)> {
        let (it, _) = &self.made.remarks[number as usize];
        let mut by = Maker::of(self, span(it.at), &it.parts.fields)?;
        let said = sentences::account(&mut by, &it.code, &it.parts.fields);
        Some((said, by.t.el.run_in(&by.cx, by.t.st)))
    }

    /// `it`, with the guess for the call that a limit stopped.
    pub(super) fn guessing_at_the_stop(&mut self, number: Option<u32>, it: ElabError) -> ElabError {
        let doing = number.and_then(|k| Some(&self.made.remarks.get(k as usize)?.0));
        match doing.and_then(|it| Some((Maker::of(self, span(it.at), &it.parts.fields)?, it))) {
            Some((mut by, doing)) => by.guessing(it, &doing.parts.fields),
            None => it,
        }
    }

    /// What a call was deciding when a limit stopped it, and what is told about that.
    pub(super) fn doing(&mut self, number: u32) -> Option<[String; 2]> {
        let (it, _) = self.made.remarks.get(number as usize)?;
        let (mut by, doing) = (
            Maker::of(self, span(it.at), &it.parts.fields)?,
            field(&it.parts.fields, "doing")?,
        );
        let (code, fields) = matter::form_of(doing)?;
        sentences::doing(&mut by, code, fields)
    }

    /// What a call adds to the refusal of its rest: the first that stands in its text. `reify` adds to a proof's refusal in the term that takes what it found.
    pub(super) fn advise(&mut self, told: &mut Vec<ElabError>) {
        use crate::elab::error::ElabErrorKind::{NoProofFound, TacticRefused, TypeMismatch};
        use antt_tree::syntax::{Tm, TmId};
        let tree = self.tree;
        let around = |call: Span| {
            let all = (0..tree.tms()).map(TmId::new);
            let all = all.filter(|&e| matches!(tree[e], Tm::App(..) | Tm::Let { .. }));
            let all = all.map(|e| span(tree.at(e))).filter(|it| it.covers(call));
            all.min_by_key(|it| it.end - it.start)
        };
        let of_a_proof =
            |e: &ElabError| matches!(e.kind, NoProofFound | TacticRefused | TypeMismatch);
        let mut of_an_atom = Vec::new();
        for note in &self.made.notes {
            if let antt_tree::made::NoteKind::Tactic(number) = note.kind
                && let (it, _) = &self.made.remarks[number as usize]
                && let atom = field(&it.parts.fields, "computed").filter(|_| it.code == simp::ATOMS)
                && let beside = atom.is_some_and(|it| *it != Part::Absent)
                && let Some(mut by) = Maker::of(self, span(it.at), &it.parts.fields)
                    .filter(|_| beside || it.is == Remark::Advice)
                && let call = by.t.el.span(by.call)
                && let Some(call) = if beside { around(call) } else { Some(call) }
                && let Some(k) =
                    (told.iter()).position(|e| call.covers(e.span) && (!beside || of_a_proof(e)))
                && !(beside && of_an_atom.contains(&k))
            {
                of_an_atom.extend(beside.then_some(k));
                let refusal = sentences::added(&mut by, told.remove(k), &it.code, &it.parts.fields);
                told.insert(k, refusal);
            }
        }
    }

    pub(super) fn remark(&mut self, number: u32) {
        let (it, _) = &self.made.remarks[number as usize];
        let fields = &it.parts.fields;
        let Some(mut by) = Maker::of(self, span(it.at), fields).filter(|_| it.is != Remark::Advice)
        else {
            return;
        };
        let (call, made) = (by.t.el.span(by.call), by.t.made);
        let mut refused = made
            .stop
            .iter()
            .flat_map(|it| std::iter::once(it).chain(&it.also));
        match (&*it.code, field(fields, "chosen"), field(fields, "@goal")) {
            // (what it has left is refused, perhaps for want of that entry)
            (
                "shut-and-idle" | "rw-made-no-use-of" | "rw-takes-no-iff" | "simp-made-no-use-of",
                ..,
            ) if refused.any(|no| call.covers(span(no.at)) && no.at.start != call.start) => {}
            ("chose-data", Some(Part::Written(chosen, _)), Some(Part::Term(goal, _))) => {
                let both = (by.t.tm(Shown(*chosen)), by.t.val(Shown(*goal)));
                (by.t.el).tells_of_data(&by.cx, by.t.st, (&by.tactic, by.at), both);
            }
            (code, ..) => {
                let before = by.t.el.notes.len();
                sentences::note(&mut by, code, fields);
                if code == rewriting::INTO_A_RECORD {
                    let notes = &mut by.t.el.notes;
                    let new = notes.len() - before;
                    notes.rotate_right(new);
                }
            }
        }
        if let Some(&Part::Number(_, making)) = field(fields, "@making") {
            self.el.idle.told_in(making as usize);
        }
    }

    /// What a call has left is not shown twice.
    pub(super) fn left_as_expected(&mut self, refusal: &ElabError) {
        const SAID: &str = "the type that the error shows as expected";
        let Some((plain, shown)) = refusal
            .sides
            .as_ref()
            .and_then(|it| it.expected.as_ref())
            .map(|it| (it.print().into_text(), it.in_a_note()))
        else {
            return;
        };
        let end = format!("what is left: `{shown}`");
        let its = |it: &&mut Note| {
            it.kind == NoteKind::Tactic && it.at.covers(refusal.span) && it.words().ends_with(&end)
        };
        if let Some(it) = (self.el.notes.iter_mut().find(its))
            .filter(|_| plain.len() > SAID.len() && crate::report::is_quoted_whole(&plain))
        {
            let words = it.words();
            *it = Note::new(
                it.at,
                it.kind,
                format!("{}{SAID}", &words[..words.len() - shown.len() - 2]),
            );
        }
    }

    /// A call may serve several cases, of which some use what others do not.
    pub(super) fn cases_of_calls(&mut self) {
        let calls = self
            .made
            .calls
            .iter()
            .map(|it| it.0.map(|call| call.ix() as u32));
        self.el.idle.of_the_makings(calls);
    }
}
