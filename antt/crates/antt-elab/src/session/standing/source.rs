// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! One of the records by which a run lets roots stand ([`Front::sources`]).

use super::*;

/// A record that the run goes by, and what it has found there.
pub(super) struct Source {
    pub(super) record: std::sync::Arc<Record>,
    /// the key under which its lines count
    pub(super) key: Digest,
    /// [`Line::under`], as this run would state it under that key
    pub(super) with_tables: Digest,
    /// `None`: the run's own record. `Some(dir)`: the record in `dir` of the other kind of run. A line of such a record counts only if nothing that its module reaches has a hole or
    /// was left unadmitted, and only over a file in `dir`: [`Source::lets_stand`].
    pub(super) lent: Option<std::path::PathBuf>,
    pub(super) found: Found,
    /// by its numbers: whether the name is a root's
    pub(super) is_root: Vec<bool>,
    /// the number that it has for the root in hand, if it knows the name
    pub(super) in_hand: Option<u32>,
    /// the roots are to be printed, so they are filled anew
    pub(super) roots_are_made: bool,
    /// the modules that stand by it, by its numbers: roots, and the lower modules that [`Front::stands_below`] has found to stand or hold
    pub(super) standing: Vec<u32>,
    /// those of them that stand as parts, or over hashed files of the lower steps
    pub(super) of_the_steps: Vec<u32>,
    /// what their lines say, for those whose lines say anything
    pub(super) says: crate::hash::Map<u32, Said>,
    /// by its numbers: whether [`Source::leads_to`] has met the name
    led_to: Vec<bool>,
    /// by its numbers: the name, once a report has it among those walked
    shared: Vec<Option<std::sync::Arc<str>>>,
    /// where their checked files lie; a part lies nowhere by itself
    pub(super) at: crate::hash::Map<u32, Option<below::ReadFrom>>,
}

/// Where the checked file lies of which `line` speaks, the line of the module `name`. `lent`, `is_root`: as in [`Source`]; `also_below`: as in [`Source::lets_stand`]. `found`: [`Found::lies`].
pub(super) fn lies_at(
    line: &crate::judged::Rest<'_>,
    name: &str,
    (lent, is_root, also_below): (Option<&std::path::Path>, bool, bool),
    (now, found): (&Now, Option<below::ReadFrom>),
) -> Option<below::ReadFrom> {
    let cache = &now.places.0;
    let look = || (now.met_first(name, also_below)).filter(|(_, bytes)| *bytes == line.bytes);
    (found.filter(|_| also_below).or_else(|| Some(look()?.0)))
        // (A line says whether its file lay beside its record or below. One beside it must lie there still, with the seal that was judged: a file of another text and of the very length may
        // lie elsewhere. A module that is no root stands only over a file below this run's directory. A file below is another run's or build step's, which may have made it anew: it must have that
        // seal too. Of a line that goes by its head the walk has asked.)
        .filter(|at| {
            let beside = lent.map_or(!at.lies_below(), |dir| at.lies_in(dir, name));
            let has_the_sum = || line.sum.is_some_and(|sum| at.is_marked(sum));
            match line.below {
                None => beside && (is_root || at.lies_below()) && has_the_sum(),
                Some(_) if beside || !at.lies_below() => false,
                Some(_) if is_root => lent.is_none() && has_the_sum(),
                Some(mark) => line.by_its_head || at.is_marked(mark),
            }
        })
        // (A file in part, or one over such a file, may lie at the module's second place.)
        .or_else(|| {
            let in_part = (line.says).is_some_and(|says| !matches!(says[6], "" | "[]"));
            let may = now.second_places && (in_part || line.over_in_part);
            let at = may.then(|| below::ReadFrom::second_place(cache, name))?;
            (at.length().ok()? == Some(line.bytes) && at.is_marked(line.sum?)).then_some(at)
        })
}

impl Source {
    /// `tables`: the marks of [`CheckOptions::passes`].
    pub(super) fn over(
        record: Record,
        (key, tables): (Digest, &[String]),
        lent: Option<std::path::PathBuf>,
    ) -> Source {
        let (n, mut h) = (record.names(), antt_text::hash::Sha256::new());
        h.bytes(&key.0);
        tables.iter().for_each(|mark| h.str(mark));
        Source {
            record: record.into(),
            key,
            with_tables: h.finish(),
            lent,
            found: Found {
                met: vec![0; n],
                holds: vec![None; n],
                deep: vec![None; n],
                over_a_hole: vec![false; n],
                lies: Default::default(),
                fixed: vec![None; n],
                open: Vec::new(),
            },
            is_root: vec![false; n],
            in_hand: None,
            roots_are_made: false,
            standing: Vec::new(),
            of_the_steps: Vec::new(),
            says: Default::default(),
            led_to: vec![false; n],
            shared: vec![None; n],
            at: Default::default(),
        }
    }

