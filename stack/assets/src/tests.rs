// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use super::*;
use std::io::ErrorKind;

/// A fresh empty folder under the system's temporary folder.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("assets-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A source folder with these files in it, and an empty output folder.
fn site(name: &str, files: &[(&str, &str)]) -> (PathBuf, PathBuf) {
    let root = folder(name);
    let source = root.join("src");
    for (path, text) in files {
        let path = source.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, *text).unwrap();
    }
    fs::create_dir_all(&source).unwrap();
    (source, root.join("out"))
}

/// The text that `build` wrote for `name`.
fn written(output: &Path, manifest: &Manifest, name: &str) -> String {
    fs::read_to_string(output.join(manifest.get(name).unwrap())).unwrap()
}

/// What the references of `sheet` say, decoded.
fn named(sheet: &str) -> Vec<String> {
    css::references(sheet.as_bytes()).into_iter().map(|r| String::from_utf8(r.value).unwrap()).collect()
}

#[test]
fn the_hash_goes_before_the_last_extension() {
    assert_eq!(hashed_name("app.css", "0123"), "app.0123.css");
    assert_eq!(hashed_name("css/app.min.css", "0123"), "css/app.min.0123.css");
    assert_eq!(hashed_name("LICENSE", "0123"), "LICENSE.0123");
    assert_eq!(hashed_name("v1.2/LICENSE", "0123"), "v1.2/LICENSE.0123");
    assert_eq!(digest(b"").len(), HASH_DIGITS);
    // The first 64 bits of the SHA-256 of "abc" (FIPS 180-2, appendix B.1).
    assert_eq!(digest(b"abc"), "ba7816bf8f01cfea");
}

#[test]
fn every_form_of_reference_is_found_with_its_escapes_decoded() {
    let sheet = r#"
        @import "base.css";
        @import url(print.css) print;
        @IMPORT 'upper.css';
        a { background: url(  a.png  ) }
        b { background: URL("b.png") }
        c { background: url( 'c.png' ) }
        d { background: url(d\.png) }
        e { background: url("e\"q.png") }
        f { background-image: image-set("f1.png" 1x, url(f2.png) 2x, 'f3.png' type("image/png")) }
        g { background-image: -webkit-image-set("g.png" 1x) }
        h { background: url(\68 .png) }
    "#;
    assert_eq!(
        named(sheet),
        ["base.css", "print.css", "upper.css", "a.png", "b.png", "c.png", "d.png", "e\"q.png", "f1.png", "f2.png", "f3.png", "g.png", "h.png"]
    );
}

