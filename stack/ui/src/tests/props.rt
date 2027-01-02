//! `props!` and `..attrs`: required props are `new`'s parameters, optional
//! and default props have setters, a generic component takes two types,
//! and a caller's attributes reach the root without overriding it.

use crate::element::{BuildError, Element};
use crate::markup;
use crate::markup::IntoChildren;
use crate::props::Attrs;
use crate::render::render_to_string;

crate::props! {
    /// A titled box around any child.
    pub struct CardProps<T: IntoChildren + Clone> {
        pub title: String,
        pub body: T,
        pub subtitle?: String,
        pub level: u8 = 2,
        pub attrs: Attrs = Attrs::new(),
    }
}

fn card<T: IntoChildren + Clone>(props: &CardProps<T>) -> Result<Element, BuildError> {
    markup!(section { class: "card", id: "card", ..props.attrs,
        if props.level == 1 { h1 { { props.title.as_str() } } } else { h2 { { props.title.as_str() } } }
        if let Some(subtitle) = &props.subtitle { p { class: "sub", { subtitle.as_str() } } }
        div { { props.body.clone() } }
    })
}

#[test]
fn props_take_what_the_caller_leaves_out_from_their_declaration() {
    // Only the required props: the optional one is absent, the default is 2.
    let plain = CardProps::new("Fruit".into(), "pear");
    assert_eq!((plain.subtitle.as_deref(), plain.level, plain.attrs.is_empty()), (None, 2, true));
    assert_eq!(
        render_to_string(&card(&plain).unwrap()),
        r#"<section class="card" id="card"><h2>Fruit</h2><div>pear</div></section>"#
    );
    // Every setter, and the same component over a second child type.
    let full = CardProps::new(String::from("Count"), 7u32).subtitle("so far").level(1u8);
    assert_eq!(
        render_to_string(&card(&full).unwrap()),
        r#"<section class="card" id="card"><h1>Count</h1><p class="sub">so far</p><div>7</div></section>"#
    );
}

#[test]
fn spread_attributes_reach_the_root_but_never_replace_its_own() {
    let attrs = Attrs::new()
        .with("class", "wide")
        .with("id", "mine")
        .with("data-test", "c1")
        .with("title", None::<&str>)
        .with("aria-label", "Fruit card");
    assert_eq!(attrs.get("title"), None, "an absent attribute was kept");
    let props = CardProps::new("Fruit".into(), "pear").subtitle("ripe").attrs(attrs);
    assert_eq!(
        render_to_string(&card(&props).unwrap()),
        r#"<section class="card wide" id="card" data-test="c1" aria-label="Fruit card"><h2>Fruit</h2><p class="sub">ripe</p><div>pear</div></section>"#
    );
    // Written before the tag's own attributes, the spread still loses to them.
    let early = markup!(p { ..Attrs::new().with("id", "theirs").with("class", "b"), class: "a", id: "own" }).unwrap();
    assert_eq!(render_to_string(&early), r#"<p class="a b" id="own"></p>"#);
    // A spread name is checked like any other.
    let bad = CardProps::new("Fruit".into(), "pear").subtitle("ripe").attrs(Attrs::new().with("on click", "x"));
    assert_eq!(card(&bad), Err(BuildError::BadAttribute("on click".into())));
}
