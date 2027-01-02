// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! How a call of a key fits a term: at its top as the term is written, and below that up to terms that are alike.

use super::keys::Lemma;
use super::read::quoted;
use super::terms::{Brought, Code, Head, N};
use super::told::Count;
use super::told::OrBroken;
use super::{Search, Stop, Try};
use crate::int::Int;
use crate::omega::kit::K;
use crate::tc::within;
use antt_values::{Level, Levels, Map, Name, Ren, Set, Tag, Tm, Val, View};

/// The most ways that are sought for one part of a key at one term.
pub const WAYS: usize = 16;
/// The most parts that are fitted by their writings along one way.
const SPELLED: usize = 64;
/// How many parts with several ways are gone into, one under the other.
const DEEP: u32 = 400;
/// The count of comparisons in a search.
const MATCHES: u64 = 12_000_000;
/// A part of a key from this height on may be shared, so it is compared with a class once.
const TALL: u32 = 6;

/// How far a call that has computed to a term is unfolded.
const UNFOLDINGS: usize = 8;

/// The steps in which a call's arguments, or a function at a new variable, are read.
const A_READING: u64 = 30_000;

/// For one call at one term: how many choices among alike terms are gone into.
const BRANCHES: u32 = 128;

/// A head, whatever its levels.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Symbol {
    Head(Head),
    Match(Tm),
    /// it fits itself alone
    Itself(N),
    /// under which all numerals are filed
    Numeral,
}

/// The head under all applications, and how many these are.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Top(pub Symbol, pub u32);

#[derive(Default)]
pub struct Kept {
    tops: Vec<Option<Top>>,
    /// a part could not be evaluated
    pub short: bool,
    /// a part that need not fit did not
    pub loose: bool,
    written: Map<Val, Option<N>>,
    /// the types that were asked whether they have one proof
    asked: Set<Val>,
    /// the answers of `ways_for`, by part and class, with the count of changes at which they hold
    ways: (u64, Map<(N, N), Vec<N>>),
}

/// For each argument of the lemma, the term that stands for it.
pub type Way = Vec<Option<N>>;

/// What a late key lets pass.
#[derive(Clone, Copy, Default)]
pub struct Lets {
    /// a variable that occurs twice, at two numbers that are equal at the values
    pub twice: bool,
    /// a variable that an earlier call of the key has told, at any number
    pub told: bool,
    /// a number with no variable, at one that is equal to it at the values
    pub closed: bool,
    /// a variable that occurs twice, at two numbers whose equation follows, if the key is tried ahead of its stage
    pub follows: bool,
}

#[derive(Clone, Copy)]
enum Task {
    /// against the term as it is written
    At(N, N),
    /// against any term that is alike
    Below(N, N),
    /// a type, or an argument that a type or a look-up tells, which need not fit
    Type(N, N),
}

#[derive(Default)]
struct Fitting<'l> {
    /// the level of the first hole, and the lemma whose arguments the holes are
    first: u32,
    lemma: Option<&'l Lemma>,
    lets: Lets,
    way: Way,
    /// parts that are compared once the holes are filled, by evaluating them
    later: Vec<(N, N)>,
    done: (Set<(N, N)>, Vec<(N, N)>),
    /// parts whose writings have been gone into, lest one hold the part again
    spelled: (Set<N>, Vec<N>),
    found: Vec<Way>,
    most: usize,
    branches: u32,
    /// how many parts with several ways stand around
    deep: u32,
}

