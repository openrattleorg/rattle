// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! One group: the run that decides, then the runs for a refusal's words, for a guess at what is left open, and for the first run's
//! own words; limits.

use crate::items::Unaccepted;
use crate::rules::of_a_term;
use crate::task::Answers;
use crate::told::SHOWN_IN_ALL;
use crate::{Ambient, El, Res};
use antt_tree::call::Tactics;
use antt_tree::finding::{
    Held, Holds, Internal, KernelKind, KernelRejected, Kind, Limit, Matter, Meta,
};
use antt_tree::ids::{Ref, Table};
use antt_tree::looks::{self, Door, Looks};
use antt_tree::made::{Answer, Ask, Made, Mode};
use antt_tree::rows::Kernel;
use antt_tree::syntax::{DeclId, DeclKind};
use antt_tree::{Finding, Place, Tree, finding};
use antt_values::view::catch;
use antt_values::{self as values, Late, Limits, Machine, Name, Session, Source, Stopped};
use std::mem::{swap, take};

/// What one thread keeps from group to group.
pub struct Worker {
    values: values::Worker,
    room: Room,
}

const _: fn() = || {
    fn goes_to_another_thread<T: Send>() {}
    goes_to_another_thread::<Worker>();
};

/// What a run has allocated, for the next.
#[derive(Default)]
struct Room {
    names: crate::cx::Names,
    items: crate::items::State,
    calls: crate::call::State,
    skeletons: crate::skeleton::Skeletons,
    keys: crate::keys::State,
    w: crate::wait::Room,
}

impl Room {
    fn trade(&mut self, el: &mut El) {
        swap(&mut self.items, &mut el.items);
        swap(&mut self.calls, &mut el.calls);
        swap(&mut self.skeletons, &mut el.skeletons);
        swap(&mut self.keys, &mut el.keys);
        el.w.trade(&mut self.w);
    }
}

/// With no entry, and its room unless that is large.
pub fn emptied<K, V>(mut it: values::Map<K, V>) -> values::Map<K, V> {
    if it.capacity() > 1 << 10 {
        return Default::default();
    }
    it.clear();
    it
}

impl Worker {
    pub fn new(session: &Session) -> Worker {
        let values = values::Worker::new(session);
        let room = Room::default();
        Worker { values, room }
    }
}

/// The items that the looks give, for a task's machine.
pub struct Items<'a>(pub &'a dyn Looks);

#[expect(
    clippy::disallowed_methods,
    reason = "the machine notes what it reads of them"
)]
impl Source for Items<'_> {
    fn item(&self, table: u8, id: u32) -> &[u8] {
        let table = [Table::Def, Table::Data, Table::Record][usize::from(table)];
        self.0.item(Ref(table, id))
    }

    fn late(&self, def: u32) -> Late<'_> {
        match self.0.late(def) {
            looks::Late::Given(part) => Late::Given(part),
            looks::Late::Never => Late::Never,
            looks::Late::NotYet => Late::NotYet,
        }
    }

    fn has_holes(&self, def: u32) -> bool {
        self.0.stands_by_its_signature(def)
    }

    fn may_be_named(&self, def: u32) -> bool {
        match self.0.row_of(antt_tree::rows::Kernel::Def(def)) {
            Some(g) => !self.0.row(g).private || self.0.at_home(g),
            None => {
                use antt_tree::names::{Made, Segment, segments};
                let name = self.0.name_of(Ref(Table::Def, def));
                segments(name).all(|it| it != Segment::Made(Made::Where))
            }
        }
    }

    fn bindings(&self, from: usize) -> Vec<Vec<u8>> {
        self.0.bindings(from).into_iter().map(|it| it.1).collect()
    }
}

pub fn limit_of(it: values::Limit) -> Limit {
    match it {
        values::Limit::Bytes => Limit::Bytes,
        values::Limit::Stack | values::Limit::Nesting => Limit::Stack,
        values::Limit::Steps => Limit::Steps,
        values::Limit::Body => Limit::Body,
        values::Limit::Rows => Limit::Rows,
        values::Limit::Ids => Limit::Ids,
        values::Limit::Memory => Limit::Memory,
        values::Limit::ForAll => Limit::ForAll,
    }
}

