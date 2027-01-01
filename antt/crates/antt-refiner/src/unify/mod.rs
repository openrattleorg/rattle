// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The unifier is conversion with this handler at blanks (s5 §5.3, §5.9).

mod cases;
mod guess;
mod record;
mod scan;
mod solve;

use crate::wait::{On, Role, Stage};
use crate::{Cx, El, Res};
use antt_tree::Finding;
use antt_tree::finding::{Blocked, LevelOrigin, Why};
use antt_values::conv::{self, Answer, Conv, Host, Judgment, Said};
use antt_values::hash::{Map, Set};
use antt_values::view::Sort;
use antt_values::{BlankId, Entry, Kind, Level, Machine, Name, Node, Open, Tag, Tm, Val, View};
pub use guess::{Guess, arguments_of_calls, as_it_stood, guessed};
pub use record::{contract, contract_to_tell, give_laws, give_unit, give_units, refine_to_product};
use solve::Tried;
pub use solve::prune;

/// `a ≡ b` at `ty`, or as types. Faces and symbols are already put into all three.
#[derive(Clone, Copy)]
pub struct Pair {
    /// the first level that is free
    pub depth: u32,
    pub ty: Option<Val>,
    pub a: Val,
    pub b: Val,
    /// the unifier's own; 0 at first
    pub more: u32,
}

impl Pair {
    pub fn at(cx: Cx, ty: Option<Val>, a: Val, b: Val) -> Pair {
        Pair {
            depth: cx.depth(),
            ty,
            a,
            b,
            more: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Problem {
    Pair(Pair),
    /// the universe of this blank's solution is owed
    Sort(BlankId),
}

impl Problem {
    pub fn guards(&self) -> bool {
        matches!(self, Problem::Pair(_))
    }
}

pub enum Compared {
    Held,
    /// it, or a part of it, has been parked
    Waits,
    Differs(Why),
}

/// What a question that solves nothing comes to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Yes,
    No,
    Waits(crate::wait::On),
}

#[derive(Default)]
pub struct State {
    /// the blanks that were split
    split: Vec<BlankId>,
    /// of a field's blank: its record's blank, and its label
    field_of: Map<BlankId, (BlankId, Name)>,
    /// how many jobs there were when a call or a check last had its last word
    pub spoke: u32,
    /// whether `the_way_back` and `what_stood_beside` have solved a blank
    gave: [bool; 2],
    /// calls of one definition that have met while an argument may have been an open blank
    pub calls: Vec<(Pair, crate::wait::Site)>,
    pub met: Set<[Val; 2]>,
    /// why the comparison in hand differs
    why: Why,
    /// another comparison, which was run meanwhile, has failed
    failed: Option<Finding>,
    /// the comparison in hand as its rule made it, and those of which parts wait
    pub whole: Option<Pair>,
    wholes: Vec<Pair>,
    /// the number of the binders that the one in hand opens, and those of the others
    opens: (u32, Vec<u32>),
    /// pairs that the rule for cases did not decide, with the blanks that stopped it
    in_vain: Map<(Val, Val, [u32; 2]), Vec<conv::On>>,
    /// the types of the comparison in hand were last looked at for this blank
    looked: Option<BlankId>,
    /// by the number of a comparison, what its dear questions at a horizon have taken
    paid_in_vain: Map<u32, u64>,
    /// cases whose head forms the rule for cases did not reach within its allowance
    dear: Set<Tm>,
    /// in the audit build: where a pair that was left to the kernel differs, or else could not be compared
    pub left_apart: Vec<(Option<antt_tree::Place>, bool)>,
    /// the stuck sides against which it has met its bound in the run that decides
    pub at_the_bound: Set<Tm>,
    /// what the kernel has said of long comparisons; only a run that decides asks
    pub judged: Map<Vec<u8>, antt_tree::made::Answer>,
}

type C<'c, 'a, 'h> = Conv<'c, 'h, El<'a, 'h>>;

/// The work that a head form may take before a horizon.
const A_LOOK: u64 = 1 << 14;

/// In the order of the words that a pair carries; the first two are conversion's.
const REASONS: [Blocked; 15] = {
    use Blocked::*;
    [
        TypeNotKnown,
        LevelNonUnitary,
        Hole,
        NotAPattern,
        NonLinear,
        UnfoldedSince,
        Occurs,
        Scope,
        ScopeUnread,
        OccursUnread,
        PruningTypeIllFormed,
        FlexFlex,
        TermWaits,
        StuckElimination,
        NotInvertible,
    ]
};
const UNDER_FACE: u8 = REASONS.len() as u8;

fn word(why: Blocked) -> u8 {
    REASONS.iter().position(|&it| it == why).expect("a reason") as u8
}

impl<'h> Host<'h> for El<'_, 'h> {
    #[inline(always)]
    fn machine(&self) -> &Machine<'h> {
        self.m
    }

    #[inline(always)]
    fn machine_mut(&mut self) -> &mut Machine<'h> {
        self.m
    }

