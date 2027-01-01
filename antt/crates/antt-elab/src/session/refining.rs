// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The core in the session: what it is asked, its door to the kernel, and what the session makes of its answer.

use super::*;
use crate::elab::termmap::outside_a_task;
use crate::trees::{lower, rows};
use crate::values::{declared::Declared as Stated, denied::Asked};
use antt_terms::globals::DefBody;
use antt_terms::syntax::{DataId, DefId, TmId};
use antt_text::door::parts;
use antt_text::names;
use antt_tree::finding::{self, KernelKind};
use antt_tree::looks::Mark;
use antt_tree::made::{About, Answer, Ask, Hole, HoleIs, Made, Mode, Part, Role, Signature, What};
use antt_values::limit::caught;

/// What the group in hand has put.
#[derive(Default)]
pub(super) struct Door {
    /// what the run evaluates with
    copy: Option<std::sync::Arc<crate::values::Loaded>>,
    /// the run is made for its recursive calls alone, and a tactic's no is passed over
    pub(super) holds_calls: bool,
    /// the run's kernel group is open
    is_open: bool,
    /// a definition may have no body: as an axiom; for its holes
    may_assume: [bool; 2],
    /// the last definition that was put is `f.@unfolding`, so the sealed `f` comes next
    held: bool,
    pub(super) took: Took,
    micros: u64,
    /// for each member of a block after the first: its kernel name, and its share of `took` and `micros`
    of_members: Vec<(String, Took, u64)>,
    of_the_first: Took,
    auxiliary: Vec<AuxReport>,
    /// `auxiliary` as it was when the kernel last refused a definition
    listed_at_a_refusal: Vec<AuxReport>,
    /// the kernel's refusals, by their numbers
    said: Vec<Refusal>,
    /// what the kernel had read when a limit last stopped it
    read_at_a_limit: antt_terms::trace::Trace,
    /// for each open mark: how many auxiliary definitions there were, and how many items had been put
    marks: Vec<(usize, usize)>,
    data: Option<(DataId, antt_terms::data::DataSig)>,
    /// [`crate::elab::Lent`]
    lent: (
        Vec<Vec<Option<ImplicitBinder>>>,
        Vec<crate::elab::decl::FormerSkeleton>,
    ),
    /// of a promise: the symbol, the holder and the constant, each with its name and what its check took
    promised: Vec<(DefId, String, TaskCost)>,
    /// the kernel's steps for projection functions and derived definitions
    generated: u64,
    /// the definitions that were given an id
    given: Vec<(DefId, String)>,
    /// what holds the body of a sealed definition
    holder: Option<DefId>,
    /// how many marks were open when a promise was kept
    kept: usize,
    /// [crate::elab::Spent::tactic_calls]
    dear_calls: Vec<crate::elab::DearCall>,
}

impl Door {
    fn keep_the_reads(&mut self, said: &Result<bool, antt_terms::Error>) {
        if let Err(no) = said
            && (no.limit).is_some_and(|it| it != antt_terms::store::Resource::Body)
        {
            self.read_at_a_limit.clone_from(no.reads());
        }
    }
}

/// Of the constructors of a group's data types, and of these.
fn implicit_places(
    tree: &antt_tree::Tree,
) -> (
    Vec<Vec<Option<ImplicitBinder>>>,
    Vec<crate::elab::decl::FormerSkeleton>,
) {
    use antt_tree::syntax::{Binder, BinderKind, DeclId, DeclKind, List, Tm};
    let add = |all: &mut Vec<_>, binders: List<Binder>| {
        for b in &tree[binders] {
            let instance = b.kind == BinderKind::Instance;
            let place = |name: &str| {
                let name = name.to_string();
                (instance || b.kind == BinderKind::Implicit)
                    .then_some(ImplicitBinder { name, instance })
            };
            all.extend(tree[b.vars].iter().map(|&x| place(tree.name(tree[x].name))));
            all.extend(b.vars.is_empty().then(|| place("_")));
        }
    };
    let along = |mut all: Vec<_>, mut ty| {
        while let Tm::Pi(binders, cod) = tree[ty] {
            add(&mut all, binders);
            ty = cod;
        }
        all
    };
    let (mut fields, mut formers) = (Vec::new(), Vec::new());
    for d in (0..tree.decls()).map(DeclId::new) {
        if let DeclKind::Data { params, ty, cons } = tree[d].kind {
            let mut all = Vec::new();
            (tree[tree.blocks].iter().map(|it| it.params).chain([params]))
                .for_each(|it| add(&mut all, it));
            formers.push((along(all, ty), Vec::new()));
            fields.extend(tree[cons].iter().map(|c| along(Vec::new(), c.ty)));
        }
    }
    (fields, formers)
}

/// Room for the trees of groups.
#[derive(Default)]
pub(crate) struct Cores {
    trees: std::sync::Mutex<Vec<antt_tree::Tree>>,
}

fn kernel_kind(kind: antt_terms::ErrorKind) -> KernelKind {
    macro_rules! alike {
        ($($k:ident)*) => { match kind { $(antt_terms::ErrorKind::$k => KernelKind::$k,)* } };
    }
    alike!(MetaInKernel UnboundVariable UnknownDefinition LevelArity LevelScope LevelTooLarge DuplicateDefinition ExpectedType
        ExpectedFunction ExpectedRecord InvalidRecordType FieldMismatch UnknownField CannotInfer TypeMismatch NotYetSupported
        InvalidSignature UnknownData ExpectedDataType ConstructorArity IndexMismatch InvalidLiteral Internal ResourceLimit
        ExpectedDimension ExpectedCofibration NotKan BoundaryMismatch ExpectedPath ExtBoundaryScope AnnotationMismatch
        CofibrationNotEntailed IllSorted InvalidSeal ExpectedVType ExpectedComposite)
}

pub(super) fn limit(it: Limit) -> finding::Limit {
    macro_rules! alike {
        ($($k:ident)*) => { match it { $(Limit::$k => finding::Limit::$k,)* } };
    }
    alike!(Steps Toil Bytes Rows Stack Ids Arena Memory Body)
}

/// The limit at which a run stopped, if it did. `Err`: it broke, and may not have handed in its reads.
pub(super) fn stopped_at(stop: &antt_tree::Finding) -> Result<Option<Limit>, ()> {
    use finding::{Internal, KernelRejected as K, Matter};
    match &stop.matter {
        Matter::KernelRejected(K::ElaborationMetALimit { met, .. }) => {
            Ok(Some(host::old_limit(*met)))
        }
        Matter::KernelRejected(K::RefusedByTheKernel { refused }) => {
            Ok(refused.limit.map(host::old_limit))
        }
        Matter::Internal(Internal::ElaborationStoppedOnAnInternalCheck { .. }) => Err(()),
        Matter::KernelRejected(K::DerivedDefinitionMetALimit { limit, .. }) => {
            Ok(limit.map(host::old_limit))
        }
        Matter::KernelRejected(K::PreparingTheDerivedDefinitionsMetALimit { limit, .. }) => {
            Ok(Some(host::old_limit(*limit)))
        }
        _ => Ok(None),
    }
}

fn members_of(group: &Scoped) -> &[Scoped] {
    match &group.kind {
        ScopedKind::Mutual(members) => members,
        _ => std::slice::from_ref(group),
    }
}

fn fields_opened(all: Option<Vec<antt_tree::made::Opened>>) -> Option<crate::scope::FieldsOpened> {
    let field = |it: antt_tree::made::Opened| crate::scope::FieldOpened {
        row: it.row.map(|g| GlobalId(g.0)),
        labels: it.labels,
        fixity: it.fixity.map(rows::old_fixity),
    };
    Some(all?.into_iter().map(field).collect())
}

/// Without the `None`s at its end, to save memory: a loaded library holds a row for each constructor.
fn to_the_last<T>(mut all: Vec<Option<T>>) -> Vec<Option<T>> {
    all.truncate(
        all.iter()
            .rposition(Option::is_some)
            .map_or(0, |last| last + 1),
    );
    all
}

/// A group with no text.
fn nothing() -> Scoped {
    Scoped {
        ast: Default::default(),
        kind: ScopedKind::Mutual(Vec::new()),
        private: false,
        sealing: Default::default(),
        levels: Vec::new(),
        modules: Vec::new(),
        fixities: Vec::new(),
        opened: Vec::new(),
    }
}

fn probes_round_a_member(tree: &antt_tree::Tree) -> Vec<Span> {
    use antt_tree::syntax::{Tm, TmId};
    let names_one = |e: &TmId| {
        let mut found = false;
        if let Tm::Hole {
            contents: Some(it), ..
        } = tree[*e]
        {
            tree.walk(it, |t| {
                found |= matches!(tree[t], Tm::Sibling(_) | Tm::Where(_));
                !found
            });
        }
        found
    };
    let all = (0..tree.tms()).map(TmId::new).filter(names_one);
    all.map(|e| crate::elab::shows::told::span(tree.at(e)))
        .collect()
}

/// A run that the core has decided.
struct Ran {
    rows: Vec<(KernelRef, crate::elab::decl::FormerSkeleton)>,
    choices: Vec<antt_tree::made::ChoiceMarks>,
    derived: Vec<crate::elab::derived::SortDerived>,
    opened: Option<crate::scope::FieldsOpened>,
    /// where a bare hole was refused, since no type is known there
    no_type_at: Option<Span>,
    /// the probes whose contents name a member of the group
    hold_calls: Vec<Span>,
    door: Door,
    figs: Figures,
    told: telling::Told,
}

fn first_place(tk: Toks<'_>, group: &Scoped) -> Span {
    let opened = names_opened(group).iter().map(|it| it.name);
    let first = group.declared_names().into_iter().chain(opened).next();
    first.map_or(Span::default(), |it| tk.span(it))
}

fn kind_of(group: &Scoped) -> crate::report::DeclKind {
    match members_of(group)[0].kind {
        ScopedKind::Data(_) => crate::report::DeclKind::Data,
        ScopedKind::Record(_) => crate::report::DeclKind::Record,
        _ => crate::report::DeclKind::Definition,
    }
}

/// It stands by its signature, which the kernel has taken.
pub(super) fn standing(kref: KernelRef) -> Assumed {
    let (took, micros) = Default::default();
    Assumed { kref, took, micros }
}