/// Ends the run at a limit that a task or the kernel has met.
pub fn meet(it: Limit) -> ! {
    values::limit::limit(match it {
        Limit::Steps | Limit::Toil => values::Limit::Steps,
        Limit::Bytes | Limit::Arena => values::Limit::Bytes,
        Limit::Rows => values::Limit::Rows,
        Limit::Stack => values::Limit::Stack,
        Limit::Ids => values::Limit::Ids,
        Limit::Memory => values::Limit::Memory,
        Limit::Body => values::Limit::Body,
        Limit::ForAll => values::Limit::ForAll,
    })
}

fn filled_in_wrongly(it: Option<values::hold::Held>) -> &'static str {
    use values::hold::Held::{Closed, Solved, Unfolds};
    match it {
        Some(Closed(..)) => {
            "antt filled in a term wrongly, in a part that it lifted (a `where` function, an `unfold … in`, a tactic's term); to get by, write out the `_`s and implicit arguments there"
        }
        Some(Solved(..)) => {
            "antt filled in a term wrongly, in the call of a `where` function or at a `_`; to get by, write out the `_`s and implicit arguments there"
        }
        Some(Unfolds(_)) => {
            "antt filled in a term wrongly, in the short form of this `abbrev`; to get by, declare it outside its `mod _` block"
        }
        _ => {
            "antt filled in a term wrongly; to get by, write out the `_`s, instances and implicit arguments under `let`s and binders here"
        }
    }
}

/// The core gets 2/5 of the step limit, so that what runs away ends as soon as a tactic's work does.
fn inside(steps: u64) -> u64 {
    steps / 5 * 2 + steps % 5 * 2 / 5
}

/// Its steps are reported times 5/2.
pub(crate) fn as_told(steps: u64) -> u64 {
    steps.saturating_mul(5).div_ceil(2)
}

pub fn group(
    worker: &mut Worker,
    tree: &Tree,
    looks: &dyn Looks,
    tactics: &dyn Tactics,
    mode: &Mode,
) -> Made {
    let mut made = runs(worker, tree, looks, tactics, mode);
    // (a stop at the limit is told as the limit)
    let told = |steps| match steps == inside(mode.steps) {
        true => mode.steps,
        false => as_told(steps),
    };
    (made.steps, made.largest) = (told(made.steps), told(made.largest));
    made.one_charge = made.one_charge.map(as_told);
    made.phases = made.phases.map(|it| it.saturating_mul(5) / 2);
    let most = (0..6).max_by_key(|&k| made.phases[k]).expect("six");
    made.phases[most] += made.steps - made.phases.iter().sum::<u64>();
    (made.solved_late.iter_mut().chain(&mut made.large))
        .for_each(|it| it.steps = as_told(it.steps));
    (made.own_work.iter_mut()).for_each(|it| it.steps = as_told(it.steps));
    made
}

