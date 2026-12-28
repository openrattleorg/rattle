//! Fonts and the favicon: the built head, refused files and faces.

use crate::head;
use crate::render::render_to_string;
use crate::page_assets::{favicon, AssetError, Font};

#[test]
fn the_head_links_the_favicon_and_preloads_the_font() {
    let font = Font::new("/fonts/inter.woff2").unwrap();
    assert_eq!(
        render_to_string(&favicon("/favicon.svg").unwrap()),
        "<head><link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\"></head>"
    );
    assert_eq!(
        render_to_string(&font.preload()),
        "<head><link rel=\"preload\" href=\"/fonts/inter.woff2\" as=\"font\" type=\"font/woff2\" crossorigin=\"\"></head>"
    );
}

#[test]
fn files_of_the_wrong_type_are_refused() {
    assert_eq!(favicon("/logo.jpg"), Err(AssetError::NotAnIcon("/logo.jpg".to_string())));
    assert!(favicon("/icon.PNG?v=2").is_ok());
    assert_eq!(Font::new("/fonts/inter.css"), Err(AssetError::NotAFont("/fonts/inter.css".to_string())));
    assert_eq!(Font::new("/f.ttf").unwrap().mime(), "font/ttf");
    assert_eq!(Font::new("/f.otf").unwrap().mime(), "font/otf");
    assert!(Font::new("/a\").woff2").is_err());
}

#[test]
fn a_face_swaps_in_and_refuses_names_that_break_out() {
    let font = Font::new("/fonts/inter.woff2").unwrap();
    assert_eq!(
        font.face("Inter", "400").unwrap(),
        "@font-face { font-family: \"Inter\"; src: url(\"/fonts/inter.woff2\") format(\"woff2\"); font-weight: 400; font-display: swap; }"
    );
    assert!(matches!(font.face("Inter\"; } body { x", "400"), Err(AssetError::BadFace(_))));
    assert!(matches!(font.face("Inter", "400; color: red"), Err(AssetError::BadFace(_))));
    assert!(head::style(&font.face("Inter", "100 900").unwrap()) != head::style(""));
}
