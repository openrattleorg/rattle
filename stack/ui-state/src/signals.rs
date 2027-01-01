//! Signals: values that remember who read them, so a write wakes exactly
//! those readers.
//!
//! Owns: `Signals<T>`, the `Signal` handle, subscriptions and the woken list.
//! Never absorbs: rendering or message scheduling, which are `runtime.rt`.
//! The properties it keeps, tested in `tests.rs` and to become contracts:
//! a write wakes every reader of that signal once, in the order they first
//! read it, and no one else; a handle to a dropped signal reads nothing,
//! never the value that later took its slot.

use std::sync::atomic::{AtomicU64, Ordering};

// Allocate an identity once per store. No signal data or scheduling state
// is shared, so this counter needs uniqueness but no ordering between stores.
static NEXT_STORE: AtomicU64 = AtomicU64::new(0);

/// The store distinguishes components. The generation distinguishes a
/// dropped signal from the one that reuses its slot in the same store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Signal {
    store: u64,
    slot: usize,
    generation: u32,
}

/// Whoever reads signals: a component, an effect. The caller picks the ids.
pub type Reader = usize;

/// The handle names a dropped signal or belongs to another store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dropped(pub Signal);

struct Slot<T> {
    value: Option<T>,
    generation: u32,
    readers: Vec<Reader>,
}

/// Every signal of one value type, with their readers.
///
/// This is `Send` when `T: Send` and `Sync` when `T: Sync`. Share a store
/// between threads with `Arc<Mutex<Signals<T>>>`: the mutex provides the
/// exclusive access required by writes while preserving borrowed reads.
pub struct Signals<T> {
    store: u64,
    slots: Vec<Slot<T>>,
    free: Vec<usize>,
    woken: Vec<Reader>,
}

impl<T> Default for Signals<T> {
    fn default() -> Self {
        Signals::new()
    }
}

impl<T> Signals<T> {
    pub fn new() -> Signals<T> {
        let store = NEXT_STORE
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("exhausted signal store identities");
        Signals { store, slots: Vec::new(), free: Vec::new(), woken: Vec::new() }
    }

    pub(super) fn store(&self) -> u64 {
        self.store
    }

    /// Every live signal and how many readers it would wake, oldest slot
    /// first, for a developer to inspect.
    pub fn census(&self) -> Vec<(Signal, usize)> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, it)| it.value.is_some())
            .map(|(slot, it)| (Signal { store: self.store, slot, generation: it.generation }, it.readers.len()))
            .collect()
    }

    /// A new signal holding `value`.
    pub fn create(&mut self, value: T) -> Signal {
        match self.free.pop() {
            Some(slot) => {
                let it = &mut self.slots[slot];
                it.value = Some(value);
                Signal { store: self.store, slot, generation: it.generation }
            }
            None => {
                self.slots.push(Slot { value: Some(value), generation: 0, readers: Vec::new() });
                Signal { store: self.store, slot: self.slots.len() - 1, generation: 0 }
            }
        }
    }

    fn live(&self, signal: Signal) -> Option<&Slot<T>> {
        if signal.store != self.store {
            return None;
        }
        let it = self.slots.get(signal.slot)?;
        (it.generation == signal.generation && it.value.is_some()).then_some(it)
    }

    fn live_mut(&mut self, signal: Signal) -> Result<&mut Slot<T>, Dropped> {
        if signal.store != self.store {
            return Err(Dropped(signal));
        }
        match self.slots.get_mut(signal.slot) {
            Some(it) if it.generation == signal.generation && it.value.is_some() => Ok(it),
            _ => Err(Dropped(signal)),
        }
    }

    /// Drops a signal and gives back its value. Its readers are not woken:
    /// whoever drops a signal has stopped showing it.
    pub fn drop_signal(&mut self, signal: Signal) -> Result<T, Dropped> {
        let it = self.live_mut(signal)?;
        let value = it.value.take().ok_or(Dropped(signal))?;
        it.readers.clear();
        // Retire exhausted slots so an old handle can never become live again.
        if let Some(next) = it.generation.checked_add(1) {
            it.generation = next;
            self.free.push(signal.slot);
        }
        Ok(value)
    }

    /// The value, without subscribing.
    pub fn peek(&self, signal: Signal) -> Option<&T> {
        self.live(signal)?.value.as_ref()
    }

    /// The value, and `reader` is woken by the next write to it.
    pub fn read(&mut self, signal: Signal, reader: Reader) -> Option<&T> {
        let it = self.live_mut(signal).ok()?;
        if !it.readers.contains(&reader) {
            it.readers.push(reader);
        }
        it.value.as_ref()
    }

    /// Replaces the value and wakes its readers. A woken reader reads again
    /// to stay subscribed, so what it depends on can change from run to run.
    /// In a debug build, a write while a component renders also logs a
    /// warning to the `devtools` sinks, naming the component.
    pub fn set(&mut self, signal: Signal, value: T) -> Result<(), Dropped> {
        let it = self.live_mut(signal)?;
        it.value = Some(value);
        let readers = std::mem::take(&mut it.readers);
        for reader in readers {
            if !self.woken.contains(&reader) {
                self.woken.push(reader);
            }
        }
        #[cfg(debug_assertions)]
        crate::render_writes::warn(signal);
        Ok(())
    }

    /// Sets the value to `f` of the old one. `f` is pure, so it is where an
    /// app's own contract goes.
    pub fn update(&mut self, signal: Signal, f: impl FnOnce(&T) -> T) -> Result<(), Dropped> {
        let next = f(self.peek(signal).ok_or(Dropped(signal))?);
        self.set(signal, next)
    }

    /// A tracked computation knows its old inputs. Detach just those edges
    /// rather than scanning unrelated signals on every rerun.
    pub(super) fn detach(&mut self, signal: Signal, reader: Reader) {
        if let Ok(it) = self.live_mut(signal) {
            it.readers.retain(|&r| r != reader);
        }
    }

    /// Forgets every subscription of `reader`, as when a component goes away.
    pub fn unsubscribe(&mut self, reader: Reader) {
        for it in &mut self.slots {
            it.readers.retain(|&r| r != reader);
        }
        self.woken.retain(|&r| r != reader);
    }

    /// The readers woken since the last call, each once, in the order they
    /// were first woken.
    pub fn take_woken(&mut self) -> Vec<Reader> {
        std::mem::take(&mut self.woken)
    }
}

#[test]
fn an_exhausted_slot_never_revives_a_dropped_handle() {
    let mut signals = Signals::new();
    let first = signals.create(0);
    assert_eq!(signals.drop_signal(first), Ok(0));

    // Skip to the last two generations without cycling the slot billions of times.
    signals.slots[first.slot].generation = u32::MAX - 1;
    let penultimate = signals.create(1);
    assert_eq!(signals.drop_signal(penultimate), Ok(1));
    let last = signals.create(2);
    assert_eq!(last.slot, first.slot);
    assert_eq!(last.generation, u32::MAX);
    assert_eq!(signals.drop_signal(last), Ok(2));

    let replacement = signals.create(3);
    assert_eq!(signals.peek(first), None);
    assert_eq!(signals.peek(last), None);
    assert_eq!(signals.set(first, 4), Err(Dropped(first)));
    assert_eq!(signals.drop_signal(first), Err(Dropped(first)));
    assert_eq!(signals.peek(replacement), Some(&3));
}
