// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What a `use` line passes to a name for the parameters of its first blocks (s4 §4.12).

use crate::call::Leading;
use crate::head::Silent;
use crate::wait::{Ending, Ends, Mark};
use crate::{Cx, El, Res};
use antt_tree::finding::{CannotInfer, DependsOnUnadmitted, LevelTooLarge, Thing};
use antt_tree::rows::Kernel;
use antt_tree::syntax::{Level as Written, LevelId, Marks, Passes, Step, Tm as Text, TmId};
use antt_tree::{Item, Place};
use antt_values::data::spine;
use antt_values::level::MAX_WRITTEN;
use antt_values::{Held, Lenv, Level, Scope, Tm, Val, View};

type Passed = (Vec<Level>, Vec<Val>);

impl El<'_, '_> {
    /// The lines give the terms that the module takes, and not its levels alone.
    pub fn gives_terms(&self, passes: Passes) -> bool {
        let last = self.tree[passes.steps].last();
        matches!(last, Some(Step::Terms(_) | Step::Let(..)))
    }

    /// How many parameters of the item's blocks the lines give, if they give terms.
    pub fn terms_given(&mut self, g: Item, passes: Passes) -> Option<u32> {
        self.gives_terms(passes).then_some(())?;
        let mut may = self.looks.row(g).lines_may_give().map(|it| it.1);
        let least = may.next().unwrap_or(0);
        let listed = match self.tree[passes.fewest] {
            [.., Step::Terms(line)] if may.any(|it| it != least) => {
                self.listed_by(line, Held::NONE)
            }
            [Step::Let(_, takes)] => return Some(self.looks.row(takes).block_params()),
            _ => None,
        };
        let terms = |body| spine(self.m.terms, self.m.terms.lams(body).1).1.len() as u32;
        Some(listed.map_or(least, terms))
    }

    /// The value of the `let` `e` has been read since `mark`. If it lists the arguments for a module, it determines them by itself, as a line does.
    pub fn determined_if_it_lists_arguments(&mut self, e: TmId, mark: Mark) -> Res {
        if self.tree.marks(e).has(Marks::ARGUMENTS) {
            self.horizon(mark, Ends::AnEntry(Ending::Text))?;
            self.levels_hold(mark)?;
            if let Some((_, at)) = self.first_unsolved(mark) {
                return Err(CannotInfer::ArgumentsOfAnImportAreNotThere.at(at));
            }
        }
        Ok(())
    }

    fn listed_by(&mut self, line: Item, held: Held) -> Option<Tm> {
        let Kernel::Def(d) = self.looks.row(line).kernel else {
            return None;
        };
        let d = self.m.def_id(d);
        self.m.body_text(d, held)
    }

    pub fn passed_by_lines(
        &mut self,
        cx: Cx,
        g: Item,
        passes: Passes,
        it: &mut Silent,
        at: Place,
    ) -> Res {
        let (row, gives_terms) = (self.looks.row(g), self.gives_terms(passes));
        let fits = |s: &Passed| {
            let (levels, terms) = (s.0.len() as u32, s.1.len() as u32);
            (row.lines_may_give()).any(|it| it.0 == levels && (!gives_terms || it.1 == terms))
        };
        let found = self.composed(cx, (g, passes), at)?;
        // (a line gives all the terms that the module takes)
        if let (Some(&Step::Terms(line)), Some(it)) = (self.tree[passes.steps].last(), &found)
            && row.lines_may_give().all(|may| may.1 as usize != it.1.len())
        {
            let item = Thing::Item(line);
            return Err(DependsOnUnadmitted::NotAdmitted { item }.at(at));
        }
        match found.filter(fits) {
            None if gives_terms => {
                let most = MAX_WRITTEN;
                Err(LevelTooLarge::BeyondTheBoundForWrittenLevels { most }.at(at))
            }
            None => Ok(()),
            Some((levels, terms)) => {
                // (what the place shares with the item is among them)
                (it.shared.0, it.levels) = (0, levels);
                if gives_terms {
                    (it.shared.1, it.places) = (0, terms.len() as u32);
                    it.leading = Leading::Passed(self.m.mk_tuple(terms));
                }
                Ok(())
            }
        }
    }

    /// The innermost `missing` binders left scope. Check the entire application,
    /// including compound arguments, before keeping any part of a direct line.
    fn uses_only_shared_terms(&self, value: Tm, missing: u32) -> bool {
        self.free_in(value).iter().all(|&ix| ix >= missing)
    }