fn runs(
    worker: &mut Worker,
    tree: &Tree,
    looks: &dyn Looks,
    tactics: &dyn Tactics,
    mode: &Mode,
) -> Made {
    let limits = Limits {
        steps: inside(mode.steps),
        bytes: mode.bytes,
        floor: mode.floor,
    };
    if !worker.values.has_room() {
        let (met, stopped) = (Limit::Memory, Box::default());
        let stop = KernelRejected::ElaborationMetALimit { met, stopped };
        let stop = Some(stop.at(tree[tree.root()].name.at));
        return Made {
            stop,
            ..Made::default()
        };
    }
    let (mark, at) = (looks.mark(), tree[tree.root()].name.at);
    let mut answers = Answers::default();
    let mut dear = None;
    let mut run = |how, limits| {
        let work = |m: &mut Machine| {
            once(
                m,
                tree,
                looks,
                (tactics, &mut answers, &mut dear),
                &mut worker.room,
                mode,
                how,
            )
        };
        worker.values.task(&Items(looks), limits, work)
    };
    let mut how = Run::default();
    let (mut first, mut next) = run(how, limits);
    if next == Next::AsFinished {
        looks.back_to(mark);
        let mut sketch = first;
        how.finished = true;
        (first, next) = run(how, limits);
        add_costs(&mut first, &mut sketch);
    }
    if next != Next::Words {
        return first;
    }
    looks.back_to(mark);
    how.last = true;
    let for_words = Run {
        wording: true,
        ..how
    };
    // Room to read the text again, unless that met the limit, and a little for the words.
    let (cut, read) = (first.stop.as_ref().is_some_and(at_a_limit), first.steps);
    let read = if read < limits.steps {
        read + read / 4
    } else {
        0
    };
    let share = if cut { limits.steps / 8 } else { u64::MAX };
    let steps = limits.steps.min(read + STEPS_FOR_WORDS.min(share));
    let open = |no: &Finding| {
        let mut named = matches!(no.open, Some(Meta::Blank(_)));
        (no.matter).each(&mut |it| named |= matches!(it, Held::Meta(Meta::Blank(_))));
        named && !matches!(no.kind(), Kind::TypeMismatch | Kind::BoundaryMismatch)
    };
    let left_open = first.stop.as_ref().map_or(!first.unsolved.is_empty(), open);
    let mut guessed = (left_open && first.steps <= CHEAP_ENOUGH_TO_GUESS).then(|| {
        let steps = limits.steps.min(2 * first.steps + STEPS_FOR_A_GUESS);
        let at = first.stop.as_ref().map_or_else(Place::default, |no| no.at);
        let guess = Some(at);
        let made = run(Run { guess, ..for_words }, Limits { steps, ..limits }).0;
        looks.back_to(mark);
        Box::new(made)
    });
    let (mut second, _) = run(for_words, Limits { steps, ..limits });
    // (a later run that broke on its way has no say)
    let sound = !take(&mut second.broke_deciding);
    if let Some(it) = &mut guessed {
        second.broke.append(&mut it.broke);
    }
    second.guessed = guessed.filter(|it| !it.told.fits.is_empty());
    second.unfolded.clone_from(&first.unfolded);
    second.solved_late.clone_from(&first.solved_late);
    second.large.clone_from(&first.large);
    second.own_work.clone_from(&first.own_work);
    let mut both = first.calls.clone();
    both.extend(second.calls.iter().map(|it| (None, it.1)));
    add_costs(&mut second, &mut first);
    // The first run has decided. The second words its refusal, or finds the fault that was left to the kernel.
    // (with less room a tactic may find nothing)
    let sure = !cut || second.nos.is_empty();
    let refuses = sure && second.stop.as_ref().is_some_and(blames_the_text);
    let open = |made: &Made| made.stop.is_none() && !made.unsolved.is_empty();
    if sound && (refuses || open(&first) && open(&second)) {
        return second;
    }
    looks.back_to(mark);
    if !sound {
        second.rows = take(&mut first.rows);
        first.untold = first.untold.map(|_| None);
    }
    (second.rows.iter_mut()).for_each(|row| row.kernel = Kernel::Unadmitted);
    if let (Some(no), Some(stopped)) = (
        first.stop.as_ref().filter(|no| by_the_kernel(no)),
        &second.stop,
    ) && at_a_limit(stopped)
    {
        // (its words name no term, and the second run tells where it stood)
        let stood = match &stopped.matter {
            Matter::KernelRejected(KernelRejected::ElaborationMetALimit { stopped, .. }) => {
                stopped.at.unwrap_or(no.at)
            }
            _ if stopped.at == at => no.at,
            _ => stopped.at,
        };
        let also = Some(stopped.clone()).filter(|it| !by_the_kernel(it));
        second.stop = Some(no.clone().moved_to(stood).and_also(also));
        return second;
    }
    if cfg!(antt_audit_read_back) && second.stop.is_none() && !cut {
        (second.broke).push("the second pass didn't find the error that the first reported".into());
    }
    if !cut && first.untold.is_some() {
        // (the first run left its words to the second, which has none)
        let (mut third, _) = run(how, limits);
        looks.back_to(mark);
        let sound = !take(&mut third.broke_deciding);
        add_costs(&mut second, &mut third);
        let found = |made: &Made| made.stop.as_ref().map(|no| (no.kind(), no.at));
        if sound && found(&third) == found(&first) {
            first = third;
        }
    }
    // (a limit is told with the steps that met it)
    let counted = if cut { &first } else { &second };
    Made {
        lifted: None,
        steps: counted.steps,
        largest: counted.largest,
        beside: counted.beside,
        phases: counted.phases,
        calls: both,
        rows: second.rows,
        broke: second.broke,
        broke_deciding: second.broke_deciding,
        ..first
    }
}

