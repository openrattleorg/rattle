use super::{Random, t};
use crate::follow::follow;
use std::collections::BTreeMap;
use ui::diff::{Path, apply, diff};
use ui::element::{Element, Node};

fn tree(random: &mut Random, depth: usize) -> Element {
    if depth == 0 || random.below(6) == 0 {
        return t(["one", "two"][random.below(2)]);
    }
    let mut node = Node::new(["div", "div", "p"][random.below(3)]).expect("a tag");
    if random.below(2) == 0 {
        node = node.attr("title", ["a", "b"][random.below(2)]).expect("an attribute");
    }
    let mut keys: Vec<usize> = (0..6).collect();
    for _ in 0..random.below(5) {
        let mut child = tree(random, depth - 1);
        if let Element::Node(inner) = child {
            let keyed = random.below(4) > 0;
            child = Element::node(if keyed { inner.key(&keys.remove(random.below(keys.len())).to_string()) } else { inner });
        }
        node = node.child(child).expect("a child");
    }
    Element::node(node)
}

/// The same tree, in which each node has a key that tells where it was.
/// `apply` doesn't look at keys, so they show where it puts each node.
fn marked(element: &Element, path: &mut Path) -> Element {
    let Element::Node(node) = element else { return element.clone() };
    let mut copy = Node::new(node.tag()).expect("a tag").key(&format!("was {path:?}"));
    for (index, child) in node.children().iter().enumerate() {
        path.push(index);
        copy = copy.child(marked(child, path)).expect("a child");
        path.pop();
    }
    Element::node(copy)
}

fn places(element: &Element, path: &mut Path, out: &mut BTreeMap<String, Path>) {
    let Element::Node(node) = element else { return };
    if let Some(key) = node.key_of() {
        out.insert(key.to_string(), path.clone());
    }
    for (index, child) in node.children().iter().enumerate() {
        path.push(index);
        places(child, path, out);
        path.pop();
    }
}

#[test]
fn a_followed_path_leads_to_the_same_node_or_nowhere() {
    let mut random = Random(0x5eed);
    let (mut moved, mut gone) = (0, 0);
    for _ in 0..3000 {
        let (old, new) = (tree(&mut random, 3), tree(&mut random, 3));
        let patches = diff(&old, &new);
        let before = marked(&old, &mut Path::new());
        let mut after = before.clone();
        apply(&mut after, &patches).expect("the patches fit");
        let (mut from, mut to) = (BTreeMap::new(), BTreeMap::new());
        places(&before, &mut Path::new(), &mut from);
        places(&after, &mut Path::new(), &mut to);
        for (mark, path) in from {
            let now = follow(&path, &patches);
            assert_eq!(now.as_ref(), to.get(&mark), "{path:?} after {patches:?}");
            moved += usize::from(now.as_ref().is_some_and(|now| *now != path));
            gone += usize::from(now.is_none());
        }
    }
    assert!(moved > 100 && gone > 100, "{moved} moved, {gone} gone");
}