#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "it reads what the group itself has put; ids and ranks are written by name and by place in what is saved; a judgment's reads go to the recorder"
)]
impl Elaborating {
    pub(super) fn new_item(&mut self, table: antt_tree::ids::Table, whole: &str) -> (u32, u128) {
        if let ahead::Turn::OnAHand(promised, _) = &self.ahead.turn {
            let all = [promised.symbol, promised.held, promised.constant];
            if let Some(k) = promised.names().into_iter().position(|it| it == whole) {
                return (all[k].0, promised.number + k as u128);
            }
        }
        let id = self.globals.reserve(table as usize);
        if table == antt_tree::ids::Table::Def {
            self.door.given.push((DefId(id), whole.into()));
        }
        (id, self.number())
    }

    /// Gives the next definition its rank.
    fn number(&mut self) -> u128 {
        match self.ahead.turn {
            ahead::Turn::Promising(_) => {
                let which = self.door.promised.len() as u128;
                self.table.number_the_promised(&mut self.globals, which)
            }
            _ => _ = self.table.number_the_next(&mut self.globals),
        }
        self.globals.unfold_rank()
    }

    pub(super) fn mark(&mut self) -> Mark {
        self.globals.begin_group();
        let marks = &mut self.door.marks;
        marks.push((self.door.auxiliary.len(), self.globals.tail().len()));
        Mark(marks.len() as u32 - 1)
    }

    /// The mark stays open.
    pub(super) fn back_to(&mut self, Mark(mark): Mark) {
        self.close_the_marks(mark as usize);
        self.mark();
    }

    /// What the run has put from that place of the tail on is withdrawn: what the kernel read for it counts as read.
    fn what_is_withdrawn_has_read(&self, since: usize) {
        let (g, own) = (&self.globals, self.globals.tail());
        let trace = |it: &antt_terms::globals::ItemRef| match *it {
            antt_terms::globals::ItemRef::Def(d) => Some(&g.def(d)?.trace),
            antt_terms::globals::ItemRef::Data(x) => Some(&g.data(x)?.trace),
            antt_terms::globals::ItemRef::Record(r) => Some(&g.record(r)?.trace),
        };
        let all = own[since..].iter().filter_map(trace);
        let (all, hashes) = (all.flat_map(|it| &it.reads), self.table.hashes(g));
        let reads = crate::incr::of_others(hashes, all, |it| own.contains(&it));
        _ = self.recorder.kernel(hashes, &reads);
    }

    fn close_the_marks(&mut self, from: usize) {
        let since = self
            .door
            .marks
            .get(from)
            .filter(|_| from > 0)
            .map_or(0, |it| it.1);
        if since < self.globals.tail().len() && self.recorder.is_enabled() {
            self.what_is_withdrawn_has_read(since);
        }
        while self.door.marks.len() > from {
            let (auxiliary, _) = self.door.marks.pop().expect("one is open");
            self.door.auxiliary.truncate(auxiliary);
            self.globals.end_group(false);
        }
        let stands = |it: &(DefId, _, _)| self.globals.def(it.0).is_some();
        self.door.promised.retain(stands);
        if let ahead::Turn::OnAHand(promised, _) = &self.ahead.turn
            && self.door.kept > from
        {
            self.door.kept = 0;
            crate::values::take_back(&self.globals, self.door.copy.as_deref(), promised.held);
            (self.table).number_on_a_hand(&mut self.globals, promised.number, false);
        }
    }

    /// What the bodies have put since the mark is withdrawn, and the signatures that were put after it are put again.
    fn by_the_signatures_alone(
        &mut self,
        Mark(mark): Mark,
        rows: &mut [antt_tree::made::Declared],
    ) {
        use antt_tree::rows::Kernel;
        let since = &self.globals.tail()[self.door.marks[mark as usize].1..];
        let put = |row: &antt_tree::made::Declared| match row.kernel {
            Kernel::Def(d) if since.contains(&antt_terms::globals::ItemRef::Def(DefId(d))) => {
                let def = self.globals.def(DefId(d))?;
                Some((def.name.clone(), def.level_names.clone(), def.ty))
            }
            _ => None,
        };
        let put = Vec::from_iter(rows.iter().map(put));
        if put.iter().flatten().count() == since.len() {
            return;
        }
        assert!(
            self.door.may_assume[1] || put.iter().all(Option::is_none),
            "a signature stands where holes are allowed"
        );
        self.close_the_marks(mark as usize);
        for (row, put) in rows.iter_mut().zip(put) {
            let Some((name, levels, ty)) = put else {
                continue;
            };
            let levels = Vec::from_iter(levels.iter().map(|it| &**it));
            self.number();
            let cost = &mut TaskCost::default();
            let again = self
                .globals
                .add_assumed_definition_with_cost(cost, &name, &levels, ty);
            let again = self.told_here(again);
            // (the kernel has taken it before, so only a limit refuses it)
            let met = again
                .as_ref()
                .err()
                .map(|no| no.limit.map_or(Limit::Stack, Limit::of));
            met.inspect(|met| self.recorder.limit_felt(*met));
            row.kernel = again.map_or(Kernel::Unadmitted, |d| Kernel::Def(d.0));
        }
    }

    fn run_the_core(
        &mut self,
        #[cfg_attr(not(test), expect(unused_variables))] tk: Toks<'_>,
        (group, tree): (&Scoped, &antt_tree::Tree),
        mode: &Mode,
    ) -> Made {
        let at_a_limit = |met| {
            let stopped = Box::default();
            let stop = finding::KernelRejected::ElaborationMetALimit { met, stopped };
            Made {
                stop: Some(stop.at(tree[tree.root()].name.at)),
                ..Made::default()
            }
        };
        let copy = match caught(|| crate::values::loaded(&self.globals)) {
            Ok(copy) => copy,
            Err(met) => return at_a_limit(antt_refiner::limit_of(met)),
        };
        self.door.copy = Some(std::sync::Arc::clone(&copy));
        let levels =
            (0..tree.decls()).map(|d| tree[antt_tree::syntax::DeclId::new(d)].levels.len());
        self.most_levels = levels.max().unwrap_or(0);
        let crate::values::Loaded {
            session,
            idle,
            cores,
        } = &*copy;
        // (the one that this thread gave back is warm)
        let thread = std::thread::current().id();
        let mut all = cores.lock().expect("no panic");
        let own = all.iter().rposition(|it| it.0 == thread);
        let worker = own
            .map(|at| all.swap_remove(at))
            .or_else(|| all.pop())
            .map(|it| it.1);
        drop(all);
        let mut worker = worker.unwrap_or_else(|| antt_refiner::Worker::new(session));
        #[cfg_attr(not(test), expect(unused_mut))]
        let mut host = host::Host::new(self, group);
        #[cfg(test)]
        {
            let names = members_of(group)
                .iter()
                .map(|m| group_name(tk, m).to_string());
            host.declares = names.collect();
        }
        let rows = &Default::default();
        let ours = antt_tactics::Tactics {
            looks: &host,
            session,
            idle,
            rows,
        };
        let tactics = tactics::Calls::new(&host, tree, ours);
        // (a limit can be met outside the core's own catch: where a task begins, or where its reads are handed in)
        let run = || caught(|| antt_refiner::group(&mut worker, tree, &host, &tactics, mode));
        let made = match antt_terms::store::catch_resource_limit(run) {
            Ok(Ok(made)) => made,
            Ok(Err(met)) => at_a_limit(antt_refiner::limit_of(met)),
            Err(met) => at_a_limit(limit(Limit::of(met.resource))),
        };
        host.el().borrow_mut().door.dear_calls = tactics.dearest(tree);
        if made.broke.is_empty() {
            cores.lock().expect("no panic").push((thread, worker));
        }
        made
    }

    pub(super) fn put(&mut self, part: &Part) -> Answer {
        let began = std::time::Instant::now();
        let (mut cost, mut nodes) = (TaskCost::default(), Vec::new());
        // (the arena can fill wherever terms are made for the part)
        let stack = self.globals.limits().stack;
        let said = outside_a_task(stack, |_| match (&part.what, &self.ahead.turn) {
            (What::Question(_), _) => {
                let said = self.ask(part, &mut cost, &mut nodes);
                self.door.keep_the_reads(&said);
                self.told_here(said)
            }
            // (the holder's type is held to the promised one, and these two follow from it)
            (_, ahead::Turn::OnAHand(it, _))
                if let Some(k) = [0, 2].iter().position(|k| it.names()[*k] == part.name) =>
            {
                cost = it.took[k].clone();
                Ok(true)
            }
            _ => {
                #[cfg(test)]
                self.cx().fault_here(FaultAt::Decoding, &part.name);
                let holds = matches!(part.what, What::Def(Role::Holder | Role::HolderOfAForm));
                let how = [holds, std::mem::replace(&mut self.door.held, holds)];
                let shares = matches!(part.what, What::Def(_));
                #[cfg(antt_second_reading)]
                let shares =
                    shares && !crate::second_reading::acts(crate::second_reading::Flip::Share);
                let shares = (shares && !self.ahead.is_drawn()).then_some((&mut self.shares, how));
                let read = parts::read(&self.globals, &part.bytes, &part.name, shares, &mut nodes);
                let said = self.put_read(part, read.expect("the core puts parts"), &mut cost);
                self.door.keep_the_reads(&said);
                let (fields, formers) = &self.door.lent;
                self.told_here_of(said, crate::elab::Lent { fields, formers })
            }
        });
        let said = said.and_then(|it| it);
        #[cfg(test)]
        let said = match self.cx().faulted(FaultAt::Door, &part.name) {
            true => Err(Refusal::new(
                antt_terms::ErrorKind::TypeMismatch,
                "a test's refusal",
            )),
            false => said,
        };
        match part.what {
            What::Def(Role::Projection | Role::Derived) => self.door.generated += cost.steps,
            _ => self.door.took = self.door.took.and(&cost),
        }
        let micros = began.elapsed().as_micros() as u64;
        self.door.micros += micros;
        let its = |it: &&mut (String, _, _)| {
            (part.name.strip_prefix(&it.0))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        };
        match self.door.of_members.iter_mut().find(its) {
            Some((_, took, all)) => (*took, *all) = (took.and(&cost), *all + micros),
            None => self.door.of_the_first = self.door.of_the_first.and(&cost),
        }
        // (a tactic goes on from a no, whose reads are listed)
        // (and nothing goes on from the audit's question, whatever the answer; that build takes a tactic's for one too, and the other builds hold what is cached after those)
        let audits =
            cfg!(antt_audit_comparisons) && matches!(part.what, What::Question(About::Proof));
        if !audits
            && !matches!(
                (&said, &part.what),
                (Ok(true), _) | (_, What::Question(About::Proof))
            )
        {
            self.recorder.keep_no_refusal();
        }
        match said {
            Ok(true) => Answer::Yes,
            Ok(false) => Answer::Differ,
            Err(mut no) => {
                if no.kind == antt_terms::ErrorKind::UnknownDefinition
                    && !audits
                    && self.names_what_is_not_in_view(part, &nodes)
                {
                    (no.kind, no.limit) = (
                        antt_terms::ErrorKind::ResourceLimit,
                        Some(antt_terms::store::Resource::Body),
                    );
                }
                if let What::Def(role) = part.what {
                    let mut listed = self.door.auxiliary.clone();
                    self.print_the_auxiliaries(listed.iter_mut(), || self.place_here());
                    self.door.listed_at_a_refusal = listed;
                    let again = no.kind == antt_terms::ErrorKind::DuplicateDefinition;
                    let helper = cuts(&part.name)
                        .next()
                        .filter(|it| !matches!(it.1, names::Made::Symbol(_)));
                    if let (true, Some((of, ..))) = (again && role != Role::Declared, helper) {
                        let of = crate::names::shown(self.table.home.short(of));
                        no.message = format!("`{of}` is declared twice: rename or remove one");
                    }
                }
                // (the author has not seen the name of what holds the body)
                if let (What::Def(Role::Holder), Some(its)) =
                    (&part.what, MadeSegment::Unfolding.above(&part.name))
                {
                    no.message = no
                        .message
                        .replace(&format!("`{}`", part.name), &format!("`{its}`"));
                }
                let told = finding::Said(self.door.said.len() as u32);
                let (kind, met) = (no.kind, no.limit);
                let named = |it: &&(u32, _)| nodes.get(it.0 as usize) == no.term.as_ref();
                let at = part.places.iter().find(named).map(|it| it.1);
                self.door.said.push(no);
                match met {
                    Some(met) => {
                        // (another run of the group may yet be admitted)
                        if !audits {
                            self.recorder.a_run_stopped_at(Limit::of(met));
                        }
                        Answer::Limit(limit(Limit::of(met)), told)
                    }
                    None => Answer::No(kernel_kind(kind), told, at),
                }
            }
        }
    }

