// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What antt knows of a name that nothing binds, as data ([`NotInScope`]; docs/elaborator/messages-as-data.md).
//!
//! The words are made of the data, in `matter/scope.rs`.

use super::*;
use crate::fixity::Operators;
use crate::matter::scope::{self as home, Guess, HowToBind, NotInScope, Unbound};
use crate::nearest::Near;

/// `Foo-a` read as the `a` of a module `Foo`.
struct Below {
    /// `Foo.a`
    name: String,
    /// the module's whole name
    module: String,
    /// the module's table has `a`. A child's table is not at hand, so it is not asked
    confirmed: bool,
}

/// Whether `Foo.a` is a better guess for `written`, `Foo-a`, than the `nearest` name. It is not if that differs from `written` in joints and case alone. One that no table has
/// `confirmed` gives way to any near name but `Foo` itself.
fn goes_before(nearest: Option<(Near, &str)>, written: &str, confirmed: bool) -> bool {
    let first = at_its_first_joint(written).map(|it| it.0);
    nearest.is_none_or(|(near, name)| near.edits > 0 && (confirmed || Some(name) == first))
}

/// `Foo` and `a` of `Foo::a`, `Foo-a`, `Foo·a` or `Foo_a`. `None`: the name has a dot or a hole, or no joint inside it.
fn at_its_first_joint(name: &str) -> Option<(&str, &str)> {
    let (first, rest) = (name.split_once("::")).or_else(|| name.split_once(['-', '·', '_']))?;
    let plain = !name.contains('.') && !atoms::has_a_hole(name);
    (plain && !first.is_empty() && !rest.is_empty()).then_some((first, rest))
}

pub(super) struct Free {
    /// where the undotted, unescaped names stand that no binder takes; without names like a variable's, names with a `◌` and names in probes
    all: Vec<Span>,
    /// what the file declares or opens, the parts of the operators that it binds, tactics' words, and what has been told
    left_out: TextSet<String>,
    /// the places of the names that the text binds
    bound: Vec<Span>,
    /// the last names of its dotted names, which may begin operators
    last: TextSet<String>,
}

impl Scoper<'_, '_> {
    /// What is known of `text`, a name that nothing binds: that it is [`Self::hidden`] here (`text` may be dotted: its first segment is looked at); that a module on a `use` line has it, which the
    /// line left out or renamed; that `Prim.Axiom` or a native extension's module has it; that it is a part of an operator of such a module; that a signature being read binds it; or that
    /// punctuation is glued to it.
    pub(super) fn unbound(&self, text: &str) -> NotInScope {
        let of = |why| NotInScope {
            name: Self::name_spelling(text),
            why,
            also: None,
            option_of: None,
            guess: None,
        };
        // (a name part, and what is no name, are stated as the text has them)
        let as_it_stands = || Self::as_it_is_kept(text);
        let head = text.split('.').next().unwrap_or(text);
        let refused = self.the_host_refuses(head);
        if let Some((f, why)) = (self.hidden.iter().rev())
            .find(|(o, _)| o.as_str() == head || !refused && atoms::atoms(o).any(|p| p == text))
        {
            let (owner, name_part) = (Self::name_spelling(f), (f != head).then(|| name_part(text)));
            let whose = match why {
                Hidden::OwnWhere => home::WhoseWhere::ItsOwn,
                Hidden::SiblingsWhere => home::WhoseWhere::OfAFunctionOfItsMutualBlock,
                Hidden::ByTheHost(reason) => {
                    let why = Unbound::RefusedByTheHost { reason: *reason };
                    let name = owner;
                    return NotInScope { name, ..of(why) };
                }
                Hidden::Fields => return of(Unbound::InItsOwnFields { record: owner }),
                Hidden::Own(part) => {
                    return of(Unbound::InItsOwn {
                        owner,
                        part: *part,
                        name_part,
                    });
                }
            };
            return of(Unbound::InAWhereBlock {
                function: owner,
                whose,
                name_part,
                in_a_pattern: self.pattern_mode,
            });
        }
        let prim = crate::session::PRIM_MODULE_NAME;
        // (behind a named block's name a member of a type of that name comes first, on a `use` line too)
        let covered = |e: &ModuleExports| {
            let shared = e.block_path().and_then(|it| self.shared(it));
            shared.is_some_and(|item| self.has_member(item, text))
        };
        let mut imported: Vec<(&str, &ModuleExports)> = (self.named_on_lines())
            .filter(|(q, e)| *q != prim && self.asked.has_a_row(e, text))
            .filter(|(_, e)| !covered(e))
            .map(|(q, e)| (q, &**e))
            .collect();
        imported.sort_unstable_by_key(|(q, _)| *q);
        let has = |e: &ModuleExports, g| {
            (self.asked.named(e, text).iter()).any(|it| it.global == g && e.passes(it).is_empty())
        };
        let brought = |g| {
            Some(format!(
                "{}.{text}",
                imported.iter().find(|it| has(it.1, g))?.0
            ))
        };
        let a_block = self.it_is_a_block(text, brought);
        if self.frames.means(text).is_none() && self.frames.means_past(text, true).is_some() {
            return of(a_block.unwrap_or(Unbound::AModule));
        }
        if let Some((q, e)) = imported.first() {
            if let Some(alias) =
                (self.asked.named(e, text).iter()).find_map(|i| self.frames.spelling_of(i.global))
                && alias != text
            {
                return of(Unbound::BroughtUnderAnotherName {
                    from: Self::as_it_is_kept(&crate::names::written(&self.mounts.written(q))),
                    alias: Self::name_spelling(alias),
                });
            }
            let module =
                |q: &str| Self::as_it_is_kept(&crate::names::written(&self.mounts.written(q)));
            return of(Unbound::AModuleHasIt {
                add: self.line_bringing(q, text),
                group: Self::as_it_is_kept(&match self.applied_as_written(q, text) {
                    Some((group, true)) => crate::names::without_parentheses(&group).to_string(),
                    Some(_) => String::new(),
                    None => self.group_as_written(q),
                }),
                module: module(q),
                also: imported[1..].iter().map(|(q, _)| module(q)).collect(),
            });
        }
        let axiom = crate::session::AXIOM_MODULE_NAME;
        let has_it = |e: &Result<Arc<ModuleExports>, _>| {
            (e.as_ref()).is_ok_and(|e| self.asked.has_a_row(e, text))
        };
        if self.available.get(axiom).is_some_and(has_it)
            && !self.taken_from.has(&Unmarked::of(axiom))
        {
            let add = crate::message::Import::of(axiom, text);
            return of(Unbound::TheAxiomModuleHasIt { add });
        }
        let mut native: Vec<&str> = (self.available.sorted())
            .filter(|(m, e)| {
                m.starts_with(crate::session::NATIVE_MODULE_PREFIX)
                    && has_it(e)
                    && !self.taken_from.has(&Unmarked::of(m.as_str()))
            })
            .map(|(m, _)| m.as_str())
            .collect();
        native.sort_unstable();
        if let Some(m) = native.first() {
            return of(Unbound::ANativeModuleHasIt {
                module: Self::as_it_is_kept(m),
                add: crate::message::Import::of(m, text),
            });
        }
        if !atoms::has_a_hole(text) {
            let mut ops: Vec<(String, &str)> = (self.named_on_lines())
                .filter(|(q, _)| *q != prim)
                .flat_map(|(q, e)| {
                    (self.asked.all_of(e).some_names().not_on_a_shelf().iter())
                        .filter(|i| {
                            atoms::has_a_hole(&i.spelling)
                                && atoms::atoms(&i.spelling).any(|p| p == text)
                        })
                        .map(move |i| (i.spelling.clone(), q))
                })
                .filter(|(op, _)| self.frames.means(op).is_none())
                .collect();
            ops.sort_unstable();
            ops.dedup();
            if let [(op, q)] = ops.as_slice() {
                return of(Unbound::NamePartOfAnOperatorNotBrought {
                    name_part: name_part(text),
                    operator: Self::name_spelling(op),
                    module: Self::as_it_is_kept(&crate::names::written(&self.mounts.written(q))),
                    add: self.line_bringing(q, op),
                });
            }
        }
        if let Some((f, how)) = (self.signatures.iter().rev())
            .find_map(|f| Some((f, self.bound_by_telescope(f.ty, text)?)))
        {
            return of(Unbound::BoundByTheSignature {
                function: self.named_at(f.name),
                remedy: self.how_to_bind_it(f, &how, text, text),
            });
        }
        if let Some(part) = crate::token::glued_punctuation(text) {
            return of(Unbound::GluedPunctuation {
                written: as_it_stands(),
                part: Self::as_it_is_kept(part),
            });
        }
        let declared = || self.named_with_underscores(text);
        if let Some(meant) = crate::names::with_holes(text).or_else(declared) {
            return of(Unbound::UnderscoresForHoles {
                meant: Self::as_it_is_kept(&meant),
            });
        }
        match self.a_block_that_has(text, false) {
            Some(in_it) => of(Unbound::ABlockHasIt { in_it }),
            None => of(a_block.unwrap_or(Unbound::NothingMoreIsKnown)),
        }
    }