/// Adds to a run's account what an earlier run of the group cost, read and broke.
fn add_costs(to: &mut Made, earlier: &mut Made) {
    to.steps += earlier.steps;
    to.largest = to.largest.max(earlier.largest);
    to.peak_bytes = to.peak_bytes.max(earlier.peak_bytes);
    to.beside = to.beside.max(earlier.beside);
    (to.told.bodies_read).extend(&earlier.told.bodies_read);
    (to.phases.iter_mut().zip(earlier.phases)).for_each(|(both, one)| *both += one);
    (to.calls).extend(earlier.calls.iter().map(|it| (None, it.1)));
    to.broke.append(&mut earlier.broke);
    to.broke_deciding |= earlier.broke_deciding;
}

const DEAR_ENOUGH_FOR_ADVICE: u64 = 1_000_000;
const STEPS_FOR_WORDS: u64 = 2_000_000;
const CHEAP_ENOUGH_TO_GUESS: u64 = 1_000_000;
const STEPS_FOR_A_GUESS: u64 = 100_000;

fn by_the_kernel(no: &Finding) -> bool {
    matches!(
        no.matter,
        Matter::KernelRejected(KernelRejected::RefusedByTheKernel { .. })
    )
}

pub fn blames_the_text(no: &Finding) -> bool {
    !at_a_limit(no) && !no.is_declined() && no.kind() != Kind::Internal
}

fn is_the_kernels(no: &Finding) -> bool {
    matches!(no.matter, Matter::KernelRejected(_))
}

/// A limit of which a second run can say where it was met.
fn says_where(no: &Finding) -> bool {
    match &no.matter {
        Matter::KernelRejected(KernelRejected::ElaborationMetALimit { met, .. }) => {
            *met == Limit::Steps
        }
        Matter::KernelRejected(KernelRejected::RefusedByTheKernel { refused }) => {
            matches!(refused.limit, Some(Limit::Steps | Limit::Bytes))
        }
        _ => false,
    }
}

pub fn at_a_limit(no: &Finding) -> bool {
    matches!(
        no.kind(),
        Kind::ResourceLimit | Kind::KernelRejected(KernelKind::ResourceLimit)
    )
}

/// Of a run of fewer, nobody asks where they went.
const MANY_STEPS: u64 = 10_000;

#[derive(Clone, Copy, Default)]
struct Run {
    wording: bool,
    /// the text is no sketch, whatever is written in it
    finished: bool,
    /// it guesses what is open, for the refusal at this place
    guess: Option<Place>,
    /// no run follows that could tell its refusal
    last: bool,
}

/// The run that is wanted after one.
#[derive(PartialEq)]
enum Next {
    Nothing,
    /// it read the text as a sketch and met no hole
    AsFinished,
    Words,
}

