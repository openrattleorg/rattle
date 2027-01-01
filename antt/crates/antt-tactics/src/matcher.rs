// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The matcher (s4 §4.13, "The matcher"): it reads a pattern and a value side by side, and proposes what stands for a lemma's arguments
//! and levels. A yes is a proposal, which the caller confirms by typing and conversion; after a no the caller passes on. It solves no
//! blank, and computes with no note before that has been held to its variable's type. It may be broken off at any step.
//! Beside it stand the helpers on values, types and levels that all tactics call.
//!
//! Words. The *pattern* holds variables ([`Vars`]); the *place* is the value that it is held against. A *note* records which value stands for a
//! variable or a level. A *bundle* is a record of operations, such as an instance of a class. The *first reading* does not go under binders,
//! and the *second* does. A *late* fit is one that a tactic accepts only when plainer ones have failed.
//! A *frame* is an argument, projection, elimination or path application on a head. The *stages* of a value are the calls through which
//! it unfolds, and its [`Way`] lists them. Two parts fit *unread* if they are let through with no look inside. A *report* is a flag that
//! a match raises for its caller.

mod bundles;
mod cube;
mod entries;
mod eta;
mod fit;
mod framed;
mod heads;
mod kept;
mod levels;
mod marks;
mod stages;
mod types;
mod under;
mod values;
mod way;

pub use {heads::lasts_may_fit, levels::in_joins};

use antt_values::{BlankId, ConId, DefId, Level, Name, Set, Tm, Val};
use std::cell::{Cell, OnceCell};

/// Names a variable of a pattern.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    /// an open blank of a list's entry
    Blank(BlankId),
    /// a variable made by `Tc::rigid`, by its level
    Rigid(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct Var {
    pub key: Key,
    /// A blank under binders comes applied to its context. So many leading arguments belong to the variable itself, and are passed over.
    pub own: u32,
    /// the type of the variable when it has those arguments; it may name the variables before it
    pub ty: Val,
}

/// The unknowns of a pattern, and three settings.
#[derive(Clone, Copy)]
pub struct Vars<'x> {
    /// in the order of the lemma's telescope
    pub terms: &'x [Var],
    /// the level parameters that are to be found
    pub levels: &'x [u32],
    /// Compares two texts of one lemma (a part with itself, or one side with the other) as they are written: calls stay folded, binders are
    /// entered at once, bundles and η at records play no part, and a variable that has a note fits again only if both are the same variable.
    pub sides: bool,
    /// A constructor pattern meets a literal by the literal's outermost constructor. If unset, it fits unread and raises [`Binds::numeral`].
    pub peels: bool,
    /// Set by `search` when it fits a rule to a goal. It admits [`State::guesses`] and raises [`State::met_a_call`].
    pub may_guess: bool,
}

impl<'x> Vars<'x> {
    /// With `sides` and `may_guess` unset.
    pub fn new(terms: &'x [Var], levels: &'x [u32], peels: bool) -> Self {
        Vars {
            terms,
            levels,
            sides: false,
            peels,
            may_guess: false,
        }
    }

    /// The variable with this key.
    fn of(&self, key: Key) -> Option<Var> {
        self.terms.iter().find(|it| it.key == key).copied()
    }
}