    /// The operator of which `part` would be a part, if a name in scope looks like it with `_` for each hole: `◌::◌` of `::`, where `_::_` is in scope. Of the local
    /// names only those count that have no letter or digit.
    fn named_with_underscores(&self, part: &str) -> Option<String> {
        let locals = (self.locals.iter().filter_map(|local| local.name.as_deref()))
            .filter(|name| !name.contains(char::is_alphanumeric));
        (self.frames.all_spellings().chain(locals))
            .filter_map(crate::names::with_holes)
            .filter(|meant| atoms::atoms(meant).any(|it| it == part))
            .min()
    }

    /// `refusal`, of the text at `within`. But if that binds a name with no letter or digit, as `x :: xs` binds `::`, and `_::_` is in scope: what a term is told of `::`.
    #[cold]
    pub(super) fn unless_a_sign_was_bound(&self, refusal: ScopeError, within: Span) -> ScopeError {
        let inside = |at: Span| within.start <= at.start && at.end <= within.end;
        let mut bound = self.locals.iter().filter(|local| inside(local.site));
        let told = bound.find_map(|local| {
            let sign = (local.name.as_deref()).filter(|n| !n.contains(char::is_alphanumeric))?;
            let meant = Self::as_it_is_kept(&self.named_with_underscores(sign)?);
            let what = Box::new(NotInScope {
                name: Self::name_spelling(sign),
                why: Unbound::UnderscoresForHoles { meant },
                also: None,
                option_of: None,
                guess: None,
            });
            Some(ScopeError::of(
                local.site,
                home::Finding::NotInScope { what },
            ))
        });
        told.unwrap_or(refusal)
    }

