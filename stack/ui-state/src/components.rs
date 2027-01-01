//! Components: plain functions from typed props to elements, kept as a
//! tree of instances that each hold their own state and rerun only when
//! they must.
//!
//! Owns: `Tree` (the instances, their state and their last output),
//! `Scope` (what a component sees while it renders: its state hooks, its
//! reader id and `child` to use another component like a tag) and
//! `State<T>` handles. Never absorbs: signals, diffing or the renderer; a
//! caller wakes instances with `wake` from `Signals::take_woken` and diffs
//! the assembled view with `ui::diff`. Tested in `tests/components.rt`.
//!
//! A component is any `Fn(&P, &mut Scope) -> Element`, usually a plain
//! `fn`. Props are checked at compile time like any argument; children
//! are a prop like any other, an `Element` the parent built. An instance
//! is named by the function, then by its key, or else by its place among
//! its parent's unkeyed child calls, so it keeps its state across reruns
//! and a keyed one keeps it when its list is reordered. It reruns when its
//! props differ (`!=`) from the last ones, when its own state is set, or
//! when it is woken because a signal it read changed; otherwise its last
//! output is reused, and a parent that reruns does not rerun it.
//!
//! Each `fn` item has its own type, which is what tells two components
//! apart. Function pointers (`fn(&P, &mut Scope) -> Element` values) share
//! one type per signature, so components passed that way are told apart
//! only by key and place.

use crate::context::Context;
use crate::signals::Reader;
use std::any::{Any, TypeId, type_name};
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;
use std::rc::Rc;
use ui::element::{Element, Node};

/// The tag that stands for a child component in its parent's output
/// until the tree assembles the view.
const PLACEHOLDER: &str = "rattle-component";
const INSTANCE: &str = "data-rattle-instance";

type Run = Rc<dyn Fn(&dyn Any, &mut Scope) -> Element>;

/// Where a child sits among its parent's child calls.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Slot {
    Key(String),
    Index(usize),
}

/// The children of an instance's last render, by what names them, so that
/// each child call finds its own without a look at the others. The number is
/// the place in the list: it tells two children of one name apart.
#[derive(Default)]
struct Old(BTreeMap<(TypeId, Slot, usize), u64>);

impl Old {
    /// The first child of this name that no call has taken yet.
    fn take(&mut self, kind: TypeId, slot: &Slot) -> Option<u64> {
        let named = (kind, slot.clone(), 0)..=(kind, slot.clone(), usize::MAX);
        let name = self.0.range(named).next()?.0.clone();
        self.0.remove(&name)
    }

    /// Those that no call has taken, in the order of the list.
    fn left(self) -> Vec<u64> {
        let mut left: Vec<(usize, u64)> = self.0.into_iter().map(|((_, _, place), id)| (place, id)).collect();
        left.sort_unstable();
        left.into_iter().map(|(_, id)| id).collect()
    }
}

struct Instance {
    kind: TypeId,
    slot: Slot,
    path: String,
    props: Rc<dyn Any>,
    run: Run,
    hooks: Vec<Box<dyn Any>>,
    children: Vec<u64>,
    output: Element,
    dirty: bool,
}

/// A piece of one instance's state. Copy it freely; it reads nothing once
/// its instance is gone.
pub struct State<T> {
    instance: u64,
    slot: usize,
    kind: PhantomData<fn() -> T>,
}

impl<T> Clone for State<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for State<T> {}

impl<T> PartialEq for State<T> {
    fn eq(&self, other: &Self) -> bool {
        (self.instance, self.slot) == (other.instance, other.slot)
    }
}

impl<T> std::fmt::Debug for State<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "State({}#{})", self.instance, self.slot)
    }
}

/// What one `render` did.
#[derive(Debug, PartialEq)]
pub struct Rendered {
    /// The whole view, every component in place.
    pub view: Element,
    /// The instances that ran, parents before children, by path such as
    /// `/app/badge:b` (keyed) or `/app/title[0]` (unkeyed, by place).
    pub reran: Vec<String>,
    /// Readers of instances that are gone; unsubscribe them from signals.
    pub dropped: Vec<Reader>,
}

/// One live instance as the inspector shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outline {
    /// Its path, such as `/app/badge:b`.
    pub path: String,
    /// How many component calls lie above it; the root is 0.
    pub depth: usize,
    /// How many pieces of state it holds.
    pub hooks: usize,
    /// Whether it reruns on the next render.
    pub dirty: bool,
}