/// `finished`: the text is no sketch, whatever is written in it. `last`: no run follows for its words.
fn once(
    m: &mut Machine,
    tree: &Tree,
    looks: &dyn Looks,
    (tactics, answers, dear): (&dyn Tactics, &mut Answers, &mut Option<Unaccepted>),
    room: &mut Room,
    mode: &Mode,
    run: Run,
) -> (Made, Next) {
    let Run {
        wording,
        finished,
        guess,
        last,
    } = run;
    let (mut made, at) = (Made::default(), tree[tree.root()].name.at);
    let mut el = El::new(m, tree, looks, tactics, mode, take(&mut room.names));
    room.trade(&mut el);
    (el.calls, el.keys) = (take(&mut el.calls).again(), take(&mut el.keys).again());
    el.skeletons = take(&mut el.skeletons).again();
    el.items.writer.reset();
    el.items.mentioned = 0;
    el.items.own.clear();
    el.items.withdrawn.clear();
    el.wording = wording;
    let guessing = guess.is_some();
    (el.sketch, el.guessing, el.told.refused_at) = (!finished, guessing, guess);
    el.knows(std::mem::take(answers));
    (el.items.known, el.items.last, el.items.decided) = (dear.clone(), None, false);
    let known = dear.as_ref().is_some_and(|it| it.1 != Answer::Differ);
    el.items.writer.asked.clear();
    let whole = |el: &mut El| {
        el.root(&mut made)?;
        match guessing && made.unsolved.is_empty() {
            true => el.guesses_are_typed(),
            false => Ok(()),
        }
    };
    let ended = catch(&mut el, |el| el.m, whole);
    let closed = el.nothing_open();
    let to_be_held = el.m.to_be_held(closed);
    el.m.meter.forgive();
    (made.steps, made.peak_bytes) = el.m.cost();
    if let Err(Stopped::Limit(values::Limit::Steps)) = ended {
        made.steps = made.steps.min(inside(mode.steps));
    }
    (made.largest, made.beside) = (made.steps, el.m.meter.work_beside());
    made.phases = el.phases(made.steps);
    if as_told(made.steps) >= MANY_STEPS {
        made.unfolded = el.m.times_opened().collect();
        made.own_work = el.own_work();
    }
    made.solved_late = el.solved_late(made.steps);
    if as_told(made.steps) >= DEAR_ENOUGH_FOR_ADVICE || ended.is_err() {
        made.large = el.large_solutions(made.steps);
    }
    let of_the_dear = std::mem::replace(&mut el.told.unfinished, el.m.unfinished());
    made.one_charge = el.m.meter.before_a_charge_over(inside(mode.steps));
    if let Err(Stopped::Limit(values::Limit::Steps)) = ended {
        el.tell_of_handing();
    }
    let spelled = |(of, all): (_, Vec<_>)| (of, all.into_iter().map(|n| el.m.text_of(n)).collect());
    made.examined = (el.told.examined.take().filter(|_| ended.is_err())).map(spelled);
    let stood = el.stopped(as_told(el.m.meter.steps_before_the_stop()));
    let stopped = |met| {
        let stopped = Box::new(stood);
        KernelRejected::ElaborationMetALimit { met, stopped }.at(at)
    };
    let broke = matches!(ended, Err(Stopped::Broke));
    made.stop = match ended {
        Ok(found) => found.err(),
        Err(Stopped::Limit(it)) => Some(stopped(limit_of(it))),
        Err(Stopped::Broke) => {
            let (what, stood) = ("an internal check failed", stood.at);
            Some(Internal::ElaborationStoppedOnAnInternalCheck { what, at: stood }.at(at))
        }
    };
    // The kernel's no or limit is told at the comparison that was too long to make again, unless the words name a place.
    if let (Some(long), Some(no)) = (el.told.dear, &made.stop)
        && known
        && el.items.known.is_none()
        && (no.is_declined() || no.text.is_none() && by_the_kernel(no))
    {
        let (around, again) = el.told.around_the_dear.unzip();
        (el.told.comparing, el.told.again) = (around.or(Some(long)), again);
        el.told.unfinished = of_the_dear;
        let (met, stopped) = (Limit::Steps, Box::new(el.stopped(as_told(made.steps))));
        let (steps, left) = (
            stopped.steps,
            KernelRejected::ElaborationMetALimit { met, stopped },
        );
        // (after a no, one of these does not hold)
        let refused = dear
            .as_ref()
            .is_some_and(|it| matches!(it.1, Answer::No(..)));
        let all = take(&mut el.told.all_dear).into_iter().filter(|_| refused);
        let each = all.map(|(cx, at, _, [found, wanted])| {
            let stopped = Box::new(finding::Stopped {
                steps,
                at: Some(at),
                comparing: Some((el.show(cx, wanted), el.show(cx, found))),
                ..finding::Stopped::default()
            });
            KernelRejected::ElaborationMetALimit { met, stopped }.at(at)
        });
        let left = left.at(long.1).and_also(Vec::from_iter(each));
        let (cx, there, types, [found, wanted]) = long;
        let differ = no.kind() == Kind::KernelRejected(KernelKind::TypeMismatch);
        let mismatch = |it: &Unaccepted| {
            use KernelKind::{IndexMismatch, TypeMismatch};
            matches!(it.1, Answer::No(TypeMismatch | IndexMismatch, ..))
        };
        let the_one = types && !el.told.more_are_dear && dear.as_ref().is_some_and(mismatch);
        made.stop = Some(match no.is_declined() {
            // (all other comparisons have held)
            true if the_one => of_a_term(el.show(cx, wanted), el.show(cx, found), None).at(there),
            true => left,
            // (the kernel has named the term whose two types these are)
            false if differ && types && no.at == there => {
                of_a_term(el.show(cx, wanted), el.show(cx, found), None).at(there)
            }
            false => no.clone().moved_to(long.1).and_also([left]),
        });
    }
    *answers = el.tell_of_calls(&mut made);
    let clean = made.stop.is_none() && made.unsolved.is_empty();
    // An `open` line of a name admits nothing: what the blocks' parameters leave open goes with the run.
    let of_a_name = matches!(
        el.tree[el.tree.root()].kind,
        DeclKind::Open { defines: false, .. }
    );
    // (a declaration may stand beside a refusal of what is derived from it)
    let mut stands = el.decls.stands;
    let whole = clean || stands && made.unsolved.is_empty();
    if whole && !el.sketch && !el.lifts.answered && !of_a_name && !el.nothing_waits() {
        stands = false;
        made.stop = Some(Finding::internal(
            at,
            "a comparison is still postponed, though nothing is left to solve",
        ));
    }
    if let (true, None, Some(it)) = (whole, &made.stop, el.unifier.left_apart.first()) {
        let what = format!("a pair was left to the kernel and does not hold: {it:?}");
        el.m.fail_the_audit(&what, &[]);
    }
    let told = |no: &Finding| {
        no.is_declined() || no.kind() == Kind::Internal || at_a_limit(no) && !says_where(no)
    };
    if made.stop.is_some() && !stands {
        (made.rows.iter_mut()).for_each(|row| row.kernel = Kernel::Unadmitted);
    }
    let again = !broke && !last && !clean && !stands && !made.stop.as_ref().is_some_and(told);
    // (nobody reads why a reading ahead did not come to its line)
    let again = again && mode.ask != Ask::UpToTheOpen;
    if !wording {
        *dear = el.items.last.take().filter(|_| made.stop.is_some());
    }
    let [all, open] = [el.m.blanks_made(), el.m.open_blanks()].map(|it| it[0]);
    made.blanks = (all, all - open);
    // Telling changes no verdict.
    made.carried = el.matches.carried();
    let holes = el.holes_met() > 0;
    let unmet = el.sketch && !holes && made.stop.is_none() && !el.lifts.answered;
    let (seen, stood) = (el.hand_in_reads(), looks.mark());
    el.items.decided = true;
    let mut decided = false;
    let told = el.telling(|el| {
        // (a host's verdict may go by these warnings)
        if clean && !guessing {
            el.look_at_patterns();
        }
        (decided, made.broke_deciding) = (true, !el.m.broke.is_empty());
        if let Some(no) = made.stop.clone().filter(|_| wording) {
            made.stop = Some(el.at_its_text(no));
        }
        looks.passes(Door::Telling);
        el.note_dead_text();
        // (the next run tells it; the kernel's words need nothing of this one)
        match again && !made.stop.as_ref().is_some_and(is_the_kernels) {
            true => el.leave_untold(&mut made, Some(Limit::Steps)),
            false => el.tell(&mut made),
        }
    });
    made.broke_deciding |= !decided && !el.m.broke.is_empty();
    looks.back_to(stood);
    if let Err(stop) = told {
        let met = match stop {
            Stopped::Limit(it) => Some(limit_of(it)),
            Stopped::Broke => None,
        };
        met.inspect(|it| looks.felt(*it));
        el.leave_untold(&mut made, met);
    }
    if !el.hand_in_reads() {
        looks.felt(Limit::Body);
    }
    if !seen {
        made.stop = Some(stopped(Limit::Body));
        (made.rows.iter_mut()).for_each(|row| row.kernel = Kernel::Unadmitted);
    }
    // (what this reads is handed in only if a term is found wrong)
    let refused = |no: &Finding| by_the_kernel(no) && !at_a_limit(no);
    let mut misplaced = false;
    if values::hold::HOLDS && !wording && made.stop.as_ref().is_some_and(refused) {
        misplaced = el.m.are_held(to_be_held).is_none();
    } else if made.stop.is_none() && !guessing {
        match el.m.are_held(to_be_held) {
            Some(unheld) => (made.unheld, made.hold_broke) = (unheld, el.m.what_broke_the_hold()),
            None => {
                // (it may have gone by a body that the group does not see yet)
                let seen = el.hand_in_reads();
                if !seen {
                    looks.felt(Limit::Body);
                }
                made.stop = Some(match seen {
                    true => Finding::internal(at, filled_in_wrongly(el.m.was_not_held())),
                    false => stopped(Limit::Body),
                });
                (made.rows.iter_mut()).for_each(|row| row.kernel = Kernel::Unadmitted);
            }
        }
    }
    made.told.bodies_read.append(&mut el.told.bodies_read);
    made.broke = std::mem::take(&mut el.m.broke);
    made.broke.extend(misplaced.then(|| {
        "the kernel refuses a term that antt filled in, and that was not written as it was found".into()
    }));
    looks.passes(Door::Out);
    room.trade(&mut el);
    room.names = el.names;
    let next = match again {
        true => Next::Words,
        false if unmet => Next::AsFinished,
        false => Next::Nothing,
    };
    (made, next)
}