    /// Of a check by the kernel that a limit stopped: the definitions that it had unfolded and whose bodies hold a recursion, five at most, those whose first unfolding came last. It counts nothing by definition.
    /// The search is bounded, for each definition and for all.
    pub(super) fn what_the_kernel_unfolded(&self) -> String {
        use antt_terms::globals::ItemRef;
        use antt_terms::trace::{Read, ReadKind};
        const HOLD: &str = "whose bodies as compiled hold a recursion";
        const LOOKS: [usize; 2] = [50_000, 400_000];
        let seen = crate::elab::seen::Seen::new(&self.table, &self.globals, &self.recorder);
        let body = |it: &Read| match (it.kind, it.item()) {
            (ReadKind::Body, ItemRef::Def(d)) => Some(d),
            _ => None,
        };
        let bodies = || self.door.read_at_a_limit.reads.iter().filter_map(body);
        let (read, mut all) = (bodies().collect(), Vec::<String>::new());
        let [at_one, mut left] = LOOKS;
        for d in bodies().rev() {
            if all.len() > 5 || left == 0 {
                break;
            }
            let looks = std::cell::Cell::new(at_one);
            if let Some(whole) = seen.def_read(d).map(|it| it.name)
                && !whole.starts_with(NATIVE_MODULE_PREFIX)
                && !crate::elab::seen::is_a_part(whole)
                && ![".below", ".rec_below"]
                    .iter()
                    .any(|it| seen.is_a_data_types(whole, it))
                && seen.recurses(d, &read, &looks)
            {
                // (what holds a function's body goes by the function's name)
                let function = |it| cuts(it).next().map_or(it, |it| it.0);
                let (its, of) = (|it| crate::names::shown(function(it)), function(whole));
                let of = match (seen.definition_met(of), seen.texts(of).next()) {
                    (Some(it), _) if seen.is_written_nowhere_here(it) => seen.out_of_reach_mark(of),
                    (_, Some(here)) => its(here).into(),
                    _ => crate::names::shown(&seen.short_or_through(of)).into(),
                };
                let name = match cuts(whole).filter(|it| it.1 == names::Made::Where).last() {
                    Some((.., own)) => {
                        format!("`{}` (in a `where` block of `{of}`)", its(&own[1..]))
                    }
                    None => format!("`{of}`"),
                };
                if !all.contains(&name) {
                    all.push(name);
                }
            }
            left = left.saturating_sub(at_one - looks.get());
        }
        let (n, mut last) = (all.len(), Vec::from_iter(all.into_iter().take(5).rev()));
        let Some(end) = last.pop() else {
            return String::new();
        };
        let said = match n {
            1 => format!("{end}, whose body as compiled holds a recursion"),
            ..=5 => format!("{} and {end}, {HOLD}", last.join(", ")),
            _ => format!(
                "more than five definitions {HOLD}, last {} and {end}",
                last.join(", ")
            ),
        };
        format!(" — the kernel had unfolded {said}")
    }

    /// The kernel does not know a definition that the part names. If it is another group's, it lies in a body that another thread has checked and
    /// not yet published, and the run stops as at a body that has not come.
    #[cold]
    fn names_what_is_not_in_view(&self, part: &Part, nodes: &[TmId]) -> bool {
        use antt_terms::syntax::Tm;
        let gone = |t: &TmId| match self.globals.terms().get(*t) {
            Tm::Def(d, _) | Tm::CofSym(d) if self.globals.def(d).is_none() => Some(d),
            _ => None,
        };
        let gone = nodes.iter().find_map(gone);
        if let Some((_, name)) = self.door.given.iter().find(|it| Some(it.0) == gone) {
            panic!(
                "what antt made for the kernel ({:?} `{}`) names `{name}`, which it has withdrawn or never handed over",
                part.what, part.name
            );
        }
        gone.is_some()
    }

    fn put_definition(
        &mut self,
        (part, id, levels): (&Part, u32, &[&str]),
        (kind, ty, body): (u8, TmId, Option<TmId>),
        cost: &mut TaskCost,
    ) -> Result<Option<DefId>, antt_terms::Error> {
        match &self.ahead.turn {
            ahead::Turn::OnAHand(promised, _) if id == promised.held.0 => {
                assert_eq!(kind, 0, "a promise is kept by a body");
                let number = promised.number;
                self.globals.set_unfold_rank(number + 1);
                let kept = self.globals.keep(cost, ty, body);
                self.ahead.type_was_not_taken |= kept.is_err() && *cost == TaskCost::default();
                (self.table).number_on_a_hand(&mut self.globals, number, true);
                self.door.kept = self.door.marks.len();
                let asked = Asked::Def(&part.name, ty, body);
                return kept
                    .map(Some)
                    .map_err(|no| self.in_words(part, no, levels, asked));
            }
            _ => {}
        }
        let name = &*part.name;
        let may = match (kind, &part.what) {
            (1, What::Def(Role::Declared)) => self.door.may_assume[0],
            (1, What::Def(role)) => *role == Role::Assumed && self.door.may_assume[1],
            (4, _) => matches!(self.ahead.turn, ahead::Turn::Promising(_)),
            _ => true,
        };
        assert!(
            may && name.starts_with(&*self.kernel_prefix),
            "internal error: `{name}` was to be admitted with no body, or in another module; this is a bug in antt: please report this"
        );
        self.number();
        let g = &mut self.globals;
        g.next_is(0, id);
        let d = match (kind, body) {
            (0, Some(body)) => g.add_definition_with_cost(cost, name, levels, ty, body),
            (1, _) => g.add_assumed_definition_with_cost(cost, name, levels, ty),
            (2, _) => g.add_sealed_definition(cost, name, levels, ty),
            (3, _) => g.add_symbol(cost, name, ty),
            _ => g.add_owing(cost, name, levels, ty),
        };
        let asked = Asked::Def(name, ty, body.filter(|_| kind == 0));
        let d = d.map_err(|no| self.in_words(part, no, levels, asked))?;
        if let ahead::Turn::Promising(_) = self.ahead.turn {
            (self.door.promised).push((d, name.into(), cost.clone()));
        }
        Ok(Some(d))
    }

    /// The kernel's no of what it was `asked`, with the place and the words that the rules give on values, if the part wants them.
    #[cold]
    fn in_words(
        &self,
        part: &Part,
        no: antt_terms::Error,
        levels: &[&str],
        asked: Asked<'_>,
    ) -> antt_terms::Error {
        use crate::values::read::Reader;
        use antt_terms::error::Part::Words;
        use antt_terms::store::{Limits, Resource::Body};
        if !no.is_unworded() {
            return no;
        }
        let plain = format!("the kernel refuses this ({:?})", no.kind);
        if !part.worded {
            return no.worded(vec![Words(plain)], None);
        }
        let seen = crate::elab::seen::Seen::new(&self.table, &self.globals, &self.recorder);
        let limits = self.globals.limits();
        let limits = match asked {
            Asked::Declared(..) => limits,
            _ => limits.with_max_steps(limits.max_steps.min(Limits::STEPS_FOR_WORDS)),
        };
        let levels = Vec::from_iter(levels.iter().map(|&it| it.into()));
        let find = |r: &mut Reader<'_, '_>| r.refusal_of(no.kind, &levels, asked);
        let ended = crate::values::to_be_shown(seen, limits, find);
        let why = match ended.found {
            Ok(Some(found)) => return no.as_found(found),
            Err(Some(met)) if met.resource == Body => {
                return antt_terms::globals::limit_error(met);
            }
            // (it may say what scope and shape tell)
            _ if matches!(asked, Asked::Declared(..)) => return no,
            Err(Some(_)) => "to say where would take too long",
            _ => "antt could not say where",
        };
        no.worded(vec![Words(format!("{plain}, and {why}"))], None)
    }

    fn declared_in_words(
        &self,
        part: &Part,
        no: antt_terms::Error,
        it: Stated<'_>,
    ) -> antt_terms::Error {
        self.in_words(part, no, &[], Asked::Declared(it, self.globals.limits()))
    }

