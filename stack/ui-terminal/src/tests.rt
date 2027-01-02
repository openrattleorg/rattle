//! Shared by the tests of each module.

mod fields;
mod follow;
mod keys;
mod layout;
mod paint;
mod screen;
mod session;
mod style;
mod width;

use ui::element::{Element, Node};

/// An element with attributes and children.
pub fn el(tag: &str, attrs: &[(&str, &str)], children: Vec<Element>) -> Element {
    let mut node = Node::new(tag).expect("a tag");
    for (name, value) in attrs {
        node = node.attr(name, value).expect("an attribute");
    }
    Element::node(node.with_children(children).expect("children"))
}

pub fn t(text: &str) -> Element {
    Element::text(text)
}

/// Numbers that look random and are the same in each run.
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % end as u64) as usize
    }
}