    /// What [`Self::not_meant`] adds to the refusal of a use of `name`, as data. `to_unfold`: it is a name to unfold, so no constructor is offered.
    pub(super) fn not_meant_either(
        &self,
        name: &str,
        to_unfold: bool,
    ) -> Option<home::NotMeantEither> {
        let stated = || Self::name_spelling(name);
        let others = match self.lookup_frames(name) {
            Some(Visible::Global(g)) => vec![g],
            Some(Visible::Cons(gs) | Visible::Ambiguous(gs)) => gs,
            Some(Visible::Where(_) | Visible::Opened(_)) => Vec::new(),
            None if self.frames.qualifier(name).is_some() => {
                return Some(home::NotMeantEither::AModule { name: stated() });
            }
            None => return None,
        };
        let mut qualified: Vec<String> = (others.iter())
            .filter_map(|g| {
                (self.frames.qualifiers().into_iter()).find_map(|(q, e)| {
                    let export = (self.asked.all_of(e).names().iter()).find(|i| i.global == *g)?;
                    (self.passes_alike(e, export, name)).then(|| format!("{q}.{}", export.spelling))
                })
            })
            .collect();
        let imported = !qualified.is_empty();
        qualified.retain(|q| q.split('.').next() != Some(name));
        let behind_its_type = |g: &GlobalId| {
            let row = self.globals.get(*g);
            let GlobalKind::Con { sort } = row.kind else {
                return None;
            };
            let names_it = |it: &&str| {
                matches!(self.lookup_frames(it), Some(Visible::Global(g)) if g == sort)
                    && self.lookup_local(it).is_none()
                    && !self.is_refused_here(it)
            };
            let ty = self.frames.all_spellings().find(names_it)?;
            let own = antt_text::names::bare(row.name);
            Some(Self::name_spelling(&format!("{ty}.{own}")))
        };
        let write: Vec<_> = others.iter().filter_map(behind_its_type).collect();
        // (a constructor that is declared under a brought name has to give way, so the advice to rename stays)
        let clashes = self.hidden.why(name) == Some(Hidden::Own(home::OwnPart::Type));
        if !imported && !to_unfold && !clashes && !write.is_empty() {
            let name = stated();
            return Some(home::NotMeantEither::AConstructor { name, write });
        }
        Some(match (imported, qualified.is_empty()) {
            (true, false) => home::NotMeantEither::Brought {
                name: stated(),
                write: qualified.iter().map(|q| Self::name_spelling(q)).collect(),
            },
            (true, true) => home::NotMeantEither::BroughtWithItsModuleSoNamed { name: stated() },
            (false, _) if self.lookup_blocks(name).is_none() => {
                home::NotMeantEither::BroughtWithoutItsModule { name: stated() }
            }
            (false, _) => home::NotMeantEither::AnotherOfTheFile { name: stated() },
        })
    }

    /// What to do about `bound`, a name that the signature of `f` binds as [`Self::bound_by_telescope`] says, so that the clause's text can write it as `written`.
    fn how_to_bind_it(&self, f: &InHand, how: &BoundSo, bound: &str, written: &str) -> HowToBind {
        let left_out = how.kind.is_implicit() && (how.again || !self.has_the_label(f, bound));
        let (function, bound, written) = (
            self.named_at(f.name),
            Self::name_spelling(bound).of_an_instance(how.kind == BinderKind::Instance),
            Self::name_spelling(written),
        );
        match (left_out, how.explicit_before) {
            (true, false) => HowToBind::OnTheLeft {
                function,
                bound,
                written,
            },
            (true, true) => HowToBind::AtItsPlaceAmongTheArguments {
                function,
                bound,
                written,
            },
            (false, _) => HowToBind::UseWhatTheLeftWrites,
        }
    }

    /// If `e` refuses the declaration `name` for a name that is not in scope, notes a refusal for each other plain name in `group` that nothing binds ([`Admit::refused_too`]).
    /// Call it in the scope of the block around. It notes nothing where a `use *` could bring names, or a missing word is of another language ([`crate::habits`]).
    pub(super) fn may_miss_more(&mut self, name: Option<TokIx>, group: &[DeclId], e: &ScopeError) {
        let missed = e.message.matter().map(|it| it.code()) == Some("not-in-scope");
        let told = missed && !self.reads_on && self.names_may_be_lent.is_none();
        let (Some(name), Some(first), Some(last), true) = (name, group.first(), group.last(), told)
        else {
            return;
        };
        let (first, last) = (
            self.whole.first_of_a_decl(*first),
            self.whole.last_of_a_decl(*last),
        );
        let a_star = |k| {
            self.toks.kind(TokIx(k)) == TokKind::Rw(crate::token::Rw::Use)
                && self.text(TokIx(k + 1)) == "*"
        };
        if (first.0..last.0).any(a_star) {
            return;
        }
        let mut free = (self.free_names.take()).unwrap_or_else(|| self.names_that_may_be_missing());
        let (
            Free {
                all,
                left_out,
                bound,
                last,
            },
            group,
        ) = (&mut free, self.span(first).join(self.span(last)));
        left_out.insert(e.span.text(self.src).to_string());
        let from = all.partition_point(|at| at.start < group.start);
        let more = self.leaving_no_mark(|this| {
            let here = all[from..].iter().take_while(|at| at.end <= group.end);
            let here = here.map(|at| (*at, at.text(this.src)));
            let bound = bound.iter().filter(|at| group.covers(**at));
            let bound = TextSet::from_iter(bound.map(|at| at.text(this.src)));
            let missing = here.filter(|(_, it)| {
                !(left_out.contains(*it) || bound.contains(it) || this.means_something(it))
            });
            let missing = Vec::from_iter(missing);
            let foreign = |it: &str| {
                (crate::habits::way(it).or(crate::habits::way_of_a_name(it))).is_some()
                    && it.starts_with(|c: char| c.is_ascii())
            };
            let words = missing.iter().map(|it| it.1).chain([e.span.text(this.src)]);
            let told = (!{ words }.any(foreign)).then_some(missing);
            let new = |(_, it): &(_, &str)| left_out.insert(it.to_string());
            Vec::from_iter(
                told.into_iter()
                    .flatten()
                    .filter(new)
                    .filter_map(|(at, it)| {
                        let what = Box::new(this.unbound(it));
                        if let Unbound::NamePartOfAnOperatorNotBrought { operator, .. } = &what.why
                            && atoms::atoms(operator.spelled()).any(|part| last.contains(part))
                        {
                            return None;
                        }
                        let finding = crate::matter::scope::Finding::NotInScope { what };
                        Some(ScopeError::of(at, finding))
                    }),
            )
        });
        let name = self.span(name);
        self.missed.extend(more.into_iter().map(|it| (name, it)));
        self.free_names = Some(free);
    }