/// The notes of a match, the settings that a caller gives it, and what it reports. Callers carry one from match to match, over the same
/// variables and with no blank solved in between; they clone it, and push notes of their own.
#[derive(Clone, Default)]
pub struct Binds {
    /// one note for each variable that was found, the first found first
    pub terms: Vec<(Key, Val)>,
    /// likewise for level parameters
    pub levels: Vec<(u32, Level)>,
    /// each join in the pattern that names a parameter which is sought, with the level that it met; a no takes none back, but those
    /// met in a search for bundles are dropped
    pub joins: Vec<(Level, Level)>,
    /// Reported: two λs, two function types or two record types were let through without a look inside.
    pub unread: bool,
    /// Reported: a literal was let through against a constructor pattern (`peels` unset).
    pub numeral: bool,
    /// Given, for a second reading: the caller has already put the earlier notes into the pattern, but not into the types in [`Vars::terms`].
    pub noted_in: bool,
    /// Given: pattern and place are types that are read only for the notes which they yield, so a variable under an application, an
    /// eliminator or a dimension fits anything, notes nothing and raises no report.
    pub in_a_type: bool,
    /// Kept here by `rw`; the matcher neither reads nor sets this and the next three.
    pub waiting: Vec<Key>,
    pub doubtful: bool,
    pub misread: bool,
    pub idle: bool,
    /// Given by `hlevel`: calls are never paired by name, only what they compute to counts, and a variable under an application,
    /// an eliminator or a dimension takes the front of any stuck value whose last frames fit.
    pub by_normal_forms: bool,
    /// Given: a call of a `where` function in the pattern is not paired by name but unfolded. Reported: such a call was met.
    pub opens_wheres: (bool, bool),
    /// Given: a variable under an eliminator may take the front of a stuck value. Callers also read it as "this fit is late".
    pub late: bool,
    /// Reported: the fit rests on reading a stuck value as the record of its fields.
    pub shown_by_eta: bool,
    /// Given: no such reading.
    pub without_eta: bool,
    /// Reported, for use after a no: an eliminated variable was met at a place where a late fit has a chance.
    pub may_fit_late: bool,
    /// Given: a variable that is applied may be settled by another occurrence and then put in. Reported: an applied variable was met in a first reading.
    pub applied: (bool, bool),
    /// Given: once `Tc::steps` is past this, the answer is no, and [`State::cut_short`] is raised.
    pub give_up_at: Option<u64>,
    /// where it has failed at a variable that may be settled elsewhere
    missed: bundles::Misses,
    /// it has failed at an eliminated variable, whatever its chance
    eliminated: bool,
    /// the patterns that have fitted once their bundles were put in, with what they came to
    put_in: Vec<(Val, Val)>,
}

impl Binds {
    /// The note for the variable.
    pub fn of(&self, key: Key) -> Option<Val> {
        Some(self.terms.iter().find(|it| it.0 == key)?.1)
    }
}

/// Means that are on a clock: each is available for 1,000,000 steps from its first use in an attempt ([`crate::Tc::is_still_paid`]).
#[derive(Clone, Copy)]
pub enum Costly {
    /// a second try for the sake of a look-up, and the types in sight that may tell a bundle
    AtInstances,
    /// records against stuck values
    ByEta,
    /// settling bundles in the types of second-reading notes
    UnderBinders,
}

/// What lasts for one call of a tactic.
#[derive(Default)]
pub struct State {
    /// Asked when two eliminators' cases look alike but were written by two definitions; such a late fit waits for this.
    pub last_try: HeldBack,
    /// `search`'s own; the matcher does not touch it.
    pub instances: HeldBack,
    /// Asked in a second reading under `may_guess`, where a variable that is applied to more than distinct bound variables faces a neutral
    /// place. If it is on, two λs also bind at domains that fit as pattern and place.
    pub guesses: HeldBack,
    /// Raised under `may_guess` when a λ of the pattern is held against a call of a definition.
    pub met_a_call: bool,
    /// Asked when a missed projection lies inside a record value, and when a look-up finds what is no record value.
    pub other_roads: HeldBack,
    /// Some bound has left work undone, so a failure is not final. Many files raise it.
    pub cut_short: Cell<bool>,
    /// kept by `Tc::look_up`
    pub refused: Set<Tm>,
    /// kept by `Tc::to_spare_work`
    pub spared_less: Cell<bool>,
    /// kept by `simp` and the walk
    pub lacked: u32,
    heads: heads::Kept,
    marks: marks::Kept,
    types: types::Kept,
    values: values::Kept,
    ways: way::Kept,
}

/// A means that is off at first. A match that could have used it says so, and the tactic may come back with it on.
#[derive(Default)]
pub struct HeldBack {
    pub on: bool,
    pub wanted: Cell<bool>,
}

impl HeldBack {
    /// Not yet wanted.
    pub fn new(on: bool) -> Self {
        let wanted = Cell::new(false);
        HeldBack { on, wanted }
    }

    /// Marks it as wanted, and tells whether it is on.
    pub fn asked(&self) -> bool {
        self.wanted.set(true);
        self.on
    }
}