#[test]
fn what_only_looks_like_a_reference_is_left_alone() {
    let sheet = r#"
        /* url(comment.png) @import "comment.css"; */
        a::before { content: "url(string.png)" }
        a { font-family: "Not A File"; background: myurl(longer.png) }
        b { background: -url(dash.png); mask: #url(hash.png); x: 10url(dimension.png) }
        c { background: url(x.png extra) }
        d { background: url(a"b.png) }
        @media print { @import "nested.css"; }
        @import layer(base) "after-layer.css";
        e { background: url("one.png" "two.png") }
        f { background: format("woff2") }
    "#;
    assert_eq!(named(sheet), ["one.png"]);
}

#[test]
fn an_unterminated_comment_or_string_hides_what_follows() {
    assert!(named("a { b: 1 } /* url(a.png)").is_empty());
    assert_eq!(named("a { content: \"url(x.png)\n; b: url(y.png) }"), ["y.png"]);
    assert_eq!(named("a { b: url(z.png"), ["z.png"]);
}

#[test]
fn a_sheet_points_at_the_hashed_files_relative_to_itself() {
    let (source, output) = site(
        "rewrite",
        &[
            ("css/app.css", "@import \"theme.css\";\nbody { background: url(../img/bg.png?v=2#top); }\n/* url(../img/bg.png) */\n"),
            ("css/theme.css", "h1 { background: image-set(\"../img/bg.png\" 1x); mask: url(#clip); x: url(data:image/png;base64,AA==); y: url(/root.png); z: url(https://example.com/a.png) }"),
            ("img/bg.png", "PNG"),
        ],
    );
    let manifest = build(&source, &output).unwrap();
    let bg = manifest.get("img/bg.png").unwrap();
    assert_eq!(bg, format!("img/bg.{}.png", digest(b"PNG")));
    let theme = manifest.get("css/theme.css").unwrap().trim_start_matches("css/").to_owned();
    assert_eq!(
        written(&output, &manifest, "css/app.css"),
        format!("@import \"{theme}\";\nbody {{ background: url(\"../{bg}?v=2#top\"); }}\n/* url(../img/bg.png) */\n")
    );
    assert_eq!(
        written(&output, &manifest, "css/theme.css"),
        format!("h1 {{ background: image-set(\"../{bg}\" 1x); mask: url(#clip); x: url(data:image/png;base64,AA==); y: url(/root.png); z: url(https://example.com/a.png) }}")
    );
    // Each sheet is named by what was written, not what was read.
    let app = written(&output, &manifest, "css/app.css");
    assert_eq!(manifest.get("css/app.css").unwrap(), hashed_name("css/app.css", &digest(app.as_bytes())));
}

#[test]
fn a_changed_image_renames_the_sheets_that_lead_to_it_and_nothing_else() {
    let files = |image: &'static str| {
        [
            ("app.css", "@import \"theme.css\";"),
            ("theme.css", "a { background: url(bg.png) }"),
            ("other.css", "b { color: red }"),
            ("bg.png", image),
            ("app.js", "export {}"),
        ]
    };
    let (source, output) = site("propagate-1", &files("one"));
    let first = build(&source, &output).unwrap();
    let (source, output) = site("propagate-2", &files("one"));
    assert_eq!(build(&source, &output).unwrap(), first, "the same files give the same names");
    let (source, output) = site("propagate-3", &files("two"));
    let second = build(&source, &output).unwrap();
    for name in ["bg.png", "theme.css", "app.css"] {
        assert_ne!(first.get(name), second.get(name), "{name}");
    }
    for name in ["other.css", "app.js"] {
        assert_eq!(first.get(name), second.get(name), "{name}");
    }
}

#[test]
fn a_reference_to_a_file_that_is_not_there_or_above_the_folder_is_an_error() {
    let (source, output) = site("missing", &[("a.css", "a { background: url(gone.png) }")]);
    assert_eq!(
        build(&source, &output),
        Err(AssetError::Missing { sheet: "a.css".into(), reference: "gone.png".into() })
    );
    // `there.png/` is a folder to a browser, and a last `.` or `..` leaves the `/` that is before it.
    for (n, reference) in ["there.png/", "there.png/.", "there.png/./", "there.png/x/..", "there.png/%2e?v=1", "x/../there.png/x/%2E.", ".", "x/.."].into_iter().enumerate() {
        let (source, output) = site(&format!("folder-{n}"), &[("a.css", &format!("a{{background:url({reference})}}")), ("there.png", "x")]);
        assert_eq!(build(&source, &output), Err(AssetError::Missing { sheet: "a.css".into(), reference: reference.into() }));
    }
    let (source, output) = site("outside", &[("css/a.css", "a { background: url(../../up.png) }")]);
    assert_eq!(
        build(&source, &output),
        Err(AssetError::Outside { sheet: "css/a.css".into(), reference: "../../up.png".into() })
    );
    let (source, output) = site("percent", &[("a.css", "a { background: url(b%2.png) }")]);
    assert_eq!(
        build(&source, &output),
        Err(AssetError::BadReference { sheet: "a.css".into(), reference: "b%2.png".into() })
    );
    // Nothing was written.
    assert!(!output.join(MANIFEST).exists());
}

#[test]
fn a_percent_escape_in_a_reference_is_decoded() {
    let (source, output) = site("decoded", &[("a.css", "a { background: url(b%2Dc.png) }"), ("b-c.png", "x")]);
    let manifest = build(&source, &output).unwrap();
    let image = manifest.get("b-c.png").unwrap();
    assert_eq!(written(&output, &manifest, "a.css"), format!("a {{ background: url(\"{image}\") }}"));
}

#[test]
fn sheets_that_import_each_other_in_a_circle_are_an_error() {
    let (source, output) = site(
        "circle",
        &[("a.css", "@import \"b.css\";"), ("b.css", "@import \"c.css\";"), ("c.css", "@import \"a.css\";")],
    );
    assert_eq!(
        build(&source, &output),
        Err(AssetError::Circle { sheets: vec!["a.css".into(), "b.css".into(), "c.css".into(), "a.css".into()] })
    );
    let (source, output) = site("self", &[("a.css", "a { cursor: url(a.css) }")]);
    assert_eq!(build(&source, &output), Err(AssetError::Circle { sheets: vec!["a.css".into(), "a.css".into()] }));
}

#[test]
fn a_name_needing_escape_or_overlapping_folders_are_refused() {
    let (source, output) = site("space", &[("my photo.png", "x")]);
    assert_eq!(build(&source, &output), Err(AssetError::BadPath { path: "my photo.png".into() }));
    let (source, _) = site("overlap", &[("a.png", "x")]);
    assert_eq!(build(&source, &source.join("out")), Err(AssetError::Overlap));
    assert_eq!(build(&source, source.parent().unwrap()), Err(AssetError::Overlap));
    assert_eq!(build(&source, &source), Err(AssetError::Overlap));
    assert!(plain_path("a/b-c_d~e.f"));
    for path in ["", "/a", "a//b", "a/./b", "a/../b", "a b", "a%20b", "a?b", "é"] {
        assert!(!plain_path(path), "{path:?}");
    }
}

#[test]
fn dotfiles_are_left_out_and_a_linked_folder_is_refused() {
    let (source, output) = site("dot", &[("a.png", "x"), (".env", "SECRET=1"), (".git/config", "x")]);
    let manifest = build(&source, &output).unwrap();
    assert_eq!(manifest.iter().map(|(name, _)| name).collect::<Vec<_>>(), ["a.png"]);
    let (source, output) = site("linked", &[("a/b.png", "x")]);
    make_folder_link(&source.join("a"), &source.join("loop"));
    assert_eq!(build(&source, &output), Err(AssetError::LinkedFolder { path: "loop".into() }));
}

#[cfg(unix)]
#[test]
fn a_file_that_is_a_link_is_refused_and_nothing_is_written() {
    for target in ["../outside.txt", ".env", "a.png"] {
        let (source, output) = site("file-link", &[("a.png", "x"), (".env", "SECRET=1")]);
        fs::write(source.join("../outside.txt"), "private").unwrap();
        std::os::unix::fs::symlink(target, source.join("b.txt")).unwrap();
        assert!(build(&source, &output).is_err(), "{target}");
        assert!(!output.join(MANIFEST).exists(), "{target}");
    }
}

/// Makes `link` a folder that leads to `target`. On Unix a symbolic link; on Windows a junction
/// (`mklink /J`), because a symbolic link needs a privilege there that a test can't count on, and a
/// junction needs none.
fn make_folder_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let made = std::process::Command::new("cmd").arg("/C").arg("mklink").arg("/J").arg(link).arg(target).output().unwrap();
        assert!(made.status.success(), "mklink /J failed: {}", String::from_utf8_lossy(&made.stdout));
    }
}