    fn names_that_may_be_missing(&mut self) -> Free {
        use term_names::{BoundKind, MentionKind};
        let read = term_names::names_in_parsed((self.src, self.toks, self.whole), self.stack);
        let names = read.map(|it| it.names).unwrap_or_default();
        let items = self.whole.exprs().iter().flat_map(|it| match it {
            cst::Expr::Seq(items) => &items[..],
            _ => &[],
        });
        let mut probes = Vec::from_iter(items.filter_map(|it| match it {
            Item::HoleFilled { open, close, .. } => Some(self.span(*open).join(self.span(*close))),
            _ => None,
        }));
        probes.sort_by_key(|it| std::cmp::Reverse(it.start));
        let free = names.mentioned.iter().filter(|it| {
            while probes.pop_if(|probe| probe.end <= it.at.start).is_some() {}
            it.kind == MentionKind::Name
                && it.binder.is_none()
                && it.at.text(self.src) == it.name
                && !atoms::has_a_hole(&it.name)
                && !crate::names::like_a_variable(&it.name)
                && !probes.last().is_some_and(|probe| probe.covers(it.at))
        });
        let all = Vec::from_iter(free.map(|it| it.at));
        let words = self.leaving_no_mark(|this| {
            let brought = (this.frames.lines().map(|it| &it.imports))
                .flat_map(|all| all.spellings().filter_map(|it| all.members(it).next()));
            let tables = this.frames.qualifiers().into_iter();
            let tables = tables.flat_map(|it| this.asked.all_of(it.1).names());
            let all = (brought.map(|it| it.global)).chain(tables.map(|it| it.global));
            let tactics = all.map(|it| this.globals.get(it).kind);
            Vec::from_iter(tactics.flat_map(|kind| match kind {
                GlobalKind::Tactic(shapes, besides) => {
                    let places = shapes.iter().flat_map(|it| it.places);
                    let words = places.filter_map(|it| match it {
                        crate::tactic::Place::Word(word) => Some(*word),
                        _ => None,
                    });
                    words
                        .chain(besides.options.iter().map(|it| it.word))
                        .collect()
                }
                _ => Vec::new(),
            }))
        });
        let its_own =
            |it: &&term_names::Bound| it.kind != BoundKind::Variable || atoms::has_a_hole(&it.name);
        let own = (names.bound.iter().filter(its_own)).flat_map(|it| atoms::atoms(&it.name));
        let left_out = own.chain(words).chain([crate::tactic::BACK_MARK]);
        let left_out = left_out.map(str::to_string).collect();
        let dotted = names
            .mentioned
            .iter()
            .filter_map(|it| it.name.rsplit_once('.'));
        Free {
            all,
            left_out,
            bound: names.bound.iter().map(|it| it.at).collect(),
            last: dotted.map(|it| it.1.to_string()).collect(),
        }
    }

    /// [`Self::unbound`], which goes through all that is in scope, if someone is told; else the bare refusal.
    pub(super) fn unbound_if_told(&self, text: &str) -> NotInScope {
        match self.refusals_are_untold() {
            true => NotInScope {
                name: Self::name_spelling(text),
                why: Unbound::NothingMoreIsKnown,
                also: None,
                option_of: None,
                guess: None,
            },
            false => self.unbound(text),
        }
    }

    fn has_the_label(&self, f: &InHand, name: &str) -> bool {
        f.labels.iter().any(|label| self.text(*label) == name)
    }

    /// [`Self::unbound_at`] without the guess.
    fn unbound_as_far_as_is_known(&self, text: &str, start: usize, at: Span) -> NotInScope {
        let mut said = self.unbound(text);
        if let Some((before, from)) = self.src.split_at_checked(at.start as usize)
            && before.ends_with(['(', '{', '⦃'])
            && let Some(names) = from.split(['(', ')', '{', '}', '"', '\n']).next()
            && let Some(tight) = (names
                .split(' ')
                .take_while(|it| *it != ":" && !it.starts_with("--")))
            .find(|word| {
                let a_type = |(_, ty): (&str, &str)| ty.starts_with(char::is_alphabetic);
                (word.ends_with(':') && !word.ends_with("::")
                    || word.split_once(':').is_some_and(a_type))
                    && self.lookup_local(word).is_none()
                    && self.lookup_frames(word).is_none()
            })
        {
            let written = Self::as_it_is_kept(tight);
            said.why = Unbound::ColonSetTight { written };
            return said;
        }
        let line_to_add = match &said.why {
            Unbound::AModuleHasIt { add, .. }
            | Unbound::TheAxiomModuleHasIt { add }
            | Unbound::ANativeModuleHasIt { add, .. }
            | Unbound::NamePartOfAnOperatorNotBrought { add, .. } => Some(add),
            _ => None,
        };
        // (No line can bring a name that the file declares, or that a child module of it has, so the advice to add one gives way, and the line goes with it. It is met under a glob: the
        // module has the name, and the declaration further down covers the glob's row.)
        if let Some(line) = line_to_add {
            let instead = match self.declared_below(text, at) {
                Some(line) => Some(Unbound::DeclaredFurtherDown { line: line as u64 }),
                None => {
                    let is_a_childs = |c: &Unmarked<'_>| takes_the_name(text, c);
                    let a_child = self.declared_children().any(|c| is_a_childs(&c))
                        || self.given_children.iter().any(is_a_childs);
                    // (of `(a.b t)` the path alone)
                    let mut words = line.path.trim_start_matches('(').split([' ', '{']);
                    let written = words.find(|word| line.path_is_text && !word.is_empty());
                    let path =
                        || written.map_or_else(|| self.on_a_line(&line.path), str::to_string);
                    a_child.then(|| Unbound::AChildModuleIsSoNamed {
                        of_module: Self::as_it_is_kept(&path()),
                    })
                }
            };
            if let Some(why) = instead {
                said.why = why;
                return said;
            }
        }
        if let Unbound::ABlockHasIt { .. } = said.why
            && let Some(line) = self.declared_below(text, at)
        {
            said.why = Unbound::DeclaredFurtherDown { line: line as u64 };
        }
        if matches!(said.why, Unbound::NothingMoreIsKnown) {
            said.why = self.what_else_is_known(text, start, at);
        }
        said
    }

