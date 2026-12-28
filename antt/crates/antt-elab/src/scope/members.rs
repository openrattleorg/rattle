// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The members of a type, of a definition or of a module, behind a dot.

use super::*;
use antt_text::names::bare;

/// The derived definition that `word` names behind any data type's name.
pub(super) fn derived_for_all(word: &str) -> Option<crate::ast::Derived> {
    match word {
        "NoConfusion" => Some(crate::ast::Derived::NoConfusion),
        "no_confusion" => Some(crate::ast::Derived::NoConfusionFn),
        "diag" => Some(crate::ast::Derived::Diag),
        "Below" => Some(crate::ast::Derived::BelowTy),
        "below" => Some(crate::ast::Derived::Below),
        "rec_below" => Some(crate::ast::Derived::RecBelow),
        "set_by_fields" => Some(crate::ast::Derived::IsSet),
        "discrete_by_fields" => Some(crate::ast::Derived::Discrete),
        _ => None,
    }
}

/// Of `ap_c` and `tail_c_d`: `c`, which may itself hold a `_`, and `d`, in canonical decimal only (`+0` and `00` are not spellings of it).
pub(super) fn derived_for_one(word: &str) -> Option<(&str, Option<u32>)> {
    let tail = || {
        let (c, d) = word.strip_prefix("tail_")?.rsplit_once('_')?;
        Some((
            c,
            Some(d.parse::<u32>().ok().filter(|n| n.to_string() == d)?),
        ))
    };
    (word.strip_prefix("ap_").map(|c| (c, None))).or_else(tail)
}