#[test]
fn the_manifest_is_written_and_read_back() {
    let (source, output) = site("manifest", &[("app.js", "export {}"), ("a/b.png", "x")]);
    let manifest = build(&source, &output).unwrap();
    assert_eq!(manifest.len(), 2);
    assert_eq!(Manifest::read(&output.join(MANIFEST)).unwrap(), manifest);
    let js = manifest.get("app.js").unwrap();
    assert_eq!(
        fs::read_to_string(output.join(MANIFEST)).unwrap(),
        format!("{{\"a/b.png\":\"{}\",\"app.js\":\"{js}\"}}", manifest.get("a/b.png").unwrap())
    );
    // Earlier builds are kept.
    fs::write(source.join("app.js"), "export const x = 1").unwrap();
    let next = build(&source, &output).unwrap();
    assert!(output.join(js).exists() && output.join(next.get("app.js").unwrap()).exists());
    assert!(!fs::read_dir(&output).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().ends_with(".partial")));
    for bad in ["[]", "{\"a\":1}", "{\"../a\":\"a\"}", "{\"a\":\"/a\"}", "nope"] {
        assert!(matches!(Manifest::from_json(bad), Err(AssetError::BadManifest { .. })), "{bad}");
    }
}

#[test]
fn urls_and_the_import_map_name_the_hashed_files_under_the_prefix() {
    for prefix in ["", "/assets", "/static/v1.2-rc_1~preview"] {
        assert!(plain_prefix(prefix), "refused {prefix:?}");
    }
    for prefix in ["assets", "/", "//assets", "/assets/", "/assets//icons", "/assets/./icons", "/assets/../icons", "/a b"] {
        assert!(!plain_prefix(prefix), "accepted {prefix:?}");
    }

    let manifest = Manifest::from_json(
        r#"{"app.js":"app.1.js","lib/util.mjs":"lib/util.2.mjs","a.css":"a.3.css","d.json":"d.4.json","bg.png":"bg.5.png"}"#,
    )
    .unwrap();
    assert_eq!(manifest.url("/assets", "app.js").as_deref(), Some("/assets/app.1.js"));
    assert_eq!(manifest.url("", "bg.png").as_deref(), Some("/bg.5.png"));
    assert_eq!(manifest.url("/assets", "gone.js"), None);
    for prefix in ["assets", "/assets/", "/a b", "/a\"b", "/</script>"] {
        assert_eq!(manifest.url(prefix, "app.js"), None, "{prefix}");
        assert_eq!(manifest.import_map(prefix), None, "{prefix}");
    }
    assert_eq!(
        manifest.import_map("/assets").unwrap(),
        r#"{"imports":{"/assets/a.css":"/assets/a.3.css","/assets/app.js":"/assets/app.1.js","/assets/d.json":"/assets/d.4.json","/assets/lib/util.mjs":"/assets/lib/util.2.mjs"}}"#
    );
}

#[test]
fn the_import_map_keeps_the_case_of_module_paths() {
    let manifest = Manifest::from_json(
        r#"{"lib/Util.JS":"lib/Util.1.JS","data.Json":"data.2.Json","icon.PNG":"icon.3.PNG"}"#,
    )
    .unwrap();
    assert_eq!(
        manifest.import_map("/assets").unwrap(),
        r#"{"imports":{"/assets/data.Json":"/assets/data.2.Json","/assets/lib/Util.JS":"/assets/lib/Util.1.JS"}}"#
    );
}

