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

#[test]
fn a_file_is_known_by_the_end_of_its_name() {
    for (href, kind) in [("/a.ico", "image/x-icon"), ("/a.png", "image/png"), ("/a.SVG?x=.png#b.ico", "image/svg+xml"), ("a.svg#x/y.png", "image/svg+xml")] {
        let built = render_to_string(&favicon(href).unwrap());
        assert!(built.contains(&format!("type=\"{kind}\"")), "{href}: {built}");
    }
    for href in ["", "/svg", "/icons.svg/a", "/a.svgz"] {
        assert_eq!(favicon(href), Err(AssetError::NotAnIcon(href.to_string())), "{href}");
    }
    for (href, mime, format) in [
        ("/f.woff2", "font/woff2", "woff2"),
        ("/f.woff", "font/woff", "woff"),
        ("/f.ttf", "font/ttf", "truetype"),
        ("/f.otf", "font/otf", "opentype"),
    ] {
        let font = Font::new(href).unwrap();
        assert_eq!(font.mime(), mime);
        assert!(font.face("Inter", "400").unwrap().contains(&format!("format(\"{format}\")")), "{href}");
    }
}

#[test]
fn a_font_address_and_a_family_hold_nothing_that_ends_them() {
    for bad in ["\"", "'", "(", ")", "\\", " ", "\n", "\u{1}"] {
        let href = format!("/a{bad}b.woff2");
        assert_eq!(Font::new(&href), Err(AssetError::NotAFont(href.clone())), "{href:?}");
    }
    let font = Font::new("/f.woff2").unwrap();
    assert!(font.face("My-Font_2 Text", "400").unwrap().starts_with("@font-face { font-family: \"My-Font_2 Text\"; "));
    for (family, weight, named) in [("", "400", ""), ("Inter\\", "400", "Inter\\"), ("Inter", "", ""), ("Inter", "bold", "bold")] {
        assert_eq!(font.face(family, weight), Err(AssetError::BadFace(named.to_string())), "{family:?} {weight:?}");
    }
}
