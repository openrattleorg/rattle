//! A ready-made card component used by the local registry tests.

use ui::element::{BuildError, Element, Node};

/// Builds a card containing `text`.
pub fn card(text: &str) -> Result<Element, BuildError> {
    let node = Node::new("section")?
        .attr("class", "card")?
        .child(Element::text(text))?;
    Ok(Element::node(node))
}