#[test]
fn a_rewritten_reference_is_quoted_and_escaped() {
    assert_eq!(css::quoted("a.png?x=\"1\"\\"), r#""a.png?x=\"1\"\\""#);
    assert_eq!(css::quoted("a\nb"), "\"a\\a b\"");
    let (source, output) = site("quote", &[("a.css", "a { background: url(\"b.png?q=a\\\"b\") }"), ("b.png", "x")]);
    let manifest = build(&source, &output).unwrap();
    let image = manifest.get("b.png").unwrap();
    assert_eq!(written(&output, &manifest, "a.css"), format!("a {{ background: url(\"{image}?q=a\\\"b\") }}"));
    assert_eq!(named(&written(&output, &manifest, "a.css")), [format!("{image}?q=a\"b")]);
}

/// `sheet` minified, as text.
fn minified(sheet: &str) -> String {
    String::from_utf8(css::minify(sheet.as_bytes()).expect("minified")).unwrap()
}

#[test]
fn minifying_takes_out_comments_and_whitespace_a_browser_does_not_need() {
    assert_eq!(
        minified("/* header */\n.a ,\n.b > .c {\n  color : red ;\n  margin: 0 auto;\n}\n\n@media screen and (min-width: 600px) {\n  .a { display: none; }\n}\n"),
        ".a,.b > .c{color :red;margin:0 auto}@media screen and (min-width:600px){.a{display:none}}"
    );
    assert_eq!(minified("a { b: c; ; }"), "a{b:c;}");
    assert_eq!(minified("a{b:calc( 1px + 2px );c:rgb( 1 , 2 , 3 )}"), "a{b:calc(1px + 2px);c:rgb(1,2,3)}");
    assert_eq!(minified("a[ x = \"y\" ] { }"), "a[x = \"y\"]{}");
    assert_eq!(minified("  \n\t "), "");
}

#[test]
fn minifying_keeps_every_space_that_means_something() {
    for sheet in [
        "a :hover{}",
        "a b{}",
        "a .b #c [d]{}",
        "@media screen and (color){}",
        "a{margin:1px -2px}",
        "a{width:calc(100% - 2px)}",
        "a{grid-area:1 / 2}",
        "a{color:red !important}",
        "a{content:\"  two  spaces  \"}",
        "@import url(a.css) screen;",
        "a{--x:  a   b  }",
    ] {
        let got = minified(sheet);
        let spaces = |s: &str| s.split(' ').filter(|w| !w.is_empty()).map(str::to_owned).collect::<Vec<_>>();
        assert!(
            got.contains(' ') || !sheet.trim().contains(' '),
            "{sheet:?} lost all its spaces: {got:?}"
        );
        if !sheet.contains('"') && !sheet.contains("--x") {
            assert_eq!(spaces(&got), spaces(sheet), "{sheet:?} gave {got:?}");
        }
    }
    assert_eq!(minified("a{content:\"  two  spaces  \"}"), "a{content:\"  two  spaces  \"}");
}

#[test]
fn what_a_browser_keeps_as_written_is_kept_as_written() {
    // A custom property's value, which a script reads as it was written.
    assert_eq!(minified("a { --x :  a   b  ; color : red }"), "a{--x :  a   b;color :red}");
    assert_eq!(minified("a { --y : { c : d } ; e : f }"), "a{--y : { c : d };e :f}");
    // A declaration that waits for var(), env() or attr().
    assert_eq!(minified("a { color : var( --x , red ) ; b : c }"), "a{color : var( --x , red );b :c}");
    assert_eq!(minified("a { margin : env( safe-area-inset-top , 0 ) }"), "a{margin : env( safe-area-inset-top , 0 )}");
    // The condition of @supports, but not its block.
    assert_eq!(
        minified("@supports (display : grid) and (not (x : y)) { a { b : c } }"),
        "@supports (display : grid) and (not (x : y)){a{b :c}}"
    );
    // Inside a nested rule too.
    assert_eq!(minified(".a { & .b { --z :  1  2 } }"), ".a{& .b{--z :  1  2}}");
}

#[test]
fn a_comment_between_tokens_that_would_run_together_stays_as_an_empty_one() {
    assert_eq!(minified("a/* x */b{}"), "a/**/b{}");
    assert_eq!(minified("a{margin:1px/* x */2px}"), "a{margin:1px/**/2px}");
    assert_eq!(minified("a{margin:1px/* x */-2px}"), "a{margin:1px/**/-2px}");
    // Where they stay apart anyway, it goes.
    assert_eq!(minified("a/* x */.b{}"), "a.b{}");
    assert_eq!(minified("a{color:red/* x */!important}"), "a{color:red!important}");
}

#[test]
fn license_comments_a_byte_order_mark_and_charset_are_kept() {
    assert_eq!(minified("/*! MIT */\n/* gone */\na { }\n/*! end */"), "/*! MIT */a{}/*! end */");
    assert_eq!(minified("\u{feff} a { }"), "\u{feff}a{}");
    assert_eq!(minified("@charset \"utf-8\";\na { }"), "@charset \"utf-8\";a{}");
    // Whitespace before it makes it no charset rule, and that stays so.
    assert_eq!(minified("\n@charset \"utf-8\";"), " @charset \"utf-8\";");
}

#[test]
fn a_sheet_with_a_broken_string_or_url_is_left_as_it_is() {
    assert_eq!(css::minify(b"a { content: \"cut\n; } b { c: d }"), None);
    assert_eq!(css::minify(b"a { background: url(a b) } c { d: e }"), None);
    // A backslash before a newline escapes nothing; without the newline it
    // would escape the `}`.
    assert_eq!(css::minify(b"a{b:c\\\n}"), None);
}

#[test]
fn a_space_after_a_colon_in_a_selector_stays() {
    // `a: first-child` is no selector, so `:is()` drops it; `a:first-child` is one.
    assert_eq!(minified(":is(.safe, a: first-child){x:y}"), ":is(.safe,a: first-child){x:y}");
    assert_eq!(minified(".card { & a: hover { b : c } }"), ".card{& a: hover{b :c}}");
    // In a declaration and in an at-rule's condition it means nothing.
    assert_eq!(minified("@media (min-width: 1px) { a { b: c } }"), "@media (min-width:1px){a{b:c}}");
}

#[test]
fn an_escaped_custom_property_name_is_kept_as_written_too() {
    assert_eq!(minified(":root{\\2d\\2d mode: left   right}"), ":root{\\2d\\2d mode: left   right}");
}

#[test]
fn a_comment_before_charset_keeps_it_from_being_a_charset_rule() {
    assert_eq!(minified("/*c*/@charset \"utf-8\";a{}"), " @charset \"utf-8\";a{}");
    assert_eq!(minified("@charset \"utf-8\";a{}"), "@charset \"utf-8\";a{}");
}

#[test]
fn many_byte_order_marks_and_many_var_rules_are_read_in_one_pass() {
    assert_eq!(minified("\u{feff}\u{feff} a { }"), "\u{feff}\u{feff}a{}");
    // One pass takes a fraction of a second; a pass for each rule takes minutes. The bound lies far from both, so a
    // busy machine does not fail it. The work is done on a thread of its own, which nobody waits for past the bound:
    // code that is too slow fails here at once, not after its minutes.
    let (done, result) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = done.send(minified(&"a { b : var( --x ) }\n".repeat(100_000)));
    });
    let read = result.recv_timeout(std::time::Duration::from_secs(10)).expect("read in one pass, within 10 seconds");
    assert!(read == "a{b : var( --x )}".repeat(100_000), "the rules are not as written");
}

