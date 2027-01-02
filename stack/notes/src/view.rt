//! The page, rendered on the server with `ui`. Every word that came from a
//! person (a name, a note, a message) goes in as text, so `ui` escapes it.

use crate::store::Note;
use ui::element::{BuildError, Element, Node};
use ui::render::render_to_string;

type Built = Result<Node, BuildError>;

/// Who is looking at the page: nobody, or an account with its notes.
pub enum Viewer<'a> {
    Nobody,
    Account { name: &'a str, notes: &'a [Note] },
}

/// The page as HTML, or `None` if it could not be built (it can't, with
/// these constant tags, but no request may panic over it).
pub fn page(viewer: &Viewer, message: Option<&str>) -> Option<String> {
    let html = build(viewer, message).ok()?;
    Some(format!("<!DOCTYPE html>{}", render_to_string(&Element::node(html))))
}

fn build(viewer: &Viewer, message: Option<&str>) -> Built {
    let head = Node::new("head")?
        .child(Element::node(Node::new("meta")?.attr("charset", "utf-8")?))?
        .child(Element::node(Node::new("meta")?.attr("name", "viewport")?.attr("content", "width=device-width, initial-scale=1")?))?
        .child(leaf("title", "Notes, an Open Rattle stack example")?)?;
    let mut body = Node::new("body")?.child(leaf("h1", "Notes")?)?;
    if let Some(message) = message {
        body = body.child(Element::node(Node::new("p")?.attr("role", "alert")?.child(Element::text(message))?))?;
    }
    body = match viewer {
        Viewer::Nobody => body
            .child(Element::node(credentials("Sign in", "/login", "current-password")?))?
            .child(Element::node(credentials("Sign up", "/signup", "new-password")?))?,
        Viewer::Account { name, notes } => body
            .child(Element::node(signed_in(name)?))?
            .child(Element::node(add_form()?))?
            .child(Element::node(list(notes)?))?,
    };
    Ok(Node::new("html")?.attr("lang", "en")?.child(Element::node(head))?.child(Element::node(body))?)
}

fn leaf(tag: &str, text: &str) -> Result<Element, BuildError> {
    Ok(Element::node(Node::new(tag)?.child(Element::text(text))?))
}

fn form(action: &str) -> Built {
    Node::new("form")?.attr("method", "post")?.attr("action", action)
}

/// A labelled field: the label wraps its input, so a click or a screen reader finds the pair.
fn field(label: &str, input: Node) -> Result<Element, BuildError> {
    Ok(Element::node(Node::new("p")?.child(Element::node(Node::new("label")?.child(Element::text(label))?.child(Element::node(input))?))?))
}

fn button(label: &str) -> Result<Element, BuildError> {
    Ok(Element::node(Node::new("button")?.attr("type", "submit")?.child(Element::text(label))?))
}

fn credentials(title: &str, action: &str, autocomplete: &str) -> Built {
    let name = Node::new("input")?
        .attr("name", "name")?
        .attr("type", "text")?
        .attr("autocomplete", "username")?
        .attr("autocapitalize", "none")?
        .attr("required", "")?;
    let password = Node::new("input")?
        .attr("name", "password")?
        .attr("type", "password")?
        .attr("autocomplete", autocomplete)?
        .attr("required", "")?;
    Node::new("section")?
        .child(leaf("h2", title)?)?
        .child(Element::node(
            form(action)?.child(field("Name ", name)?)?.child(field("Password ", password)?)?.child(button(title)?)?,
        ))
}

fn signed_in(name: &str) -> Built {
    Node::new("section")?
        .child(Element::node(Node::new("p")?.child(Element::text(&format!("Signed in as {name}.")))?))?
        .child(Element::node(form("/logout")?.child(button("Sign out")?)?))
}

fn add_form() -> Built {
    let text = Node::new("input")?.attr("name", "text")?.attr("type", "text")?.attr("required", "")?;
    form("/notes")?.child(field("New note ", text)?)?.child(button("Add")?)
}

fn list(notes: &[Note]) -> Built {
    let mut list = Node::new("ul")?.attr("id", "notes")?;
    for note in notes {
        let delete = form(&format!("/notes/{}/delete", note.id))?.child(button("Delete")?)?;
        let item = Node::new("li")?.key(&note.id.to_string()).child(Element::node(Node::new("span")?.child(Element::text(&note.text))?))?;
        list = list.child(Element::node(item.child(Element::node(delete))?))?;
    }
    Ok(list)
}