    fn would_be_chosen(&self, b: BlankId) -> bool {
        self.is_of_an_entry(b)
    }

    fn is_last(&self) -> bool {
        self.stage() == Stage::Last
    }

    fn calls_have_met(&mut self, depth: u32, [a, b]: [Val; 2]) {
        if self.tree.decls() > 0 && !self.is_in_a_try() && self.unifier.met.insert([a, b]) {
            whole(self);
            let (of, site) = (
                self.unifier.whole.expect("a comparison"),
                self.site().clone(),
            );
            (self.unifier.calls).push((Pair { depth, a, b, ..of }, site));
        }
    }

    fn blank(c: &mut Conv<'_, 'h, Self>, j: Judgment) -> Said {
        at_blank(c, j)
    }

    fn types_first(c: &mut Conv<'_, 'h, Self>, whole: Judgment) {
        let (mut found, why) = (Vec::new(), c.host.unifier.why.take());
        c.within_its_own(A_LOOK, |m| m.stuck_parts(whole, &mut found));
        let until = c.meter.spent() + A_LOOK;
        for j in found {
            let (now, on) = ([j.a, j.b], [j.a, j.b].map(|v| c.blocker(v)));
            let left = until.saturating_sub(c.meter.spent());
            let wanted = c.host.unifier.looked.filter(|&b| c.is_wanted(b));
            let open = |k: &usize| wanted.is_some() && [on[*k], on[1 - k]] == [wanted, None];
            // (the part that tells it may tell more)
            if let Some(k) = (0..2).find(open).filter(|_| left > 0 && !c.is_cut())
                && let Some(Said::Again(a, b)) =
                    cases::invert(c, j, now[k], [now[1 - k], j.met[1 - k]], left)
            {
                c.premise(j.cx, Val::NONE, a, b);
            }
        }
        c.host.unifier.why = why;
    }

    fn levels(&mut self, l: Level, m: Level) -> Answer {
        match self.levels_equal(l, m) {
            Compared::Held => Answer::Holds,
            Compared::Waits => Answer::Waits,
            Compared::Differs(why) => {
                self.unifier.why = why;
                Answer::Differs
            }
        }
    }

    fn park(&mut self, it: conv::Pair, on: &[conv::On]) {
        let mut seen = antt_values::Set::default();
        let new = |it: &On| on.len() < 2 || seen.insert(*it);
        let all = Vec::from_iter(on.iter().map(|&it| waits_on(it)).filter(new));
        let why = match REASONS.get(it.why as usize) {
            Some(&why) => why,
            None => Blocked::UnderFace(self.show(self.site().cx, Val::TOP)),
        };
        let pair = Pair {
            depth: it.depth,
            ty: it.ty.some(),
            a: it.a,
            b: it.b,
            more: whole(self),
        };
        // (one that was given up wakes nothing)
        let unsolved = |it| match it {
            conv::On::Blank(b) => self.m.solution(b).is_none(),
            it => self.m.is_open(it),
        };
        match on.iter().all(|&it| unsolved(it)) {
            true => El::park(self, Problem::Pair(pair), &all, why),
            false => self.park_soon(Problem::Pair(pair)),
        }
    }

    fn catch_up(&mut self) -> bool {
        // (an error that is already there stays: it is what ends the comparison)
        if self.unifier.failed.is_none() {
            self.unifier.failed = self.run_woken().err();
        }
        self.unifier.failed.is_none()
    }