#[test]
fn a_minified_sheet_is_hashed_as_written_and_names_the_hashed_files() {
    let files = [("a.css", "@import \"b.css\";\n/* note */\nbody {\n  background: url(bg.png);\n}\n"), ("b.css", "p { color: red; }\n"), ("bg.png", "x")];
    let (source, output) = site("minify", &files);
    let manifest = build_with(&source, &output, Options { minify_css: true, ..Options::default() }).unwrap();
    let (b, bg) = (manifest.get("b.css").unwrap(), manifest.get("bg.png").unwrap());
    assert_eq!(written(&output, &manifest, "b.css"), "p{color:red}");
    let a = written(&output, &manifest, "a.css");
    assert_eq!(a, format!("@import \"{b}\";body{{background:url(\"{bg}\")}}"));
    assert_eq!(manifest.get("a.css").unwrap(), hashed_name("a.css", &digest(a.as_bytes())));
    // Without the option, nothing is minified.
    let (source, output) = site("no-minify", &files);
    let plain = build(&source, &output).unwrap();
    assert_eq!(written(&output, &plain, "b.css"), "p { color: red; }\n");
    assert_ne!(plain.get("b.css"), manifest.get("b.css"));
}

/// `script` minified, as text.
fn js_minified(script: &str) -> String {
    String::from_utf8(js::minify(script.as_bytes()).expect("minified")).unwrap()
}

#[test]
fn a_script_loses_comments_and_the_whitespace_between_its_tokens() {
    assert_eq!(
        js_minified("// note\nimport { a } from \"./a.js\";\n/* block */\nexport function f ( x , y ) {\n    return x + y ;\n}\n"),
        "import{a}from\"./a.js\";export function f(x,y){return x+y;}"
    );
    assert_eq!(js_minified("const s = `a  ${ b + 1 }  c`;"), "const s=`a  ${b+1}  c`;");
    assert_eq!(js_minified("x = 'it\\'s  here' ;"), "x='it\\'s  here';");
    assert_eq!(js_minified("  \n// only a comment\n"), "");
}

#[test]
fn a_space_that_keeps_tokens_apart_stays() {
    for (script, want) in [
        ("a + +b", "a+ +b"),
        ("a - -b", "a- -b"),
        ("a + ++b", "a+ ++b"),
        ("1 .toString()", "1 .toString()"),
        ("x = a / /re/.source", "x=a/ /re/.source"),
        ("typeof x === 'y'", "typeof x==='y'"),
        ("a = b ? .5 : 1", "a=b? .5:1"),
        ("let x = y in z", "let x=y in z"),
        ("a < !b", "a< !b"),
        ("a-- > b", "a-- >b"),
        ("x = a ** -b", "x=a**-b"),
        // What follows a number may not be a name, and names after a regular expression are its flags.
        ("1. in x", "1. in x"),
        ("/a/ in x", "/a/ in x"),
        ("'a' in x", "'a'in x"),
    ] {
        assert_eq!(js_minified(script), want, "{script}");
    }
}

#[test]
fn a_line_end_stays_where_a_semicolon_could_be_inserted() {
    // `return` ends at the line end: the value is not returned.
    assert_eq!(js_minified("function f() {\n  return\n  1\n}"), "function f(){return\n1}");
    // Each line is a statement of its own.
    assert_eq!(js_minified("let a = 1\nlet b = 2\na\n++b\n"), "let a=1\nlet b=2\na\n++b");
    // A block comment with a line end in it counts as one.
    assert_eq!(js_minified("a /*\n*/ b"), "a\nb");
    // Where none could be, it goes.
    assert_eq!(js_minified("f(\n  a,\n  b\n)\n{\n  x\n}\n"), "f(a,b)\n{x}");
}

#[test]
fn a_slash_is_read_as_the_grammar_reads_it() {
    // Division after a value, a regular expression where an expression starts.
    assert_eq!(js_minified("x = a / b / c"), "x=a/b/c");
    assert_eq!(js_minified("x = ( a ) / 2"), "x=(a)/2");
    assert_eq!(js_minified("x = y[ 0 ] / 2"), "x=y[0]/2");
    assert_eq!(js_minified("x = [ /a b/g , / c/ ]"), "x=[/a b/g,/ c/]");
    assert_eq!(js_minified("if ( a ) / b /.test( c )"), "if(a)/ b /.test(c)");
    assert_eq!(js_minified("return / [/] x /"), "return/ [/] x /");
    assert_eq!(js_minified("return\u{a0}/a +b/.test(s)"), "return/a +b/.test(s)");
    // The flags end there too, and the next word is not one of them.
    assert_eq!(js_minified("if(c) return\u{a0}/a/\u{2028}throw /a +b/"), "if(c)return/a/\nthrow/a +b/");
    assert_eq!(js_minified("x = `${ a }` / 2"), "x=`${a}`/2");
    assert_eq!(js_minified("x = a.if ( b ) / 2"), "x=a.if(b)/2");
    assert_eq!(js_minified("x = a.return / 2 / b.of / 3"), "x=a.return/2/b.of/3");
    assert_eq!(js_minified("for await ( const x of y ) / z /.exec( x )"), "for await(const x of y)/ z /.exec(x)");
    // Keywords an expression follows, whose spaces in a regular expression
    // would otherwise be taken for spaces between tokens.
    assert_eq!(js_minified("export default / a b /.source"), "export default/ a b /.source");
    assert_eq!(js_minified("class A extends / a b /.constructor {}"), "class A extends/ a b /.constructor{}");
    for word in ["debugger", "break", "continue"] {
        let script = format!("for (;;) {{ {word}\n/a +b/.test( x ) }}");
        assert_eq!(js_minified(&script), format!("for(;;){{{word}\n/a +b/.test(x)}}"), "{word}");
    }
    // As property names they are values, and a slash after them divides.
    assert_eq!(js_minified("x = a.default / 2 / b.extends / 3"), "x=a.default/2/b.extends/3");
    assert_eq!(js_minified("x = a.b\n/ 2"), "x=a.b\n/2");
}