impl<'a, 'h> El<'a, 'h> {
    /// What is done after the run has the run's limit again, beside what showing may take.
    fn telling(&mut self, work: impl FnOnce(&mut Self)) -> Result<(), Stopped> {
        let beside = self.m.meter.beside(SHOWN_IN_ALL);
        let meter = std::mem::replace(&mut self.m.meter, beside);
        self.told.began = self.m.meter.spent();
        self.m.reads_to_show(true);
        let told = catch(self, |el| el.m, work);
        self.m.reads_to_show(false);
        self.m.meter = meter;
        told
    }

    pub(crate) fn new(
        m: &'a mut Machine<'h>,
        tree: &'a Tree,
        looks: &'a dyn Looks,
        tactics: &'a dyn Tactics,
        mode: &'a Mode,
        mut names: crate::cx::Names,
    ) -> Self {
        names.begin(
            tree.vars(),
            Ambient {
                decl: tree.root(),
                declared_type: false,
                instances: 0,
                members: 0,
                serving: 0,
                split: false,
                leaf: 0,
                second: false,
                there: 0,
                form: 0,
                compared: 0,
                assumed: 0,
                unfolded: 0,
                header: 0,
                again: 0,
                listing: false,
                opens_a_name: false,
                in_axiom_statement: false,
                in_a_value: false,
                in_where: false,
                reading: 0,
                in_a_form: false,
                calls: 0,
                copy: 0,
                case: 0,
                case_outside: 0,
                copied: 0,
                unnamed: 0,
                guest: false,
                parameters: 0,
            },
        );
        El {
            m,
            tree,
            looks,
            sees: looks,
            tactics,
            mode,
            wording: false,
            guessing: false,
            sketch: false,
            leaves: false,
            rests_on: None,
            names,
            spelled: vec![Name(0); tree.names()],
            w: Default::default(),
            told: Default::default(),
            levels: Default::default(),
            items: Default::default(),
            calls: Default::default(),
            decls: Default::default(),
            faces: Default::default(),
            now: Default::default(),
            records: Default::default(),
            lifts: Default::default(),
            skeletons: Default::default(),
            looked: Default::default(),
            ends: Default::default(),
            keys: Default::default(),
            matches: Default::default(),
            tasks: Default::default(),
            unifier: Default::default(),
            read: crate::text::Reading::of(tree),
        }
    }

