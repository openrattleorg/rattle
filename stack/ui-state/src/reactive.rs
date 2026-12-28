//! Cached computations and effects on top of `Signals`.
//!
//! A write settles all affected memos before it returns. Effects wait for
//! the renderer's `after_apply` call. Neither phase calls a renderer.

use crate::signals::{Dropped, Reader, Signal, Signals};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::{Rc, Weak};

/// The handle returned by [`Reactive::effect`]. Scoped to the creating graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectId {
    store: u64,
    reader: Reader,
}

// A component can leave without borrowing the graph. Record its effect
// for removal before the next flush, including any pending run.
pub(super) struct Watch {
    id: EffectId,
    removed: Weak<RefCell<Vec<EffectId>>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(removed) = self.removed.upgrade() {
            removed.borrow_mut().push(self.id);
        }
    }
}

impl Watch {
    pub(super) fn current<T>(&self, ui: &Reactive<T>) -> bool {
        self.id.store == ui.values.store() && !ui.pending.contains(&self.id.reader)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The target belongs to another store or is no longer live.
    UnknownSignal(Signal),
    /// A write targeted a memo output.
    ReadOnly(Signal),
    /// An effect tried to write one of its direct or indirect inputs.
    Cycle,
    /// The effects did not settle within [`MAX_EFFECT_RUNS`] callbacks.
    Runaway,
}

impl From<Dropped> for Error {
    fn from(Dropped(signal): Dropped) -> Self {
        Self::UnknownSignal(signal)
    }
}

pub const MAX_EFFECT_RUNS: usize = 10_000;

/// The reads of one run. A memo can only depend on earlier memos, even
/// when a later run takes a different branch.
pub struct Inputs<'a, T> {
    values: &'a Signals<T>,
    producers: &'a BTreeMap<Signal, Reader>,
    before: Option<Reader>,
    reads: BTreeSet<Signal>,
}

impl<'a, T> Inputs<'a, T> {
    fn new(
        values: &'a Signals<T>,
        producers: &'a BTreeMap<Signal, Reader>,
        before: Option<Reader>,
    ) -> Self {
        Self {
            values,
            producers,
            before,
            reads: BTreeSet::new(),
        }
    }

    /// Read and subscribe. A missing signal or a forward memo reference
    /// returns None and does not create a subscription.
    pub fn read(&mut self, signal: Signal) -> Option<&'a T> {
        let producer = self.producers.get(&signal);
        if matches!((self.before, producer), (Some(limit), Some(&id)) if id >= limit) {
            return None;
        }
        let value = self.values.peek(signal)?;
        self.reads.insert(signal);
        Some(value)
    }
}

/// Effects read one consistent snapshot. Writes are checked together
/// when the callback returns, so even writing *before* reading is checked.
pub struct EffectContext<'a, T> {
    inputs: Inputs<'a, T>,
    writes: BTreeMap<Signal, T>,
}

impl<'a, T> EffectContext<'a, T> {
    pub fn read(&mut self, signal: Signal) -> Option<&'a T> {
        self.inputs.read(signal)
    }

    /// Queue a write. The last value for each signal wins.
    pub fn set(&mut self, signal: Signal, value: T) {
        self.writes.insert(signal, value);
    }
}

/// Called once, before the next run or when the effect leaves the graph.
pub type Cleanup = Box<dyn FnOnce()>;
type Compute<T> = Box<dyn FnMut(&mut Inputs<T>) -> T>;
type Run<T> = Box<dyn FnMut(&mut EffectContext<T>) -> Option<Cleanup>>;

struct Memo<T> {
    output: Signal,
    compute: Compute<T>,
    reads: BTreeSet<Signal>,
}

struct Effect<T> {
    run: Run<T>,
    cleanup: Option<Cleanup>,
    reads: BTreeSet<Signal>,
}

impl<T> Effect<T> {
    fn clean(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
    }
}

impl<T> Drop for Effect<T> {
    fn drop(&mut self) {
        self.clean();
    }
}

