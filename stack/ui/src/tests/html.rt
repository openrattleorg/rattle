//! HTML to `markup!`: translate a page and look at the markup.

use crate::html::{Flag, to_markup, to_markup_keeping_whitespace};

#[test]
fn unsupported_parts_are_flagged_and_the_rest_is_kept() {
    let t = to_markup("<div>\n  <my-widget><b>x</b></my-widget>\n  <p @click=\"f\" id=a ID=b>&bogus; &copy;</p>\n</span></div>");
    assert_eq!(
        t.flags,
        [
            Flag::UnknownEntity("&bogus;".into()),
            Flag::StrayClose("span".into()),
            Flag::UnknownTag("my-widget".into()),
            Flag::BadAttribute("@click".into()),
            Flag::DuplicateAttribute("ID".into()),
        ]
    );
    assert_eq!(
        t.code,
        "markup!(div {\n    // <my-widget> is not a known tag; its children follow\n    b { \"x\" }\n    p { id: \"a\", \"&bogus; ©\" }\n})\n"
    );

    let t = to_markup("<ul><li>one<li>two</ul>stray");
    assert_eq!(
        t.flags,
        [Flag::Unclosed("li".into()), Flag::Unclosed("li".into()), Flag::TextOutsideElement("stray".into())]
    );

    let t = to_markup_keeping_whitespace("<p>\n  <b>x</b>\n</p>");
    assert_eq!(t.code, "markup!(p {\n    \"\\n  \"\n    b { \"x\" }\n    \"\\n\"\n})\n");
    let t = to_markup("<pre>\n  a\n</pre><textarea>a &lt; b</textarea><script>if (a < b && c) {}</script>");
    assert_eq!(
        t.code,
        "markup!(pre { \"\\n  a\\n\" })\nmarkup!(textarea { \"a < b\" })\nmarkup!(script { \"if (a < b && c) {}\" })\n"
    );
}

#[test]
fn textarea_text_is_not_ended_by_a_longer_tag_name() {
    let t = to_markup("<textarea>one</textarea-extra>two</TeXtArEa ><p>after</p>");
    assert_eq!(t.flags, []);
    assert_eq!(
        t.code,
        "markup!(textarea { \"one</textarea-extra>two\" })\nmarkup!(p { \"after\" })\n"
    );
}