    fn ask(
        &mut self,
        part: &Part,
        cost: &mut TaskCost,
        nodes: &mut Vec<TmId>,
    ) -> Result<bool, antt_terms::Error> {
        use antt_terms::store::Resource::Body;
        let said = self.globals.judge_written(cost, &part.bytes);
        let said = said.map_err(|no| {
            let internal = no.kind == antt_terms::ErrorKind::Internal;
            if !(no.is_unworded() && (part.worded || internal)) {
                return no;
            }
            let read = parts::read(&self.globals, &part.bytes, "", None, nodes);
            let Some(parts::Part::Judge(_, levels, statement)) = read else {
                panic!("the part is not what it is said to be")
            };
            // (of terms that are handed over, the door says what is wrong with their form, or names what is not in view)
            let by_form = !crate::values::denied::may_tell(no.kind);
            let final_terms = !nodes.iter().any(|it| it.is_scratch());
            match (by_form && final_terms).then(|| self.globals.judge(&levels, statement)) {
                Some(Err(found))
                    if !found.is_unworded() && matches!(found.limit, None | Some(Body)) =>
                {
                    no.as_found(found)
                }
                _ => self.in_words(part, no, &levels, Asked::Judge(statement)),
            }
        })?;
        let (Ok(reads) | Err(reads)) = &said;
        let listed = (self.recorder).kernel(self.table.hashes(&self.globals), reads);
        listed.map_err(antt_terms::globals::limit_error)?;
        Ok(said.is_ok())
    }

    fn put_read(
        &mut self,
        part: &Part,
        read: parts::Part<'_>,
        cost: &mut TaskCost,
    ) -> Result<bool, antt_terms::Error> {
        self.globals.set_home(self.kernel_prefix.len());
        match (&part.what, read) {
            (
                &What::Def(role),
                parts::Part::Def {
                    id,
                    levels,
                    kind,
                    ty,
                    body,
                    ..
                },
            ) => {
                let head = (part, id, &levels[..]);
                let put = self.put_definition(head, (kind, ty, body), cost)?;
                let Some(def) = put.and_then(|d| self.globals.def(d)) else {
                    return Ok(true);
                };
                if role == Role::Holder {
                    self.door.holder = put;
                }
                let short = part
                    .name
                    .strip_prefix(&*self.kernel_prefix)
                    .unwrap_or(&part.name);
                let of = cuts(short).next().map_or(short, |it| it.0);
                let own = (cuts(short).find(|it| it.1 == names::Made::Where))
                    .map_or(short, |it| &it.2[1..]);
                let said = match role {
                    Role::Where => {
                        format!("the `where`-bound function `{}`", crate::names::shown(own))
                    }
                    Role::Shared => format!(
                        "a part of what `{}` was compiled to, kept as a definition of its own because several places refer to it",
                        crate::names::shown(of)
                    ),
                    _ => String::new(),
                };
                let (what, body): (&str, Words) = match role {
                    Role::Declared | Role::Assumed | Role::Symbol => return Ok(true),
                    Role::Projection | Role::Derived | Role::Clauses => return Ok(true),
                    Role::Holder => (AuxReport::THE_BODY, AuxReport::AS_WRITTEN.into()),
                    Role::Twin => (AuxReport::THE_TWIN, AuxReport::AS_WRITTEN.into()),
                    Role::Where | Role::Shared => (&said, self.unprinted()),
                    Role::Call => ("a tactic's call", AuxReport::OF_A_CALL.into()),
                    Role::HolderOfAForm => (AuxReport::THE_FORM, AuxReport::AFTER_IN.into()),
                    Role::Form => (AuxReport::THE_FORMS_CONSTANT, "".into()),
                };
                self.door.auxiliary.push(AuxReport {
                    name: def.name.clone(),
                    what: what.to_string().into(),
                    ty: self.unprinted(),
                    body,
                });
            }
            (What::Data(sorts, cons), parts::Part::Data(id, mut sig)) => {
                assert_eq!(
                    (sig.sorts.len(), sig.cons.len()),
                    (sorts.len(), cons.len()),
                    "a name for each"
                );
                (sig.sorts.iter_mut().zip(sorts)).for_each(|(s, name)| s.name.clone_from(name));
                (sig.cons.iter_mut().zip(cons)).for_each(|(c, name)| c.name.clone_from(name));
                self.globals.next_is(1, id);
                let added = self.globals.add_data_with_cost(cost, &sig);
                let its = Stated::Data(antt_terms::syntax::DataId(id), &sig);
                let id = added.map_err(|no| self.declared_in_words(part, no, its))?;
                self.door.data = Some((id, sig));
            }
            (What::Record, parts::Part::Record(id, sig)) => {
                self.globals.next_is(2, id);
                let added = self.globals.add_record_with_cost(cost, &sig);
                added.map_err(|no| self.declared_in_words(part, no, Stated::Record(&sig)))?;
            }
            _ => panic!("the part is not what it is said to be"),
        }
        Ok(true)
    }

    /// Elaborates the group, hands it to the kernel, enters its names and reports it.
    #[inline(never)]
    pub(super) fn elaborate(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        (group, declared): (&Scoped, &Declared),
        enter: &mut Enter<'_>,
    ) {
        let ask = match self.ahead.turn {
            _ if declared.ahead => Ask::UpToTheOpen,
            ahead::Turn::Promising(_) => Ask::Statement,
            _ => Ask::Whole,
        };
        let mut probes = Probes::of(&[group]);
        let functions = matches!(members_of(group)[0].kind, ScopedKind::Function { .. });
        let judges = functions && ask == Ask::Whole && !probes.at.is_empty();
        #[cfg(antt_second_reading)]
        let alone = self.read_alone(tk, (group, ask));
        let mut ran = match judges {
            true => self.with_bare_probes((tk, group), &mut probes, None).1,
            false => self.run(tk, group, ask, self.allow_holes),
        };
        #[cfg(antt_second_reading)]
        self.read_without_flips(tk, (group, ask), &mut ran, alone);
        if judges {
            self.judge_by_the_core(tk, scope, group, &mut probes, &mut ran);
        }
        if let ScopedKind::Mutual(_) = group.kind {
            declared.was_ahead(tk, group);
        }
        self.take(tk, scope, (group, ask), ran, enter);
    }

    /// A function's signature, read with no body in sight, or why it is refused so. (Not one with an `unfold … in`, whose constants are its run's.)
    #[cfg(antt_second_reading)]
    fn read_alone(
        &mut self,
        tk: Toks<'_>,
        (group, ask): (&Scoped, Ask),
    ) -> Option<Result<TmId, Option<ElabError>>> {
        use crate::second_reading::{Flip, acts};
        let ScopedKind::Function { ty, .. } = group.kind else {
            return None;
        };
        let headers = group.modules.iter().flat_map(|it| &it.1).map(|b| b.ty);
        let plain = group
            .ast
            .unfolded_below(&Vec::from_iter(headers.chain([ty])))
            .is_empty();
        (ask == Ask::Whole && plain && !group.sealing.bundle && acts(Flip::Alone)).then_some(())?;
        self.globals.begin_group();
        let alone = self.signature_by_the_core(tk, group);
        let pretype = |e: &ElabError| {
            (e.message.matter()).is_some_and(|it| it.code() == "type-of-an-axiom-is-a-pretype")
        };
        let read = match alone.kernel {
            KernelRef::Def(d) => Some(Ok(self.globals.def(d).expect("admitted").ty)),
            // (an `abbrev` may leave levels to its body)
            _ if !group.sealing.opaque && alone.report.errors.is_empty() => None,
            // (only a definition may have a pretype)
            _ if alone.report.errors.iter().any(pretype) => None,
            _ => Some(Err(alone.report.errors.first().cloned())),
        };
        self.globals.end_group(false);
        read
    }

    /// If only a run without the flips ends clean, that one is kept, so that one fall does not hide what rests on it.
    #[cfg(antt_second_reading)]
    fn read_without_flips(
        &mut self,
        tk: Toks<'_>,
        (group, ask): (&Scoped, Ask),
        kept: &mut Ran,
        alone: Option<Result<TmId, Option<ElabError>>>,
    ) {
        use crate::second_reading as second;
        let clean = |it: &Ran| it.told.result.is_ok() && it.told.unsolved.is_empty();
        let first = &members_of(group)[0];
        let name = self.cx().kernel_name(&group_name(tk, first));
        if !clean(kept)
            && second::some_act_in_a_run()
            && matches!(first.kind, ScopedKind::Function { .. })
        {
            let turned = std::mem::replace(
                kept,
                second::without(|| self.run(tk, group, ask, self.allow_holes)),
            );
            if clean(kept) {
                second::fell(&name, turned.told.result.as_ref().err());
            }
        }
        match (alone, kept.rows.first().map(|it| it.0)) {
            (Some(Ok(ty)), Some(KernelRef::Def(d) | KernelRef::Sealed(d))) => {
                second::alone(&self.globals, d, ty)
            }
            (Some(Err(why)), Some(KernelRef::Def(_) | KernelRef::Sealed(_)))
                if kept.told.goals.is_empty() =>
            {
                second::fell(&name, why.as_ref())
            }
            _ => {}
        }
    }

    /// A function's group through the core and the kernel's door; nothing is entered or reported.
    pub(super) fn function_by_the_core(&mut self, tk: Toks<'_>, group: &Scoped) -> FunctionOutcome {
        let ran = self.run(tk, group, Ask::Whole, self.allow_holes);
        self.outcome(tk, group, ran)
    }

    /// The function by its signature alone, as a definition with no body.
    pub(super) fn signature_by_the_core(
        &mut self,
        tk: Toks<'_>,
        group: &Scoped,
    ) -> FunctionOutcome {
        #[cfg(not(antt_second_reading))]
        assert!(
            self.allow_holes,
            "a signature stands where holes are allowed"
        );
        let mut alone = group.clone();
        alone.sealing = crate::scope::Sealing {
            opaque: true,
            axiom: true,
            ..Default::default()
        };
        if let ScopedKind::Function { clauses, .. } = &mut alone.kind {
            clauses.clear();
        }
        let ran = self.run_as(tk, &alone, Ask::Whole, false, true);
        self.outcome(tk, &alone, ran)
    }