    fn may_judge(&mut self) -> bool {
        let it = self.unifier.whole.map(|it| from_its_start(self, it));
        let depth = self.site().cx.depth();
        self.tree.decls() > 0 && it.is_some_and(|it| it.depth == depth && self.nothing_open_in(it))
    }

    fn judges(&mut self, share: &mut Option<u64>) -> Option<bool> {
        let (it, site) = (from_its_start(self, self.unifier.whole?), self.site());
        let found = self.judged((site.cx, site.face, Some(site.at)), it, share);
        found.unwrap_or_else(|no| {
            self.unifier.failed = Some(no);
            Some(false)
        })
    }

    fn keeps(c: &mut Conv<'_, 'h, Self>, j: Judgment) -> bool {
        if cfg!(antt_audit_comparisons) && !c.host.wording {
            let ty = c.type_of_pair(j).unwrap_or(Val::NONE);
            c.host.audit_what_is_left(j.cx.depth, [ty, j.a, j.b]);
        }
        c.host.wording && {
            let ty = c.type_of_pair(j).unwrap_or(Val::NONE);
            c.host.differ_at_small_cost(j.cx.depth, [ty, j.a, j.b])
        }
    }
}

/// The number of the comparison in hand, from 1.
fn whole(el: &mut El) -> u32 {
    let whole = el.unifier.whole.as_mut().expect("a comparison");
    if whole.more == 0 {
        el.unifier.wholes.push(*whole);
        el.unifier.opens.1.push(el.unifier.opens.0);
        whole.more = el.unifier.wholes.len() as u32;
    }
    whole.more
}

/// The comparison as its rule asked it.
pub fn from_its_start(el: &El, it: Pair) -> Pair {
    if it.more == 0 {
        it
    } else {
        as_it_was_asked(el, it)
    }
}

/// The comparison of which this one is a part.
pub fn as_it_was_asked(el: &El, part: Pair) -> Pair {
    el.unifier.wholes[part.more as usize - 1]
}

fn waits_on(on: conv::On) -> On {
    match on {
        conv::On::Blank(b) => On::Blank(b),
        conv::On::Level(p) => On::Level(p),
    }
}

fn sides(pair: Pair) -> [Val; 3] {
    [pair.ty.unwrap_or(Val::NONE), pair.a, pair.b]
}

/// Solves what is forced and parks what must wait. `leave`: parts with nothing open may be left to the kernel.
/// An `Err` is the failure of another comparison, which was run meanwhile.
pub fn compare(el: &mut El, pair: Pair, leave: bool) -> Res<Compared> {
    let (outer, stage) = (el.unifier.why.take(), el.stage() as u32);
    let whole = el.unifier.whole.replace(pair);
    let opens = match pair.more.checked_sub(1) {
        Some(k) => el.unifier.opens.1[k as usize],
        None => el.m.a_comparison(sides(pair)),
    };
    let around = std::mem::replace(&mut el.unifier.opens.0, opens);
    let looked = std::mem::take(&mut el.unifier.looked);
    // (for words the universes of two types with other heads are asked last, so that types that differ decide no level)
    let last = el.wording && pair.ty.is_none() && {
        let [one, other] = [pair.a, pair.b].map(|v| (v.tag(), el.m.head_call(v).0));
        one != other || one.0 != Tag::Pi && one.1.is_none()
    };
    let mut answer = match pair.ty.is_some() || last || levels_first(el, pair) {
        true => Conv::new(el).unify((pair.depth, opens), sides(pair), stage, leave),
        false => Answer::Differs,
    };
    if last && answer != Answer::Differs && !levels_first(el, pair) {
        answer = Answer::Differs;
    }
    (el.unifier.opens.0, el.unifier.looked) = (around, looked);
    let why = std::mem::replace(&mut el.unifier.why, outer);
    el.unifier.whole = whole;
    if let Some(failed) = el.unifier.failed.take() {
        return Err(failed);
    }
    Ok(match answer {
        Answer::Holds => Compared::Held,
        Answer::Waits => Compared::Waits,
        Answer::Differs => Compared::Differs(why),
    })
}

/// A parked problem, at `el.stage()`.
pub fn resume(el: &mut El, problem: Problem) -> Res<Compared> {
    match problem {
        Problem::Pair(pair) => compare(el, pair, el.may_leave_again()),
        Problem::Sort(b) => Ok(solve::owed_universe(el, b)),
    }
}