#[test]
fn a_name_ends_at_any_space_and_any_line_end_of_unicode() {
    for space in "\t\u{b}\u{c} \u{a0}\u{feff}\u{1680}\u{2000}\u{200a}\u{202f}\u{205f}\u{3000}".chars() {
        assert_eq!(js_minified(&format!("return{space}/a  b/{space}in{space}c")), "return/a  b/ in c", "{space:?}");
    }
    for end in ['\n', '\r', '\u{2028}', '\u{2029}'] {
        assert_eq!(js_minified(&format!("return{end}/a  b/g{end}c")), "return\n/a  b/g\nc", "{end:?}");
    }
    // Characters beside them are part of a name.
    assert_eq!(js_minified("\u{e9} in \u{200c}\u{3001}"), "\u{e9} in \u{200c}\u{3001}");
}

#[test]
fn a_script_that_cannot_be_read_with_certainty_is_left_as_it_is() {
    for script in [
        // A slash after `}`, after `++` or after a word that is a keyword only
        // in some places could start either.
        "function f() {}\n/ x /.test(y)",
        "a++ / 2",
        "of / 2",
        "yield / x /",
        // At the start of a line, where the line before may have ended a
        // statement: here each is a regular expression.
        "var a\n/x  y/.test(z)",
        "for (;;) { break a\n/x  y/.test(z) }",
        "import 'a'\n/x  y/.test(z)",
        // HTML-like comments, in scripts.
        "x = 1 <!-- y\n",
        "\n--> comment\n",
        // Strings, templates, comments and regular expressions that never end.
        "x = 'open",
        "x = `open ${ y }",
        "x = 1 /* open",
        "x = / open",
        // Brackets that do not match.
        "f(a]",
        "}",
    ] {
        assert_eq!(js::minify(script.as_bytes()), None, "{script:?}");
    }
}

#[test]
fn a_license_comment_and_a_hashbang_are_kept() {
    assert_eq!(js_minified("#!/usr/bin/env node\n/*! MIT */\n// gone\nrun ( )\n"), "#!/usr/bin/env node\n/*! MIT */run()");
    assert_eq!(js_minified("a\n/*! keep */\nb"), "a\n/*! keep */b");
    // The hashbang line ends, whatever follows it.
    assert_eq!(js_minified("#!/usr/bin/env node\n;run()"), "#!/usr/bin/env node\n;run()");
}

#[test]
fn private_names_escapes_and_numbers_are_whole_tokens() {
    assert_eq!(js_minified("class A { #x = 1 ; m ( ) { return this . #x } }"), "class A{#x=1;m(){return this.#x}}");
    assert_eq!(js_minified("var \\u0061b = 1_000n + 0x1F + .5e-3"), "var \\u0061b=1_000n+0x1F+.5e-3");
    assert_eq!(js_minified("a ?. b ?? c"), "a?.b??c");
    // An escape in braces is part of the name, first in it or not.
    assert_eq!(js_minified("\\u{61} in b\\u{63} in d"), "\\u{61} in b\\u{63} in d");
    assert_eq!(js_minified("this . #\\u{61}b in c"), "this.#\\u{61}b in c");
}

#[test]
fn a_minified_script_is_hashed_as_written() {
    let files = [("app.js", "import { x } from './util.js' ;\nconsole.log( x )\n"), ("util.js", "export const x = 1 ;\n"), ("data.json", "{ \"a\" : 1 }")];
    let (source, output) = site("minify-js", &files);
    let manifest = build_with(&source, &output, Options { minify_js: true, ..Options::default() }).unwrap();
    let app = written(&output, &manifest, "app.js");
    assert_eq!(app, "import{x}from'./util.js';console.log(x)");
    assert_eq!(manifest.get("app.js").unwrap(), hashed_name("app.js", &digest(app.as_bytes())));
    assert_eq!(written(&output, &manifest, "data.json"), "{ \"a\" : 1 }", "only scripts");
    let (source, output) = site("no-minify-js", &files);
    let plain = build(&source, &output).unwrap();
    assert_eq!(written(&output, &plain, "util.js"), "export const x = 1 ;\n");
}

/// A picture of gradients, `width` × `height`, as a PNG or JPEG file.
fn picture_file(width: u32, height: u32, format: Format) -> Vec<u8> {
    let pixels = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| [(x * 255 / width) as u8, (y * 255 / height) as u8, 128, 255])
        .collect();
    let picture = image::Image::new(width, height, pixels).unwrap();
    match format {
        Format::Png => image::png::encode(&picture),
        Format::Jpeg => image::jpeg::encode(&picture, 90).unwrap(),
        Format::Gif => unreachable!(),
    }
}