    fn root(&mut self, made: &mut Made) -> Res {
        // (the numbers of levels past so many parameters are those of blanks)
        let most = (0..self.tree.decls()).map(|d| self.tree[DeclId::new(d)].levels.len());
        let most = most.max();
        if most >= Some(values::level::MOST_PARAMETERS as usize) {
            values::limit::limit(values::Limit::Ids)
        }
        self.begin_group();
        let (told, root) = (self.told.mark(), self.tree[self.tree.root()].kind);
        let found = (self.declaration(made)).or_else(|no| self.with_what_failed(no));
        let found = found.map_err(|no| match self.rests_on.take() {
            Some(skipped) if blames_the_text(&no) => skipped,
            _ => no,
        });
        if self.lifts.answered {
            self.told.back_to(told);
            (made.rows, made.opened) = (Vec::new(), self.lifts.opened.take());
            return Ok(());
        }
        made.opened = (self.lifts.opened.take()).filter(|_| matches!(root, DeclKind::Open { .. }));
        // (text behind an `open` line may be refused for that line's fault, which is then told)
        let opens = |d| matches!(self.tree[DeclId::new(d)].kind, DeclKind::Open { .. });
        let a_field_opens = matches!(root, DeclKind::Record { lines, .. } if self.tree[lines].iter().any(|it| it.opened.is_some()));
        let passed_over = match (found.is_ok(), made.unsolved.len()) {
            // (a run that guesses ends with the body, and never stands)
            (true, 0) if !self.guessing => self.nothing_is_passed_over(),
            _ if (1..self.tree.decls()).any(opens) || a_field_opens => Ok(()),
            _ => self.no_text_is_refused(),
        };
        if self.group_holds(crate::text::HOLE) {
            made.holes_spared = self.holes_in_reserve();
        }
        passed_over.and(found)
    }