/// The fuller matches: with η at records, and with what these fields allow.
#[derive(Clone, Copy, Default)]
pub struct LooksUp<'r> {
    /// the variables in `⦃ ⦄`: one that the place does not show may be found by `Tc::look_up`
    pub in_brackets: &'r [Key],
    /// Asked, outside types, when a call fits by its arguments and these note a constructor with fields. If it is on and the place
    /// computes within 100,000 steps, that fit is set aside for a late match from the pattern's next stage. `None`: not asked.
    pub fired: Option<&'r HeldBack>,
    /// Gates the late try of `instance` and `candidate`. `None`: nothing gates it.
    pub late: Option<&'r HeldBack>,
    /// `Some` in a round of `simp`; `Some(true)`: this place gets no look-up yet.
    pub round: Option<bool>,
}

/// The result of a second reading: new notes for terms, new notes for levels, and whether some pair of binders did not fit inside.
pub type Noted = (Vec<(Key, Val)>, Vec<(u32, Level)>, bool);

/// One elimination in a spine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Frame {
    /// the argument
    App(Val),
    Proj(Name),
    /// the value that is this elimination, with all that it stands on
    Elim(Val),
    /// likewise
    ExtApp(Val),
}

/// A neutral value or a folded call, taken apart.
#[derive(Clone, Debug)]
pub struct Spine {
    pub whole: Val,
    /// A variable, a blank, a stuck form of the cube, or the node of a definition's call. That node still holds its arguments.
    pub head: Val,
    /// innermost first, one for each argument, those of a definition's call included
    pub frames: Vec<Frame>,
}

/// A summary by which callers index lemmas and pass over those that cannot fit.
#[derive(Clone, Debug)]
pub struct Heads {
    /// each definition of which the value is a call at some stage of unfolding, once, the first stage first; a sealed constant or axiom on which it ends is the last
    pub defs: Vec<DefId>,
    /// what the head form is
    pub last: Last,
    /// of the outermost eliminator among the head form's frames: [`crate::Tc::eliminator`], and the number of frames outside it
    pub under: Option<((u32, u32), u32)>,
    /// that frame
    pub last_eliminator: Option<Val>,
    /// for each of `defs`, the number of frames at its first call, arguments included; and the number of applications in which the head form ends
    pub arguments: (Vec<u32>, usize),
}

/// The kind of a head form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Last {
    /// of a pattern, a bare variable; of a place, a value that is stuck on a blank
    Any,
    /// a pattern's variable whose first frame is a projection
    UnderAProjection,
    /// … an eliminator
    Eliminated,
    /// … an application, to a term or a dimension
    NoPattern,
    /// stuck on this variable, which is none of the pattern's
    Var(u32),
    /// of a pattern, stuck on a blank that is none of its variables
    Blank(BlankId),
    /// stuck on a constant; true if it is sealed
    Rigid(DefId, bool),
    /// stuck on a form of the cube
    Unstable,
    Con(ConId),
    Lit,
    Rec,
    /// anything else, by [`crate::Tc::shape`]
    Shape(u8),
}

/// Tells the walk in which projections of a stuck value an occurrence may hide.
#[derive(Clone, Debug)]
pub enum Ends {
    Anything,
    /// Only in the value projected by a nonempty tail of these fields. `frames`: if known, the number of frames that the projected value has in all.
    Fields {
        fields: Vec<Name>,
        frames: Option<u32>,
    },
}

/// The unfoldings of a value, call by call. `calls.rs` builds and splices these itself. A way holds while no blank in its value is solved.
#[derive(Clone)]
pub struct Way {
    /// a call's node, and the index in `over` of the innermost frame that waits for it, or 0
    pub calls: Vec<(Val, usize)>,
    /// a waiting frame, the index of the frame outside it (0: none), and the number of frames from it outward, each argument counted; entry 0 is `(Val::NONE, 0, 0)`
    pub over: Vec<(Val, usize, usize)>,
    /// entries below this index may be named by `calls`, and are never removed
    pub kept: usize,
    /// the head form; `None` while the last call has not been unfolded
    pub end: Option<Val>,
    /// of a whole way: definition, number of frames and number of each call, in this order; the matcher fills it, and others leave it empty
    pub by_name: OnceCell<Vec<(u32, usize, usize)>>,
}