    /// [`Found::walk`], and [`Source::bind`] of each line of the own record whose deep mark comes out. (A lent line is bound when something goes by it.)
    pub(super) fn walk(&mut self, k: u32, now: &mut Now, resolve: &mut Resolve<'_>) {
        self.found.walk(k, &self.key, &self.record, now, resolve);
        for at in 0..self.found.open.len() {
            let k = self.found.open[at];
            // (The lower come first. So a line that cannot be bound shows by its edges, and no later call walks down to find that out.)
            let cannot = |it: (u32, Edge)| {
                it.1 != Edge::Child && self.found.fixed[it.0 as usize] == Some(false)
            };
            if self.lent.is_none() && self.unmoved(k) {
                self.bind(k, now);
            } else if !self.may_have_its_id(k, now) || self.record.edges(k).any(cannot) {
                self.found.fixed[k as usize] = Some(false);
            }
        }
        self.found.open.clear();
    }

    /// False: `k` has no line, has another id than its line states, or is yet to be filled for a print.
    fn may_have_its_id(&self, k: u32, now: &Now) -> bool {
        let is = now.ids.of(self.record.name(k));
        let is_made = self.roots_are_made && self.is_root[k as usize];
        (self.record.content(k)).is_some_and(|was| is.map_or(!is_made, |it| it.id() == was))
    }

    /// A LINE IS BELIEVED WITH ALL THAT IT LEADS TO: `k` and each module beneath it get the ids that their lines state. False, and none gets one: not all of them may ([`Source::may_have_its_id`]).
    /// Ask it only of a line whose deep mark has come out: then the lines beneath state what its judge held.
    pub(super) fn bind(&mut self, k: u32, now: &mut Now) -> bool {
        if let Some(known) = self.found.fixed[k as usize] {
            return known;
        }
        let (mut new, mut todo, mut all) = (Vec::new(), vec![k], true);
        while let Some(k) = todo.pop().filter(|_| all) {
            if let Some(known) = self.found.fixed[k as usize] {
                all = known;
                continue;
            }
            self.found.fixed[k as usize] = Some(true);
            new.push(k);
            all = self.may_have_its_id(k, now);
            let edges = self.record.edges(k).filter(|it| it.1 != Edge::Child);
            todo.extend(edges.map(|it| it.0));
        }
        for to in new {
            self.found.fixed[to as usize] = (all || to == k).then_some(all);
            let stated = self.record.content(to).filter(|_| all);
            _ = stated.map(|it| now.ids.fix(self.record.name(to), it));
        }
        all
    }

    /// Whether the root in hand, `name`, stands by this record; if so, it is noted. `also_below`: it may stand over a file in a directory below. A root may under `--allow-holes` alone, since a host may keep
    /// what such runs check in a directory of its own, over that of the runs without the flag.
    pub(super) fn lets_stand(
        &mut self,
        name: &str,
        now: &mut Now,
        also_below: bool,
        resolve: &mut Resolve<'_>,
    ) -> bool {
        let Some(k) = self.in_hand else {
            return false;
        };
        self.walk(k, now, resolve);
        let record = &self.record;
        let deep = self.found.deep[k as usize];
        #[cfg(test)]
        let deep = match EVERY_LINE_HOLDS.get() && self.found.holds[k as usize] == Some(true) {
            true => record.deep(k),
            false => deep,
        };
        let line = record.rest(k).filter(|line| {
            deep.is_some()
                && deep == record.deep(k)
                && !line.visited
                && line.under.is_none_or(|it| it == self.with_tables)
                // (On the road without the flag a declaration with a hole is not admitted. So all that reaches one is there in part, over a file in part, or without a line; and a line
                // that is none of these says that nothing which its module reaches has a hole or a refusal. Under the flag a hole stands on its module's line. Of a module that reaches neither, a run says the same with the flag and without it.)
                && !(self.lent.is_some() && (line.over_in_part || self.found.over_a_hole[k as usize]))
        });
        // (a root that was stopped has no file, and a line that is lent says nothing of it)
        if line
            .as_ref()
            .is_some_and(|line| KeptStop::read(line.says).is_some())
        {
            let counts = self.lent.is_none() && self.is_root[k as usize];
            let said = counts.then(|| Found::said((k, true), record, now, resolve));
            let Some(said) = said.flatten().flatten().filter(|_| self.is_as_stated(k)) else {
                return false;
            };
            self.says.insert(k, said);
            self.standing.push(k);
            return true;
        }
        // (And a file of the length of its checked file is to lie where this run would take that from: a caller may gather the files by the modules' names, or by where a report says
        // that they lie. Another run may have written there since the line was made.)
        let by_its_head = line.as_ref().is_some_and(|line| line.by_its_head);
        let Some(at) = line.and_then(|line| {
            // (the sums of the parts are in the key)
            if !self.is_root[k as usize] && is_absent(name, resolve) {
                return Some(None);
            }
            let whose = (self.lent.as_deref(), self.is_root[k as usize], also_below);
            lies_at(&line, name, whose, (now, self.found.lies.remove(&k))).map(Some)
        }) else {
            return false;
        };
        // (What its line says is read here, before the loop: a root whose line cannot be read is asked for.)
        match Found::said((k, self.is_root[k as usize]), record, now, resolve) {
            None => return false,
            // (a lent line of a module that was not admitted whole)
            Some(Some(said)) if self.lent.is_some() && !said.skipped.is_empty() => return false,
            Some(said) if self.bind(k, now) => self.says.extend(said.map(|said| (k, said))),
            Some(_) => return false,
        }
        let a_steps = |at: &below::ReadFrom| at.is_a_steps(&now.plain, name);
        (self.of_the_steps).extend((!by_its_head && at.as_ref().is_none_or(a_steps)).then_some(k));
        self.standing.push(k);
        self.at.insert(k, at);
        true
    }