    /// None: the lines come to nothing.
    fn composed(&mut self, cx: Cx, (g, passes): (Item, Passes), at: Place) -> Res<Option<Passed>> {
        let mut so_far: Option<Passed> = None;
        for &step in &self.tree[passes.fewest] {
            so_far = Some(match step {
                Step::Same => return Ok(None),
                Step::Levels(written) => {
                    let mut levels = Vec::new();
                    for &l in &self.tree[written] {
                        let l = match (l, &so_far) {
                            (Some(l), None) => Some(self.level(cx, l, at)?),
                            (l, Some(s)) => l.and_then(|l| self.level_at(l, &s.0)),
                            _ => None,
                        };
                        let Some(l) = l else { return Ok(None) };
                        levels.push(l);
                    }
                    (levels, Vec::new())
                }
                Step::Let(x, takes) => {
                    let Text::Var(x) = self.tree[x] else {
                        unreachable!("it is made so")
                    };
                    let value = self.variable(cx, x, at)?.0.val;
                    let (value, row) = (self.m.open(value), self.looks.row(takes));
                    // (they are for the blocks of what takes them)
                    let its = self.looks.row(match self.tree[passes.fewest] {
                        [_] => g,
                        [_, Step::Terms(line), ..] => line,
                        _ => takes,
                    });
                    let all = [its.shared_with(&its.blocks), row.shared_with(&row.blocks)];
                    let fits = its.shared_with(&row.blocks) == all[0].min(all[1]);
                    match (self.m.view(value), row.kernel) {
                        (View::Call(d, lv, terms), Kernel::Def(it))
                            if d == self.m.def_id(it)
                                && terms.len() == row.block_params() as usize
                                && fits =>
                        {
                            let levels = Some(lv.levels()).filter(|it| it.0 != 0);
                            let levels = levels.map_or(&[][..], |it| self.m.terms.levels(it));
                            (levels.to_vec(), terms.iter().collect())
                        }
                        _ => return Err(CannotInfer::ArgumentsOfAnImportAreNotThere.at(at)),
                    }
                }
                Step::Terms(line) => {
                    let row = self.looks.row(line);
                    let Some(body) = self.listed_by(line, cx.k.held()) else {
                        let item = Thing::Item(line);
                        return Err(DependsOnUnadmitted::NotAdmitted { item }.at(at));
                    };
                    let (levels, mut terms) = match so_far {
                        Some(s) => s,
                        None => {
                            let all = row.shared_with(&self.looks.around().blocks);
                            let (l, t) = self.shared_here(cx, line, all.unwrap_or_default());
                            let terms = self.block_parameters_for(cx, line, t, at)?;
                            ((0..l).map(|p| self.m.level_param(p)).collect(), terms)
                        }
                    };
                    let large = |&l: &Level| self.m.terms.level_constant(l) > MAX_WRITTEN;
                    if levels.iter().any(large) {
                        let most = MAX_WRITTEN;
                        return Err(LevelTooLarge::BeyondTheBoundForWrittenLevels { most }.at(at));
                    }
                    // (it may stand in a block further out than the one that was applied)
                    let takes = (row.level_names.len(), row.block_params() as usize);
                    let Some(levels) = levels.get(..takes.0) else {
                        return Ok(None);
                    };
                    let (under, value) = self.m.terms.lams(body);
                    if terms.len() < takes.1 {
                        if under != row.block_params()
                            || !matches!(self.tree[passes.steps], [Step::Terms(_)])
                            || !self.uses_only_shared_terms(value, under - terms.len() as u32)
                        {
                            return Ok(None);
                        }
                        // Preserve outer indices. No argument reads the added slots.
                        terms.resize(takes.1, Val::STAR);
                    }
                    let terms = &terms[..takes.1];
                    let (head, args) = spine(self.m.terms, value);
                    if self.m.terms.def(head).is_none() || under != row.block_params() {
                        let item = Thing::Item(line);
                        return Err(DependsOnUnadmitted::NotAdmitted { item }.at(at));
                    }
                    let lv = Lenv::new(self.m.levels(levels), cx.k.held());
                    let own = self.m.terms.levels_at(head).filter(|ls| ls.0 != 0);
                    let own = own.map_or(&[][..], |ls| self.m.terms.levels(ls));
                    let levels = own.iter().map(|&l| self.m.level_in(lv, l)).collect();
                    let value = |&u| self.m.later_with(Scope::empty(lv), terms, u);
                    (levels, args.iter().map(value).collect())
                }
            });
        }
        Ok(so_far)
    }

    /// A written level with these for its parameters.
    fn level_at(&mut self, l: LevelId, params: &[Level]) -> Option<Level> {
        self.m.meter.probe();
        Some(match self.tree[l] {
            Written::Num(n) => self.m.level_nat(n),
            Written::Param(p) => *params.get(p as usize)?,
            Written::Plus(l, n) => {
                let l = self.level_at(l, params)?;
                self.raised(l, n)
            }
            Written::Max(a, b) => {
                let (a, b) = (self.level_at(a, params)?, self.level_at(b, params)?);
                self.m.level_max(a, b)
            }
            Written::Blank => return None,
        })
    }
}