/// As they stand: nothing is solved or parked.
pub fn ask(el: &mut El, pair: Pair) -> Asked {
    match Conv::new(el.m).ask(pair.depth, sides(pair)) {
        Ok(()) => Asked::Yes,
        Err(None) => Asked::No,
        Err(Some(on)) => Asked::Waits(waits_on(on)),
    }
}

/// On a face, the value of the term behind a bare stand-in, if its comparisons hold there.
pub fn through_face(el: &mut El, v: Val) -> Option<Val> {
    let View::Blank(g, at) = el.m.view(v) else {
        return None;
    };
    let (tm, cx, own) = (el.behind(g)?, el.origin(g).cx.k, el.m.row(g).cx);
    let term = antt_values::At { tm, cx };
    let (mut met, mut known) = (Vec::<(Val, u32)>::new(), Val::TOP);
    let mut dims = Vec::from_iter(el.m.cube_levels(own));
    dims.retain(|&l| el.m.entry_at(own, l) == Entry::Dim);
    for &l in dims.iter().rev() {
        let r = el.m.at_level(at, l);
        let first = met.iter().find(|it| it.0 == r).map(|it| Val::dim(it.1));
        let equation = el.m.cof_eq(
            Val::dim(l),
            first.unwrap_or(if r.atom().is_none() { r } else { Val::dim(l) }),
        );
        known = el.m.cof_and(known, equation);
        met.push((r, l));
    }
    let pending = Vec::from_iter(
        el.pending(g)
            .into_iter()
            .map(|it| (it.0, it.1.cx.k, it.1.face)),
    );
    let holds = |(problem, cx, face): (_, antt_values::Cx, _)| match problem {
        // (what other text has asked says nothing of these dimensions)
        Problem::Pair(_) if !el.m.is_made_from(cx, term.cx) => false,
        Problem::Pair(part) => {
            let pair = el.unifier.wholes[part.more as usize - 1];
            let mut there = el.m.cof_and(known, face);
            for &l in &dims {
                let fixed = el.m.cof_eq(Val::dim(l), el.m.at_level(cx.env, l));
                there = el.m.cof_and(there, fixed);
            }
            el.m.clauses(there).all(|s| {
                let [ty, a, b] = sides(pair).map(|v| el.m.subst(v, s));
                el.m.conv(pair.depth as usize, ty, a, b)
            })
        }
        Problem::Sort(_) => true,
    };
    (known != Val::TOP && pending.into_iter().all(holds)).then(|| el.m.value_in_place_of(v, term))
}

/// Equal types lie in one universe; that is asked where it decides a blank.
fn one_universe(el: &mut El, depth: u32, [a, b]: [Val; 2]) -> bool {
    let [a, b] = [a, b].map(|v| el.m.open(v));
    let universes = a.as_universe().and(b.as_universe()).is_some();
    if el.m.open_blanks()[1] == 0 || !a.meta() && !b.meta() || universes {
        return true;
    }
    // (a signature whose level hangs on a hole keeps its body back)
    let hole = |el: &mut El, v| {
        let v = el.m.force(v);
        (el.m.blocker(v)).is_some_and(|b| el.hangs_on_a_hole(On::Blank(b)))
    };
    if el.sketch && (hole(el, a) || hole(el, b)) && el.ambient(el.site().cx).declared_type {
        return true;
    }
    let [Sort::Kan(l), Sort::Kan(m)] = [a, b].map(|v| el.m.sort_of(depth, v)) else {
        return true;
    };
    let open = |l| el.m.terms.has_blank(l);
    // (a hole for a type may be filled with one that takes implicit arguments first)
    let of_a_hole = |p| match el.level_origin(p).1 {
        LevelOrigin::UniverseOf(b) => el.role(BlankId(b.0)) == Role::Hole,
        _ => false,
    };
    let decides =
        |l, m| open(l) && !open(m) && (el.m.terms.atom(l)).is_some_and(|it| !of_a_hole(it.0));
    if !decides(l, m) && !decides(m, l) {
        return true;
    }
    // (for words, two types that differ at sight decide nothing)
    let differ = |m: &mut Machine| Conv::new(m).ask(depth, [Val::NONE, a, b]) == Err(None);
    !(el.wording && el.m.within(4096, differ) == Some(true)) && el.levels(l, m) != Answer::Differs
}