    /// The run in which each probe but `filled` is a bare hole, unless no type is known there: then its contents are part of the text.
    fn with_bare_probes(
        &mut self,
        (tk, group): (Toks<'_>, &Scoped),
        probes: &mut Probes,
        filled: Option<Span>,
    ) -> (Scoped, Ran) {
        let (mut before, room) = (
            DeclSteps::default(),
            self.whole_types.as_ref().map(|it| it.left()),
        );
        loop {
            let copy = probes.taken(group, filled);
            let mut ran = self.run(tk, &copy, Ask::Whole, false);
            ran.figs.steps.and_those_of(before);
            let wanted = |at: &Span| probes.at.contains(at) && !probes.synthesized.contains(at);
            let Some(at) = ran.no_type_at.filter(wanted) else {
                return (copy, ran);
            };
            probes.synthesized.push(at);
            before = ran.figs.steps;
            (self.whole_types.iter().zip(room)).for_each(|(whole, room)| whole.set_left(room));
        }
    }

    /// What the probes of a function or a block ask is answered; then it stands by its signature if it may.
    fn judge_by_the_core(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
        probes: &mut Probes,
        ran: &mut Ran,
    ) {
        let a_block = matches!(group.kind, ScopedKind::Mutual(_));
        let built = &mut ran.told;
        // (contents that gave the type are part of the text, and a recursive call in them is judged with them in place)
        for &at in &ran.hold_calls {
            if built.result.is_err() {
                break;
            }
            self.begin_unit();
            self.door.holds_calls = true;
            let again = self.with_bare_probes((tk, group), probes, Some(at)).1;
            self.door.holds_calls = false;
            self.close_unit(false);
            ran.figs.steps.and_those_of(again.figs.steps);
            match again.told.result {
                Err(no) if no.kind != ElabErrorKind::NotStructural && no.blames_the_text() => {}
                Err(no) => {
                    (built.goals.iter_mut()).for_each(|g| g.met_before_a_stop = no.at_a_limit());
                    built.result = Err(no);
                }
                Ok(_) => {}
            }
        }
        let what = if a_block {
            "`mutual` block"
        } else {
            "declaration"
        };
        let refused = built.result.as_ref().err();
        if refused.is_some_and(|no| !no.blames_the_text()) {
            return probes.note_the_unjudged(Some(what), &built.goals, &mut built.notes);
        }
        let refused = refused.map(|_| what);
        let mut goals = std::mem::take(&mut built.goals);
        let judged = self.judge_the_probes(
            (probes, refused),
            &mut goals,
            &built.unsolved,
            &mut built.notes,
            &mut built.info,
            &mut ran.figs,
            |this, probes, at| {
                let (copy, ran) = this.with_bare_probes((tk, group), probes, Some(at));
                if !a_block {
                    let outcome = this.outcome(tk, &copy, ran);
                    return (outcome.report, outcome.info);
                }
                let (from, types) = (this.decls.len(), this.info.len());
                let mut nowhere =
                    |_: &mut GlobalTable, _: &mut Table, _, _, _, _, _| GlobalId(u32::MAX);
                this.take(tk, scope, (&copy, Ask::Whole), ran, &mut nowhere);
                let mut all = this.decls.split_off(from);
                let leads = (all.iter().position(|it| !it.errors.is_empty())).unwrap_or(0);
                let mut report = all.remove(leads);
                for m in all {
                    report.steps.and_those_of(m.steps);
                    report.memory.and_that_of(m.memory);
                    report.counters.and_the_time_of(m.counters);
                    report.note_each(m.noted);
                    report.goals.extend(m.goals);
                    report.obligations.extend(m.obligations);
                }
                (report, this.info.split_off(types))
            },
        );
        match judged {
            Ok(()) => built.goals = goals,
            Err(bug) => built.result = Err(bug),
        }
        // (as any sketch stands: the run that was told has put nothing)
        if self.allow_holes && built.result.is_ok() && !built.goals.is_empty() {
            let room = self.whole_types.as_ref().map(|room| room.left());
            let again = self.run(tk, &probes.taken(group, None), Ask::Whole, true);
            (self.whole_types.iter().zip(room)).for_each(|(whole, room)| whole.set_left(room));
            ran.figs.steps.and_those_of(again.figs.steps);
            ran.figs.memory.and_that_of(again.figs.memory);
            ran.figs.pending.signature = again.figs.pending.signature;
            built.auxiliary = again.told.auxiliary;
            match again.told.result {
                Ok(_) => (ran.rows, ran.door) = (again.rows, again.door),
                Err(no) => {
                    (built.goals.iter_mut()).for_each(|g| g.met_before_a_stop = no.at_a_limit());
                    built.result = Err(no);
                }
            }
        }
    }

    /// One run, told. What it has put stays unless it was refused. A panic in it refuses the group.
    fn run(&mut self, tk: Toks<'_>, group: &Scoped, ask: Ask, allow_holes: bool) -> Ran {
        self.run_as(tk, group, ask, allow_holes, false)
    }

    fn run_as(
        &mut self,
        tk: Toks<'_>,
        group: &Scoped,
        ask: Ask,
        allow_holes: bool,
        signature_recovery: bool,
    ) -> Ran {
        let around = std::mem::take(&mut self.door);
        self.door.holds_calls = around.holds_calls;
        let run = || self.run_or_break(tk, group, ask, allow_holes, signature_recovery);
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run));
        let ran = ran.unwrap_or_else(|unwound| {
            let stopped = self.stopped_by_unwinding(unwound);
            self.close_the_marks(0);
            if self.door.is_open {
                self.globals.end_group(false);
            }
            if let ahead::Turn::OnAHand(promised, _) = &self.ahead.turn {
                (self.table).number_on_a_hand(&mut self.globals, promised.number, false);
            }
            let (mut figs, at) = (Figures::default(), first_place(tk, group));
            figs.pending.kind = kind_of(group);
            let told = telling::broke_down(tk, at, stopped, telling::nothing());
            let (rows, choices, derived, opened, no_type_at, hold_calls, door) = Default::default();
            Ran {
                rows,
                choices,
                derived,
                opened,
                no_type_at,
                hold_calls,
                door,
                figs,
                told,
            }
        });
        self.door = around;
        ran
    }

    /// A full arena, which the next group would meet too, unwinds further.
    fn stopped_by_unwinding(&self, payload: Box<dyn std::any::Any + Send>) -> TaskStopped {
        use antt_terms::store::{Resource, ResourceLimitExceeded};
        let limits = self.globals.limits();
        let of_the_core =
            (payload.downcast_ref()).map(|it| crate::values::met(*it, limits, (0, 0)));
        match of_the_core.or(payload.downcast_ref::<ResourceLimitExceeded>().copied()) {
            Some(met) if matches!(met.resource, Resource::TermArena(_)) => {
                std::panic::resume_unwind(payload)
            }
            Some(met) => {
                self.recorder.limit_felt(Limit::of(met.resource));
                let refusal = Refusal::of_words(antt_terms::globals::limit_error(met));
                TaskStopped::Limit(refusal, met.into())
            }
            None => {
                let what = bug_sentence(payload).expect("no limit");
                self.cx().caught(ItsOwnRun, &what);
                TaskStopped::Bug(what)
            }
        }
    }

    fn run_or_break(
        &mut self,
        tk: Toks<'_>,
        group: &Scoped,
        ask: Ask,
        allow_holes: bool,
        signature_recovery: bool,
    ) -> Ran {
        let caught_before = self.caught.borrow().len();
        let fillings = match self.gather {
            // (a group that may have a record does not touch it)
            Gather::Fillings(at) if self.pack.is_none() => Some(lower::place(at)),
            _ => None,
        };
        let shown = self.note_types || fillings.is_some();
        let (members, limits) = (members_of(group), self.globals.limits());
        let common = std::sync::Arc::clone(&self.table.common);
        let trees = || common.cores.trees.lock().expect("no panic");
        let mut tree = trees().pop().unwrap_or_default();
        #[cfg(test)]
        self.cx()
            .fault_here(FaultAt::Lowering, &group_name(tk, group));
        let (back, lowered) = lower::lower(tk, group, limits.stack, &mut tree);
        let mut mode = Mode {
            ask,
            allow_holes,
            signature_recovery,
            hovers: shown && ask == Ask::Whole,
            asked: antt_tree::made::Asked {
                within: self.table.types_within.map(lower::place),
                terms_over: (self.table.normal_form_of).map(|it| lower::place(it.tokens)),
                fillings,
                goals: !self.table.parts_of_the_goal.is_empty(),
                work: if self.whole_types.is_some() {
                    1 << 28
                } else {
                    0
                },
            },
            advice: !(group.sealing.no_help || self.no_advice),
            probe: (self.judging_a_probe).map(|(at, notes)| (lower::place(at), notes)),
            steps: limits.max_steps.min(self.in_a_trial.unwrap_or(u64::MAX)),
            bytes: limits.max_bytes,
            floor: limits.stack.floor(),
        };
        let named = |m: &Scoped| {
            (
                self.cx().kernel_name(tk.text(m.declared_names()[0])),
                Took::default(),
                0,
            )
        };
        self.door.of_members = members.iter().skip(1).map(named).collect();
        self.door.may_assume = [group.sealing.axiom, allow_holes && self.allow_holes];
        self.door.lent = if lowered.is_ok() {
            implicit_places(&tree)
        } else {
            Default::default()
        };
        let began = std::time::Instant::now();
        let mut unrecorded = Vec::new();
        self.globals.begin_group();
        self.door.is_open = true;
        let made = match lowered {
            Ok(()) => match self.run_the_core(tk, (group, &tree), &mode) {
                // (no verdict turns on whether an editor is watching)
                watched if mode.hovers && !watched.broke.is_empty() => {
                    self.close_the_marks(0);
                    mode.hovers = false;
                    let made = self.run_the_core(tk, (group, &tree), &mode);
                    unrecorded.extend(watched.broke.into_iter().filter(|_| made.broke.is_empty()));
                    made
                }
                made => made,
            },
            Err(why) => Made {
                stop: Some(why.refusal(tree[tree.root()].name.at)),
                ..Made::default()
            },
        };
        let mut made = made;
        #[cfg(test)]
        if self.cx().faulted(FaultAt::Telling, &group_name(tk, group)) {
            made.told = Default::default();
        }
        #[cfg(test)]
        if self
            .cx()
            .faulted(FaultAt::TellingAtALimit, &group_name(tk, group))
        {
            (made.told, made.shown) = Default::default();
            made.untold = Some(Some(finding::Limit::Stack));
        }
        (made.broke.iter()).for_each(|it| self.cx().caught(ItsOwnRun, it));
        #[cfg(test)]
        if self.cx().faulted(FaultAt::Holding, &group_name(tk, group)) {
            made.hold_broke = Some("(a test's fault)".into());
        }
        if let Some(what) = made.hold_broke.take() {
            self.lists_a_harmless_panic(group_name(tk, group), what);
        }
        (unrecorded.iter()).for_each(|it| self.cx().caught(Recording, it));
        // (A name that comes from a block's `unfolding` line has an empty place after the block's first definition: its note is told once.)
        if !tk.tokens().minted {
            use antt_tree::made::NoteKind::UnfoldsNothing;
            (made.notes).retain(|it| it.kind != UnfoldsNothing || it.place.start < it.place.end);
        }
        #[cfg(test)]
        if let Some(limit) = crate::tests::feels(&group_name(tk, group), limits) {
            self.recorder.a_run_stopped_at(limit);
        }
        // (a run that no report tells of can stop too)
        if let Some(Ok(Some(met))) = made.stop.as_ref().map(stopped_at) {
            match met {
                Limit::Body => self.recorder.limit_felt(met),
                _ => self.recorder.a_run_stopped_at(met),
            }
        }
        let tells = |made: &&Made| {
            let whole = made.stop.is_none() && made.holes.is_empty() && made.unsolved.is_empty();
            match ask {
                Ask::Whole => {
                    !(whole && made.notes.is_empty() && !telling::has_rows(made) && !mode.hovers)
                }
                Ask::UpToTheOpen => made.opened.is_none(),
                Ask::Statement | Ask::Derived(_) => false,
            }
        };
        let late = std::cell::OnceCell::new();
        let tell = |made: &Made| {
            let of = (made, &tree, &back);
            tells(&made)
                .then(|| self.told_by_the_core(tk, (group, members), of, (&self.door.said, &late)))
        };
        let told = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tell(&made)));
        let told = told.unwrap_or_else(|unwound| {
            let what = if unwound.is::<antt_values::Limit>() {
                Err(unwound)
            } else {
                bug_sentence(unwound)
            };
            let what = what.unwrap_or_else(|limit| std::panic::resume_unwind(limit));
            self.cx().caught(ItsOwnRun, &what);
            (made.told, made.shown, made.guessed) = Default::default();
            made.untold = Some(None);
            made.broke.push(what);
            tell(&made)
        });
        (self.recorder.take_what_broke().iter()).for_each(|it| self.cx().caught(ItsOwnRun, it));
        let broke = made.broke.first().filter(|_| made.broke_deciding).cloned();
        let hold_calls = probes_round_a_member(&tree);
        let a_hole =
            |t: &antt_tree::syntax::TmId| matches!(tree[*t], antt_tree::syntax::Tm::Hole { .. });
        let mut written = (0..tree.tms())
            .map(antt_tree::syntax::TmId::new)
            .filter(a_hole);
        let all_spared = written.all(|t| made.holes_spared.contains(&t));
        let refusals = (made.stop.iter()).flat_map(|it| std::iter::once(it).chain(&it.also));
        let bare = finding::Matter::CannotInfer(finding::CannotInfer::BareHoleWhereNoTypeIsKnown);
        let no_type_at = { refusals }.find(|it| it.matter == bare);
        let no_type_at = no_type_at.map(|it| crate::elab::shows::told::span(it.at));
        trees().push(tree);
        // (a data type or a record stands though what is derived from it does not)
        let stands = {
            use antt_terms::globals::ItemRef::{Data, Record};
            use finding::{Internal as I, KernelRejected as K, Matter};
            let put = |it| self.globals.tail().contains(&it);
            match (
                made.rows.first().map(|it| rows::old_kernel(it.kernel)),
                made.stop.as_ref().map(|it| &it.matter),
            ) {
                (
                    Some(KernelRef::Sort(it)),
                    Some(Matter::Internal(I::DerivedDefinitionRejectedByTheKernel { .. })),
                )
                | (
                    Some(KernelRef::Sort(it)),
                    Some(Matter::KernelRejected(
                        K::DerivedDefinitionAtTooLargeALevel { .. }
                        | K::DerivedDefinitionMetALimit { .. }
                        | K::PreparingTheDerivedDefinitionsMetALimit { .. },
                    )),
                ) => put(Data(it.data)),
                (Some(KernelRef::Record(it)), Some(Matter::KernelRejected(why))) => {
                    put(Record(it))
                        && !matches!(
                            why,
                            K::ElaborationMetALimit {
                                met: finding::Limit::Body,
                                ..
                            }
                        )
                }
                _ => false,
            }
        };
        let admitted =
            |row: &antt_tree::made::Declared| row.kernel != antt_tree::rows::Kernel::Unadmitted;
        let whole =
            made.holes.is_empty() && made.unsolved.is_empty() || made.rows.iter().any(admitted);
        let stays = made.stop.is_none() && whole || stands;
        let stays = stays && (broke.is_none() || made.stop.is_some());
        if broke.is_some() && !stays {
            (made.rows.iter_mut()).for_each(|row| row.kernel = antt_tree::rows::Kernel::Unadmitted);
        }
        let stays = stays && ask != Ask::UpToTheOpen && (ask == Ask::Whole || self.may_promise());
        if let (true, Some(mark)) = (stays, made.lifted) {
            self.by_the_signatures_alone(mark, &mut made.rows);
        }
        let since = self.door.marks.first().map_or(usize::MAX, |it| it.1);
        let put =
            crate::elab::parts::definitions(self.globals.tail().get(since..).unwrap_or_default());
        let assumes = { put }.any(|d| self.globals.def(d).is_some_and(|it| it.body.is_assumed()));
        match stays {
            false => self.close_the_marks(0),
            true => (self.door.marks.drain(..)).for_each(|_| _ = self.globals.end_group(true)),
        }
        // (a block stands by all its signatures or by none)
        let held = |row: &antt_tree::made::Declared| match rows::old_kernel(row.kernel) {
            KernelRef::Def(d) => self.globals.def(d).is_some(),
            _ => false,
        };
        if !made.holes.is_empty() && !made.rows.iter().all(held) {
            (made.rows.iter_mut()).for_each(|row| row.kernel = antt_tree::rows::Kernel::Unadmitted);
        }
        let mut door = std::mem::take(&mut self.door);
        self.door.is_open = true;
        if !stays {
            (made.rows.iter_mut()).for_each(|row| row.kernel = antt_tree::rows::Kernel::Unadmitted);
            use finding::{KernelRejected::RefusedByTheKernel, Matter::KernelRejected};
            if let Some(KernelRejected(RefusedByTheKernel { .. })) =
                made.stop.as_ref().map(|it| &it.matter)
            {
                door.auxiliary = std::mem::take(&mut door.listed_at_a_refusal);
            }
            self.print_the_auxiliaries(door.auxiliary.iter_mut(), || self.place_here());
            door.promised.clear();
        }
        if ask != Ask::Statement || !stays {
            self.door.is_open = false;
            assert_eq!(self.globals.end_group(stays), stays);
        }
        if let ahead::Turn::OnAHand(promised, _) = &self.ahead.turn {
            (self.table).number_on_a_hand(&mut self.globals, promised.number, false);
        }
        let mut figs = Figures::default();
        let calls = || made.calls.iter().map(|it| it.1);
        figs.steps.elaboration = made.steps + calls().sum::<u64>();
        figs.steps.phases.0 = made.phases;
        figs.steps.phases.0[crate::elab::Phase::Terms as usize] += calls().sum::<u64>();
        figs.steps.largest_task.elaboration = made.largest.max(calls().max().unwrap_or(0));
        figs.steps.toil.elaboration = telling::toil(&made);
        figs.spent =
            (figs.steps.elaboration >= crate::elab::Spent::WORTH && !mode.hovers).then(|| {
                let (of, tactic_calls) =
                    (figs.steps.elaboration, std::mem::take(&mut door.dear_calls));
                let named =
                    |&(d, n): &(u32, u64)| Some((self.globals.def(DefId(d))?.name.to_string(), n));
                let mut unfolded = Vec::from_iter(made.unfolded.iter().filter_map(named));
                unfolded.sort_by(|a, b| (b.1, &a.0).cmp(&(a.1, &b.0)));
                unfolded.truncate(crate::elab::Spent::SHOWN);
                let (solved_late, whose) = late.into_inner().unwrap_or_default();
                let own_work = telling::own_work(&made, whose);
                Box::new(crate::elab::Spent {
                    of,
                    unfolded,
                    solved_late,
                    tactic_calls,
                    own_work,
                })
            });
        figs.memory.elaboration_peak_bytes = made.peak_bytes;
        figs.memory.elaboration_peak_charged_bytes = made.peak_bytes;
        figs.pending.kind = kind_of(group);
        figs.pending.signature = match made.signature {
            Signature::Rejected => crate::report::Signature::Rejected,
            Signature::HasHoles => crate::report::Signature::HasHoles,
            Signature::Admitted => crate::report::Signature::Admitted,
        };
        figs.pending.counters = DeclCounters {
            metas_created: made.blanks.0,
            metas_solved: made.blanks.1,
            elab_micros: (began.elapsed().as_micros() as u64).saturating_sub(door.micros),
            kernel_micros: door.micros,
        };
        figs.add_kernel(door.took);
        figs.steps.generated = door.generated;
        let mut told = told.unwrap_or_else(telling::nothing);
        if let Some(what) =
            broke.filter(|_| !told.result.as_ref().is_err_and(ElabError::blames_antt))
        {
            self.recorder.keep_no_refusal();
            told = telling::broke_down(tk, first_place(tk, group), TaskStopped::Bug(what), told);
        }
        // (what broke after the verdict leaves it standing)
        let marked = told.result.as_ref().is_err_and(ElabError::blames_antt)
            || told.notes.iter().any(|it| it.kind == NoteKind::Internal);
        if let Some(it) = self.caught.borrow()[caught_before..]
            .iter()
            .find(|it| it.during == ItsOwnRun && !marked)
        {
            let said = format!(
                "antt has decided this declaration, and an internal check failed while it put what it found into words ({}); please report this with the file",
                it.what
            );
            told.notes.push(Note::new(
                first_place(tk, group),
                NoteKind::Internal,
                crate::report::internal_note(said),
            ));
        }
        let whole = told.result.is_ok() && told.goals.is_empty() && told.unsolved.is_empty();
        assert!(
            !whole
                || ask != Ask::Whole
                || self.has_its_items(tk, &made, group) && (!assumes || group.sealing.axiom),
            "internal error: antt was about to report a declaration as admitted that the kernel did not admit; this is a bug in antt: please report this"
        );
        assert!(
            !whole || ask != Ask::Whole || all_spared,
            "internal error: antt was about to report a declaration as admitted that holds a hole; this is a bug in antt: please report this"
        );
        told.auxiliary = std::mem::take(&mut door.auxiliary);
        if let Some(what) = unrecorded.first() {
            let said = format!(
                "the editor shows no types inside this declaration: an internal check of antt's failed while they were recorded ({what}); please report this with the file"
            );
            let said = crate::report::internal_note(said);
            told.notes
                .push(Note::new(first_place(tk, group), NoteKind::Internal, said));
        }
        let probes = |gave| {
            let these = move |it: &&Hole| matches!(it.is, HoleIs::Goal { probe, .. } if probe == Some(gave));
            (made.holes.iter().filter(these)).map(|it| crate::elab::shows::told::span(it.place))
        };
        if !matches!(members[0].kind, ScopedKind::Function { .. }) {
            let said = "antt judges probes only in a function's signature and clauses; here it reads this one as a hole";
            let said = format!("{} {said}", crate::report::PROBE_NOT_JUDGED_NOTE);
            let note = |at| Note::new(at, NoteKind::ProbeNotJudged, &said);
            (told.notes).extend(probes(false).chain(probes(true)).map(note));
        }
        let row = |it: antt_tree::made::Declared| {
            let determined = rows::old_determined(&it.determined);
            let former = (rows::old_telescope(it.telescope), determined);
            (rows::old_kernel(it.kernel), former)
        };
        let mut choices = Vec::with_capacity(made.rows.len());
        let rows = made
            .rows
            .into_iter()
            .map(|it| {
                choices.push(it.choice);
                row(antt_tree::made::Declared {
                    choice: antt_tree::made::ChoiceMarks::default(),
                    ..it
                })
            })
            .collect();
        Ran {
            no_type_at,
            hold_calls: probes(true).filter(|at| hold_calls.contains(at)).collect(),
            rows,
            choices,
            derived: made.derived.into_iter().map(rows::old_derived).collect(),
            opened: fields_opened(made.opened),
            door,
            figs,
            told,
        }
    }

    /// Nothing is refused or open, and each name stands for an item of its own that the kernel took with its body.
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "an assertion on the group's own items"
    )]
    fn has_its_items(&self, tk: Toks<'_>, made: &Made, group: &Scoped) -> bool {
        use antt_terms::syntax::Tm;
        let (g, ts, mut names) = (&self.globals, self.globals.terms(), Vec::new());
        group.declares(&mut |name, kind| {
            names.push((name, kind));
            GlobalId(u32::MAX)
        });
        let has_a_body = |d| {
            g.def(d)
                .is_some_and(|it| matches!(it.body, DefBody::Checked(_)))
        };
        let holder = |d| {
            let Tm::SubTy(.., mut it) = ts.get(g.def(d)?.ty) else {
                return None;
            };
            while let Tm::App(f, _) = ts.get(it) {
                it = f;
            }
            let Tm::Def(holder, _) = ts.get(it) else {
                return None;
            };
            Some(holder)
        };
        let levels = || members_of(group)[0].levels.iter().map(|it| tk.text(*it));
        let is = |whole: &str, at: &[std::sync::Arc<str>], name| {
            whole.strip_prefix(&*self.kernel_prefix) == Some(tk.text(name))
                && at.iter().map(|it| &**it).eq(levels())
        };
        let named = |d, name| {
            g.def(d)
                .is_some_and(|it| is(&it.name, &it.level_names, name))
        };
        let taken = |(&(name, kind), row): (_, &antt_tree::made::Declared)| match (
            rows::old_kernel(row.kernel),
            kind,
        ) {
            (KernelRef::Def(d), GlobalKind::Def) => {
                named(d, name) && (group.sealing.axiom || has_a_body(d))
            }
            (KernelRef::Sealed(d), GlobalKind::Def) => {
                named(d, name) && holder(d).is_some_and(has_a_body)
            }
            (KernelRef::Def(d), GlobalKind::Bundle) => g.def(d).is_some_and(|it| {
                matches!(it.body, DefBody::Symbol(_))
                    && it.name.strip_prefix(&*self.kernel_prefix) == Some(tk.text(name))
            }),
            (KernelRef::Field(d), GlobalKind::Field { .. }) => has_a_body(d),
            (KernelRef::Sort(s), GlobalKind::Sort) => (g.data(s.data))
                .is_some_and(|it| is(&it.sorts[s.sort as usize].name, &it.level_names, name)),
            (KernelRef::Con(c), GlobalKind::Con { .. }) => {
                (g.data(c.data)).is_some_and(|it| is(&it.con(c).name, &it.level_names, name))
            }
            (KernelRef::Record(r), GlobalKind::Record) => {
                (g.record(r)).is_some_and(|it| is(&it.name, &it.level_names, name))
            }
            _ => false,
        };
        (made.stop.is_none() && made.holes.is_empty() && made.unsolved.is_empty())
            && (names.len() == made.rows.len() && names.iter().zip(&made.rows).all(taken))
    }

    fn may_promise(&self) -> bool {
        self.door.promised.len() == 3
            && (self
                .recorder
                .felt_the_limit()
                .or(self.recorder.was_stopped_at()))
            .is_none()
            && !self.table.has_missed()
    }

    /// [crate::elab::modules::BlockUse] of the admitted definition whose type and body that item holds.
    fn block_use(&self, (d, holds): (DefId, DefId)) -> Option<Box<crate::elab::modules::BlockUse>> {
        use antt_terms::syntax::Tm;
        let (known, ts) = (self.block_uses.as_ref()?, self.globals.terms());
        let holder = self.globals.def(holds)?;
        let (mut sig, mut body) = (holder.ty, holder.body.term().unwrap_or(holder.ty));
        if let (Tm::LamP(_, under), Tm::Pi(.., rest)) = (ts.get(body), ts.get(sig)) {
            (sig, body) = (rest, under);
        }
        let mut blocks = crate::elab::modules::ModuleTelescope::default();
        for _ in 0..self.stands_here.blocks.params() {
            let Tm::Pi(x, ty, rest) = ts.get(sig) else {
                return None;
            };
            blocks.params.push((x, ty));
            (sig, body) = (rest, *ts.children(body).last()?);
        }
        let found = blocks.block_use(ts, &known.borrow(), sig, body)?;
        if !found.used.is_empty() {
            known.borrow_mut().insert(d, found.used.clone());
        }
        Some(Box::new(found))
    }

    fn outcome(&mut self, tk: Toks<'_>, group: &Scoped, ran: Ran) -> FunctionOutcome {
        let (name, built, mut figs) = (group.declared_names()[0], ran.told, ran.figs);
        let none = (KernelRef::Unadmitted, Default::default());
        let row = ran.rows.into_iter().next().filter(|_| built.result.is_ok());
        let choice = ran
            .choices
            .into_iter()
            .next()
            .filter(|_| built.result.is_ok())
            .unwrap_or_default();
        let (mut kernel, (skeleton, determined)) = row.unwrap_or(none);
        let (text, axiom) = (tk.text(name).to_string(), group.sealing.axiom);
        let whole = built.goals.is_empty() && built.unsolved.is_empty();
        let assumed = match kernel {
            KernelRef::Def(d) if axiom || !whole => {
                Some((d.0, (Some(self.kernel_prefix.clone()), text.clone())))
            }
            _ => None,
        };
        let mut report = match built.result {
            Err(e) => figs.rejected(tk, name, e, built.goals, built.notes),
            Ok(_) if whole => {
                let bodiless = axiom || group.sealing.bundle;
                if let (KernelRef::Def(d) | KernelRef::Sealed(d), false) = (kernel, bodiless) {
                    figs.block_use = self.block_use((d, ran.door.holder.unwrap_or(d)));
                }
                let status = if axiom {
                    Status::Axiom
                } else {
                    Status::Admitted
                };
                let mut report = figs.report(text, tk.span(name), status);
                report.assumed = axiom;
                report.note_each(built.notes);
                report.settled()
            }
            Ok(_) => {
                let stands = assumed.is_some().then(|| standing(kernel));
                let (goals, unsolved) = (built.goals, built.unsolved);
                let report;
                (report, kernel) = figs.with_holes(tk, name, goals, unsolved, built.notes, stands);
                report
            }
        };
        if !matches!(report.status, Status::HasHoles | Status::Unsolved) {
            report.auxiliary = built.auxiliary;
        }
        FunctionOutcome {
            name,
            report,
            info: built.info,
            filled: built.filled,
            kernel,
            skeleton,
            determined,
            assumed,
            choice,
        }
    }

    /// A record or data types that the kernel has taken. They stand also if a definition that is derived from them was refused.
    #[expect(
        clippy::disallowed_fields,
        reason = "it writes the group's own entries, as the group is admitted"
    )]
    fn take_a_type(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
        ran: Ran,
        enter: &mut Enter<'_>,
    ) {
        let (mut built, figs, members) = (ran.told, ran.figs, members_of(group));
        self.info.append(&mut built.info);
        self.filled.append(&mut built.filled);
        self.table.data_sigs.extend(ran.door.data);
        self.next_unit(true);
        for it in ran.derived {
            (self.table.derived).insert((it.sort.data.0, it.sort.sort), it);
        }
        let errors = (built.result.err()).map_or(Vec::new(), ElabError::with_the_others);
        let status = if errors.is_empty() {
            Status::Admitted
        } else {
            Status::Rejected
        };
        let named = |m: &Scoped| {
            (
                tk.text(m.declared_names()[0]).to_string(),
                tk.span(m.declared_names()[0]),
            )
        };
        let (name, at) = named(&members[0]);
        let mut rep = figs.report(name, at, status);
        (rep.errors, rep.auxiliary) = (errors, built.auxiliary);
        rep.note_each(built.notes);
        self.decls.push(rep.settled());
        let others = members[1..].iter().map(named);
        (self.decls).extend(others.map(|(name, at)| figs.sibling_report(name, at, status)));
        let (mut rows, mut choices, mut sorts) =
            (ran.rows.into_iter(), ran.choices.into_iter(), Vec::new());
        let mut record = None;
        group.declares(&mut |tok, kind| {
            let (kernel, (telescope, mut determined)) = rows.next().expect("its row");
            let choice = choices.next().unwrap_or_default();
            if let KernelRef::Con(_) = kernel {
                determined = to_the_last(determined);
            }
            let g = enter(
                scope,
                &mut self.table,
                tok,
                kind,
                kernel,
                telescope,
                determined,
            );
            if choice.is_any() && kernel != KernelRef::Unadmitted {
                self.table.choice_marks.insert(g, (kernel, choice));
            }
            match (kind, kernel, record) {
                (_, KernelRef::Sort(sort), _) => sorts.push(sort),
                (_, KernelRef::Record(id), _) => record = Some((id, tok)),
                // (messages name the function as written, `R.f`; `r.f` finds the entry by the record and the field's number)
                (GlobalKind::Field { index, .. }, _, Some((id, of))) => {
                    (self.table).rename(g, format!("{}.{}", tk.text(of), tk.text(tok)));
                    self.table.fields.insert((id, index), g);
                }
                _ => {}
            }
            g
        });
        for sort in sorts {
            self.table.tell_what_is_derived(scope, sort);
        }
    }

    /// What is derived from a built-in data declaration, of which there is no text.
    pub(super) fn derived_by_the_core(
        &mut self,
        data: DataId,
    ) -> Result<Vec<crate::elab::derived::SortDerived>, String> {
        use antt_tree::syntax::{Con, Decl, DeclId, DeclKind, Label, List, Origin, Tm};
        let decl = self.globals.data(data).expect("admitted");
        let name = decl.sorts[0].name.clone();
        let own = |whole: &str| whole.rfind('.').map_or(0, |dot| dot + 1);
        let prefix = decl.sorts[0].name[..own(&decl.sorts[0].name)].to_string();
        let mut tree = antt_tree::Tree::default();
        let ty = tree.add_tm(Tm::Blank, Default::default(), Default::default());
        let label = |tree: &mut antt_tree::Tree, name: &str| Label {
            name: tree.add_name(name),
            at: Default::default(),
        };
        let levels = Vec::from_iter(decl.level_names.iter().map(|it| label(&mut tree, it)));
        let levels = tree.add_list(levels);
        let add = |tree: &mut antt_tree::Tree, name, kind| {
            tree.add_decl(Decl {
                name,
                origin: Origin::Written,
                kind,
                private: false,
                sealing: Default::default(),
                levels,
                bounds: List::EMPTY,
                slots: 0,
            })
        };
        let names = (decl.sorts.iter()).map(|it| label(&mut tree, &it.name[prefix.len()..]));
        let names = Vec::from_iter(names);
        if names.len() > 1 {
            let members = tree.add_list((1..=names.len()).map(DeclId::new));
            add(&mut tree, names[0], DeclKind::Mutual(members));
        }
        for (sort, name) in decl.sorts.iter().zip(names) {
            let bare = |c: &u32| &decl.cons[*c as usize].name[own(&decl.cons[*c as usize].name)..];
            let con = |c| Con {
                name: label(&mut tree, bare(c)),
                ty,
            };
            let cons = Vec::from_iter(sort.cons.iter().map(con));
            let (params, cons) = (List::EMPTY, tree.add_list(cons));
            add(&mut tree, name, DeclKind::Data { params, ty, cons });
        }
        let limits = self.globals.limits();
        let mode = Mode {
            ask: Ask::Derived(data.0),
            allow_holes: false,
            signature_recovery: false,
            hovers: false,
            asked: Default::default(),
            advice: true,
            probe: None,
            steps: limits.max_steps,
            bytes: limits.max_bytes,
            floor: limits.stack.floor(),
        };
        let (group, tokens) = (nothing(), Default::default());
        let prefix = std::mem::replace(&mut self.kernel_prefix, prefix);
        self.globals.begin_group();
        let made = self.run_the_core(Toks::new("", &tokens), (&group, &tree), &mode);
        let door = std::mem::take(&mut self.door);
        (0..=door.marks.len()).for_each(|_| _ = self.globals.end_group(made.stop.is_none()));
        self.kernel_prefix = prefix;
        match made.stop {
            None => Ok(made.derived.into_iter().map(rows::old_derived).collect()),
            Some(stop) => {
                let why = door.said.last().map_or(stop.code(), |it| &it.message);
                Err(format!("deriving definitions for `{name}` failed: {why}"))
            }
        }
    }

    /// Reports the group and enters its names.
    fn take(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        (group, ask): (&Scoped, Ask),
        mut ran: Ran,
        enter: &mut Enter<'_>,
    ) {
        let members = members_of(group);
        let whole =
            ran.told.result.is_ok() && ran.told.goals.is_empty() && ran.told.unsolved.is_empty();
        let a_block = matches!(group.kind, ScopedKind::Mutual(_));
        match &members[0].kind {
            _ if ask == Ask::Statement && ran.door.promised.is_empty() => {}
            ScopedKind::Function { name, .. } if ask == Ask::Statement => {
                let (kernel, (skeleton, determined)) = ran.rows.pop().expect("its row");
                assert_eq!(
                    kernel,
                    KernelRef::Sealed(ran.door.promised[2].0),
                    "the row is the promise's"
                );
                let (table, kind) = (&mut self.table, GlobalKind::Def);
                let row = enter(scope, table, *name, kind, kernel, skeleton, determined);
                let three = ran.door.promised.try_into().expect("three items");
                self.close_the_promise(row, three);
            }
            _ if ask == Ask::UpToTheOpen => {
                let (name, built, figs) = (group.declared_names()[0], ran.told, ran.figs);
                self.fields_opened = ran.opened;
                match built.result {
                    Err(e) => self.reject(&figs, tk, name, e, built.goals, built.notes),
                    Ok(_) if built.unsolved.is_empty() => {}
                    Ok(_) => {
                        let (goals, open) = (built.goals, built.unsolved);
                        self.has_holes(&figs, tk, name, goals, open, built.notes, None);
                    }
                }
            }
            ScopedKind::Function { .. } if a_block => {
                let specs = member_specs(&Vec::from_iter(members));
                let (admitted, formers): (Vec<_>, Vec<_>) = ran.rows.into_iter().unzip();
                let choices = ran.choices;
                let out = |(skeleton, determined)| MemberOut {
                    skeleton,
                    determined,
                };
                let mut built = telling::with(ran.told, formers.into_iter().map(out).collect());
                let whose = |e| Owners::of(&specs, tk).of_the_error(e);
                let failed = built.result.as_ref().err().map_or(0, whose);
                self.info.append(&mut built.info);
                self.filled.append(&mut built.filled);
                // (each member that the kernel took reports what that took)
                let from = self.decls.len();
                let of_members = whole.then_some(ran.door.of_members);
                if let Some(all) = &of_members {
                    let figs = &mut ran.figs;
                    figs.steps.kernel -= all.iter().map(|it| it.1.steps).sum::<u64>();
                    figs.steps.largest_task.kernel = ran.door.of_the_first.largest;
                    figs.pending.counters.kernel_micros -= all.iter().map(|it| it.2).sum::<u64>();
                }
                let e = ElaboratedFunctionGroup {
                    specs,
                    failed,
                    figs: ran.figs,
                    built,
                    admitted,
                    choices,
                };
                self.finish_function_group(tk, scope, e, enter);
                for (rep, it) in self.decls[from + 1..]
                    .iter_mut()
                    .zip(of_members.iter().flatten())
                {
                    let (took, micros) = (it.1, it.2);
                    rep.take_assumed(Some(Assumed {
                        took,
                        micros,
                        ..standing(KernelRef::Unadmitted)
                    }));
                }
            }
            ScopedKind::Function { .. }
            | ScopedKind::Open {
                defines: Some(_), ..
            } => {
                let outcome = Box::new(self.outcome(tk, group, ran));
                let a_function = matches!(group.kind, ScopedKind::Function { .. });
                let helped = (a_function && Probes::of(&[group]).at.is_empty()).then_some(group);
                match &mut self.ahead.turn {
                    ahead::Turn::OnAHand(_, left) => *left = Some(outcome),
                    _ => self.help_and_commit(tk, scope, outcome, helped.filter(|_| !whole), enter),
                }
                self.tell_a_body_that_did_not_scope(tk, group);
            }
            ScopedKind::Open { names, .. } => {
                let (mut built, item, figs) = (ran.told, names[0].name, ran.figs);
                self.info.append(&mut built.info);
                self.filled.append(&mut built.filled);
                self.open_refused = false;
                match built.result {
                    Err(e) => {
                        self.reject(&figs, tk, item, e, built.goals, built.notes);
                        let last = self.decls.last();
                        self.open_refused = last.is_some_and(|d| d.blame() == Blame::User);
                    }
                    Ok(_) => {
                        if !built.goals.is_empty() {
                            let (goals, notes) = (built.goals, built.notes);
                            self.has_holes(&figs, tk, item, goals, Vec::new(), notes, None);
                        }
                        self.fields_opened = ran.opened;
                    }
                }
            }
            ScopedKind::Record(_) | ScopedKind::Data(_)
                if (ran.rows.first()).is_some_and(|it| it.0 != KernelRef::Unadmitted) =>
            {
                self.take_a_type(tk, scope, group, ran, enter)
            }
            // (all of it is signature: with a hole it is not admitted, flag or no flag)
            ScopedKind::Record(_) | ScopedKind::Data(_) => {
                let (mut built, figs) = (ran.told, ran.figs);
                self.info.append(&mut built.info);
                self.filled.append(&mut built.filled);
                let names = Vec::from_iter(members.iter().map(|m| m.declared_names()[0]));
                let lies_in = |e: &ElabError| {
                    (names.iter().rev().copied()).find(|d| tk.span(*d).start <= e.span.start)
                };
                let raised_in = |e: &ElabError| {
                    members
                        .iter()
                        .position(|m| Some(m.ast.tree()) == e.made_in())
                };
                let whose = |e| raised_in(e).map(|k| names[k]).or_else(|| lies_in(e));
                let lead = (built.result.as_ref().err().and_then(whose)).unwrap_or(names[0]);
                let refused = built.result.is_err().then_some(Status::Rejected);
                let told = match built.result {
                    Err(e) => {
                        self.reject(&figs, tk, lead, e, built.goals, built.notes);
                        "refused"
                    }
                    Ok(_) => {
                        let (goals, open) = (built.goals, built.unsolved);
                        self.has_holes(&figs, tk, lead, goals, open, built.notes, None);
                        "not admitted,"
                    }
                };
                let status = refused.unwrap_or(self.decls.last().expect("just reported").status);
                for name in names.into_iter().filter(|it| *it != lead) {
                    let at = tk.span(name);
                    let mut rep = figs.sibling_report(tk.text(name).to_string(), at, status);
                    let lead = crate::names::shown(tk.text(lead));
                    let see = format!("{told} with its `mutual` block: see `{lead}`");
                    rep.note(Note::new(at, NoteKind::WithItsBlock, see));
                    self.decls.push(rep);
                }
                groups::enter_unadmitted(group, scope, &mut self.table, enter);
            }
            ScopedKind::Mutual(_) | ScopedKind::Ruleset { .. } => unreachable!("not asked"),
        }
    }
}

/// A name cut at each segment that antt made: what stands before it, the segment, and the rest.
fn cuts(name: &str) -> impl Iterator<Item = (&str, names::Made<'_>, &str)> {
    name.match_indices('.').filter_map(|(dot, _)| {
        let (made, rest) = names::Made::at_the_start_of(&name[dot + 1..])?;
        Some((&name[..dot], made, rest))
    })
}
