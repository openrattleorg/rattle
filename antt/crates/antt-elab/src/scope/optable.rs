// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The operator-shaped names in scope, indexed for mixfix resolution (spec §2.4, R1/R2): which
//! of them a name part belongs to, which begin with a given part in each role, which a section
//! token abbreviates — maintained as names are bound and unbound, never rebuilt. Each layer of
//! the scope (locals, pending group members, block frames) reports its bindings here
//! through the one method that changes it, so that the index and the scope do not drift apart
//! (`Scoper::check_ops` checks that they agree, in every build); what a name *denotes* stays with the
//! layer and is looked up there when an operator is actually met (`OpsHere::winner`). The cost of
//! an event is proportional to the names it adds or removes, with a lookup of each where the next
//! sequence begins; the cost of a query to the few names sharing the queried part.
//!
//! Every query is asked *at a watermark*: locals in slots at or above it do not count. A
//! sequence is classified and resolved against the operators usable where it begins, while a
//! pattern's variables are already in scope for name lookup in its later items; the watermark is
//! the depth of the context at its start, and behind a Σ binder the depth beneath that. Nothing
//! but locals changes while a sequence is read, which [`OpIndex::generation`] lets the caller
//! assert.

use crate::hash::TextMap;

use crate::fixity::{self, OpId, PatElem};
use antt_text::atoms;

/// One operator-shaped spelling that is or was bound, with where it is bound now.
struct Entry {
    spelling: Box<str>,
    pattern: Vec<PatElem>,
    /// the spelling with its holes deleted: what every section of it shares
    skeleton: Box<str>,
    /// slots of the live locals so named, in binding order
    locals: Vec<u32>,
    /// members of the group being scoped so named
    pending: u32,
    /// block frames binding it, and those whose lines bring one operator under it (not an ambiguous set)
    frames: u32,
    /// how often it stands in [`super::Hiddens`]: it is read here, and refused
    hidden: u32,
    /// it stands in [`OpIndex::changed`]
    changed: bool,
    /// it was entered into the part maps, or taken out, since [`OpIndex::take_changed`] was last called
    relisted: bool,
}

impl Entry {
    fn bound(&self) -> bool {
        self.bound_at(u32::MAX)
    }

    fn bound_at(&self, watermark: u32) -> bool {
        self.frames > 0
            || self.pending > 0
            || self.hidden > 0
            || self.locals.first().is_some_and(|&s| s < watermark)
    }

    fn parts(&self) -> impl Iterator<Item = &str> {
        self.pattern.iter().filter_map(|e| match e {
            PatElem::Part(p) => Some(p.as_str()),
            PatElem::Hole => None,
        })
    }

    /// (does the pattern begin with a hole, its first name part)
    fn first(&self) -> (bool, &str) {
        let led = matches!(self.pattern.first(), Some(PatElem::Hole));
        let first = self
            .parts()
            .next()
            .expect("an operator name has a name part");
        (led, first)
    }
}

/// A layer of the scope an operator name can be bound in, innermost kind first.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Layer {
    /// a local, by slot
    Local(u32),
    /// a member of the group being scoped
    Pending,
    /// a name of a block frame, or what its lines bring
    Frame,
    /// a name that cannot be used here ([`super::Hiddens`]). Its parts stay parts, so that a text which it reads is refused, and not read by other operators
    Hidden,
}

#[derive(Default)]
pub(super) struct OpIndex {
    entries: Vec<Entry>,
    ids: TextMap<Box<str>, OpId>,
    /// name part → the bound names it is a part of, by spelling
    by_part: TextMap<Box<str>, Vec<OpId>>,
    /// first name part → the bound names whose pattern begins with it (prefix and closed use) …
    nud: TextMap<Box<str>, Vec<OpId>>,
    /// … or with a hole and then it (infix and postfix use), by spelling
    led: TextMap<Box<str>, Vec<OpId>>,
    /// skeleton → the bound names with it, by spelling
    by_skeleton: TextMap<Box<str>, Vec<OpId>>,
    generation: u64,
    /// the spellings bound or unbound since [`OpIndex::take_changed`] was last called, each once
    changed: Vec<OpId>,
}

