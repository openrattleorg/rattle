//! What a parent hands a child from one render to the next: plain values
//! that hooks can follow, callbacks that keep their identity, and a child
//! that reruns only when what it was given changed.
//!
//! Owns: `Prop` (a plain prop as a signal, written only when it differs),
//! `Callback` (one identity across renders, the latest body) and `Pure`
//! (a child's view, kept while its props are equal). Never absorbs: the
//! component tree or the renderer; a component keeps these in its own
//! state and passes them on. Tested in `tests/props.rt`.

use crate::reactive::{Error, Reactive};
use crate::signals::Signal;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// A plain prop that memos and effects can read like a signal. The
/// component keeps it across renders and passes each render's value to
/// `receive`; a value equal (`==`) to the last one wakes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prop {
    signal: Signal,
}

impl Prop {
    /// The prop at its first render.
    pub fn new<T: PartialEq>(graph: &mut Reactive<T>, value: T) -> Prop {
        Prop { signal: graph.signal(value) }
    }

    /// The signal to read in a memo or an effect.
    pub fn signal(self) -> Signal {
        self.signal
    }

    /// This render's value. Returns whether it differed from the last one,
    /// that is whether the hooks that read it will rerun.
    pub fn receive<T: PartialEq>(self, graph: &mut Reactive<T>, value: T) -> Result<bool, Error> {
        // Receiving a prop is part of rendering, so it earns no warning.
        #[cfg(debug_assertions)]
        let _paused = crate::render_writes::pause();
        if graph.peek(self.signal).ok_or(Error::UnknownSignal(self.signal))? == &value {
            return Ok(false);
        }
        graph.set(self.signal, value)?;
        Ok(true)
    }
}

/// A function passed as a prop. Clones are the same callback and compare
/// equal; two callbacks made apart never do, even with the same code. The
/// parent keeps one and gives it a new body each render with `update`, so
/// a child holding a clone sees no change in its props, and a call runs
/// the body of the latest render, with the values it captured.
pub struct Callback<A, R = ()> {
    body: Rc<RefCell<Rc<dyn Fn(A) -> R>>>,
}

impl<A, R> Callback<A, R> {
    pub fn new(body: impl Fn(A) -> R + 'static) -> Self {
        Callback { body: Rc::new(RefCell::new(Rc::new(body))) }
    }

    /// Replaces the body; every clone runs the new one from now on.
    pub fn update(&self, body: impl Fn(A) -> R + 'static) {
        *self.body.borrow_mut() = Rc::new(body);
    }

    /// Runs the latest body. The body may call or update this callback.
    pub fn call(&self, argument: A) -> R {
        let body = Rc::clone(&self.body.borrow());
        body(argument)
    }
}

impl<A, R> Clone for Callback<A, R> {
    fn clone(&self) -> Self {
        Callback { body: Rc::clone(&self.body) }
    }
}

impl<A, R> PartialEq for Callback<A, R> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.body, &other.body)
    }
}

impl<A, R> Eq for Callback<A, R> {}

impl<A, R> fmt::Debug for Callback<A, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Callback({:p})", Rc::as_ptr(&self.body))
    }
}

/// A child's view, built again only when its props differ (`!=`) from the
/// last ones. Keep it in the parent's state across renders.
pub struct Pure<P, V> {
    last: Option<(P, V)>,
    runs: u64,
}

impl<P: PartialEq, V> Default for Pure<P, V> {
    fn default() -> Self {
        Pure { last: None, runs: 0 }
    }
}

impl<P: PartialEq, V> Pure<P, V> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The view for `props`: the kept one if they equal the last props,
    /// otherwise `view(&props)`, kept for next time.
    pub fn render(&mut self, props: P, view: impl FnOnce(&P) -> V) -> &V {
        if !matches!(&self.last, Some((last, _)) if *last == props) {
            self.runs += 1;
            let built = view(&props);
            self.last = Some((props, built));
        }
        &self.last.as_ref().expect("set above").1
    }

    /// How many times the view was built.
    pub fn runs(&self) -> u64 {
        self.runs
    }
}