/// Every live component instance.
#[derive(Default)]
pub struct Tree {
    instances: BTreeMap<u64, Instance>,
    root: Option<u64>,
    next: u64,
    reran: Vec<String>,
    dropped: Vec<Reader>,
    context: Context,
}

/// What a component sees while it renders.
pub struct Scope<'t> {
    tree: &'t mut Tree,
    id: u64,
    path: String,
    hooks: Vec<Box<dyn Any>>,
    hook: usize,
    unkeyed: usize,
    old: Old,
    children: Vec<u64>,
}

impl Tree {
    pub fn new() -> Tree {
        Tree::default()
    }

    /// The context at the root of this tree, the same one its components
    /// see as `Scope::context`. Each tree has its own.
    pub fn context(&self) -> &Context {
        &self.context
    }

    /// Render from `root`: the first time everything runs; after that only
    /// the instances whose props, state or signals changed.
    pub fn render<P, F>(&mut self, root: F, props: P) -> Rendered
    where
        P: PartialEq + Any,
        F: Fn(&P, &mut Scope) -> Element + Any,
    {
        // What a render that panicked reran is no part of this one.
        self.reran.clear();
        let mut old = self.named(self.root.into_iter().collect());
        let id = self.place(&mut old, "", Slot::Index(0), root, props);
        self.root = Some(id);
        for gone in old.left() {
            self.drop_instance(gone);
        }
        self.visit(id);
        let view = self.assemble_instance(id);
        Rendered {
            view,
            reran: std::mem::take(&mut self.reran),
            dropped: std::mem::take(&mut self.dropped),
        }
    }

    /// Mark the instances behind these readers to rerun on the next
    /// render, as when `Signals::take_woken` names them. Unknown readers
    /// are skipped.
    pub fn wake(&mut self, readers: impl IntoIterator<Item = Reader>) {
        for reader in readers {
            if let Some(instance) = self.instances.get_mut(&(reader as u64)) {
                instance.dirty = true;
            }
        }
    }

    /// The value of a piece of state, while its instance lives.
    pub fn get<T: Any>(&self, state: State<T>) -> Option<&T> {
        self.instances.get(&state.instance)?.hooks.get(state.slot)?.downcast_ref()
    }

    /// Set a piece of state and rerun its instance on the next render.
    /// Returns false when the instance is gone.
    pub fn set<T: Any>(&mut self, state: State<T>, value: T) -> bool {
        self.update(state, |slot| *slot = value)
    }

    /// Change a piece of state in place and rerun its instance on the next
    /// render. Returns false when the instance is gone.
    pub fn update<T: Any>(&mut self, state: State<T>, change: impl FnOnce(&mut T)) -> bool {
        let Some(instance) = self.instances.get_mut(&state.instance) else {
            return false;
        };
        let Some(slot) = instance.hooks.get_mut(state.slot).and_then(|hook| hook.downcast_mut()) else {
            return false;
        };
        change(slot);
        instance.dirty = true;
        true
    }

    /// How many instances are alive.
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// Every live instance, parents before children and siblings in the
    /// order their parent called them, for a developer to inspect.
    pub fn outline(&self) -> Vec<Outline> {
        let mut out = Vec::with_capacity(self.instances.len());
        let mut stack: Vec<(u64, usize)> = self.root.into_iter().map(|id| (id, 0)).collect();
        while let Some((id, depth)) = stack.pop() {
            let Some(instance) = self.instances.get(&id) else { continue };
            out.push(Outline {
                path: instance.path.clone(),
                depth,
                hooks: instance.hooks.len(),
                dirty: instance.dirty,
            });
            stack.extend(instance.children.iter().rev().map(|&child| (child, depth + 1)));
        }
        out
    }

    /// The children `ids`, by what names them.
    fn named(&self, ids: Vec<u64>) -> Old {
        let mut old = Old::default();
        for (place, id) in ids.into_iter().enumerate() {
            if let Some(instance) = self.instances.get(&id) {
                old.0.insert((instance.kind, instance.slot.clone(), place), id);
            }
        }
        old
    }

