//! CSS modules: per-module names, the sheet and refused values.

use crate::css_module::{class_name, sheet};
use crate::style::StyleError;

mod header {
    crate::css_module! {
        pub mod styles {
            title { "font-size": "2em" }
            sub_title { "color": "gray", "margin": "0" }
        }
    }
}

mod footer {
    crate::css_module! {
        pub mod styles {
            title { "font-size": "1em" }
        }
    }
}

crate::css_module! {
    pub mod r#type {
        r#match { "color": "blue" }
    }
}

#[test]
fn raw_keywords_make_plain_css_class_names() {
    let name = r#type::r#match();
    assert!(name.starts_with("type-match-") && !name.contains('#'), "{name}");
}

#[test]
fn two_modules_defining_title_get_different_classes() {
    let (a, b) = (header::styles::title(), footer::styles::title());
    assert_ne!(a, b);
    assert!(a.starts_with("styles-title-") && b.starts_with("styles-title-"), "{a} {b}");
    // The same module gives the same name every time.
    assert_eq!(a, header::styles::title());
    assert_eq!(header::styles::sub_title(), class_name(&format!("{}::header::styles", module_path!()), "sub_title"));
    assert!(header::styles::sub_title().starts_with("styles-sub-title-"));
}

#[test]
fn the_sheet_styles_exactly_the_names_the_classes_return() {
    let css = header::styles::sheet().unwrap();
    assert_eq!(
        css,
        format!(".{} {{ font-size: 2em; }} .{} {{ color: gray; margin: 0; }}", header::styles::title(), header::styles::sub_title())
    );
    assert_eq!(footer::styles::sheet().unwrap(), format!(".{} {{ font-size: 1em; }}", footer::styles::title()));
    assert_eq!(r#type::sheet().unwrap(), format!(".{} {{ color: blue; }}", r#type::r#match()));
    assert_eq!(header::styles::attach().unwrap(), crate::head::style(&css));
}

#[test]
fn a_module_value_that_could_break_out_is_refused() {
    assert_eq!(sheet("m", &[("t", &[("color", "red} p {")])]), Err(StyleError::BadValue("red} p {".to_string())));
    assert_eq!(sheet("m", &[("t", &[("co lor", "red")])]), Err(StyleError::BadProperty("co lor".to_string())));
    assert_eq!(sheet("m", &[]), Ok(String::new()));
}

#[test]
fn a_name_that_could_break_out_of_a_selector_is_refused() {
    for (module, class) in [("m", "a {} body"), ("m", "a,p"), ("m} body {x", "a"), ("m", "a\\"), ("m", "a</style>")] {
        let got = sheet(module, &[(class, &[("color", "red")])]);
        assert!(matches!(got, Err(StyleError::BadClass(_))), "{module:?} {class:?}: {got:?}");
    }
    assert!(sheet("app::m\u{e9}", &[("gr\u{fc}n", &[("color", "green")])]).is_ok());
}