impl OpIndex {
    /// Counts every change but the binding and unbinding of locals: two reads agree on all
    /// other layers iff they see one generation.
    pub(super) fn generation(&self) -> u64 {
        self.generation
    }

    /// How many operator-shaped spellings are or were bound.
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    /// A change to what a bound name denotes that binds nothing (a fixity declared).
    pub(super) fn touch(&mut self) {
        self.generation += 1;
    }

    /// `name` is bound in `layer` (no-op for a name that is not an operator's).
    pub(super) fn bind(&mut self, name: &str, layer: Layer) {
        if !fixity::is_operator_name(name) {
            return;
        }
        let id = self.intern(name);
        let e = &mut self.entries[id.0 as usize];
        let was_bound = e.bound();
        match layer {
            Layer::Local(slot) => {
                assert!(
                    e.locals.last().is_none_or(|&s| s < slot),
                    "locals enter in the order of their slots"
                );
                e.locals.push(slot);
            }
            Layer::Pending => e.pending += 1,
            Layer::Frame => e.frames += 1,
            Layer::Hidden => e.hidden += 1,
        }
        if !matches!(layer, Layer::Local(_)) {
            self.generation += 1;
        }
        self.note(id);
        if !was_bound {
            self.register(id);
        }
    }

    /// One binding of `name` in `layer` is gone (for a local: the one in that slot, which is
    /// the innermost so named — locals leave innermost first).
    pub(super) fn unbind(&mut self, name: &str, layer: Layer) {
        if !fixity::is_operator_name(name) {
            return;
        }
        let id = *self.ids.get(name).expect("unbinding a name that was bound");
        let e = &mut self.entries[id.0 as usize];
        match layer {
            Layer::Local(slot) => {
                let top = e.locals.pop();
                assert_eq!(top, Some(slot), "locals leave innermost first");
            }
            Layer::Pending => e.pending -= 1,
            Layer::Frame => e.frames -= 1,
            Layer::Hidden => e.hidden -= 1,
        }
        let bound = e.bound();
        if !matches!(layer, Layer::Local(_)) {
            self.generation += 1;
        }
        self.note(id);
        if !bound {
            self.unregister(id);
        }
    }

    /// A binding of the spelling has come or gone.
    fn note(&mut self, id: OpId) {
        if !std::mem::replace(&mut self.entries[id.0 as usize].changed, true) {
            self.changed.push(id);
        }
    }

    /// Set the index's count of blocks binding `name` to zero, and do not note the spelling as changed.
    #[cfg(test)]
    pub(super) fn forget_untold(&mut self, name: &str) {
        let id = *self.ids.get(name).expect("a name that was bound");
        self.entries[id.0 as usize].frames = 0;
    }

    /// Put `name` into the list under one of its keys, or take it out, and do not note the spelling as
    /// changed.
    #[cfg(test)]
    pub(super) fn relist(&mut self, name: &str, key: super::OpsKey, listed: bool) {
        use super::OpsKey::*;
        let id = *self.ids.get(name).expect("a name that was bound");
        let Self {
            entries,
            by_part,
            nud,
            led,
            by_skeleton,
            ..
        } = self;
        let e = &entries[id.0 as usize];
        let (is_led, first) = e.first();
        let (map, at) = match key {
            FirstPart => (by_part, first),
            LastPart => (by_part, e.parts().last().expect("a part")),
            Role => (if is_led { led } else { nud }, first),
            OtherRole => (if is_led { nud } else { led }, first),
            Skeleton => (by_skeleton, &*e.skeleton),
        };
        match listed {
            true => insert_sorted(list(map, at), id, entries),
            false => remove_sorted(map.get_mut(at), id, entries),
        }
    }

