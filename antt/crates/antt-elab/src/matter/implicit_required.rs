// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `ImplicitRequired`: an implicit argument must be written where it stands.

use super::clauses::BinderSort;
use super::reason::Reason;
use super::{NamedItem, ShownTerm, Worded, Wording};

shaped! {
/// What is found.
pub enum Finding in ImplicitRequired {
    /// An implicit argument that is left out is a dimension, a cofibration or a proof.
    ImplicitArgumentOfABinderSort = "implicit-argument-of-a-binder-sort" {
        binder: NamedItem,
        head: NamedItem,
        is: BinderSort,
    },
    /// An `open` line opens a name, or a projection of one, whose instance argument is left out.
    InstanceOfAnOpenedName = "instance-of-an-opened-name" { binder: NamedItem, head: NamedItem },
    /// An instance argument is left out directly inside an `axiom` statement or the parameters of a `mod _` block that leads one, where synthesized instance lookups are forbidden.
    InstanceSearchInAxiomStatement = "instance-search-in-axiom-statement" { binder: NamedItem, head: NamedItem },
    /// An instance argument is left out, and the look-up does not fill it.
    InstanceIsNotFilled = "instance-is-not-filled" {
        binder: NamedItem,
        head: Box<NamedItem>,
        /// its type
        wanted: ShownTerm,
        /// that type says `IsProp` or `IsSet`
        level: bool,
        /// antt reads the term for a host: the `use` leaves that come with such a term bring no instance
        for_a_host: bool,
        why: Box<NotFilled>,
        /// the types say what it is
        forced: bool,
        /// what they say, if the text can write that here
        forced_to: Option<Box<ShownTerm>>,
    },
}
}

shaped! {
/// Why a look-up fills nothing. `goal` is the type that is wanted, or a premise on the way to it.
pub enum NotFilled {
    /// no instance fits; `premise`: one would, but nothing fits this premise of it
    NoneFits { premise: Option<ShownTerm> },
    /// two fit, and they are not equal
    TwoFit { goal: ShownTerm, first: ShownTerm, second: ShownTerm },
    /// the goal does not show every argument of the instance
    ArgumentLeftOpen { goal: ShownTerm, instance: NamedItem },
    /// the instance fits the goal, an enclosing `elim` with no motive takes it apart, and no other fit equals it
    IsTakenApart { goal: ShownTerm, instance: NamedItem },
    /// the instance may fit a premise of `of` that can lead back to itself and need not get smaller, so its own premise is not looked up;
    /// `ring`: the instances on that way, if none of them gets smaller, or else those on one shortest way from `premise` back to `of`; `fits`: another one fits the argument's type
    PremiseNotFollowed { instance: NamedItem, premise: ShownTerm, of: NamedItem, ring: Vec<NamedItem>, fits: Option<ShownTerm> },
    /// the goal says what stands for a premise of the instance, and the look-up finds another or none
    GoalNamesAnother { instance: NamedItem, premise: ShownTerm },
    /// the goal or the instance binds a dimension, a cofibration or a proof of one
    BindsADimension { goal: ShownTerm },
    /// the goal is a function type, and the result type of the instance is one of its arguments or is computed from one, so it may fit the whole or only what that returns
    EndsInAnArgument { goal: ShownTerm, instance: NamedItem },
    /// what fits holds a private instance, and other modules read the text; `generated`: its name was generated, so no text can write it; `shows`: it is an `abbrev` whose body leads to this private item (for a constructor, its type); `a_type`: that item is a data type or a record
    IsPrivate { instance: NamedItem, generated: bool, shows: Option<NamedItem>, a_type: bool },
    /// what the types say of the argument does not hold of the one instance that fits; `shut`: why that instance does not compute here; empty if the types fix the argument, or if it waits on no definition
    DiffersFromTheTypes { found: ShownTerm, shut: Reason },
}
}