/// `one_universe`; or, of two function types, that they end in equal universes or declared types, behind the binders that both write.
fn levels_first(el: &mut El, Pair { depth, a, b, .. }: Pair) -> bool {
    if el.m.open_blanks()[1] == 0 || a.tag() != Tag::Pi || b.tag() != Tag::Pi {
        return one_universe(el, depth, [a, b]);
    }
    let (terms, [lv, lw]) = (el.m.terms, [a, b].map(|v| el.m.scope_of(v).lv));
    let [mut t, mut u] = [a, b].map(|v| el.m.text_in(v));
    while let (Node::Pi(dom, x), Node::Pi(_, y)) = (terms.node(t), terms.node(u)) {
        if let Node::PrfSort(_) = terms.node(dom) {
            return true;
        }
        (t, u) = (x, y);
    }
    let (one, other);
    let (ls, ms) = match (terms.node(terms.head_of(t)), terms.node(terms.head_of(u))) {
        (Node::Type(l), Node::Type(m)) => {
            (one, other) = ([l], [m]);
            (&one[..], &other[..])
        }
        (Node::Data(d, s, ls), Node::Data(e, r, ms)) if (d, s) == (e, r) => {
            (terms.levels(ls), terms.levels(ms))
        }
        (Node::Record(d, ls), Node::Record(e, ms)) if d == e => {
            (terms.levels(ls), terms.levels(ms))
        }
        _ => return true,
    };
    ls.iter().zip(ms).all(|(&l, &m)| {
        let (l, m) = (el.m.level_in(lv, l), el.m.level_in(lw, m));
        l == m || el.levels(l, m) != Answer::Differs
    })
}

/// An open blank under frames.
struct Spine {
    id: BlankId,
    head: Val,
    /// the innermost first
    frames: Vec<Val>,
    /// how many of them, from the first, are applications
    applied: usize,
}

impl Spine {
    fn of(m: &Machine, mut v: Val) -> Option<Spine> {
        let mut frames = Vec::new();
        while v.stale() && m.is_frame(v) {
            frames.push(v);
            v = m.part(v, 0);
        }
        let View::Blank(id, _) = m.view(v) else {
            return None;
        };
        frames.reverse();
        let applies = |&&f: &&Val| matches!(m.kind(f), Kind::App | Kind::ExtApp);
        let applied = frames.iter().take_while(applies).count();
        Some(Spine {
            id,
            head: v,
            frames,
            applied,
        })
    }

    /// The blank under its applications.
    fn applied(&self) -> Val {
        self.frames[..self.applied]
            .last()
            .copied()
            .unwrap_or(self.head)
    }