impl<'a, 't> Scoper<'a, 't> {
    /// For the words of a refusal at a place that reads no member (after `unfolding` and `unfold`, the value of an `open`). If what stands
    /// before the last dot of `name` names a record or a data type here: what that is ([`OwnerBehind`]), and
    /// what `name` is of it. `None` under a variable spelled like the first segment: in a term a member behind it is refused there too.
    pub(super) fn member_behind<'n>(&self, name: Dotted<'n>) -> Option<(OwnerBehind<'n>, Behind)> {
        use crate::matter::scope::OwnerKind;
        let (m, f) = name.names.rsplit_once('.')?;
        if !name.rooted && self.lookup_local(name.names.split('.').next()?).is_some() {
            return None;
        }
        let head = match self.path_begins(name) {
            Begins::Modules(exports, rest, _) => {
                match self.asked.named(&exports, rest.rsplit_once('.')?.0)[..] {
                    [row] => row.global,
                    _ => return None,
                }
            }
            // (behind the whole path of the file's own module)
            Begins::Own(rest) => match self.frames.of_the_module(rest.rsplit_once('.')?.0)? {
                (_, Visible::Global(g)) => *g,
                _ => return None,
            },
            _ if name.rooted => return None,
            _ => match self.lookup_frames(m) {
                Some(Visible::Global(g)) => g,
                _ => return None,
            },
        };
        let looks = self.globals.looks();
        let generated = |found: bool| {
            if found {
                Behind::Generated
            } else {
                Behind::Nothing
            }
        };
        let (kind, what) = match self.globals.get(head).kind {
            GlobalKind::Record => (
                OwnerKind::Record,
                generated(looks.field_of(head, f).is_some()),
            ),
            GlobalKind::Sort if self.derived_named(head, f).is_some() => {
                (OwnerKind::DataType, Behind::DerivedName)
            }
            GlobalKind::Sort if looks.con_of(head, f).is_some() => {
                (OwnerKind::DataType, Behind::Constructor)
            }
            GlobalKind::Sort => (OwnerKind::DataType, Behind::Nothing),
            _ => return None,
        };
        let written = Dotted { names: m, ..name };
        let owner = OwnerBehind {
            kind,
            item: head,
            written,
        };
        Some((owner, what))
    }

    /// What the dotted `name` is told after `unfolding` or `unfold` (`after`) if it is written like a member ([`Self::member_behind`]).
    #[cold]
    #[inline(never)]
    pub(super) fn member_is_not_unfolded(
        &self,
        name: Dotted<'_>,
        after: crate::matter::scope::UnfoldWord,
    ) -> Option<crate::message::Message> {
        use crate::matter::scope::{Finding, WrittenLikeAMember};
        let (of, what) = self.member_behind(name)?;
        let finding = Finding::NamedToUnfoldIsWrittenLikeAMember {
            name: Self::dotted_name(name),
            after,
            of: Box::new(self.owner(&of)),
            it_is: match what {
                Behind::Constructor => WrittenLikeAMember::AConstructor,
                Behind::Generated => WrittenLikeAMember::Generated,
                Behind::DerivedName => WrittenLikeAMember::ADerivedName,
                Behind::Nothing => WrittenLikeAMember::NoMember,
            },
        };
        Some(ScopeError::of(Span::default(), finding).message)
    }

    /// The message of the dotted `name` after `unfolding` or `unfold` (`after`), which leads into a module that has no definition under it.
    #[cold]
    #[inline(never)]
    pub(super) fn is_no_definition_of_its_module(
        name: Dotted<'_>,
        after: crate::matter::scope::UnfoldWord,
    ) -> crate::message::Message {
        let finding = crate::matter::scope::Finding::NamedToUnfoldIsNoDefinitionOfItsModule {
            name: Self::dotted_name(name),
            after,
        };
        ScopeError::of(Span::default(), finding).message
    }

    /// Refuses, at `at`, the field `field` of the record written `record` if this text cannot name it: the field is not
    /// marked `pub`, and this module is neither the record's nor below it. (A record's module is known by what the
    /// session says of its file, [`Self::with_homes`], or else by a line of this file that names the module. Where neither
    /// tells, the field is refused.)
    pub(super) fn field_refused(
        &self,
        field: GlobalId,
        record: impl std::fmt::Display,
        at: Span,
    ) -> SResult<()> {
        let (e, file) = (self.globals.get(field), self.globals.file_of(field));
        let GlobalKind::Field {
            public: false,
            record: of,
            ..
        } = e.kind
        else {
            return Ok(());
        };
        if file == self.file {
            return Ok(());
        }
        let home = self.module_of_the_file(file);
        let below = matches!(
            (home, self.module_name.as_deref()),
            (Some(home), Some(here)) if ModuleExports::seen_whole_from(home, here)
        );
        if below {
            return Ok(());
        }
        let f = crate::names::label(e.name);
        self.finds_cold(at, |s| crate::matter::scope::Finding::PrivateField {
            field: s.item(field, f.to_string()),
            record: Box::new(s.item(of, record.to_string())),
            module: home.map(|home| Box::new(s.module_by_its_name(home))),
        })
    }

    /// Whether `of`, another module's item, has a member `name`: a record's field, whether or not this file may name it; a data type's constructor, or a
    /// definition that antt has derived for the type. It is asked where a module shares the item's spelling:
    /// a member covers the module's name, and what the item does not have covers nothing.
    pub(super) fn has_member(&self, of: GlobalId, name: &str) -> bool {
        let looks = self.globals.looks();
        match looks.get(of).kind {
            GlobalKind::Record => self.fields_or_constructors(of).contains(name),
            GlobalKind::Sort => {
                self.fields_or_constructors(of).contains(name)
                    || (self.derived_named(of, name)).is_some_and(|which| {
                        looks.file_of(of) == self.file || looks.has_derived(of, which)
                    })
            }
            _ => false,
        }
    }

    /// The names of the fields of the record `of`, or of the constructors of the data type `of`. They are gathered once: to find one takes a walk of the
    /// session's table, and `List.map` is asked for as often as it is written. Each call leaves the same marks: `of` and its members.
    pub(super) fn fields_or_constructors(&self, of: GlobalId) -> Arc<TextSet<String>> {
        let looks = self.globals.looks();
        if let Some((rows, names)) = self.members_known.borrow().get(&of) {
            looks.again(of, rows);
            return Arc::clone(names);
        }
        let rows = match looks.get(of).kind {
            GlobalKind::Record => looks.fields_of(of),
            _ => looks.cons_of(of),
        };
        let names: TextSet<String> =
            (rows.iter().map(|g| bare(looks.get(*g).name).to_string())).collect();
        let names = Arc::new(names);
        (self.members_known.borrow_mut()).insert(of, (rows, Arc::clone(&names)));
        names
    }

    /// Whether `item` has a member that is spelled like `row`, a row of the table of a module that shares the item's spelling, and is another thing than what the
    /// row denotes: then `Q.x` is the member, and the module's `x` is covered. A data type's constructor under its own name is one thing by
    /// both roads. Under the name of another constructor of the type, `pub use c.D.{T.a as b}`, it is covered like anything else.
    pub(super) fn covers(&self, item: GlobalId, row: &Import) -> bool {
        let looks = self.globals.looks();
        let name = row.spelling.as_str();
        match looks.get(item).kind {
            GlobalKind::Record => {
                self.fields_or_constructors(item).contains(name)
                    && looks.field_of(item, name) != Some(row.global)
            }
            GlobalKind::Sort => {
                (self.derived_named(item, name)).is_some_and(|which| {
                    looks.file_of(item) == self.file || looks.has_derived(item, which)
                }) || (self.fields_or_constructors(item).contains(name)
                    && looks.con_of(item, name) != Some(row.global))
            }
            _ => false,
        }
    }

    /// The names of the module whose table is `table` that a member of `item` covers where the two share a spelling ([`Self::covers`]), sorted. Of a data type or a
    /// record the table is asked for each member's name, and for nothing else: the type's own row says which members it has. A definition has none.
    pub(super) fn covered_by(&self, item: GlobalId, table: &ModuleExports) -> Vec<String> {
        let looks = self.globals.looks();
        let mut members: Vec<String> = match looks.get(item).kind {
            GlobalKind::Def | GlobalKind::Bundle => Vec::new(),
            _ => (self.fields_or_constructors(item).sorted().cloned()).collect(),
        };
        for which in looks.all_derived(item) {
            let constructors = self.fields_or_constructors(item);
            let name_of = |c| bare(looks.get(c).name).to_string();
            members.push(which.written(name_of, |name| constructors.contains(name)));
        }
        members.sort();
        members.dedup();
        members.retain(|name| {
            (self.asked.named(table, name).iter()).any(|row| self.covers(item, row))
        });
        members
    }

    /// Which derived definition `f` names behind the name of the data sort `head` (§6.7), going by the name alone: whether the type has it is another
    /// question ([`Looks::has_derived`]), which can be asked only of another module's type. None is named like a constructor of the type ([`crate::names::given_way`]).
    pub(super) fn derived_named(
        &self,
        head: GlobalId,
        written: &str,
    ) -> Option<crate::ast::Derived> {
        let con_named = |c: &str| self.globals.looks().con_of(head, c);
        let f = &*crate::names::before_it_gave_way(written);
        let which = derived_for_all(f).or_else(|| match derived_for_one(f)? {
            (c, None) => con_named(c).map(crate::ast::Derived::Ap),
            (c, Some(n)) => con_named(c).map(|g| crate::ast::Derived::Tail(g, n)),
        });
        which.filter(|_| crate::names::given_way(f, |c| con_named(c).is_some()) == written)
    }

    /// `R.f` for a record `R` (its projection function `f`)
    /// or `Y.d` for a data sort `Y` (a definition derived for it, §6.7:
    /// `Y.NoConfusion`, `Y.no_confusion`, `Y.diag`, `Y.ap_c`, `Y.tail_c_d`, `Y.Below`, `Y.below`,
    /// `Y.rec_below`, `Y.set_by_fields`, `Y.discrete_by_fields`; or its constructor `d`) —
    /// `head` being the record or sort, however it was reached (this file, an import, a module
    /// path). `from_outside`: it was reached by the whole path of the file's own module, and a `module _` block that is still open declares it, so a
    /// projection function or a derived definition is meant as other modules see it. `m` and `name` are for messages.
    pub(super) fn dotted_member(
        &mut self,
        (head, from_outside, passes): (GlobalId, bool, Passes),
        m: &str,
        f: &str,
        span: Span,
        name: Dotted<'_>,
    ) -> SResult<Node> {
        use crate::matter::scope::OwnerOfMembers;
        let no_such = |this: &Self, of_is| {
            this.finds_cold(span, |s| crate::matter::scope::Finding::NoSuchMember {
                written: Self::dotted_name(name),
                of: Box::new(s.item(head, crate::names::shown(m).into_owned())),
                of_is,
                member: Box::new(Self::name_spelling(f)),
            })
            .map_err(|mut refusal: ScopeError| {
                if this.is_bare_in_its_block(m, f) {
                    let (m, f) = (crate::names::shown(m), crate::names::shown(f));
                    (refusal.message).append(format!(
                        " — here `{m}` is the type; for the `{f}` of the block write `{f}`"
                    ));
                }
                refusal
            })
        };
        match self.globals.get(head).kind {
            GlobalKind::Record => match self.globals.looks().field_of(head, f) {
                Some(g) => {
                    self.field_refused(g, crate::names::shown(&m), span)?;
                    let s = self.globals.for_the_editor(g);
                    self.record(span, s, ResKind::Field);
                    Ok(match from_outside {
                        true => self.group_mut().global_from_outside(g, span),
                        false => {
                            let passes = self.all_given(passes, (name.names, span))?;
                            self.group_mut().global_at(g, passes, span)
                        }
                    })
                }
                None => no_such(self, OwnerOfMembers::Record),
            },
            GlobalKind::Sort => {
                let con = || self.globals.looks().con_of(head, f);
                match self.derived_named(head, f).ok_or_else(con) {
                    Ok(which) => {
                        let s = self.globals.for_the_editor(head);
                        self.record(span, s, ResKind::Def);
                        let met = (from_outside, self.all_given(passes, (name.names, span))?);
                        Ok(self.group_mut().derived_at(head, which, met, span))
                    }
                    Err(Some(c)) => {
                        let s = self.globals.for_the_editor(c);
                        self.record(span, s, ResKind::Con);
                        Ok((self.group_mut()).constructor_written(vec![c], from_outside, span))
                    }
                    Err(None) => {
                        let of_is = self.a_data_type_that_lacks(head, f);
                        no_such(self, of_is)
                    }
                }
            }
            GlobalKind::Def => no_such(self, OwnerOfMembers::Definition),
            _ => no_such(self, OwnerOfMembers::SomethingElse),
        }
    }

    /// The item that the file's own module has declared so far under `head`, the first name behind the module's whole path in `name`, whatever nearer name is
    /// spelled like it; and whether a `module _` block that is still open declares it ([`Frames::of_the_module`]). Or why there is none.
    pub(super) fn own_item(
        &self,
        head: &str,
        span: Span,
        name: Dotted<'_>,
    ) -> SResult<(bool, Visible)> {
        if let Some((in_an_open_block, found)) = self.frames.of_the_module(head) {
            return Ok((in_an_open_block, found.clone()));
        }
        use crate::matter::scope::{Finding, NotDeclaredSoFar};
        use fixity::Operators;
        let brought = self.frames.means(head).is_some_and(|it| !it.own)
            || matches!(self.lookup_blocks(head), Some(Visible::Opened(_)));
        let has_the_part = |it: &&str| {
            atoms::atoms(it).next() == Some(head) && self.frames.of_the_module(it).is_some()
        };
        let ops = self.ops_at(usize::MAX);
        let operators = || ops.with_part(head).into_iter().map(|op| ops.name(op));
        let in_the_file = |frame| self.frames.scope_of(frame) == FILE;
        let why = match self.lookup_pending(head) {
            Some(it) if !brought || in_the_file(it.frame) => NotDeclaredSoFar::BeingDeclared,
            _ if brought => NotDeclaredSoFar::BroughtIn,
            _ => match operators().find(has_the_part) {
                Some(it) => NotDeclaredSoFar::PartOf {
                    operator: Self::name_spelling(it).into(),
                },
                None => NotDeclaredSoFar::NothingAbove,
            },
        };
        self.finds_cold(span, |_| Finding::OwnPathNamesNothingDeclared {
            written: Self::dotted_name(name),
            name: Self::name_spelling(head),
            why,
        })
    }

    /// The refusal of `name`, which has two names or more behind the item `g`, spelled `head`.
    fn goes_on_behind_a_member<T>(
        &self,
        (g, head): (GlobalId, &str),
        span: Span,
        name: Dotted<'_>,
    ) -> SResult<T> {
        self.finds_cold(span, |s| {
            crate::matter::scope::Finding::PathGoesOnBehindAMember {
                written: Self::dotted_name(name),
                item: s.item(g, crate::names::shown(head).into_owned()),
            }
        })
    }

    /// What remains of the whole path of the file's own module after the module's names: an item `f` that the module has declared
    /// so far, meant as other modules see it, or `R.f` for a member of such a record or data type. A private item too: the place is inside its module.
    pub(super) fn own_member(
        &mut self,
        rest: &str,
        span: Span,
        name: Dotted<'_>,
    ) -> SResult<Named> {
        let (head, member) = match rest.split_once('.') {
            Some((r, f)) => (r, Some(f)),
            None => (rest, None),
        };
        let is_con =
            |s: &Self, g: GlobalId| matches!(s.globals.get(g).kind, GlobalKind::Con { .. });
        let (in_an_open_block, found) = self.own_item(head, span, name)?;
        let constructors = match (found, member) {
            (Visible::Global(g), Some(f)) if !is_con(self, g) => {
                if f.contains('.') {
                    return self.goes_on_behind_a_member((g, head), span, name);
                }
                self.names_the_item(g, span);
                let of = (g, in_an_open_block, Passes::default());
                let member = self.dotted_member(of, head, f, span, name);
                return member.map(Named::Term);
            }
            (_, Some(_)) => {
                return self.finds_cold(span, |_| {
                    crate::matter::scope::Finding::ConstructorHasNoMembers {
                        written: Self::dotted_name(name),
                        constructor: Self::name_spelling(head),
                        of_module: None,
                    }
                });
            }
            (Visible::Global(g), None) if !is_con(self, g) => {
                self.names_the_item(g, span);
                let (to, kind) = (self.globals.for_the_editor(g), self.global_res_kind(g));
                self.record(span, to, kind);
                if let Some(it) = self.tactic_at(g, to.site, span)? {
                    return Ok(Named::Tactic(it));
                }
                // (Where no open block declares it, the place shares no block with it, and the bare name's node says the same. A `ruleset` takes nothing of
                // its blocks.)
                let n = match in_an_open_block && self.globals.get(g).kind != GlobalKind::Set {
                    true => self.group_mut().global_from_outside(g, span),
                    false => self.group_mut().global(g, span),
                };
                return Ok(Named::Term(n));
            }
            (Visible::Global(c), None) => vec![c],
            (Visible::Cons(cs), None) => cs,
            (Visible::Where(_) | Visible::Ambiguous(_) | Visible::Opened(_), None) => {
                unreachable!("the module declares items alone")
            }
        };
        for c in &constructors {
            self.names_the_item(*c, span);
        }
        for site in self.con_sites(&constructors) {
            self.record(span, site, ResKind::Con);
        }
        let n = (self.group_mut()).constructor_written(constructors, in_an_open_block, span);
        Ok(Named::Term(n))
    }

    /// The refusal of the dotted `name` if a module below that of `exports` stands in its way: one that the loader looked for because the text holds this path, and
    /// could not fetch, or that this file may not name. `rest`: what is left of `name` after the names that lead to `exports`.
    fn barred_below(
        &self,
        exports: &ModuleExports,
        rest: &str,
        name: Dotted<'_>,
    ) -> Option<crate::message::Message> {
        let (run, why) =
            (rest.match_indices('.').map(|(cut, _)| &rest[..cut])).find_map(|run| {
                let below = format!("{}.{run}", exports.module);
                Some((run, self.held(&below)?.err()?))
            })?;
        let not_had = crate::message::NotHad {
            mounts: self.mounts.clone(),
            module: format!("{}.{run}", exports.module),
            why: why.clone(),
            said: crate::message::SaidOfAModule::ByItsName,
        };
        Some(Self::barred(name, not_had))
    }

    /// The refusal of the dotted `name`: the module in `bars` stands in its way.
    pub(super) fn barred(
        name: Dotted<'_>,
        bars: crate::message::NotHad,
    ) -> crate::message::Message {
        crate::message::Message::of(crate::matter::scope::Finding::ModuleBarsAPath {
            name: Self::dotted_name(name),
            bars: Box::new(bars),
        })
    }

    /// `why`, the refusal of the dotted `name` on a line that wants a thing of one kind (`unfolding`, `unfold … in`, `open`, for its record and for its value) and finds none by it; or, if
    /// `name` may be a path that a module bars, that finds no module or that is all a module's, what a term is told of such a path, in place of `why` or as advice behind it. A term that a
    /// front end hands over gets no such advice: nothing is fetched for one.
    pub(super) fn or_what_is_in_the_way(
        &self,
        name: Dotted<'_>,
        why: impl Into<crate::message::Message>,
    ) -> crate::message::Message {
        let why = why.into();
        match (self.asked).for_what_only_a_refusal_tells(|| self.path_begins(name)) {
            Begins::Modules(exports, rest, _) => match self.barred_below(&exports, rest, name) {
                Some(barred) => barred,
                // (the same words whether or not something else in the file has had that table fetched)
                None => {
                    let led_to = Some((&*exports.module, rest));
                    match self.a_name_that_is_all_a_modules_path(name, led_to) {
                        Some(a_module) => crate::message::Message::of(a_module),
                        None => why,
                    }
                }
            },
            Begins::NotHad(module, rest) => self.not_had(&module, rest, name),
            Begins::Nothing if name.rooted => self.no_path_behind_package(name),
            Begins::Nothing => {
                if let Some(a_module) = self.a_name_that_is_all_a_modules_path(name, None) {
                    return crate::message::Message::of(a_module);
                }
                let mut why = why;
                let path = (name.names.rsplit_once('.')).filter(|_| self.mentioned.is_some());
                if let Some((m, f)) = path
                    && let Some(path) = self.of_a_whole_path(m, f)
                {
                    let advice = crate::matter::Wording::said_by(&path);
                    let path = Box::new(path);
                    why.adding(
                        || Some(crate::matter::Added::OfAWholePath { path }),
                        |why| why.advise(advice),
                    );
                }
                why
            }
            Begins::Type(..) | Begins::Own(_) => why,
        }
    }

    /// The refusal of the dotted `name`, whose walk stopped at the module `module` with `rest` left ([`Begins::NotHad`]). That `name` is all a module's path, if it is. Else why the file may not name
    /// the child of the next name, by the tree. Else the loader's reason for `module`, or for a module above it, where the walk came there through a row and the file cannot write the module's
    /// own path.
    pub(super) fn not_had(
        &self,
        module: &str,
        rest: &str,
        name: Dotted<'_>,
    ) -> crate::message::Message {
        if let Some(a_module) = self.a_name_that_is_all_a_modules_path(name, Some((module, rest))) {
            return crate::message::Message::of(a_module);
        }
        let next = Unmarked::of(rest);
        let next = next.first();
        let next = next.characters();
        let barred = match self.by_the_tree(module, next, false) {
            ByTheTree::Barred(why) => Some((format!("{module}.{next}"), why)),
            _ => None,
        };
        let above = || {
            std::iter::successors(Some(module), |at| Some(at.rsplit_once('.')?.0))
                .find_map(|at| Some((at.to_string(), self.held(at)?.err()?.clone())))
        };
        match barred.or_else(above) {
            Some((module, why)) => {
                let not_had = crate::message::NotHad {
                    mounts: self.mounts.clone(),
                    module,
                    why,
                    said: crate::message::SaidOfAModule::ByItsName,
                };
                Self::barred(name, not_had)
            }
            None if self.module_name.as_deref() == Some(module) => format!(
                "`{name}`: this term cannot reach its own module by a path. Bring the name in with a `use` line"
            )
            .into(),
            None if self.stopped_at_one_of_two.get() => {
                (self.one_of_two(&name.to_string(), module, next)).into()
            }
            None => format!(
                "`{name}`: the module `{}` cannot be had here",
                crate::names::written(&self.mounts.written(module))
            )
            .into(),
        }
    }

    /// What remains of a module path after its qualifier, and after the names that denote modules ([`Self::module_path`]): an export
    /// `f` (all constructors of that spelling together), or `R.f` for a member of an exported record or sort.
    pub(super) fn module_member(
        &mut self,
        exports: &ModuleExports,
        rest: &str,
        span: Span,
        name: Dotted<'_>,
    ) -> SResult<Named> {
        use crate::matter::scope::{Finding, Hint};
        let (head, member) = match rest.split_once('.') {
            Some((r, f)) => (r, Some(f)),
            None => (rest, None),
        };
        if let (Some((tok, kind)), None) = (self.being_declared_in(exports, head), member) {
            self.refuse_hidden(head, name.names, span)?;
            self.record(span, self.site(self.span(tok)), kind);
            let tok = crate::names::NameRef::of_name_tok(tok);
            return Ok(Named::Term(self.group_mut().sibling(tok, span)));
        }
        let rows = self.asked.named(exports, head);
        let hits: Vec<GlobalId> = rows.iter().map(|i| i.global).collect();
        let passes = (rows.first()).map_or(Passes::default(), |row| exports.passes(row));
        for g in &hits {
            self.names_the_item(*g, span);
        }
        let is_con = |g: &GlobalId| matches!(self.globals.get(*g).kind, GlobalKind::Con { .. });
        match (hits.as_slice(), member) {
            ([], None)
                if self
                    .asked
                    .all_of(exports)
                    .syntax()
                    .iter()
                    .any(|s| s == head) =>
            {
                self.err(span, self.syntax_is_no_term(head, &exports.module))
            }
            ([], _) => {
                let alias = (self.frames.qualifiers().into_iter())
                    .find(|(_, e)| e.module == crate::session::AXIOM_MODULE_NAME)
                    .map(|(q, _)| q);
                let hidden = self.asked.hides(exports, head);
                if let Some(barred) = self.barred_below(exports, rest, name) {
                    return self.err(span, barred);
                }
                // (The same words whether or not something else in the file has had this table fetched. But where the table has a private item of that name, the author may have meant
                // the item, and is told how it can be named.)
                let led_to = Some((&*exports.module, rest));
                if !hidden
                    && let Some(a_module) = self.a_name_that_is_all_a_modules_path(name, led_to)
                {
                    return self.finds(span, a_module);
                }
                let row = self.asked.module_named(exports, &Unmarked::of(rest));
                if let Some(block) = row.filter(|it| it.table.block_in > 0) {
                    let (written, module) =
                        (Self::dotted_name(name), self.module_had(&block.table));
                    let module = Box::new(module);
                    return self.finds(span, Finding::NameIsAModule { written, module });
                }
                let begun = &self.qualified.0[self.qualified.1..];
                let known = match self.why_it_is_left_out(exports, head, span) {
                    None if begun.iter().any(|it| it.has_part(head)) => Some(Hint::ALaterPart {
                        part: Self::name_spelling(head),
                    }),
                    None => (self.of_prim(alias, &exports.module, head))
                        .map(|hint| Hint::OfPrim { hint })
                        .or_else(|| self.the_nearest_in(exports, head)),
                    known => known,
                };
                self.finds(
                    span,
                    Finding::NoSuchNameBehindAModule {
                        written: Self::dotted_name(name),
                        name: self.named_by(head, &[]),
                        stood_in: Box::new(self.module_led_to(exports, name, rest)),
                        hint: known.map(Box::new),
                    },
                )
                .map_err(|mut refusal: ScopeError| {
                    // (in words, behind the finding)
                    if let Some(covered) = self.of_a_covered_library(span, name.names) {
                        refusal.message.append(covered);
                    }
                    refusal
                })
            }
            ([g], Some(f)) if !is_con(g) => {
                if f.contains('.') {
                    return self.goes_on_behind_a_member((*g, head), span, name);
                }
                let outside = passes.is_empty() && self.is_meant_from_outside(*g);
                let of = (*g, outside, passes);
                self.dotted_member(of, head, f, span, name).map(Named::Term)
            }
            (_, Some(_)) => self.finds_cold(span, |s| Finding::ConstructorHasNoMembers {
                written: Self::dotted_name(name),
                constructor: Self::name_spelling(head),
                of_module: Some(Box::new(s.module_led_to(exports, name, rest))),
            }),
            ([g], None) if !is_con(g) => {
                let (to, kind) = (self.globals.for_the_editor(*g), self.global_res_kind(*g));
                self.record(span, to, kind);
                if let Some(it) = self.tactic_at(*g, to.site, span)? {
                    return Ok(Named::Tactic(it));
                }
                if passes.is_empty() && self.is_meant_from_outside(*g) && kind != ResKind::Ruleset {
                    return Ok(Named::Term(self.group_mut().global_from_outside(*g, span)));
                }
                let wanted = !(self.pattern_mode && exports.wants_its_terms());
                let passes = if wanted { passes } else { Passes::default() };
                let passes = self.all_given(passes, (name.names, span))?;
                Ok(Named::Term(self.group_mut().global_at(*g, passes, span)))
            }
            (cs, None) if cs.iter().all(is_con) => {
                if self.sees_one_of_two(exports, head) {
                    return self.err(
                        span,
                        self.one_of_two(&name.to_string(), &exports.module, head),
                    );
                }
                let cs = cs.to_vec();
                for site in self.con_sites(&cs) {
                    self.record(span, site, ResKind::Con);
                }
                let outside = cs.iter().any(|c| self.is_meant_from_outside(*c));
                let named = self.group_mut().constructor_written(cs, outside, span);
                Ok(Named::Term(named))
            }
            (cs, None) => self.finds_cold(span, |s| Finding::AmbiguousInAModule {
                written: Self::dotted_name(name),
                module: Box::new(s.module_had(exports)),
                declarations: cs.len(),
            }),
        }
    }
}