    /// [`Self::unbound_as_far_as_is_known`] of a name of which [`Self::unbound`] knows no more than that it is not in scope.
    fn what_else_is_known(&self, text: &str, start: usize, at: Span) -> Unbound {
        if let Some(line) = self.declared_below(text, at) {
            return Unbound::DeclaredFurtherDown { line: line as u64 };
        }
        let in_force = |(label, binder): &&(TokIx, TokIx)| {
            let means = self.lookup_local(self.text(*binder));
            self.text(*label) == text && means.is_some_and(|(_, l)| l.site == self.span(*binder))
        };
        if let Some((_, binder)) = self.labels_before_as.iter().rev().find(in_force) {
            let binder = self.named_at(*binder);
            return Unbound::ALabelBeforeAs { binder };
        }
        let mut locals = self.locals.iter().rev().filter_map(|it| it.name.as_deref());
        let tight = |it: &&str| {
            let ty = it.strip_prefix(text).and_then(|it| it.strip_prefix(':'));
            ty.is_some_and(|ty| ty.is_empty() || ty.starts_with(char::is_alphabetic))
        };
        if let Some(binder) = locals.find(tight) {
            let written = Self::as_it_is_kept(binder);
            return Unbound::ColonSetTight { written };
        }
        let before =
            (self.src.get(..at.start as usize)).and_then(|it| it.split_whitespace().last());
        if let Some(part) = before.map(|before| format!("{before}{text}"))
            && !part.contains(char::is_alphanumeric)
            && self.ops_at(start).is_part(&part)
        {
            let write = Self::as_it_is_kept(&part);
            return Unbound::SetApartFromItsOperator { write };
        }
        // (Rust's byte string is read as the name `b` and a quoted text)
        let quoted =
            text == "b" && (self.src.get(at.end as usize..)).is_some_and(|t| t.starts_with('"'));
        let module = Unmarked::of(text);
        // (not in a term that a front end hands over, whose modules its author does not see)
        if !quoted
            && self.mod_lines.is_some()
            && (self.frames.qualifier(module.characters()).is_some()
                || self.declared_children().any(|c| c == module))
        {
            return Unbound::AModule;
        }
        let spelled = match text {
            _ if quoted => "b\"a\"",
            _ if crate::token::begins_like_a_list(text) => "[x]",
            _ => text,
        };
        // (`-3` may be `- 3`, which is looked at first)
        let signed = (text.strip_prefix('-')).is_some_and(crate::token::Numeral::is);
        let elsewhere = crate::habits::way(spelled).is_some() && !self.is_the_files_own(text);
        if quoted || elsewhere && !signed {
            let written = Self::as_it_is_kept(spelled);
            return Unbound::WrittenSoElsewhere { written };
        }
        let bound = |name: &str| {
            name.is_empty()
                || crate::token::Numeral::is(name)
                || self.lookup_local(name).is_some()
                || self.lookup_pending(name).is_some()
                || self.lookup_frames(name).is_some()
        };
        let declared = |name: &str| {
            self.lookup_local(name).is_none()
                && (self.lookup_pending(name).is_some() || self.lookup_frames(name).is_some())
        };
        let cuts: Vec<usize> = (text.char_indices().map(|(i, _)| i))
            .chain([text.len()])
            .collect();
        if cuts.len() > 40 {
            return Unbound::NothingMoreIsKnown;
        }
        let ops = self.ops_at(start);
        // (working back from the end: how the name from each cut on splits into names and operator parts in turn, at the fewest parts; an empty name only at either end)
        let mut words: Vec<Option<Vec<&str>>> = vec![None; cuts.len()];
        for (k, &from) in cuts.iter().enumerate().rev() {
            let ends = || (k..cuts.len()).flat_map(|i| (i + 1..cuts.len()).map(move |j| (i, j)));
            let cut = |(i, j): (usize, usize)| {
                let (left, part) = (&text[from..cuts[i]], &text[cuts[i]..cuts[j]]);
                let rest = words[j].as_ref()?;
                (part != text
                    && (from == 0 || !left.is_empty())
                    && !part.chars().any(char::is_alphanumeric)
                    // (a dash between two declared names is how a lemma is named, `length-map`)
                    && (part != "-" || !(declared(left) && declared(rest[0])))
                    && ops.is_part(part)
                    && bound(left))
                .then(|| [&[left, part], &rest[..]].concat())
            };
            let whole = Some(vec![&text[from..]]).filter(|it| bound(it[0]));
            words[k] = whole.or_else(|| ends().filter_map(cut).min_by_key(Vec::len));
        }
        // (`-x` is offered as `- x` only if `-` is a prefix operator or the word before can end an operand)
        let wants_more = |word: &str| {
            let operators = ops.with_part(word);
            word.ends_with(['(', '[', '{', '=', ',', ';', '.', '|', ':', '↦', '→', '←'])
                || word == "in"
                || !operators.is_empty()
                    && !operators.iter().any(|op| ops.name(*op).ends_with(word))
        };
        let reads = |words: &Vec<&str>| {
            !words[0].is_empty()
                || ops.starting_with(false, words[1]).next().is_some()
                || before.is_some_and(|word| !wants_more(word))
        };
        match words[0].take().filter(|it| it.len() > 1 && reads(it)) {
            None if elsewhere => Unbound::WrittenSoElsewhere {
                written: Self::as_it_is_kept(spelled),
            },
            Some(mut words) => Unbound::ReadAsOneName {
                part: Self::as_it_is_kept(words[1]),
                several: words.len() > 3,
                write: {
                    words.retain(|word| !word.is_empty());
                    Self::as_it_is_kept(&words.join(" "))
                },
            },
            None => match text.strip_prefix('⟨') {
                Some(dim) if !dim.trim_end_matches('⟩').is_empty() => {
                    let dim = dim.strip_suffix('⟩').unwrap_or(dim);
                    if dim.contains(['⟨', '⟩']) {
                        return Unbound::NothingMoreIsKnown;
                    }
                    Unbound::TheCoreTextsAbstraction {
                        dimension: Self::as_it_is_kept(dim),
                        next: Self::as_it_is_kept(if dim == "j" { "k" } else { "j" }),
                    }
                }
                None if text == "‹private" => Unbound::MarkOfAPrivateItem,
                None if text == "‹out" => Unbound::MarkOfWhatIsOutOfReach,
                _ => Unbound::NothingMoreIsKnown,
            },
        }
    }