/// A source folder with these files in it, and an empty output folder.
fn site_of_bytes(name: &str, files: &[(&str, Vec<u8>)]) -> (PathBuf, PathBuf) {
    let (source, output) = site(name, &[]);
    for (path, bytes) in files {
        let path = source.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    (source, output)
}

fn widths(list: &[u32]) -> Options {
    Options { image_widths: list.to_vec(), ..Options::default() }
}

/// The size of the picture `build` wrote for `name`.
fn size_written(output: &Path, manifest: &Manifest, name: &str) -> (u32, u32) {
    let (_, picture) = image::decode(&fs::read(output.join(manifest.get(name).unwrap())).unwrap()).unwrap();
    (picture.width(), picture.height())
}

#[test]
fn a_picture_is_written_at_each_width_below_its_own_and_srcset_lists_them_all() {
    let (source, output) = site_of_bytes(
        "widths",
        &[("img/photo.jpg", picture_file(40, 30, Format::Jpeg)), ("icon.png", picture_file(20, 20, Format::Png))],
    );
    let manifest = build_with(&source, &output, widths(&[30, 10, 20, 100, 20])).unwrap();
    let names: Vec<&str> = manifest.iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        [
            "icon.10w.png",
            "icon.20w.png",
            "icon.png",
            "img/photo.10w.jpg",
            "img/photo.20w.jpg",
            "img/photo.30w.jpg",
            "img/photo.40w.jpg",
            "img/photo.jpg"
        ]
    );
    assert_eq!(size_written(&output, &manifest, "img/photo.10w.jpg"), (10, 8));
    assert_eq!(size_written(&output, &manifest, "img/photo.30w.jpg"), (30, 23));
    assert_eq!(size_written(&output, &manifest, "icon.10w.png"), (10, 10));
    // A picture at its own width is the picture itself: no copy.
    assert_eq!(manifest.get("img/photo.40w.jpg"), manifest.get("img/photo.jpg"));
    assert_eq!(fs::read(output.join(manifest.get("img/photo.jpg").unwrap())).unwrap(), picture_file(40, 30, Format::Jpeg));
    let hashed = |name: &str| manifest.get(name).unwrap().to_owned();
    assert_eq!(
        manifest.srcset("/assets", "img/photo.jpg").unwrap(),
        format!(
            "/assets/{} 10w, /assets/{} 20w, /assets/{} 30w, /assets/{} 40w",
            hashed("img/photo.10w.jpg"),
            hashed("img/photo.20w.jpg"),
            hashed("img/photo.30w.jpg"),
            hashed("img/photo.jpg")
        )
    );
    assert_eq!(manifest.srcset("", "icon.png").unwrap(), format!("/{} 10w, /{} 20w", hashed("icon.10w.png"), hashed("icon.png")));
    assert_eq!(manifest.srcset("/assets", "missing.png"), None);
    // Read back from its JSON, the manifest gives the same srcset.
    let read = Manifest::from_json(&manifest.to_json()).unwrap();
    assert_eq!(read.srcset("/a", "img/photo.jpg"), manifest.srcset("/a", "img/photo.jpg"));
}

#[test]
fn smaller_copies_are_named_by_their_content_and_the_same_site_gives_the_same_names() {
    let files = [("a.jpg", picture_file(64, 48, Format::Jpeg)), ("b.png", picture_file(33, 17, Format::Png))];
    let (source, output) = site_of_bytes("same", &files);
    let first = build_with(&source, &output, widths(&[16, 32])).unwrap();
    let second = build_with(&source, &output, widths(&[16, 32])).unwrap();
    assert_eq!(first, second);
    let copy = first.get("a.16w.jpg").unwrap();
    let bytes = fs::read(output.join(copy)).unwrap();
    assert_eq!(copy, hashed_name("a.16w.jpg", &digest(&bytes)));
    // A lower quality gives smaller JPEG copies, and the same PNG copies.
    let (source, low_out) = site_of_bytes("low", &files);
    let low = build_with(&source, &low_out, Options { jpeg_quality: 20, ..widths(&[16, 32]) }).unwrap();
    let size = |out: &Path, m: &Manifest, name: &str| fs::read(out.join(m.get(name).unwrap())).unwrap().len();
    assert!(size(&low_out, &low, "a.32w.jpg") < size(&output, &first, "a.32w.jpg"));
    assert_eq!(low.get("b.16w.png"), first.get("b.16w.png"));
}

#[test]
fn a_sheet_may_name_a_smaller_copy() {
    let (source, output) = site_of_bytes(
        "sheet",
        &[("img/bg.png", picture_file(50, 10, Format::Png)), ("app.css", b"a{background:url(img/bg.25w.png)}".to_vec())],
    );
    let manifest = build_with(&source, &output, widths(&[25])).unwrap();
    assert_eq!(written(&output, &manifest, "app.css"), format!("a{{background:url(\"{}\")}}", manifest.get("img/bg.25w.png").unwrap()));
}

#[test]
fn a_picture_that_cannot_be_read_as_a_browser_reads_it_is_left_as_it_is() {
    // An animated PNG: its chunk acTL makes it unsupported.
    let mut animated = picture_file(30, 30, Format::Png);
    let actl = [0, 0, 0, 8, b'a', b'c', b'T', b'L', 0, 0, 0, 1, 0, 0, 0, 0];
    let mut chunk = actl.to_vec();
    chunk.extend_from_slice(&compress_crc(&actl[4..]).to_be_bytes());
    animated.splice(33..33, chunk);
    // A PNG named .jpg.
    let misnamed = picture_file(30, 30, Format::Png);
    let (source, output) = site_of_bytes("left", &[("anim.png", animated.clone()), ("real.jpg", misnamed)]);
    let manifest = build_with(&source, &output, widths(&[10])).unwrap();
    let names: Vec<&str> = manifest.iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["anim.png", "real.jpg"]);
    assert_eq!(fs::read(output.join(manifest.get("anim.png").unwrap())).unwrap(), animated);
    assert_eq!(manifest.srcset("", "anim.png"), None);
}