/// One component's signals, memos and effects, all of one value type.
/// A handle from another graph cannot read or change a local value.
/// Dropping the graph removes all its effects.
pub struct Reactive<T> {
    values: Signals<T>,
    next_reader: Reader,
    producers: BTreeMap<Signal, Reader>,
    memos: BTreeMap<Reader, Memo<T>>,
    effects: BTreeMap<Reader, Effect<T>>,
    pending: BTreeSet<Reader>,
    removed: Option<Rc<RefCell<Vec<EffectId>>>>,
}

impl<T> Default for Reactive<T> {
    fn default() -> Self {
        Self {
            values: Signals::new(),
            next_reader: 0,
            producers: BTreeMap::new(),
            memos: BTreeMap::new(),
            effects: BTreeMap::new(),
            pending: BTreeSet::new(),
            removed: None,
        }
    }
}

impl<T: PartialEq> Reactive<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn signal(&mut self, value: T) -> Signal {
        self.values.create(value)
    }

    /// Read the current value outside a tracked computation.
    pub fn peek(&self, signal: Signal) -> Option<&T> {
        self.values.peek(signal)
    }

    /// Compute now and again only when a tracked input changes. The result
    /// is a read-only signal. Use a pure function of the values you read.
    pub fn memo(&mut self, mut compute: impl FnMut(&mut Inputs<T>) -> T + 'static) -> Signal {
        let id = self.next_reader;
        self.next_reader += 1;
        let mut cx = Inputs::new(&self.values, &self.producers, Some(id));
        let value = compute(&mut cx);
        let reads = cx.reads;
        for &input in &reads {
            self.values.read(input, id);
        }
        let output = self.values.create(value);
        self.producers.insert(output, id);
        self.memos.insert(
            id,
            Memo {
                output,
                compute: Box::new(compute),
                reads,
            },
        );
        output
    }

    /// Schedule a first run after the next view is applied. Repeated
    /// writes before that point wake an effect only once.
    pub fn effect(
        &mut self,
        run: impl FnMut(&mut EffectContext<T>) -> Option<Cleanup> + 'static,
    ) -> EffectId {
        let id = self.next_reader;
        self.next_reader += 1;
        self.effects.insert(
            id,
            Effect {
                run: Box::new(run),
                cleanup: None,
                reads: BTreeSet::new(),
            },
        );
        self.pending.insert(id);
        EffectId {
            store: self.values.store(),
            reader: id,
        }
    }

    pub(super) fn watch(
        &mut self,
        mut run: impl FnMut(&mut Inputs<T>) -> Option<Cleanup> + 'static,
    ) -> Watch {
        self.detach_removed();
        Watch {
            id: self.effect(move |cx| run(&mut cx.inputs)),
            removed: Rc::downgrade(self.removed.get_or_insert_with(Rc::default)),
        }
    }

    fn detach_removed(&mut self) {
        let Some(removed) = &self.removed else { return };
        for id in removed.take() {
            self.remove_effect(id);
        }
    }

    /// Cancel even a pending run. The last cleanup runs before this returns.
    pub fn remove_effect(&mut self, handle: EffectId) -> bool {
        if handle.store != self.values.store() {
            return false;
        }
        let id = handle.reader;
        let Some(effect) = self.effects.remove(&id) else {
            return false;
        };
        self.pending.remove(&id);
        for &input in &effect.reads {
            self.values.detach(input, id);
        }
        true
    }

    fn writable(&self, signal: Signal) -> Result<(), Error> {
        if self.producers.contains_key(&signal) {
            return Err(Error::ReadOnly(signal));
        }
        self.values
            .peek(signal)
            .ok_or(Error::UnknownSignal(signal))?;
        Ok(())
    }

    /// Replace a source value, bringing the derived values up to date.
    pub fn set(&mut self, signal: Signal, value: T) -> Result<(), Error> {
        self.writable(signal)?;
        if self.peek(signal) == Some(&value) {
            return Ok(());
        }
        self.values.set(signal, value)?;
        self.settle()
    }

    // A memo only reads earlier memos. Taking the least id first therefore
    // settles all paths into a join before running it, even in a diamond.
    fn settle(&mut self) -> Result<(), Error> {
        let mut dirty = BTreeSet::new();
        loop {
            for id in self.values.take_woken() {
                if self.memos.contains_key(&id) {
                    dirty.insert(id);
                } else {
                    self.pending.insert(id);
                }
            }
            let Some(id) = dirty.pop_first() else { break };
            let memo = self.memos.get_mut(&id).expect("queued memo");
            let mut cx = Inputs::new(&self.values, &self.producers, Some(id));
            let next = (memo.compute)(&mut cx);
            let new_reads = cx.reads;
            subscribe(&mut self.values, id, &mut memo.reads, new_reads);
            if self.values.peek(memo.output) != Some(&next) {
                // Updating a memo is bookkeeping for the original write.
                #[cfg(debug_assertions)]
                let _paused = crate::render_writes::pause();
                self.values.set(memo.output, next)?;
            }
        }
        Ok(())
    }

    // Walk backwards through the live dependencies. A repeated visit can
    // just be a diamond. Only reaching a write target closes a cycle.
    fn check_writes(
        &self,
        id: Reader,
        writes: &BTreeMap<Signal, T>,
        causes: &BTreeMap<Signal, BTreeSet<Reader>>,
    ) -> Result<(), Error> {
        let mut todo: Vec<_> = self.effects[&id].reads.iter().copied().collect();
        for &target in writes.keys() {
            self.writable(target)?;
        }
        let mut seen = BTreeSet::new();
        while let Some(input) = todo.pop() {
            if !seen.insert(input) {
                continue;
            }
            if writes.contains_key(&input) {
                return Err(Error::Cycle);
            }
            if let Some(producer) = self.producers.get(&input) {
                todo.extend(&self.memos[producer].reads);
            } else if let Some(previous) = causes.get(&input) {
                for writer in previous {
                    todo.extend(&self.effects[writer].reads);
                }
            }
        }
        Ok(())
    }

    /// Call after mounting or applying the view. Follow-up writes can wake
    /// more effects in the same call. On error the failing callback's writes
    /// are refused together. Previous runs stand and other work stays queued.
    /// Feedback through other effects is checked within this call.
    pub fn after_apply(&mut self) -> Result<(), Error> {
        // A source written by an effect depends on what that effect read
        // during this flush. Ordinary writes between views start a new chain.
        let mut causes = BTreeMap::<Signal, BTreeSet<Reader>>::new();
        let mut targets = BTreeMap::<Reader, Vec<Signal>>::new();
        let mut runs = 0;
        loop {
            self.detach_removed();
            // An earlier callback may have removed a component whose
            // resource was next in line. It must not use a turn.
            let Some(&id) = self.pending.first() else {
                break;
            };
            if runs == MAX_EFFECT_RUNS {
                return Err(Error::Runaway);
            }
            runs += 1;
            self.pending.remove(&id);
            let effect = self.effects.get_mut(&id).expect("queued effect");
            effect.clean();
            let mut cx = EffectContext {
                inputs: Inputs::new(&self.values, &self.producers, None),
                writes: BTreeMap::new(),
            };
            effect.cleanup = (effect.run)(&mut cx);
            let writes = cx.writes;
            let new_reads = cx.inputs.reads;
            subscribe(&mut self.values, id, &mut effect.reads, new_reads);
            // On a rerun forget only this writer's old targets, including
            // when its new branch writes nothing.
            if let Some(old) = targets.remove(&id) {
                for signal in old {
                    if let Some(writers) = causes.get_mut(&signal) {
                        writers.remove(&id);
                    }
                }
            }
            if writes.is_empty() {
                continue;
            }
            self.check_writes(id, &writes, &causes)?;
            // Every write is an edge, even when the value is unchanged
            // or a second effect also writes this signal. Only changes wake readers.
            targets.insert(id, writes.keys().copied().collect());
            for (signal, value) in writes {
                causes.entry(signal).or_default().insert(id);
                if self.peek(signal) != Some(&value) {
                    self.values.set(signal, value)?;
                }
            }
            // One callback is one change. Settle after *all* its writes.
            self.settle()?;
        }
        Ok(())
    }
}

// set() consumes subscriptions on a written signal. Replace the whole
// read set, including inputs whose values didn't change but are no longer read.
fn subscribe<T>(
    values: &mut Signals<T>,
    id: Reader,
    old: &mut BTreeSet<Signal>,
    new: BTreeSet<Signal>,
) {
    for &signal in old.difference(&new) {
        values.detach(signal, id);
    }
    for &signal in &new {
        values.read(signal, id);
    }
    *old = new;
}