    /// What [`Self::not_in_scope_at`] says, as data: its doc lists what is looked at, and in which order.
    pub(super) fn unbound_at(&self, text: &str, start: usize, at: Span) -> NotInScope {
        let mut said = self.unbound_as_far_as_is_known(text, start, at);
        // (a lemma is often named by several operators, `n+0≡n`: a near name comes first)
        let several = matches!(said.why, Unbound::ReadAsOneName { several: true, .. });
        // (`arith` keeps its hint beside the near name: a project may have a set of rules of its own)
        let arith = text == "arith" && matches!(said.why, Unbound::WrittenSoElsewhere { .. });
        if several || arith || matches!(said.why, Unbound::NothingMoreIsKnown) {
            said.guess = (self.as_a_goal_shows_it(text, start)).or_else(|| {
                let nearest = self.the_nearest_name(text);
                let near = nearest.as_ref().map(|it| (it.0, it.1));
                if !near.is_some_and(|it| self.is_the_files_own(it.1))
                    && self.is_named_so_elsewhere(text)
                {
                    return Some(Guess::NamedSoElsewhere);
                }
                let path = (self.in_a_module(text)).filter(|it| goes_before(near, text, it.0));
                (path.map(|it| it.1).or(nearest.map(|it| it.2))).or_else(|| self.a_hidden_one(text))
            });
            if said.guess.is_some() && !arith {
                said.why = Unbound::NothingMoreIsKnown;
            }
        }
        // (a near name that is in scope may be what was meant)
        if let Some((place, tactic, options)) = &self.anothers_option
            && *place == at
            && matches!(said.why, Unbound::NothingMoreIsKnown)
            && !matches!(said.guess, Some(Guess::DidYouMean { add: None, .. }))
        {
            said.guess = None;
            said.why = Unbound::NoOptionOfThisTactic {
                tactic: Self::name_spelling(tactic),
                options: (options.iter().map(|o| Self::word_of_a_tactic(o.word))).collect(),
            };
        }
        if let Some((place, tactic, word)) = &self.a_word_with_no_numeral
            && *place == at
            && *word == text
        {
            said.option_of = Some(Self::name_spelling(tactic));
        }
        said
    }

    /// Whether [`crate::habits::NAMES`] has `text`, and the file binds or declares no such name, nor a field.
    fn is_named_so_elsewhere(&self, text: &str) -> bool {
        let is = |t| self.text(t) == text || parts_of(self.text(t)).any(|part| part == text);
        crate::habits::way_of_a_name(text).is_some()
            && !self.is_the_files_own(text)
            && !self.cst.has_a_field(is)
    }

    /// What the name `text`, which is not in scope, is if it was pasted from a goal: `two'` where the signature of a function being defined binds `two` as an implicit argument. A goal shows that argument, which is out of
    /// scope in a clause that does not bind it, with a suffix where the plain spelling means something else. Otherwise the suffix tells another variable from the argument.
    /// The scope checker cannot know where a text came from, so this is said with an "if", as advice that may not bear on what was found, and only where nothing surer is known.
    fn as_a_goal_shows_it(&self, text: &str, start: usize) -> Option<Guess> {
        let plain = with_the_displays_suffix_off(text);
        let binding = |bound| {
            (self.signatures.iter().rev())
                .filter_map(move |f| Some((f, self.bound_by_telescope(f.ty, bound)?)))
        };
        let (bound, (f, how)) = (plain.iter()).find_map(|it| Some((it, binding(it).next()?)))?;
        let so_named = |local: &&Local<'_>| local.name.as_deref() == Some(bound);
        let variables = self.locals.iter().filter(so_named).count();
        // (then it may as well be a variable that another hides, or the signature's earlier one)
        if variables > 1 || how.again {
            return None;
        }
        // (also in another clause's `where` block, off whose names the display keeps too)
        let is = |it: TokIx| self.text(it) == bound || parts_of(self.text(it)).any(|p| p == bound);
        let declares = |d: &cst::Decl| match d {
            cst::Decl::Sig { name, .. } => is(*name),
            cst::Decl::Open(o) => o.using.items.iter().any(|it| is(it.local())),
            _ => false,
        };
        let means_something_else = variables == 1
            || self.cst.decls.iter().any(declares)
            || self.lookup_pending(bound).is_some()
            || self.lookup_frames(bound).is_some()
            || self.level_index(bound).is_some()
            || self.ops_at(start).is_part(bound)
            || crate::tactic::is_the_preludes(bound)
            || atoms::has_a_hole(bound);
        let from_a_goal = |f: &InHand, how: &BoundSo| Guess::FromAGoal {
            bound: Self::name_spelling(bound),
            function: self.named_at(f.name),
            remedy: self.how_to_bind_it(f, how, bound, text),
        };
        // (an outer function's argument gives way to the inner one's)
        let left_out =
            |(f, how): &(&InHand, BoundSo)| how.kind.is_implicit() && !self.has_the_label(f, bound);
        if let Some((f, how)) = binding(bound).skip(1).find(left_out) {
            return (!means_something_else).then(|| from_a_goal(f, &how));
        }
        let passed_over = || Guess::PassedOver {
            bound: Self::name_spelling(bound),
            function: self.named_at(f.name),
            written: Self::name_spelling(text),
        };
        (how.kind.is_implicit()).then(|| {
            match self.has_the_label(f, bound) || !means_something_else {
                true => passed_over(),
                false => from_a_goal(f, &how),
            }
        })
    }

    /// `n'` under two variables `n`: a goal shows the outer one so.
    fn a_hidden_one(&self, text: &str) -> Option<Guess> {
        with_the_displays_suffix_off(text).iter().find_map(|it| {
            let (slot, nearest) = self.lookup_local(it)?;
            self.locals.lookup_among(it, slot)?;
            let written = nearest.site.holds_in(self.src) && nearest.site != Span::default();
            written.then(|| Guess::Hidden {
                bound: Self::name_spelling(it),
                nearer: crate::message::Place::new(self.src, self.lines(), nearest.site),
            })
        })
    }