impl Worded for Finding {
    fn word(&self, to: &mut Wording) {
        match self {
            Finding::ImplicitArgumentOfABinderSort { binder, head, .. } => {
                to.words("the implicit argument `")
                    .braced(binder)
                    .words("` of `")
                    .name(head)
                    .words("` is a dimension, cofibration or proof, which is never inferred")
                    .advice()
                    .words("write it as `")
                    .braced_given(binder)
                    .words("`");
            }
            Finding::InstanceOfAnOpenedName { binder, head } => {
                to.words("`")
                    .braced(binder)
                    .words("` of `")
                    .name(head)
                    .words("` is left out on an `open` line: each use of an opened name would look it up again, and could find another instance")
                    .advice()
                    .words("write `")
                    .braced_given(binder)
                    .words("` right after `")
                    .name(head)
                    .words("`, with both in brackets if a projection follows");
            }
            Finding::InstanceSearchInAxiomStatement { binder, head } => {
                to.words("`")
                    .braced(binder)
                    .words("` of `")
                    .name(head)
                    .words("` is left out inside an `axiom` statement: synthesized instance lookups are forbidden in `axiom` statements")
                    .advice()
                    .words("write `")
                    .braced_given(binder)
                    .words("` explicitly");
            }
            Finding::InstanceIsNotFilled {
                binder,
                head,
                wanted,
                level,
                for_a_host,
                why,
                forced,
                forced_to,
            } => {
                to.words("`").braced(binder).words("` of `").name(head);
                to.words("`, of type `")
                    .term(wanted)
                    .words("`, is left out, and ");
                match &**why {
                    NotFilled::NoneFits { premise: None } => to.words("no instance in scope fits"),
                    NotFilled::NoneFits { premise: Some(it) } => {
                        to.words("no instance in scope fits: one of them needs `").term(it).words("`, and nothing fits that")
                    }
                    NotFilled::TwoFit { goal, first, second } => {
                        to.words("two instances fit `").term(goal).words("` and are not equal: `");
                        to.term(first).words("` and `").term(second).words("`")
                    }
                    NotFilled::ArgumentLeftOpen { goal, instance } => {
                        to.words("the instance `").name(instance).words("` may fit `").term(goal);
                        to.words("`, but that type does not show what each of its arguments is")
                    }
                    NotFilled::IsTakenApart { goal, instance } => {
                        to.words("the instance `").name(instance).words("` fits `").term(goal);
                        to.words("`, but in the cases of an `elim` on it with no motive a look-up takes neither it nor an instance that differs from it")
                    }
                    NotFilled::PremiseNotFollowed { instance, premise, of, ring, .. } => {
                        to.words("the instance `").name(instance).words("` needs `").term(premise);
                        to.words("`, which is not looked up, because `").name(instance).words("` would fill a premise of `").name(of);
                        to.words("` that can lead back to itself through the instances in scope, and need not get smaller on the way");
                        let [before, after] = if ring.is_empty() { [""; 2] } else { [" (through `", "`)"] };
                        to.words(before).list(ring, "`, `", |to, it| _ = to.name(it)).words(after)
                    }
                    NotFilled::GoalNamesAnother { instance, premise } => {
                        to.words("the instance `").name(instance).words("` needs `").term(premise);
                        to.words("`, for which that type names something that is not the instance in scope")
                    }
                    NotFilled::BindsADimension { goal } => {
                        to.words("`").term(goal).words("`, or an instance that may fit it, binds a dimension or a cofibration, which the look-up does not enter")
                    }
                    NotFilled::EndsInAnArgument { goal, instance } => {
                        to.words("the result type of the instance `").name(instance);
                        to.words("` is one of its arguments or is computed from one, so it may fit the whole function type `");
                        to.term(goal).words("` or only what that returns")
                    }
                    NotFilled::IsPrivate {
                        instance,
                        generated,
                        shows,
                        a_type: _,
                    } => {
                        to.words("what fits holds the instance `").name(instance);
                        match (shows, generated) {
                            (Some(shows), _) => (to.words("`, an `abbrev` whose body leads to `").name(shows))
                                .words("`, which is private"),
                            (_, true) => to.words("`, whose name was generated"),
                            _ => to.words("`, which is not marked `pub`"),
                        };
                        to.words(", while other modules read this text")
                    }
                    NotFilled::DiffersFromTheTypes { found, shut } => {
                        to.words("the instance that fits, `").term(found);
                        to.words(match shut.0.is_empty() {
                            true => "`, is not the one that the types here speak of",
                            false => "`, does not compute here to what the types speak of",
                        });
                        to.clause(shut)
                    }
                };
                to.advice();
                if let NotFilled::IsPrivate {
                    instance,
                    generated,
                    shows,
                    a_type,
                } = &**why
                {
                    let marked = shows.as_ref().unwrap_or(instance);
                    match *generated && shows.is_none() {
                        true => to.words("declare it `pub` under a name that is not generated"),
                        false => to.words("mark `").name(marked).words("` `pub`"),
                    };
                    if !a_type {
                        to.words(", or `abbrev` if it has a body and no `unfolding` line");
                    }
                    to.words("; or ");
                    if shows.is_some() && !generated {
                        to.words("mark `").name(instance);
                        to.words("` `pub` in place of `abbrev`, which shuts it; or ");
                    }
                    to.words("write `");
                    to.braced_blank(binder)
                        .words("` if the types say what it is");
                    return;
                }
                if *forced {
                    to.words("to take what the types here say, write `");
                    if let Some(term) = forced_to {
                        to.braced_given_as(binder, term).words("` or `");
                    }
                    to.braced_blank(binder).words("`");
                    return;
                }
                match &**why {
                    NotFilled::PremiseNotFollowed { fits: Some(it), .. } => to
                        .words("write one that fits, `")
                        .braced_given_as(binder, it),
                    _ => to.words("write it, `").braced_given(binder),
                };
                to.words(match level {
                    true => "` (`hlevel` may prove it), or `",
                    false => "`, or `",
                });
                to.braced_blank(binder)
                    .words("` if the types say what it is");
                if let NotFilled::ArgumentLeftOpen { instance, .. }
                | NotFilled::EndsInAnArgument { instance, .. }
                | NotFilled::PremiseNotFollowed { of: instance, .. } = &**why
                {
                    to.words("; or, if `").name(instance).words("` is marked `instance`, keep it out of look-ups: take the mark off it, or take its name off the `use` line");
                }
                if matches!(**why, NotFilled::NoneFits { .. }) && !for_a_host {
                    to.words("; or name an instance on a `use` line");
                }
            }
        }
    }
}