/// The CRC-32 of a PNG chunk's type and data.
fn compress_crc(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 == 1 { 0xEDB8_8320 ^ (crc >> 1) } else { crc >> 1 };
        }
    }
    !crc
}

#[test]
fn a_damaged_picture_or_a_copy_whose_name_is_taken_is_an_error_and_nothing_is_written() {
    let mut damaged = picture_file(30, 30, Format::Jpeg);
    damaged.truncate(damaged.len() - 40);
    let (source, output) = site_of_bytes("damaged", &[("broken.jpg", damaged.clone())]);
    assert!(matches!(build_with(&source, &output, widths(&[10])), Err(AssetError::Image { path, .. }) if path == "broken.jpg"));
    // With no widths, pictures are not read, and the file is copied as it is.
    assert!(build_with(&source, &output, Options::default()).is_ok());
    let (source, output) = site_of_bytes(
        "clash",
        &[("p.png", picture_file(40, 10, Format::Png)), ("p.20w.png", picture_file(20, 5, Format::Png))],
    );
    assert_eq!(build_with(&source, &output, widths(&[20])), Err(AssetError::Clash { path: "p.20w.png".to_owned() }));
    assert!(!output.join(MANIFEST).exists());
    // The name of a picture at its own width is taken too.
    let (source, output) = site_of_bytes(
        "own",
        &[("p.png", picture_file(40, 10, Format::Png)), ("p.40w.png", picture_file(20, 5, Format::Png))],
    );
    assert_eq!(build_with(&source, &output, widths(&[20])), Err(AssetError::Clash { path: "p.40w.png".to_owned() }));
}

#[test]
fn srcset_takes_only_names_with_a_plain_width() {
    let manifest = Manifest::from_json(
        r#"{"a.jpg":"a.1.jpg","a.10w.jpg":"a.10w.2.jpg","a.010w.jpg":"x.jpg","a.w.jpg":"y.jpg","a.10x.jpg":"z.jpg",
            "a.b.10w.jpg":"q.jpg","a.10w.png":"r.png","ab.10w.jpg":"s.jpg","LICENSE":"LICENSE.1",
            "a.9w.jpg":"a.9w.3.jpg","a.100w.jpg":"a.100w.4.jpg"}"#,
    )
    .unwrap();
    // Smallest first by number, not by name: 9, 10, 100.
    assert_eq!(manifest.srcset("", "a.jpg").unwrap(), "/a.9w.3.jpg 9w, /a.10w.2.jpg 10w, /a.100w.4.jpg 100w");
    assert_eq!(manifest.srcset("", "LICENSE"), None);
    assert_eq!(width_name("img/a.b.jpg", 5), "img/a.b.5w.jpg");
}

#[test]
fn a_very_long_chain_of_imports_is_followed_and_a_circle_at_its_end_is_named() {
    let chain = 100_000;
    let mut files: BTreeMap<String, Vec<u8>> =
        (0..chain).map(|at| (format!("{at}.css"), format!("@import \"{}.css\";", at + 1).into_bytes())).collect();
    files.insert(format!("{chain}.css"), Vec::new());
    assert_eq!(crate::hash_all(&files, &Options::default()).unwrap().len(), chain + 1);
    files.insert(format!("{chain}.css"), format!("@import \"{}.css\";", chain - 1).into_bytes());
    let Err(AssetError::Circle { sheets }) = crate::hash_all(&files, &Options::default()) else { panic!("no circle") };
    assert_eq!(sheets, [format!("{}.css", chain - 1), format!("{chain}.css"), format!("{}.css", chain - 1)]);
}

/// A reader that goes, or a disk that is full, once it has this many bytes. With `late` it only says so at the flush.
struct Ends {
    left: usize,
    kind: ErrorKind,
    late: bool,
    got: Vec<u8>,
    over: bool,
}

impl Write for Ends {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        assert!(!self.over, "written to after it failed");
        let n = buf.len().min(self.left - self.got.len());
        if n == 0 && !self.late {
            self.over = true;
            return Err(self.kind.into());
        }
        self.got.extend_from_slice(&buf[..n]);
        Ok(if self.late { buf.len() } else { n })
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if self.late { Err(self.kind.into()) } else { Ok(()) }
    }
}

#[test]
fn the_names_are_printed_a_file_a_line_and_only_a_reader_that_has_gone_is_no_error() {
    let manifest = Manifest::from_json(r#"{"a.css": "a.1111111111111111.css", "b.js": "b.2222222222222222.js"}"#).unwrap();
    let whole = b"a.css a.1111111111111111.css\nb.js b.2222222222222222.js\n";
    let mut out = Vec::new();
    manifest.print(&mut out).unwrap();
    assert_eq!(out, whole);
    for left in 0..whole.len() {
        for late in [false, true] {
            let mut gone = Ends { left, kind: ErrorKind::BrokenPipe, late, got: Vec::new(), over: false };
            assert!(manifest.print(&mut gone).is_ok(), "gone after {left} bytes");
            assert_eq!(gone.got, whole[..left]);
            let mut full = Ends { left, kind: ErrorKind::StorageFull, late, got: Vec::new(), over: false };
            assert_eq!(manifest.print(&mut full).unwrap_err().kind(), ErrorKind::StorageFull, "full after {left} bytes");
        }
    }
}