    /// "did you mean `le_trans`?": a guess at what the name `text`, which is not in scope, was meant to be. The candidates are the names in scope here and, after them, the
    /// names that the modules named on this file's `use` lines have and the lines do not bring: such a one comes with the line to add. Only the one that is strictly nearest is given, and
    /// [`crate::nearest`] alone says what is near and how; the words go by that. Of a name that differs only in a hole for a `_`, that is said.
    /// It is a guess, so it is put as a question, and as advice that may not bear on what was found: what was found is the same with the guess and without. A
    /// qualified name gets none. What is looked through is marked as neither used nor read.
    fn the_nearest_name(&self, text: &str) -> Option<(Near, &str, Guess)> {
        if text.contains('.') {
            return None;
        }
        let plain = with_the_displays_suffix_off(text);
        let refused = |name: &str| self.the_host_refuses(name) && self.lookup_local(name).is_none();
        let another = |name: &str| !plain.iter().any(|base| base == name) && !refused(name);
        let here = (self.locals.iter().filter_map(|l| l.name.as_deref()))
            .chain(self.pending.iter().map(|p| p.name.as_str()))
            .chain(self.frames.all_spellings())
            .filter(|name| another(name))
            .map(|name| (name, None));
        let prim = crate::session::PRIM_MODULE_NAME;
        let (near, name, module) = (self.asked).for_what_only_a_refusal_tells(|| {
            let elsewhere = (self.named_on_lines())
                .filter(|(q, _)| *q != prim)
                .map(|it| (it, self.asked.all_of(it.1).some_names().spellings()))
                .flat_map(|(it, names)| names.into_iter().map(move |name| (name, Some(it))))
                .filter(|(name, _)| another(name));
            crate::nearest::nearest(text, here.chain(elsewhere))
        })?;
        // (a row for an item of a file from which no line brought any need not be looked up)
        let is_brought = |table: &ModuleExports| {
            let brought = (self.frames.lines().map(|it| &it.imports))
                .flat_map(|all| all.spellings().flat_map(|it| all.members(it)));
            let mut files = brought.map(|it| self.globals.file_of(it.global));
            let home = self.asked.all_of(table).some_names().late_row(name);
            home.is_none_or(|it| files.any(|file| file == it.of.2))
                && (self.asked.named(table, name).first())
                    .is_some_and(|it| self.frames.spelling_of(it.global).is_some())
        };
        let add = match module {
            None => None,
            Some((_, it)) if (self.asked).for_what_only_a_refusal_tells(|| is_brought(it)) => {
                return None;
            }
            Some((q, _)) => Some(self.line_bringing(q, name)),
        };
        let marks = (near == Near::SAME_CHARACTERS).then(|| match name.contains(atoms::HOLE) {
            true => home::WhichHasTheHole::ThatName,
            false => home::WhichHasTheHole::ThisName,
        });
        let (spelled, name) = (name, Self::name_spelling(name));
        Some((near, spelled, Guess::DidYouMean { name, add, marks }))
    }

    /// `Foo-a`, `Foo·a` or `Foo_a`, which is not in scope, as `Foo.a`: if a module is in scope as `Foo` and has `a`, or if one module alone on a `use` line has a module `Foo` ([`Self::below`]).
    /// Not if the text binds or declares `Foo` itself. With the guess, [`Below::confirmed`].
    fn in_a_module(&self, text: &str) -> Option<(bool, Guess)> {
        let (first, rest) = at_its_first_joint(text)?;
        if self.is_the_files_own(first) {
            return None;
        }
        let (name, add, confirmed) = (self.asked).for_what_only_a_refusal_tells(|| {
            let behind = |q: &str, module| {
                let name = format!("{q}.{}", self.however_joined(module, rest)?);
                Some((name, None, true))
            };
            let as_a_module = Unmarked::of(first);
            if let Some(module) = self.frames.qualifier(as_a_module.characters()) {
                return behind(first, module);
            }
            let mut found =
                (self.taken_from.in_words()).filter_map(|(q, e)| Some((q, self.below(e, text)?)));
            let (q, below) = found.next().filter(|_| found.next().is_none())?;
            if let Some((alias, module)) = self.frames.qualifier_of(&below.module) {
                return behind(alias, module);
            }
            let taken = self.row_spelled_for(RowFor::ModuleBrought(&as_a_module), None);
            let line = crate::message::Import::module(&below.module);
            let line = line.by_the_path(&format!("{q}.{first}"));
            (taken.is_none()).then_some((below.name, Some(line), below.confirmed))
        })?;
        let (name, marks) = (Self::name_spelling(&name), None);
        Some((confirmed, Guess::DidYouMean { name, add, marks }))
    }

    /// `Foo-a`, `Foo·a` or `Foo_a` as `Foo.a`, if `table` has a row for a module `Foo` that has `a`, or its module has a child `Foo` other than this file.
    fn below(&self, table: &ModuleExports, name: &str) -> Option<Below> {
        let (first, rest) = at_its_first_joint(name)?;
        let (rest, module, confirmed) = match self.asked.module_named(table, &Unmarked::of(first)) {
            Some(row) => {
                let rest = self.however_joined(&row.table, rest)?;
                (rest.to_string(), row.table.module.clone(), true)
            }
            None => {
                let child = self.a_child_to_be_named(&table.module, first)?;
                (rest.replace('·', "-"), child, false)
            }
        };
        (self.module_name.as_ref() != Some(&module)).then(|| Below {
            name: format!("{first}.{rest}"),
            module,
            confirmed,
        })
    }