    /// Move the index's innermost local of `name` one slot outward, and do not note the spelling as
    /// changed.
    #[cfg(test)]
    pub(super) fn move_innermost_local(&mut self, name: &str) {
        let id = *self.ids.get(name).expect("a name that was bound");
        *self.entries[id.0 as usize]
            .locals
            .last_mut()
            .expect("a local") -= 1;
    }

    /// The spellings bound or unbound since the last call, each with whether the part maps were
    /// changed for it.
    pub(super) fn take_changed(&mut self) -> Vec<(OpId, bool)> {
        let changed = std::mem::take(&mut self.changed).into_iter();
        let with_maps = changed.map(|id| {
            let e = &mut self.entries[id.0 as usize];
            e.changed = false;
            (id, std::mem::take(&mut e.relisted))
        });
        with_maps.collect()
    }

    fn intern(&mut self, name: &str) -> OpId {
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let id = OpId(u32::try_from(self.entries.len()).expect("operator names fit u32"));
        self.entries.push(Entry {
            spelling: name.into(),
            pattern: fixity::pattern(name),
            skeleton: atoms::without_holes(name).into_boxed_str(),
            locals: Vec::new(),
            pending: 0,
            frames: 0,
            hidden: 0,
            changed: false,
            relisted: false,
        });
        self.ids.insert(name.into(), id);
        id
    }

    /// Enter a name that has just become bound into the part maps, at its place by spelling.
    fn register(&mut self, id: OpId) {
        self.entries[id.0 as usize].relisted = true;
        let Self {
            entries,
            by_part,
            nud,
            led,
            by_skeleton,
            ..
        } = self;
        let e = &entries[id.0 as usize];
        for part in e.parts() {
            insert_sorted(list(by_part, part), id, entries);
        }
        let (is_led, first) = e.first();
        insert_sorted(list(if is_led { led } else { nud }, first), id, entries);
        insert_sorted(list(by_skeleton, &e.skeleton), id, entries);
    }

    /// Take a name no longer bound anywhere out of the part maps.
    fn unregister(&mut self, id: OpId) {
        self.entries[id.0 as usize].relisted = true;
        let Self {
            entries,
            by_part,
            nud,
            led,
            by_skeleton,
            ..
        } = self;
        let e = &entries[id.0 as usize];
        for part in e.parts() {
            remove_sorted(by_part.get_mut(part), id, entries);
        }
        let (is_led, first) = e.first();
        remove_sorted((if is_led { led } else { nud }).get_mut(first), id, entries);
        remove_sorted(by_skeleton.get_mut(&*e.skeleton), id, entries);
    }

    // ---- queries, at a watermark

    pub(super) fn name(&self, id: OpId) -> &str {
        &self.entries[id.0 as usize].spelling
    }

    pub(super) fn pattern(&self, id: OpId) -> &[PatElem] {
        &self.entries[id.0 as usize].pattern
    }

    /// Has a spelling like `name` ever been bound?
    pub(super) fn has_met(&self, name: &str) -> bool {
        self.ids.contains_key(name)
    }

    /// Is the spelling bound at the watermark?
    pub(super) fn is_bound_at(&self, id: OpId, watermark: u32) -> bool {
        self.entries[id.0 as usize].bound_at(watermark)
    }

    /// The slot of the innermost live local of that spelling.
    pub(super) fn innermost_local(&self, id: OpId) -> Option<u32> {
        self.entries[id.0 as usize].locals.last().copied()
    }

    /// Roughly the steps that [`OpIndex::is_listed_as_bound`] takes, at a step per eight bytes of
    /// spelling compared and leaving out the logarithm of a list's length: one binary search per name
    /// part and three more, each of which may compare whole spellings.
    pub(super) fn listing_steps(&self, id: OpId) -> usize {
        let e = &self.entries[id.0 as usize];
        (3 + e.parts().count()) * (1 + e.spelling.len() / 8)
    }