    /// The first frame that is no application.
    fn next(&self, m: &Machine) -> Option<Kind> {
        self.frames.get(self.applied).map(|&f| m.kind(f))
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "bindings are in the key of the session"
)]
fn at_blank(c: &mut C, j: Judgment) -> Said {
    let (now, spines) = ([j.a, j.b], [j.a, j.b].map(|v| Spine::of(c, v)));
    let role = spines
        .each_ref()
        .map(|s| s.as_ref().map(|s| c.host.role(s.id)));
    let (mut waits, mut refused) = (None, None);
    if let [Some(x), Some(y)] = &spines
        && x.id == y.id
    {
        if x.frames.len() + y.frames.len() == 0 {
            if c.as_they_stand(j) {
                return Said::Is(true);
            }
            if role[0] == Some(Role::Free) && solve::intersect(c, j) {
                return Said::Again(j.a, j.b);
            }
            c.note(conv::On::Blank(x.id));
            return Said::Waits(word(Blocked::FlexFlex));
        }
        let bare = |s: &Spine| s.next(c) == Some(Kind::OutS) && s.frames.len() == s.applied + 1;
        if bare(x)
            && bare(y)
            && let Some(said) = solve::both_out(c, j, [x, y])
        {
            return said;
        }
        waits = Some(word(Blocked::FlexFlex));
    }
    let younger = match &spines {
        [Some(x), Some(y)] => usize::from(y.id > x.id),
        _ => 0,
    };
    let before = c.moves();
    for k in [younger, 1 - younger] {
        let Some(spine) = &spines[k] else {
            continue;
        };
        let bare = |s: &Spine| s.next(c).is_none() && !c.host.ends_before(spine.id, s.id);
        let hole = role[1 - k] == Some(Role::Hole) && spines[1 - k].as_ref().is_some_and(bare);
        let free = matches!(role[k], Some(Role::Free | Role::Instance)) && !hole;
        // (another blank that repeats a variable has no head to give, and what is read later may say more)
        let headless = |c: &mut C, s: &Spine| {
            role[1 - k] == Some(Role::Free)
                && s.next(c).is_none()
                && solve::repeats(c, s, j.cx.depth)
        };
        if !j.cx.late && spines[1 - k].as_ref().is_some_and(|s| headless(c, s)) {
            waits = waits.or(Some(word(Blocked::FlexFlex)));
            continue;
        }
        let tried = match spine.next(c) {
            _ if spines[1 - k].as_ref().is_some_and(|s| s.id == spine.id) => continue,
            None if free => solve::solve(c, j, spine, [j.met[1 - k], now[1 - k]]),
            Some(Kind::OutS) if spine.frames.len() == spine.applied + 1 => {
                solve::out(c, j, spine, j.met[1 - k], free)
            }
            _ => continue,
        };
        match tried {
            Tried::Said(said) => return said,
            // (a premise has solved or pruned something, so the sides are to be looked at anew)
            _ if c.moves() != before => return Said::Again(j.met[0], j.met[1]),
            Tried::Waits(why) => waits = waits.or(Some(why)),
            Tried::Refused(why) => refused = refused.or(Some(why)),
        }
    }
    if let (None, Some(why)) = (waits, refused) {
        c.host.unifier.why = Some(Box::new(why));
        return Said::Is(false);
    }
    if j.types() && !one_universe(c.host, j.cx.depth, now) {
        return Said::Is(false);
    }
    let on = now.map(|v| c.blocker(v));
    let said = not_solved(c, j, &spines, on);
    on.iter()
        .flatten()
        .for_each(|&b| c.note(conv::On::Blank(b)));
    said.unwrap_or_else(|| {
        let by_role = role.iter().flatten().find_map(|role| match role {
            Role::Hole => Some(Blocked::Hole),
            Role::StandIn => Some(Blocked::TermWaits),
            _ => None,
        });
        let kan = |v| match c.view(v) {
            View::Rigid(d, ..) => c.is_op(d),
            view => matches!(view, View::Kan(_) | View::OutS(_) | View::Cube(_)),
        };
        let stuck = match now.into_iter().any(kan) {
            true => Blocked::StuckElimination,
            false => Blocked::NotInvertible,
        };
        Said::Waits(waits.unwrap_or(word(by_role.unwrap_or(stuck))))
    })
}