impl Search<'_, '_, '_> {
    pub fn top(&mut self, n: N) -> Top {
        let (mut way, mut at) = (Vec::new(), n);
        let mut top = loop {
            let known = self.of_matching.tops.get(at.0 as usize).copied().flatten();
            match known {
                Some(it) => break it,
                None if self.head(at) == Head::App => way.push(at),
                None => {
                    let it = Top(self.symbol(at), 0);
                    break self.noted(at, it);
                }
            }
            at = self.kid(at, 0);
        };
        for at in way.into_iter().rev() {
            top = self.noted(at, Top(top.0, top.1 + 1));
        }
        top
    }

    fn noted(&mut self, n: N, top: Top) -> Top {
        let all = &mut self.of_matching.tops;
        if all.len() <= n.0 as usize {
            all.resize(n.0 as usize + 1, None);
        }
        *all[n.0 as usize].insert(top)
    }

    fn symbol(&mut self, n: N) -> Symbol {
        Symbol::Head(match self.head(n) {
            Head::Hole(_) => Head::Hole(0),
            Head::Const(d, _) | Head::Op(d) => Head::Op(d),
            Head::Data(d, sort, _) => Head::Data(d, sort, Levels::NONE),
            Head::Record(r, _) => Head::Record(r, Levels::NONE),
            Head::Type(_) => Head::Type(Level(0)),
            Head::Elim(_) => match self.head(self.kid(n, 1)) {
                Head::Code(_, text) => return Symbol::Match(self.levelless(text)),
                _ => return Symbol::Itself(self.kid(n, 1)),
            },
            Head::Code(Code::Pi, _) => Head::Code(Code::Pi, Tm(0)),
            Head::Code(kind, text) => Head::Code(kind, self.levelless(text)),
            Head::Unknown(text) => Head::Unknown(self.levelless(text)),
            Head::Num(_) | Head::Lit(_) | Head::Unread(_) | Head::Untold => {
                return Symbol::Itself(n);
            }
            head => head,
        })
    }

    /// Its *writings*: the calls that have computed to the term, as they are written.
    pub fn writings(&mut self, n: N) -> Vec<N> {
        self.writings_by(n, None)
    }

    /// The writings whose definitions are among `names`.
    pub fn writings_by(&mut self, n: N, names: Option<&Set<u32>>) -> Vec<N> {
        let Some(calls) = self.terms.calls.get(&n).cloned() else {
            return Vec::new();
        };
        let brought = Brought {
            chain: self.node(n).chain,
            ..Brought::default()
        };
        let (mut all, outer) = (
            Vec::new(),
            std::mem::replace(&mut self.terms.brought, brought),
        );
        for call in self.on_the_way(&calls) {
            if names.is_some_and(|it| !it.contains(&self.tc.m.aux(call))) {
                continue;
            }
            let known = self.of_matching.written.get(&call).copied();
            let it = known
                .unwrap_or_else(|| within(self, |s| s.tc, A_READING, |s| s.call_as_written(call)));
            self.of_matching
                .written
                .insert(call, it.or_broken(&self.broken));
            all.extend(it.filter(|it| !all.contains(it)));
        }
        self.terms.brought = outer;
        all
    }

    /// The calls, and those to which they unfold.
    pub fn on_the_way(&mut self, from: &[Val]) -> Vec<Val> {
        let mut all = Vec::new();
        for &(mut call) in from {
            for _ in 0..UNFOLDINGS {
                all.push(call);
                let next = self.tc.m.step(call);
                call = self.tc.fold(next);
                // (and on through a field that is taken of an instance)
                while let (Tag::Flex, View::App(on, _) | View::Proj(on, _)) =
                    (call.tag(), self.view(call))
                    && let head = self.force(on)
                    && !head.neutral()
                {
                    let next = self.tc.m.replay(call, head);
                    call = self.tc.fold(next);
                }
                if call.tag() != Tag::Call || self.tc.m.is_operation(call) {
                    break;
                }
            }
        }
        all
    }

    fn is_a_written_type(&self, n: N) -> bool {
        matches!(self.head(n), Head::Code(Code::Pi | Code::RecTy, _))
    }

    /// A part of a key and its writings: those of a written type at once, since its name may show what the type has dropped, and
    /// the others under `Means::wide`.
    pub fn forms_of_a_part(&mut self, p: N) -> Vec<N> {
        let more = match self.how.means.wide || self.is_a_written_type(p) {
            true => self.writings(p),
            false => Vec::new(),
        };
        Vec::from_iter([p].into_iter().chain(more))
    }

    /// The ways, no more than `most`, in which the call fits the term as it is written, each an extension of `from`.
    pub fn fits(
        &mut self,
        lemma: &Lemma,
        (call, term): (N, N),
        from: Way,
        (lets, most): (Lets, usize),
    ) -> Try<Vec<Way>> {
        let (first, lemma, way) = (lemma.first, Some(lemma), from);
        let mut it = Fitting {
            first,
            lemma,
            lets,
            way,
            most,
            ..Default::default()
        };
        self.fit(&mut it, vec![Task::At(call, term)])?;
        Ok(it.found)
    }

    /// The terms, the earliest first and no two alike, that stand for the hole where the call fits a term in sight.
    pub fn terms_for(&mut self, call: N, hole: N, most: usize) -> Try<Vec<N>> {
        let top = self.top(call);
        let terms = self.in_sight_at(top).to_vec();
        self.terms_among(terms, call, hole, most)
    }

    /// The same, where it fits one of these.
    pub fn terms_among(&mut self, terms: Vec<N>, call: N, hole: N, most: usize) -> Try<Vec<N>> {
        let levels = Vec::from_iter(self.holes_in(call).into_iter().map(|it| it.0));
        let (Some(&first), Some(&last), Head::Hole(own)) =
            (levels.iter().min(), levels.iter().max(), self.head(hole))
        else {
            return Ok(Vec::new());
        };
        let mut all = Vec::<N>::new();
        for term in terms {
            let way = vec![None; (last - first) as usize + 1];
            let mut it = Fitting {
                first,
                way,
                most,
                ..Default::default()
            };
            self.fit(&mut it, vec![Task::At(call, term)])?;
            for n in
                (it.found.iter()).filter_map(|way| *way.get(own.wrapping_sub(first) as usize)?)
            {
                if all.len() < most && !all.iter().any(|&had| self.alike(had, n)) {
                    all.push(n);
                }
            }
        }
        Ok(all)
    }

    /// The holes in the term, each once, with its level.
    pub fn holes_in(&mut self, p: N) -> Vec<(u32, N)> {
        let all = self.over_holes(&[p]).into_iter();
        let hole = |n| match self.head(n) {
            Head::Hole(level) => Some((level, n)),
            _ => None,
        };
        all.filter_map(hole).collect()
    }

    fn a_comparison(&mut self, it: &Fitting) -> Try {
        let more = 1 + it.way.len() as u64 / 64;
        let before = self.used.matches / 4;
        self.used.matches += more;
        self.toil(self.used.matches / 4 - before);
        match self.used.matches > self.most(MATCHES) {
            true => Err(Stop::Count(Count::Matches)),
            false => Ok(()),
        }
    }

    /// Goes through the tasks, the last first. Where a part has several ways, each is followed to its end.
    fn fit(&mut self, it: &mut Fitting, mut todo: Vec<Task>) -> Try {
        self.probe();
        while let Some(task) = todo.pop() {
            self.a_comparison(it)?;
            let (p, t) = match task {
                Task::At(p, t) => {
                    if self.fit_the_top(p, t, &mut todo) {
                        continue;
                    }
                    return Ok(());
                }
                Task::Type(p, t) if !self.node(p).holes || self.head(t) == Head::Untold => continue,
                Task::Type(p, t) if !matches!(self.head(p), Head::Hole(_)) => {
                    let tried = (p, N(1 << 31 | self.root_alike(t).0));
                    if !it.done.0.insert(tried) {
                        continue;
                    }
                    it.done.1.push(tried);
                    let way = self.fit_apart(it, |s, part| s.fit(part, vec![Task::Below(p, t)]))?;
                    self.of_matching.loose |= way.is_none();
                    it.way = way.unwrap_or(std::mem::take(&mut it.way));
                    continue;
                }
                Task::Below(p, t) | Task::Type(p, t) => (p, t),
            };
            let wide = self.how.means.wide;
            if let Head::Hole(level) = self.head(p) {
                // (a hole that is not the lemma's, at which two functions are compared, fits itself alone and is captured by nothing)
                match it.way.get_mut(level.wrapping_sub(it.first) as usize) {
                    None if p == t => {}
                    None => return Ok(()),
                    Some(None) if self.node(t).holes => return Ok(()),
                    Some(None) if self.is_another_class(it.lemma, p, t) => {}
                    Some(open @ None) => *open = Some(t),
                    Some(&mut Some(u)) => {
                        let passes = self.alike(u, t) || matches!(task, Task::Type(..));
                        if passes
                            || it.lets.twice && self.of_one_value(u, t)
                            || it.lets.told && self.is_a_number(u) && self.is_a_number(t)
                            || it.lets.follows && self.are_one_number(u, t)?
                            || self.are_one_type(u, t)
                        {
                            continue;
                        }
                        let code = |n| matches!(self.head(n), Head::Code(Code::Lam, _));
                        self.met.wants.wide |= code(u) || code(t);
                        if !(wide && self.is_a_function(t)) {
                            return Ok(());
                        }
                        todo.push(Task::Below(u, t));
                    }
                }
                continue;
            }
            let holes = self.node(p).holes;
            if self.terms.proofs.get(&t) == Some(&t) {
                continue;
            }
            if !holes && (self.alike(p, t) || it.lets.closed && self.of_one_value(p, t)) {
                continue;
            }
            if self.node(p).height >= TALL {
                let both = (p, self.root_alike(t));
                if !it.done.0.insert(both) {
                    continue;
                }
                it.done.1.push(both);
            }
            if holes && self.may_match_linear(it, p, t) && self.is_filled(it, p) {
                it.later.push((p, t));
                continue;
            }
            let mut all = Vec::new();
            let forms = match it.spelled.1.len() == SPELLED || it.spelled.0.contains(&p) {
                true => vec![p],
                false => self.forms_of_a_part(p),
            };
            if forms.len() > 1 {
                it.spelled.0.insert(p);
                it.spelled.1.push(p);
            }
            for q in forms {
                all.extend(self.ways_for(q, t).into_iter().map(|u| (q, u)));
            }
            match all[..] {
                [] if let Some(f) = self.as_a_function(it, p, t) => {
                    todo.push(Task::Below(self.kid(p, 0), f));
                }
                [] if holes
                    && self.fits_late()
                    && let Some((x, a, u)) = self.affine_step(p, t) =>
                {
                    it.later.push((p, u));
                    todo.push(Task::Below(x, a));
                }
                [] if holes && (self.may_evaluate(p, t) || self.may_match_linear(it, p, t)) => {
                    it.later.push((p, t));
                }
                [] => match self.a_late_way(p, t) {
                    Some(more) => todo.extend(more),
                    None => return Ok(()),
                },
                [(q, u)] => todo.push(Task::At(q, u)),
                _ if self.is_filled(it, p) => {
                    // (it binds nothing, so whether it fits does not turn on the rest)
                    if (self.fit_apart(it, |s, part| s.fit_each(part, &[], &all))?).is_none() {
                        return Ok(());
                    }
                }
                _ => return self.fit_each(it, &todo, &all),
            }
        }
        self.a_way_is_found(it)
    }

    /// The first way in which a part fits by itself.
    fn fit_apart(
        &mut self,
        it: &mut Fitting,
        work: impl FnOnce(&mut Self, &mut Fitting) -> Try,
    ) -> Try<Option<Way>> {
        if it.deep == DEEP {
            return Ok(None);
        }
        let mut part = Fitting {
            way: it.way.clone(),
            most: 1,
            spelled: std::mem::take(&mut it.spelled),
            later: Vec::new(),
            done: std::mem::take(&mut it.done),
            found: Vec::new(),
            deep: it.deep + 1,
            ..*it
        };
        self.toil(1 + it.way.len() as u64 / 4);
        let done = part.done.1.len();
        work(self, &mut part)?;
        if part.found.is_empty() {
            for both in part.done.1.drain(done..) {
                part.done.0.remove(&both);
            }
        }
        (it.spelled, it.branches, it.done) = (part.spelled, part.branches, part.done);
        Ok(part.found.pop())
    }

    /// Joins two writings of one type or function.
    fn are_one_type(&mut self, a: N, b: N) -> bool {
        let alike = match (self.head(a), self.head(b)) {
            (Head::Code(c, _), Head::Code(d, _)) => c == d && c != Code::Cases,
            (c @ (Head::Data(..) | Head::Record(..)), d) => c == d,
            _ => false,
        };
        alike && self.is_added(a) && self.is_added(b) && self.join_if_they_convert(a, b)
    }

    /// Whether keys fit more terms than at first.
    pub(super) fn fits_late(&self) -> bool {
        self.how.means.wide || self.instances.stage.0 >= 2
    }

    fn is_a_function(&mut self, n: N) -> bool {
        self.type_head(n).tag() == Tag::Pi
    }

    /// What is left where no term of the class has the part's head.
    fn a_late_way(&mut self, p: N, t: N) -> Option<Vec<Task>> {
        let means = self.how.means;
        if !self.met.wants.one_proof && self.is_added(t) {
            let ty = self.type_head(t);
            let new = ty.tag() == Tag::Obj && self.of_matching.asked.insert(ty);
            self.met.wants.one_proof = new && self.has_one_proof(ty);
        }
        if self.instances.stage.0 >= 5 && self.operation(p) == Some(K::Pow) {
            let base = self.numeral(self.kid(p, 0))?.clone();
            let power = self.numeral(self.form(t)?)?.clone();
            self.toil(u64::from(power.bits().min(1_024) / 4));
            let k = self.numeral_term(&exponent(&base, &power)?);
            return Some(vec![Task::Below(self.kid(p, 1), k)]);
        }
        if means.parts && self.operation(p) == Some(K::Add) {
            // (a part of the text's code has been added up)
            let less = self.numeral(self.form(t)?)? - self.numeral(self.kid(p, 1))?;
            let less = (!less.is_neg()).then(|| self.numeral_term(&less))?;
            return Some(vec![Task::Below(self.kid(p, 0), less)]);
        }
        let unread = |s: &Self, n| matches!(s.head(n), Head::Unread(_));
        let far = (self.class_alike(t).into_iter()).find(|&u| unread(self, u));
        if unread(self, p) || far.is_some() {
            self.met.wants.wide = true;
            means.wide.then_some(())?;
            let (q, u) = (self.read_on(p), self.read_on(far.unwrap_or(t)));
            let further = (q, u) != (p, far.unwrap_or(t)) && (far.is_none() || !self.alike(u, t));
            return further.then(|| vec![Task::Below(q, u)]);
        }
        if let Head::Rec(labels) = self.head(p) {
            let bare = |&it: &N| matches!(self.head(it), Head::Hole(_));
            // (a variable that a case has bound is met by its fields at once; another term is opened, and met again)
            let bound = matches!(self.head(t), Head::Var(..)) && !self.node(t).of_the_text;
            let opens = bound || means.widest || self.fields(p).iter().all(bare);
            self.met.wants.widest |= !opens;
            let ty = (opens && self.is_added(t)).then(|| self.type_head(t))?;
            self.tc
                .m
                .record_fields(ty.some()?)
                .filter(|it| it.2 == labels)?;
            let declared = crate::fields::declared_record(self.tc.m, ty);
            (declared.is_none_or(|r| crate::fields::private_field(self.tc, r).is_none()))
                .then_some(())?;
            if !bound {
                self.show_fields(t);
                return None;
            }
            let (whole, all) = (self.shown(t), self.tc.m.terms.labels(labels));
            let parts = self.fields(p).to_vec();
            let field = |(q, &label)| {
                let it = self.tc.m.proj(whole, label);
                let it = self.read(it, Val::NONE);
                self.add(it);
                Task::Below(q, it)
            };
            return Some(parts.into_iter().zip(all).rev().map(field).collect());
        }
        let code = |s: &Self, n| matches!(s.head(n), Head::Code(Code::Lam, _));
        let t = self.form(t).unwrap_or(t);
        (code(self, p) || code(self, t)).then_some(())?;
        self.met.wants.wide = true;
        (means.wide && self.is_a_function(p) && self.is_a_function(t)).then_some(())?;
        let (dom, _) = {
            let ty = self.type_of(t);
            self.tc.term_pi(ty)?
        };
        // (one variable, which each side has at its own type; its node has the term's)
        let (level, x) = self.tc.rigid(dom);
        self.read(x, dom);
        let at_x = |s: &mut Self, f: N| {
            let (ty, f) = (s.type_head(f), s.shown(f));
            let own = s.tc.m.pi_dom(ty);
            let x = s.tc.m.var(level as usize, own);
            let (ty, v) = (s.tc.m.pi_cod(ty, x), s.tc.m.app(f, x));
            s.read(v, ty)
        };
        let both = |s: &mut Self| Task::Below(at_x(s, p), at_x(s, t));
        Some(vec![self.at_a_look(A_READING, both)?])
    }

    fn is_filled(&mut self, it: &Fitting, p: N) -> bool {
        let filled = |level: u32| it.way.get(level.wrapping_sub(it.first) as usize);
        (self.holes_in(p).iter()).all(|hole| filled(hole.0).is_none_or(Option::is_some))
    }

    fn fit_each(&mut self, it: &mut Fitting, todo: &[Task], all: &[(N, N)]) -> Try {
        let (way, later, done) = (it.way.clone(), it.later.len(), it.done.1.len());
        let (found, spelled) = (it.found.len(), it.spelled.1.len());
        if it.deep == DEEP {
            self.cut(Count::Ways);
            return Ok(());
        }
        self.has_steps()?;
        // (a part whose variables are all told tells nothing, so one way is enough)
        let told = |(x, _): (u32, N)| way.get(x.wrapping_sub(it.first) as usize) != Some(&None);
        let idle = self.holes_in(all[0].0).into_iter().all(told);
        for &(p, u) in all {
            it.branches += 1;
            if it.branches > BRANCHES {
                self.cut(Count::Ways);
            }
            if idle && it.found.len() > found || it.found.len() >= it.most || it.branches > BRANCHES
            {
                break;
            }
            let todo = Vec::from_iter(todo.iter().copied().chain([Task::At(p, u)]));
            self.toil(1 + (todo.len() + way.len()) as u64 / 4);
            it.deep += 1;
            self.fit(it, todo)?;
            it.deep -= 1;
            it.way.clone_from(&way);
            it.later.truncate(later);
            for part in it.spelled.1.drain(spelled..) {
                it.spelled.0.remove(&part);
            }
            for both in it.done.1.drain(done..) {
                it.done.0.remove(&both);
            }
        }
        Ok(())
    }

    /// The terms alike to `t` that have the top of `p`, one for each choice of parts.
    fn ways_for(&mut self, p: N, t: N) -> Vec<N> {
        if self.is_alone(t) || self.form(t).is_some_and(|it| self.is_a_written_type(it)) {
            return self.ways_anew(p, t, t);
        }
        let (key, kept) = ((p, self.root_alike(t)), &mut self.of_matching.ways);
        if std::mem::replace(&mut kept.0, self.changes) != self.changes {
            kept.1.clear();
        }
        let mut all = kept.1.get(&key).cloned().unwrap_or_else(|| {
            let all = self.ways_anew(p, t, key.1);
            self.of_matching.ways.1.insert(key, all.clone());
            all
        });
        self.toil(1);
        if !all.contains(&t) && self.top(p) == self.top(t) {
            // (the term itself goes first, and in place of one with the same parts)
            let parts = |n| self.kids(n).iter().map(|&it| self.root_alike(it));
            all.retain(|&it| self.kids(it).is_empty() || !parts(it).eq(parts(t)));
            all.insert(0, t);
        }
        all
    }

    fn ways_anew(&mut self, p: N, t: N, first: N) -> Vec<N> {
        let (top, mut applied) = (self.top(p), Map::default());
        let (mut all, mut had) = (Vec::new(), Vec::<Vec<N>>::new());
        let mut class = self.class_alike(t);
        if let (Head::App, Some(ty)) = (
            self.head(p),
            self.form(t).filter(|&it| self.is_a_written_type(it)),
        ) {
            // (a call may have dropped a variable of another case)
            let all = self.writings(ty);
            class.extend(all.iter().filter(|&&it| self.is_in_scope(self.shown(it))));
        }
        self.toil(class.len() as u64 / 2);
        if self.is_empty(t) {
            class.retain(|&it| self.node(it).chain < 2 || self.fields(it).is_empty());
        }
        // (the term itself and the earliest, so that what a class gains does not feed the key forever)
        class.sort_unstable_by_key(|&it| (it != first, it));
        for u in class {
            let its = self.top(u);
            let fits = match top {
                Top(Symbol::Head(Head::Hole(_)), n) => its.1 >= n,
                Top(Symbol::Head(Head::Suc), _) => {
                    its == top || self.numeral(u).is_some_and(Int::is_pos)
                }
                _ if its == top || self.head(u) != Head::App => its == top,
                _ => {
                    let f = self.root_alike(self.kid(u, 0));
                    *(applied.entry(f)).or_insert_with(|| self.applies_an_equal(p, u))
                }
            };
            if !fits {
                continue;
            }
            let parts = Vec::from_iter(self.kids(u).iter().map(|&it| self.root_alike(it)));
            if parts.is_empty() || !had.contains(&parts) {
                if all.len() == WAYS {
                    self.cut(Count::Ways);
                    break;
                }
                had.push(parts);
                all.push(u);
            }
        }
        all
    }

    /// Under no more applications than `p` has, the function of `t` is alike to one with the top that `p` has there.
    fn applies_an_equal(&mut self, mut p: N, mut t: N) -> bool {
        while (self.head(p), self.head(t)) == (Head::App, Head::App) {
            (p, t) = (self.kid(p, 0), self.kid(t, 0));
            let (top, all) = (
                self.top(p),
                if self.is_alone(t) {
                    Vec::new()
                } else {
                    self.class_alike(t)
                },
            );
            self.toil(all.len() as u64 / 4);
            if all.into_iter().any(|it| self.top(it) == top) {
                return true;
            }
        }
        false
    }

    /// Whether the heads agree. The parts are put on the list so that the first is taken first.
    fn fit_the_top(&mut self, p: N, t: N, todo: &mut Vec<Task>) -> bool {
        match (self.head(p), self.head(t)) {
            (Head::Hole(_), _) => todo.push(Task::Below(p, t)),
            (Head::App, Head::App) => {
                let (mut p, mut t, mut last) = (p, t, true);
                while (self.head(p), self.head(t)) == (Head::App, Head::App)
                    && (last || self.is_alone(t))
                {
                    let (x, y) = (self.kid(p, 1), self.kid(t, 1));
                    todo.push(match self.is_told_otherwise(p, last) {
                        true => Task::Type(x, y),
                        false => Task::Below(x, y),
                    });
                    (p, t, last) = (self.kid(p, 0), self.kid(t, 0), false);
                }
                // (a function fits each that is alike)
                todo.push(match self.is_alone(t) {
                    true => Task::At(p, t),
                    false => Task::Below(p, t),
                });
            }
            (Head::Suc, Head::Num(_)) => {
                let less = self.numeral(t).expect("a numeral") - &Int::ONE;
                if less.is_neg() {
                    return false;
                }
                let less = self.numeral_term(&less);
                todo.push(Task::Below(self.kid(p, 0), less));
            }
            (Head::Op(_), Head::Num(_)) => todo.push(Task::Below(p, t)),
            _ if p == t => {}
            // (function types that are written otherwise fit by their domains, and at a variable)
            (Head::Code(Code::Pi, a), Head::Code(Code::Pi, b))
                if self.levelless(a) != self.levelless(b) =>
            {
                let [Some(f), Some(g)] = [p, t].map(|n| self.tc.term_pi(self.node(n).val)) else {
                    return false;
                };
                // (one variable, which each side has at its own type; its node has the term's)
                let (level, x) = self.tc.rigid(g.0);
                self.read(x, g.0);
                let parts = |s: &mut Self| {
                    [f, g].map(|(dom, pi)| {
                        let x = s.tc.m.var(level as usize, dom);
                        [s.tc.m.pi_cod(pi, x), dom].map(|it| s.read(it, Val::NONE))
                    })
                };
                let Some([a, b]) = self.at_a_look(A_READING, parts) else {
                    return false;
                };
                todo.extend(a.into_iter().zip(b).map(|(a, b)| Task::Below(a, b)));
            }
            _ if self.top(p) != self.top(t) || self.kids(p).len() != self.kids(t).len() => {
                return false;
            }
            (head, _) => {
                // (where the choice of a value may depend on it, a λ in a type fits late; `search` has no later fit)
                let open = |&it: &N| {
                    matches!(self.head(it), Head::Code(Code::Lam, _)) && self.node(it).holes
                };
                let a_type = matches!(head, Head::Data(..) | Head::Record(..));
                if a_type
                    && self.kids(p).iter().any(open)
                    && !(self.call.for_search && self.call.takes_any_term(self.tc)
                        || self.any_proof_serves())
                {
                    self.met.wants.wide = true;
                    if !self.how.means.wide {
                        return false;
                    }
                }
                if matches!(head, Head::Code(Code::Lam, _))
                    && self.would_take_a_written_numeral(p, t)
                {
                    return false;
                }
                let fields = match head {
                    Head::Con(_) | Head::Rec(_) | Head::Code(..) => self.fields(p).len(),
                    _ => usize::MAX,
                };
                for (k, (a, b)) in self.side_by_side(p, t).into_iter().enumerate().rev() {
                    let built = self.node(a).holes && !matches!(self.head(a), Head::Hole(_));
                    let declared = matches!(head, Head::Record(..)) && k < 64;
                    let found = built && declared && self.tc.in_brackets(self.node(p).val, k);
                    todo.push(match head {
                        _ if k >= fields || found => Task::Type(a, b),
                        Head::Elim(_) if k == 1 => Task::At(a, b),
                        _ => Task::Below(a, b),
                    });
                }
            }
        }
        true
    }

    /// Other text reads the value that the call gives, and a variable in the key's λ meets a numeral that is written in the term's λ.
    fn would_take_a_written_numeral(&mut self, p: N, t: N) -> bool {
        let written =
            |(&x, &k): (&N, &N)| matches!(self.head(x), Head::Hole(_)) && self.numeral(k).is_some();
        self.kids(p).iter().zip(self.kids(t)).any(written)
            && self.tc.read_by_others()
            && !self.call.takes_any_term(self.tc)
    }

    /// A variable in `⦃ ⦄` has met an instance of another record type, and is left to the look-up.
    fn is_another_class(&mut self, lemma: Option<&Lemma>, hole: N, t: N) -> bool {
        let arg = lemma.and_then(|it| Some(&it.args[self.place(it, hole)?]));
        let Some(arg) = arg.filter(|it| it.in_brackets) else {
            return false;
        };
        let both = [self.force(arg.ty), self.type_head(t)];
        let [own, met] = both.map(|it| crate::fields::declared_record(self.tc.m, it));
        own.is_some() && met.is_some() && own != met
    }

    /// Whether the argument of the application is built over variables, and stands in `⦃ ⦄` or, under `Means::wide`, in the type of a
    /// later one.
    fn is_told_otherwise(&mut self, p: N, last: bool) -> bool {
        let (x, mut f) = (self.kid(p, 1), p);
        if !self.node(x).holes || matches!(self.head(x), Head::Hole(_)) {
            return false;
        } else if !last && self.is_leaned_on(p, 1) {
            self.met.wants.wide = true;
            if self.how.means.wide {
                return true;
            }
        }
        while self.head(f) == Head::App {
            f = self.kid(f, 0);
        }
        let k = self.top(p).1 as usize - 1;
        k < 64 && matches!(self.head(f), Head::Const(..)) && self.tc.in_brackets(self.shown(f), k)
    }

    /// Joins two numbers whose equation follows.
    fn are_one_number(&mut self, a: N, b: N) -> Try<bool> {
        let new = |s: &mut Self| s.instances.asked.insert((a, b, s.facts.all.len()));
        let added = self.is_added(a) && self.is_added(b);
        if !(added && self.of_one_value(a, b) && new(self)) {
            return Ok(false);
        }
        Ok(self.follows_eq(a, b)?.map(|p| self.join(p)).is_some())
    }

    /// For a variable of the lemma that is applied to the variable at which two functions are compared: the term as a function
    /// of that.
    fn as_a_function(&mut self, it: &Fitting, p: N, t: N) -> Option<N> {
        (self.head(p) == Head::App && self.node(t).holes).then_some(())?;
        let (Head::Hole(_), Head::Hole(x)) = (self.head(self.kid(p, 0)), self.head(self.kid(p, 1)))
        else {
            return None;
        };
        (x.wrapping_sub(it.first) as usize >= it.way.len()).then_some(())?;
        // (a function that is made here takes apart or builds no record with a private field)
        for n in self.over_holes(&[t]) {
            let record = match self.head(n) {
                Head::Proj(_) => self.kid(n, 0),
                _ => n,
            };
            if self.node(n).holes && matches!(self.head(n), Head::Proj(_) | Head::Rec(_)) {
                let ty = self.type_head(record);
                (!self.has_a_private_field(ty)).then_some(())?;
            }
        }
        let (cx, dom, ty) = (
            self.cx,
            self.type_of(self.kid(p, 1)),
            self.type_of(t).some()?,
        );
        let (v, dom) = (self.shown(t), quoted(self.tc.m, cx, dom, Val::NONE)?);
        let m = &mut *self.tc.m;
        let mut under = Ren::own(cx);
        (under.dst, under.stamp) = (cx.depth + 1, m.stamp());
        under.extra.level(x, cx.depth);
        let body = m.read_at(&under, v, ty, cx.depth).ok()?;
        let cod = m.read_at(&under, ty, Val::NONE, cx.depth).ok()?;
        let f = m.out().lams(1, body);
        let ty = m.out().pi(Name(0), dom, cod);
        let [f, ty] = [f, ty].map(|it| m.eval_in(cx.env, it));
        Some(self.read(f, ty))
    }

    pub fn of_one_value(&mut self, a: N, b: N) -> bool {
        self.is_a_number(a) && self.is_a_number(b) && self.value(a) == self.value(b)
    }

    fn may_evaluate(&self, p: N, t: N) -> bool {
        let value = |it| !matches!(self.head(it), Head::Code(..));
        let power = self.instances.stage.0 >= 5 && self.operation(p) == Some(K::Pow)
            || self.how.means.parts && self.operation(p) == Some(K::Add);
        matches!(
            self.head(p),
            Head::App | Head::Op(_) | Head::Proj(_) | Head::Elim(_)
        ) && !power
            && (self.form(t).is_some_and(value) || self.takes_a_field(p))
    }

    /// Whether `p` is an affine-by-numeral pattern (`suc x`, `x + c`, `c + x`, `x - c`, `pred x`)
    /// that may match `t` modulo linear arithmetic.
    fn is_linear_op(&self, p: N) -> bool {
        if matches!(self.head(p), Head::Suc) {
            return true;
        }
        match self.operation(p) {
            Some(K::Pred) => true,
            Some(K::Add) => {
                self.numeral(self.kid(p, 0)).is_some() || self.numeral(self.kid(p, 1)).is_some()
            }
            Some(K::Sub) => self.numeral(self.kid(p, 1)).is_some(),
            _ => false,
        }
    }

    fn may_match_linear(&mut self, it: &Fitting, p: N, t: N) -> bool {
        (it.lets.twice || it.lets.follows) && self.is_linear_op(p) && self.is_a_number(t)
    }

    /// Splits a 1-step affine pattern `suc x`, `x + c`, or `c + x` (numeral `c ≥ 1`) into `(x, c)`.
    fn affine_parts(&self, n: N) -> Option<(N, Int)> {
        if matches!(self.head(n), Head::Suc) {
            return Some((self.kid(n, 0), Int::ONE));
        }
        if self.operation(n) == Some(K::Add) {
            let (a, b) = (self.kid(n, 0), self.kid(n, 1));
            if let Some(c) = self.numeral(b).filter(|c| c.is_pos()) {
                return Some((a, c.clone()));
            }
            if let Some(c) = self.numeral(a).filter(|c| c.is_pos()) {
                return Some((b, c.clone()));
            }
        }
        None
    }

    /// Matches an affine pattern `x + c` / `c + x` / `suc x` against an equivalent term `u` in `t`'s class (`suc a`, `a + c`, `c + a`).
    fn affine_step(&self, p: N, t: N) -> Option<(N, N, N)> {
        let (x, c) = self.affine_parts(p)?;
        for u in self.class_alike(t) {
            if let Some((a, d)) = self.affine_parts(u)
                && d == c
            {
                return Some((x, a, u));
            }
        }
        None
    }

    /// Model value of an instantiated linear term `n` without adding `n` to the graph yet.
    fn linear_value(&mut self, n: N) -> Option<Int> {
        // A loop, since an instance can be nested as deep as the terms it is made of. Each shared part is read once.
        let (mut todo, mut found) = (vec![n], Map::<N, Int>::default());
        while let Some(&at) = todo.last() {
            let known = if self.is_added(at) && self.is_a_number(at) {
                Some(self.value(at))
            } else {
                self.numeral(at).cloned()
            };
            let value = if let Some(known) = known {
                known
            } else {
                let is_suc = matches!(self.head(at), Head::Suc);
                let of = self.operation(at);
                let parts = match of {
                    _ if is_suc => 1,
                    Some(K::Pred) => 1,
                    Some(K::Add | K::Sub) => 2,
                    _ => return None,
                };
                let missing = (0..parts)
                    .map(|k| self.kid(at, k))
                    .find(|part| !found.contains_key(part));
                if let Some(part) = missing {
                    todo.push(part);
                    continue;
                }
                let first = &found[&self.kid(at, 0)];
                match of {
                    _ if is_suc => first + &Int::ONE,
                    Some(K::Add) => first + &found[&self.kid(at, 1)],
                    Some(K::Sub) => at_least_zero(first - &found[&self.kid(at, 1)]),
                    _ => at_least_zero(first - &Int::ONE),
                }
            };
            found.insert(at, value);
            todo.pop();
        }
        found.remove(&n)
    }

    /// A field of a variable of the lemma, perhaps applied, which computes once a record stands for the variable.
    fn takes_a_field(&self, p: N) -> bool {
        let field = |&n: &N| matches!(self.head(n), Head::Proj(_)).then(|| self.kid(n, 0));
        let last = std::iter::successors(field(&self.spine(p).0), field).last();
        last.is_some_and(|n| matches!(self.head(n), Head::Hole(_)))
    }

    fn a_way_is_found(&mut self, it: &mut Fitting) -> Try {
        for k in 0..it.later.len() {
            let (p, t) = it.later[k];
            let came_to = (it.lemma).and_then(|lemma| self.evaluated(lemma, &it.way, p, t));
            self.of_matching.short |= came_to.is_none();
            let fits = match came_to {
                Some(n) => {
                    if self.is_like(n, t)? {
                        true
                    } else if self.is_linear_op(p)
                        && self.is_a_number(t)
                        && self.linear_value(n) == Some(self.value(t))
                    {
                        if !self.is_added(n) {
                            self.add(n);
                        }
                        self.follows_eq(n, t)?
                            .map(|eq| self.see_and_join(eq))
                            .is_some()
                    } else {
                        false
                    }
                }
                None => false,
            };
            if !fits {
                return Ok(());
            }
        }
        let roots =
            |s: &Self, way: &Way| Vec::from_iter(way.iter().map(|n| n.map(|n| s.root_alike(n))));
        self.toil((it.found.len() * (1 + it.way.len() / 8)) as u64);
        let new = roots(self, &it.way);
        if it.found.iter().all(|had| roots(self, had) != new) {
            it.found.push(it.way.clone());
        }
        Ok(())
    }

    /// Whether a term with no hole, which need not be in the graph, fits `t`.
    fn is_like(&mut self, n: N, t: N) -> Try<bool> {
        let mut it = Fitting {
            most: 1,
            ..Default::default()
        };
        self.fit(&mut it, vec![Task::Below(n, t)])?;
        Ok(!it.found.is_empty())
    }

    /// What the part comes to at the known forms of its variables' terms, at the type of `t`.
    fn evaluated(&mut self, lemma: &Lemma, way: &Way, p: N, t: N) -> Option<N> {
        if self.takes_a_field(p) || self.is_linear_op(p) {
            let ty = self.type_of(t);
            return self.part_at(lemma, (p, ty), way);
        }
        let (mut by, mut holes) = (Vec::<(Val, Val)>::new(), self.holes_in(p));
        holes.sort_unstable();
        for (level, n) in holes {
            let at = level.wrapping_sub(lemma.first) as usize;
            let value = self.node(self.form((*way.get(at)?)?)?).val;
            let ty = self.tc.m.replaced(lemma.args[at].ty, &by);
            if self.tc.names_a_rigid(ty) || !self.lies_in(value, ty) {
                return None;
            }
            by.push((self.node(n).val, value));
        }
        let (v, ty) = (self.tc.m.replaced(self.shown(p), &by), self.type_of(t));
        Some(self.read(v, ty))
    }
}

/// The difference of two natural numbers, which stops at zero.
fn at_least_zero(difference: Int) -> Int {
    if difference.is_neg() {
        Int::ZERO
    } else {
        difference
    }
}

/// The `k` at which `base ^ k` is `power`, if that has 1,024 bits at most.
pub fn exponent(base: &Int, power: &Int) -> Option<Int> {
    (base.bits() > 1 && power.bits() <= 1_024).then_some(())?;
    let (mut k, mut at) = (0, Int::ONE);
    while at < *power {
        (k, at) = (k + 1, &at * base);
    }
    (at == *power).then(|| Int::from(k))
}