    /// The name of `table` that is `name`, or is `name` but for how it is joined and cased.
    fn however_joined<'t>(&self, table: &'t ModuleExports, name: &str) -> Option<&'t str> {
        let is_there = self.asked.has_a_row(table, name);
        let names = self.asked.all_of(table).some_names().spellings();
        if is_there {
            return names.into_iter().find(|it| *it == name);
        }
        let names = names.into_iter().map(|it| (it, ()));
        let (near, name, ()) = crate::nearest::nearest(name, names)?;
        (near.edits == 0).then_some(name)
    }

    /// Advice for the dotted name `text`, if its last two names with a dash or a `_` between them are one name.
    pub(super) fn with_a_dash(&self, text: &str) -> Option<crate::message::Parts> {
        let (before, last) = text.rsplit_once('.')?;
        (['-', '_'].iter())
            .find_map(|joint| self.as_one_name(before, format!("{before}{joint}{last}")))
    }

    /// Advice to write `dashed`, which begins with `before`, if it names something: behind the names before its last, or in scope, or in a module on a `use` line. In a pattern, only
    /// if that is a constructor.
    fn as_one_name(&self, before: &str, dashed: String) -> Option<crate::message::Parts> {
        let line = (self.asked).for_what_only_a_refusal_tells(|| {
            let fits = |g| {
                !self.pattern_mode || matches!(self.globals.get(g).kind, GlobalKind::Con { .. })
            };
            // (a row that has not been looked up is no constructor's)
            let has_it = |e: &ModuleExports, name| match e.waits_for(name) {
                true => !self.pattern_mode,
                false => (self.asked.named(e, name).first())
                    .is_some_and(|row| !self.pattern_mode || self.is_a_constructor(row.global)),
            };
            if before.contains('.') {
                let begins = self.path_begins(Dotted::plain(&dashed));
                let found = matches!(begins, Begins::Modules(e, name, _) if has_it(&e, name));
                return found.then_some(None);
            }
            match self.lookup_frames(&dashed) {
                Some(Visible::Cons(_)) => return Some(None),
                Some(Visible::Global(g)) => return fits(g).then_some(None),
                Some(_) => return (!self.pattern_mode).then_some(None),
                None => {}
            }
            // (A note asks this of text that is admitted too, at each projection from an item. So what no module has is asked once.)
            if self.no_module_has.borrow().contains(&dashed) {
                return None;
            }
            let found = (self.taken_from.in_words()).find(|(_, e)| has_it(e, &dashed));
            if found.is_none() && !self.pattern_mode {
                self.no_module_has.borrow_mut().insert(dashed.clone());
            }
            Some(Some(self.line_bringing(found?.0, &dashed)))
        })?;
        let asked = format!("did you mean `{}`?", crate::names::shown(&dashed));
        Some(match line {
            None => asked.into(),
            Some(line) => crate::m![asked, " If so, add `", line, "`"],
        })
    }

    /// `Foo-a` or `Foo_a` for the path `Foo.a` of a `use` line, if `table` has such a name.
    pub(super) fn dashed_in(&self, table: &ModuleExports, path: &str) -> Option<String> {
        let mut joined = ["-", "_"].map(|joint| path.replace('.', joint)).into_iter();
        let found = || joined.find(|it| it != path && self.asked.has_a_row(table, it));
        self.asked.for_what_only_a_refusal_tells(found)
    }

    /// The name of `table` that is nearest to `name`, which it lacks, or the path into a module below it that is spelled as `name` is, but first the name with a sign for `<=`, `>=`, `==` or `!=`; or else those of its names that begin as `name` does.
    pub(super) fn the_nearest_in(&self, table: &ModuleExports, name: &str) -> Option<home::Hint> {
        (self.asked).for_what_only_a_refusal_tells(|| {
            let names = self.asked.all_of(table).some_names().spellings();
            let names = || names.iter().copied();
            let nearest = crate::nearest::nearest(name, names().map(|n| (n, ())));
            let nearest = nearest.map(|it| (it.0, it.1));
            let path =
                (self.below(table, name)).filter(|it| goes_before(nearest, name, it.confirmed));
            let with_a_sign = [("<=", "≤"), (">=", "≥"), ("==", "≡"), ("!=", "≢")]
                .map(|(ascii, sign)| name.replace(ascii, sign))
                .into_iter()
                .find(|it| names().any(|offered| offered == it));
            let meant = (path.map(|it| it.name)).or(nearest.map(|it| it.1.to_string()));
            if let Some(meant) = with_a_sign.or(meant) {
                let name = Self::name_spelling(&meant);
                return Some(home::Hint::DidYouMean { name });
            }
            let alike = crate::nearest::beginning_alike(name, names());
            let names: Vec<_> = alike.into_iter().map(Self::name_spelling).collect();
            (!names.is_empty()).then_some(home::Hint::BeginAlike { names })
        })
    }

    /// The data type `sort`, as the refusal of its member `member` tells of it.
    #[cold]
    pub(super) fn a_data_type_that_lacks(
        &self,
        sort: GlobalId,
        member: &str,
    ) -> home::OwnerOfMembers {
        const DERIVED_BEGIN: [&str; 12] = [
            "ap_", "ap-", "tail_", "tail-", "noconf", "no_conf", "no-conf", "diag", "below", "rec",
            "is_", "isset",
        ];
        let lower = crate::names::before_it_gave_way(member).to_lowercase();
        let named = |g| Self::name_spelling(self.globals.get(g).name);
        home::OwnerOfMembers::DataType {
            constructors: (self.globals.looks().cons_of(sort).into_iter())
                .map(named)
                .collect(),
            like_a_derived_name: !self.pattern_mode
                && DERIVED_BEGIN.iter().any(|it| lower.starts_with(it)),
        }
    }

    /// The module below `table` that is nearest to `name`, which it lacks, and at most `most` edits away: a child that this file may name, or a module that the table passes on.
    pub(super) fn the_nearest_module_in(
        &self,
        table: &ModuleExports,
        name: &str,
        most: usize,
    ) -> Option<home::Hint> {
        (self.asked).for_what_only_a_refusal_tells(|| {
            let lines = self.mod_lines_for_the_leaves.iter();
            let children = (lines.flat_map(|lines| lines.children(&table.module)))
                .filter(|child| self.a_child_to_be_named(&table.module, child).is_some());
            let rows = self.asked.all_of(table).modules().into_iter();
            let modules = children.chain(rows.map(|row| row.spelling.characters()));
            let (near, meant, ()) = crate::nearest::nearest(name, modules.map(|it| (it, ())))?;
            let name = Self::name_spelling(meant);
            (near.edits <= most).then_some(home::Hint::DidYouMean { name })
        })
    }
}