    pub(crate) fn nothing_is_passed_over(&self) -> Res {
        self.no_text_is_refused()?;
        self.all_clauses_are_checked()?;
        self.all_text_is_asked_about()?;
        self.all_readings_are_compared()?;
        self.all_holes_are_met()?;
        self.all_text_is_read()
    }

    /// A rule goes another way after this refusal. If it was for what is not admitted, or for a limit, no later fault can be laid to the
    /// text.
    pub(crate) fn passes_over(&mut self, no: &Finding) {
        if no.kind() == Kind::DependsOnUnadmitted || at_a_limit(no) {
            self.rests_on.get_or_insert_with(|| no.clone());
        }
    }

    /// A refusal of the kernel's, at the text from which the fault comes.
    fn at_its_text(&mut self, no: Finding) -> Finding {
        let large = no.kind() == Kind::KernelRejected(KernelKind::LevelTooLarge);
        match large.then(|| self.levels_hold(Default::default())) {
            Some(Err(placed)) => placed,
            _ => self.at_its_clause(no),
        }
    }

    fn declaration(&mut self, made: &mut Made) -> Res {
        let d = self.tree.root();
        if !matches!(
            self.tree[d].kind,
            DeclKind::Function { .. } | DeclKind::Mutual(_)
        ) {
            self.write_out_the_patterns()?;
        }
        match self.tree[d].kind {
            DeclKind::Function { .. } if self.tree[d].sealing.bundle => self.bundle(d, made),
            DeclKind::Function { .. } => self.declare_functions(d, &[d], made),
            DeclKind::Data { .. } => self.data(&[d], made),
            DeclKind::Record { .. } => self.record(d, made),
            DeclKind::Mutual(members) => self.mutual(d, &self.tree[members], made),
            DeclKind::Open { .. } => self.open_line(d, made),
            DeclKind::Ruleset(_) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