/// No side is solved as the pair stands.
fn not_solved(
    c: &mut C,
    j: Judgment,
    spines: &[Option<Spine>; 2],
    on: [Option<BlankId>; 2],
) -> Option<Said> {
    use conv::Reads::{AtMostOne, One};
    let (now, stage) = ([j.a, j.b], c.host.stage());
    for (spine, other) in spines.iter().zip([now[1], now[0]]) {
        let Some(spine) = spine.as_ref().filter(|s| s.next(c) == Some(Kind::Proj)) else {
            continue;
        };
        // (against the same field of another value, what is read later may solve it whole)
        let (last, shown) = (*spine.frames.last().expect("a field"), c.a_few_steps(other));
        let field = |c: &C, v: Val| c.is_frame(v) && c.header(v) == c.header(last);
        let alike = shown.waits() || field(c, other) || field(c, shown);
        // (against a hole no field is solved, but in an entry)
        let a_hole = |&b: &_| c.host.role(b) == Role::Hole && !c.host.ends_before(spine.id, b);
        let a_hole = on.iter().flatten().any(a_hole);
        // (at a type with one element the pair would hold, and tell nothing)
        let one = |c: &mut C| {
            let ty = c.type_of_pair(j);
            ty.is_some_and(|ty| matches!(c.is_read(j.cx.depth, ty), One | AtMostOne))
        };
        // (where it stands at a term, its fields would stand there too, so that it helps other pairs at most)
        let at_a_term = |c: &mut C| {
            let found = solve::invert(c, spine, j.cx.depth, stage);
            stage < Stage::Last && found.is_err_and(|why| why == word(Blocked::NotAPattern))
        };
        let due = (j.cx.late || !alike || one(c)) && !a_hole && !at_a_term(c);
        if due && record::split(c.host, spine) {
            return Some(Said::Again(j.met[0], j.met[1]));
        }
    }
    let in_a_look = !j.cx.late && stage > Stage::Walk;
    let cases = (stage >= Stage::Invert || !c.host.is_trying()) && on.contains(&None) && !in_a_look;
    let eliminated = |c: &C, v: Val| cases::under_cases(c, v).is_some();
    if let Some(k) = now.iter().position(|v| v.waits()) {
        // (what names no blank comes to no blank; its head form is wanted only to be held against what the other is stuck in)
        // (beside a hole it matters only whether it comes to that hole)
        let names = |c: &mut C, hole: BlankId| {
            let mut open = Vec::new();
            c.every_open(now[k], &mut Default::default(), &mut open);
            open.contains(&Ok(hole))
        };
        if let Some(spine) = &spines[1 - k]
            && !(cases && eliminated(c, now[1 - k]))
            && (c.open_in(now[k]) == Open::Nothing
                || c.host.role(spine.id) == Role::Hole
                    && spine.next(c).is_none()
                    && !names(c, spine.id))
        {
            let ty = c.type_of_pair(j)?;
            return (c.is_read(j.cx.depth, ty) == conv::Reads::One).then_some(Said::Is(true));
        }
        let goes = j.cx.late || c.within(A_LOOK, |m| m.force(now[k])).is_some();
        return goes.then_some(Said::GoesOn);
    }
    // (a blank there takes what stands against it)
    if c.come_to_nothing(now) {
        return Some(Said::GoesOn);
    }
    let passed = c.passed();
    if c.as_they_stand(j) {
        // (the yes passed over a blank at a type with one element: if that is not given the element, it may take the other side)
        let mut open = Vec::new();
        if c.passed() != passed && (stage < Stage::Last || c.has_met_an_empty_type()) {
            (now.iter()).for_each(|&v| c.every_open(v, &mut Default::default(), &mut open));
        }
        let takes = |b| {
            let (depth, ty) = (c.row(b).cx.depth, c.row(b).ty);
            match c.is_read(depth, ty) {
                One => stage < Stage::Last && c.only_element(depth, ty).is_none(),
                it => it == AtMostOne,
            }
        };
        return (!open.into_iter().flatten().any(takes)).then_some(Said::Is(true));
    }
    if c.is_cut() {
        return Some(Said::Is(false));
    }
    let ty = c.type_of_pair(j).and_then(|ty| c.kind_of(ty));
    let eta = matches!(ty, Some(Kind::Pi | Kind::Ext | Kind::RecTy | Kind::Record));
    let free = |s: &Spine| c.host.role(s.id) == Role::Free;
    let splits =
        j.cx.late && now.iter().any(|v| v.tag() == Tag::Rec) && spines.iter().flatten().any(free);
    if eta && (splits || cases && now.iter().any(|&v| eliminated(c, v))) {
        return Some(Said::Eta);
    }
    let k = on
        .iter()
        .position(Option::is_some)
        .filter(|_| on.contains(&None))?;
    if stays_stuck(c, now[k]) && now[1 - k].stuck() && c.alike(j.a, j.b) {
        return Some(Said::GoesOn);
    }
    cases.then(|| cases::invert(c, j, now[k], [now[1 - k], j.met[1 - k]], u64::MAX))?
}

/// An elimination with no frame on it that gives a constructor if it computes.
fn stays_stuck(m: &mut Machine, v: Val) -> bool {
    let at = match m.kind(v) {
        Kind::Rigid | Kind::StuckTCoe => return true,
        Kind::StuckCoe => {
            let z = m.fresh_for(m.part(v, 2));
            m.app(m.part(v, 2), Val::dim(z))
        }
        Kind::StuckHCom => m.part(v, 2),
        _ => return false,
    };
    m.force(at).tag() == Tag::Data
}