    /// Find or make the instance for one child call and give it its props.
    /// The caller writes the id down before it calls `visit`, so that the
    /// instance has a parent also when it panics.
    fn place<P, F>(&mut self, old: &mut Old, parent: &str, slot: Slot, render: F, props: P) -> u64
    where
        P: PartialEq + Any,
        F: Fn(&P, &mut Scope) -> Element + Any,
    {
        let kind = TypeId::of::<F>();
        let run: Run = Rc::new(move |props: &dyn Any, cx: &mut Scope| {
            render(props.downcast_ref::<P>().expect("an instance keeps the props type of its function"), cx)
        });
        match old.take(kind, &slot) {
            Some(id) => {
                let instance = self.instances.get_mut(&id).expect("only live instances are named");
                if instance.props.downcast_ref::<P>() != Some(&props) {
                    instance.props = Rc::new(props);
                    instance.dirty = true;
                }
                instance.run = run;
                id
            }
            None => {
                let id = self.next;
                self.next += 1;
                let name = type_name::<F>().rsplit("::").next().unwrap_or("component");
                let path = match &slot {
                    Slot::Key(key) => format!("{parent}/{name}:{key}"),
                    Slot::Index(_) if parent.is_empty() => format!("/{name}"),
                    Slot::Index(index) => format!("{parent}/{name}[{index}]"),
                };
                self.instances.insert(
                    id,
                    Instance {
                        kind,
                        slot,
                        path,
                        props: Rc::new(props),
                        run,
                        hooks: Vec::new(),
                        children: Vec::new(),
                        output: Element::text(""),
                        dirty: true,
                    },
                );
                id
            }
        }
    }

    /// Rerun the instance if it must; either way, reach its children.
    fn visit(&mut self, id: u64) {
        let instance = self.instances.get_mut(&id).expect("visited instances are alive");
        if !instance.dirty {
            for child in instance.children.clone() {
                self.visit(child);
            }
            return;
        }
        let (run, props, path) = (Rc::clone(&instance.run), Rc::clone(&instance.props), instance.path.clone());
        let (hooks, children) = (std::mem::take(&mut instance.hooks), std::mem::take(&mut instance.children));
        self.reran.push(path.clone());
        let old = self.named(children);
        #[cfg(debug_assertions)]
        let rendering = crate::render_writes::enter(&path);
        let mut scope = Scope { tree: self, id, path, hooks, hook: 0, unkeyed: 0, old, children: Vec::new() };
        let output = run(props.as_ref(), &mut scope);
        #[cfg(debug_assertions)]
        drop(rendering);
        for gone in std::mem::take(&mut scope.old).left() {
            scope.tree.drop_instance(gone);
        }
        drop(scope);
        let instance = self.instances.get_mut(&id).expect("an instance outlives its render");
        instance.output = output;
        instance.dirty = false;
    }

    fn drop_instance(&mut self, id: u64) {
        if let Some(instance) = self.instances.remove(&id) {
            self.dropped.push(id as Reader);
            for child in instance.children {
                self.drop_instance(child);
            }
        }
    }

    fn assemble_instance(&self, id: u64) -> Element {
        let mut visiting = Vec::new();
        self.assemble_instance_inner(id, &mut visiting)
    }

    fn assemble_instance_inner(&self, id: u64, visiting: &mut Vec<u64>) -> Element {
        visiting.push(id);
        let instance = &self.instances[&id];
        let mut view = self.assemble_inner(&instance.output, visiting);
        visiting.pop();
        if let (Slot::Key(key), Element::Node(node)) = (&instance.slot, &view)
            && node.key_of().is_none()
        {
            view = Element::node(node.clone().key(key));
        }
        view
    }

    /// Put each child's output where its placeholder stands.
    fn assemble_inner(&self, element: &Element, visiting: &mut Vec<u64>) -> Element {
        let Element::Node(node) = element else {
            return element.clone();
        };
        if node.tag() == PLACEHOLDER
            && let Some(id) = placeholder_id(node)
            && self.instances.contains_key(&id)
            && !visiting.contains(&id)
        {
            return self.assemble_instance_inner(id, visiting);
        }
        let mut children: Vec<Element> = node.children().iter().map(|child| self.assemble_inner(child, visiting)).collect();
        if children == node.children() {
            return element.clone();
        }
        // The key on a component's own root counts, but the parent that built
        // this list doesn't know it, and two may be the same. Then each child
        // has the key that the parent gave it, or none.
        if repeats_a_key(&children) {
            for (child, given) in children.iter_mut().zip(node.children()) {
                if let (Element::Node(view), Element::Node(given)) = (&*child, given)
                    && view.key_of() != given.key_of()
                {
                    *child = rebuild(view, given.key_of(), view.children().to_vec());
                }
            }
        }
        rebuild(node, node.key_of(), children)
    }
}