    /// Do the part maps hold the spelling under each of its keys if it is bound anywhere, and under
    /// none if it is not?
    pub(super) fn is_listed_as_bound(&self, id: OpId) -> bool {
        let e = &self.entries[id.0 as usize];
        let holds = |map: &TextMap<Box<str>, Vec<OpId>>, key: &str| {
            let by_spelling = |o: &OpId| match *o == id {
                true => std::cmp::Ordering::Equal,
                false => self.entries[o.0 as usize].spelling.cmp(&e.spelling),
            };
            (map.get(key)).is_some_and(|ids| ids.binary_search_by(by_spelling).is_ok())
        };
        let (is_led, first) = e.first();
        let (here, there) = if is_led {
            (&self.led, &self.nud)
        } else {
            (&self.nud, &self.led)
        };
        e.parts().all(|p| holds(&self.by_part, p) == e.bound())
            && holds(here, first) == e.bound()
            && !holds(there, first)
            && holds(&self.by_skeleton, &e.skeleton) == e.bound()
    }

    fn bound_in<'s>(
        &'s self,
        list: Option<&'s Vec<OpId>>,
        watermark: u32,
    ) -> impl Iterator<Item = OpId> + 's {
        list.into_iter()
            .flatten()
            .copied()
            .filter(move |id| self.entries[id.0 as usize].bound_at(watermark))
    }

    /// Is `text` a name part of an operator usable here (R1)?
    pub(super) fn is_part(&self, text: &str, watermark: u32) -> bool {
        self.bound_in(self.by_part.get(text), watermark)
            .next()
            .is_some()
    }

    /// The operators usable here with `part` among their name parts, by spelling.
    pub(super) fn with_part(&self, part: &str, watermark: u32) -> impl Iterator<Item = OpId> + '_ {
        self.bound_in(self.by_part.get(part), watermark)
    }

    /// The operators usable here whose pattern begins with `part` — after a leading hole when
    /// `led` — by spelling.
    pub(super) fn starting_with(
        &self,
        led: bool,
        part: &str,
        watermark: u32,
    ) -> impl Iterator<Item = OpId> + '_ {
        let map = if led { &self.led } else { &self.nud };
        self.bound_in(map.get(part), watermark)
    }

    /// The operators usable here that `text` is a section of, with the kept-hole masks, by
    /// spelling.
    pub(super) fn sections_of(&self, text: &str, watermark: u32) -> Vec<(OpId, Vec<bool>)> {
        if !atoms::has_a_hole(text) {
            return Vec::new();
        }
        let skeleton = atoms::without_holes(text);
        self.bound_in(self.by_skeleton.get(skeleton.as_str()), watermark)
            .filter_map(|id| fixity::section_of(text, self.name(id)).map(|kept| (id, kept)))
            .collect()
    }
}

/// The list under `key`, made if absent (the key is copied only then).
fn list<'m>(map: &'m mut TextMap<Box<str>, Vec<OpId>>, key: &str) -> &'m mut Vec<OpId> {
    if !map.contains_key(key) {
        map.insert(key.into(), Vec::new());
    }
    map.get_mut(key).expect("just ensured")
}

/// Keep `ids` sorted by spelling; a name already there (a part occurring twice in it) stays once.
fn insert_sorted(ids: &mut Vec<OpId>, id: OpId, entries: &[Entry]) {
    let spelling = &entries[id.0 as usize].spelling;
    if let Err(at) = ids.binary_search_by(|other| entries[other.0 as usize].spelling.cmp(spelling))
    {
        ids.insert(at, id);
    }
}

fn remove_sorted(ids: Option<&mut Vec<OpId>>, id: OpId, entries: &[Entry]) {
    let ids = ids.expect("a registered name is in each of its lists");
    let spelling = &entries[id.0 as usize].spelling;
    if let Ok(at) = ids.binary_search_by(|other| entries[other.0 as usize].spelling.cmp(spelling)) {
        ids.remove(at);
    }
}