    /// The modules that are no roots and to which the lines of `todo` lead, but for those that an earlier call gave. (A root leads on by itself, and so does a module of the graph.)
    pub(super) fn leads_to(&mut self, mut todo: Vec<u32>, graph: &ByName) -> Vec<String> {
        let mut all = Vec::new();
        while let Some(k) = todo.pop() {
            for (to, _) in self.record.edges(k).filter(|(_, edge)| edge.fetches()) {
                if !self.is_root[to as usize]
                    && !std::mem::replace(&mut self.led_to[to as usize], true)
                {
                    let name = self.record.name(to);
                    todo.extend((!graph.contains_key(name)).then_some(to));
                    all.push(name.to_string());
                }
            }
        }
        all
    }

    /// `standing`, each after those on its line.
    pub(super) fn standing_from_below(&self) -> Vec<u32> {
        let (mut met, mut all) = (vec![false; self.record.names()], Vec::new());
        for &root in &self.standing {
            let mut stack = vec![(root, 0)];
            while let Some((k, next)) = stack.pop() {
                if next == 0 && std::mem::replace(&mut met[k as usize], true) {
                    continue;
                }
                match self.record.edge(k, next) {
                    Some((to, _)) => {
                        stack.push((k, next + 1));
                        stack.extend(self.at.contains_key(&to).then_some((to, 0)));
                    }
                    None => all.push(k),
                }
            }
        }
        all
    }

    /// The report of the module `k`, which stands, but for its file's number and what goes by the call. `last`: nobody asks for it again,
    /// so the text and what the line says are moved out. Else they are copied, since the visit that asked can still fail.
    pub(super) fn report(
        &mut self,
        k: u32,
        now: &mut Now,
        last: bool,
        resolve: &mut Resolve<'_>,
    ) -> Option<ModuleReport> {
        let record = &self.record;
        let name = record.name(k);
        let crate::judged::Rest {
            library,
            declarations,
            items,
            over_in_part,
            unread,
            ..
        } = record.rest(k)?;
        let mut report = ModuleReport::new(name.to_string());
        report.passes_whole = unread.map_or_else(Vec::new, super::passes_whole_of);
        report.asked_for = self.is_root[k as usize];
        report.library = library.map(str::to_string);
        // What was handed over, if anything was: where the mark had to be summed; and where the run has something to say of the module, whose places are places of its text. Of any other
        // module only this is said: which plug-in made it ([`crate::plugin::behind`]).
        let (text, said) = match last {
            true => (now.texts.remove(name), self.says.remove(&k)),
            false => (now.texts.get(name).cloned(), self.says.get(&k).cloned()),
        };
        let text = text.or_else(|| {
            let a_text = resolve.plugins().leave_to_a_file(name);
            a_text.then(|| resolve.read(name).ok())?
        });
        match text {
            Some(text) => {
                (report.path, report.plugin) = (text.path, text.plugin);
                report.src = text.src.clone();
            }
            None => report.plugin = resolve.plugins().unread(name),
        }
        let (mut notes, mut in_part) = (Vec::new(), false);
        if let Some(mut said) = said {
            notes = said.notes;
            report.unused = said.unused;
            report.header_warnings = said.warnings;
            report.tactic_calls = said.tactic_calls;
            report.walked = said.walked;
            report.handles = said.handles;
            in_part = !said.skipped.is_empty();
            crate::incr::reuse::with_their_refusals(&mut said.holes, &mut said.skipped);
            report.decls = said.axioms;
            report.rests_on = said.rests_on;
            report.decls.extend(said.skipped);
            report.decls.extend(said.holes);
            crate::incr::reuse::with_what_they_rest_on(&mut report.decls, said.resting);
            report.stopped = said.stopped;
        }
        if report.stopped.is_some() {
            return Some(report);
        }
        let walked = record.walked(k).map(|(to, at, by)| {
            let module = self.shared[to as usize].get_or_insert_with(|| record.name(to).into());
            let module = module.clone();
            crate::scope::Walked { module, at, by }
        });
        report.walked = walked.collect();
        report.origin = taken_from(in_part, items, declarations, notes);
        report.over_a_file_in_part = over_in_part;
        report.checked_file = CheckedFile::Held(crate::artifact::Validity::StandsAsJudged);
        report.checked_file_at = self.at.get(&k).and_then(|at| Some(at.as_ref()?.told()));
        Some(report)
    }
}