/// `node` with this key and these children, which no two share a key of.
fn rebuild(node: &Node, key: Option<&str>, children: Vec<Element>) -> Element {
    let mut rebuilt = Node::new(node.tag()).expect("the tag was valid when built");
    if let Some(key) = key {
        rebuilt = rebuilt.key(key);
    }
    for (name, value) in node.attrs() {
        rebuilt = rebuilt.attr(name, value).expect("the attributes were valid when built");
    }
    Element::node(rebuilt.with_children(children).expect("no key is repeated"))
}

fn repeats_a_key(children: &[Element]) -> bool {
    let mut keys = BTreeSet::new();
    children.iter().any(|child| matches!(child, Element::Node(node) if node.key_of().is_some_and(|key| !keys.insert(key))))
}

fn placeholder_id(node: &Node) -> Option<u64> {
    node.attrs().iter().find(|(name, _)| name == INSTANCE)?.1.parse().ok()
}

impl Scope<'_> {
    /// This component's own piece of state, made with `init` on its first
    /// render and kept after that. Call the state hooks of a component in
    /// the same order every render; a different type in the same place
    /// panics.
    pub fn state<T: Any>(&mut self, init: impl FnOnce() -> T) -> State<T> {
        let slot = self.hook;
        self.hook += 1;
        if slot == self.hooks.len() {
            self.hooks.push(Box::new(init()));
        } else if !self.hooks[slot].is::<T>() {
            panic!("{}: state hook {slot} changed type; call hooks in the same order every render", self.path);
        }
        State { instance: self.id, slot, kind: PhantomData }
    }

    /// The value of one of this component's own pieces of state. A handle
    /// from another component panics: pass values down as props instead.
    pub fn get<T: Any>(&self, state: State<T>) -> &T {
        assert_eq!(state.instance, self.id, "{}: read another component's state; pass the value as a prop", self.path);
        self.hooks[state.slot].downcast_ref().expect("a handle keeps its type")
    }

    /// The id to read signals with, so `Tree::wake` can rerun this
    /// component alone when one of them changes.
    pub fn reader(&self) -> Reader {
        self.id as Reader
    }

    /// The context at the root of this component's tree, however deep the
    /// component is: `provide_root` gives the whole tree a value and `find`
    /// reads one.
    pub fn context(&self) -> &Context {
        &self.tree.context
    }

    /// Use another component like a tag. `key` names it among its
    /// siblings; without one it is named by its place among this
    /// component's unkeyed child calls. Returns a stand-in to put in this
    /// component's output, children props included, where the child's
    /// view goes.
    pub fn child<P, F>(&mut self, key: Option<&str>, render: F, props: P) -> Element
    where
        P: PartialEq + Any,
        F: Fn(&P, &mut Scope) -> Element + Any,
    {
        let slot = match key {
            Some(key) => Slot::Key(key.to_string()),
            None => {
                self.unkeyed += 1;
                Slot::Index(self.unkeyed - 1)
            }
        };
        let id = self.tree.place(&mut self.old, &self.path, slot, render, props);
        self.children.push(id);
        self.tree.visit(id);
        let mut stand_in = Node::new(PLACEHOLDER).expect("a valid tag");
        if let Some(key) = key {
            stand_in = stand_in.key(key);
        }
        Element::node(stand_in.attr(INSTANCE, &id.to_string()).expect("a valid attribute"))
    }
}

impl Drop for Scope<'_> {
    /// Gives the instance back its state and its children. A component that
    /// panicked ends here too: its instance is still marked to rerun and has
    /// the children it had, so a program that caught the panic can render
    /// again.
    fn drop(&mut self) {
        if let Some(instance) = self.tree.instances.get_mut(&self.id) {
            instance.hooks = std::mem::take(&mut self.hooks);
            instance.children = std::mem::take(&mut self.children);
            instance.children.extend(std::mem::take(&mut self.old).left());
        }
    }
}
