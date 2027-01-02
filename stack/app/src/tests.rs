// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Cursor, Read, Write};
use std::path::PathBuf;

use http::request::{parse, Parsed};
use http::router::Found;

use crate::args::{self, Command};
use crate::doctor::{self, Answer, Ask, State, System};
use crate::{complete, package, page, run, template, watch};

mod deb;
mod msi;
mod rpm;

/// A fresh empty folder under the system's temporary folder.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("app-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn parsed(line: &str) -> Result<Command, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    args::parse(&words)
}

#[test]
fn a_command_line_means_one_command_or_is_refused() {
    assert_eq!(parsed(""), Ok(Command::Help));
    assert_eq!(parsed("help"), Ok(Command::Help));
    assert_eq!(parsed("doctor"), Ok(Command::Doctor));
    assert_eq!(parsed("new shop"), Ok(Command::New { name: "shop".into() }));
    assert_eq!(parsed("serve"), Ok(Command::Serve { dir: ".".into(), port: args::DEFAULT_PORT }));
    assert_eq!(parsed("serve shop --port 9000"), Ok(Command::Serve { dir: "shop".into(), port: 9000 }));
    assert_eq!(parsed("serve --port 1 shop"), Ok(Command::Serve { dir: "shop".into(), port: 1 }));
    assert_eq!(parsed("serve --port 65535"), Ok(Command::Serve { dir: ".".into(), port: 65535 }));
    assert_eq!(parsed("bundle"), Ok(Command::Bundle { dir: ".".into(), out: None }));
    assert_eq!(parsed("bundle shop --out site"), Ok(Command::Bundle { dir: "shop".into(), out: Some("site".into()) }));
    assert_eq!(parsed("completions fish"), Ok(Command::Completions { shell: complete::Shell::Fish }));
    for refused in [
        "completions",
        "completions tcsh",
        "completions bash zsh",
        "build",
        "help me",
        "doctor shop",
        "doctor --fix",
        "new",
        "new --force",
        "new shop extra",
        "serve --port",
        "serve --port 0",
        "serve --port 65536",
        "serve --port -1",
        "serve --port 80x",
        "serve --port 1 --port 2",
        "serve a b",
        "serve --out x",
        "bundle --out",
        "bundle --out a --out b",
        "bundle a b",
        "bundle --port 1",
    ] {
        assert!(parsed(refused).is_err(), "{refused:?} was taken");
    }
}

#[test]
fn only_plain_lowercase_names_are_valid() {
    for good in ["a", "shop", "my-shop", "app2", "a-b-c", &"a".repeat(template::MAX_NAME)] {
        assert!(template::valid_name(good), "{good:?}");
        assert!(template::files(good).is_some(), "{good:?}");
    }
    for bad in ["", "Shop", "2app", "-shop", "shop-", "my_shop", "my shop", "../x", "a/b", ".", "é", "<b>", &"a".repeat(template::MAX_NAME + 1)] {
        assert!(!template::valid_name(bad), "{bad:?}");
        assert!(template::files(bad).is_none(), "{bad:?}");
    }
}

/// The page shows its button while the scripts still load: a click then would be lost.
#[test]
fn the_starter_button_can_be_pressed_only_once_its_script_listens() {
    let files = template::files("shop").unwrap();
    let text = |name: &str| files.iter().find(|(path, _)| *path == name).unwrap().1.as_str();
    assert!(text("index.html").contains("<button id=\"count\" type=\"button\" disabled>"));
    let script = text("assets/app.js");
    assert!(script.find("button.addEventListener(\"click\"").unwrap() < script.find("button.disabled = false;").unwrap());
}

#[test]
fn new_refuses_a_bad_name_or_an_existing_folder_and_writes_nothing() {
    let parent = folder("new-refuses");
    assert!(run::create(&parent, "../escape").is_err());
    assert!(run::create(&parent, "Bad").is_err());
    assert_eq!(fs::read_dir(&parent).unwrap().count(), 0, "a refused name wrote something");
    fs::create_dir(parent.join("taken")).unwrap();
    fs::write(parent.join("taken/notes.txt"), "mine").unwrap();
    let error = run::create(&parent, "taken").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(parent.join("taken/notes.txt")).unwrap(), "mine");
    assert_eq!(fs::read_dir(parent.join("taken")).unwrap().count(), 1);
}

#[test]
fn a_new_app_bundles_cleanly_with_its_pages_on_the_hashed_assets() {
    let parent = folder("new-bundles");
    let app = run::create(&parent, "shop").unwrap();
    for (path, _) in template::files("shop").unwrap() {
        assert!(app.join(path).is_file(), "{path} was not written");
    }
    let bundled = run::bundle(&app, None).unwrap();
    assert_eq!(bundled.out, fs::canonicalize(app.join(args::DEFAULT_OUT)).unwrap());
    assert_eq!(bundled.pages, ["index.html"]);
    let html = fs::read_to_string(bundled.out.join("index.html")).unwrap();
    for name in ["style.css", "app.js", "label.js"] {
        let hashed = bundled.manifest.get(name).unwrap();
        assert_ne!(hashed, name);
        assert!(bundled.out.join("assets").join(hashed).is_file(), "{hashed} is missing");
        if name != "label.js" {
            assert!(html.contains(&format!("\"assets/{hashed}\"")), "{name} is not pointed at {hashed}:\n{html}");
        }
        assert!(!html.contains(&format!("\"assets/{name}\"")), "{name} is still named as it was");
    }
    // The style sheet is minified, and reads the same.
    let source = fs::read_to_string(app.join("assets/style.css")).unwrap();
    let sheet = fs::read_to_string(bundled.out.join("assets").join(bundled.manifest.get("style.css").unwrap())).unwrap();
    assert!(sheet.len() < source.len() && !sheet.contains('\n'), "not minified:\n{sheet}");
    assert_eq!(assets::css::minify(source.as_bytes()).as_deref(), Some(sheet.as_bytes()));
    // So are the scripts.
    for name in ["app.js", "label.js"] {
        let source = fs::read(app.join("assets").join(name)).unwrap();
        let script = fs::read(bundled.out.join("assets").join(bundled.manifest.get(name).unwrap())).unwrap();
        assert_eq!(assets::js::minify(&source).as_deref(), Some(script.as_slice()), "{name} is not minified");
        assert!(script.len() < source.len(), "{name} is no smaller");
    }
    // label.js is only imported by app.js: the import map sends it on.
    let map = html.find("<script type=\"importmap\">").expect("no import map");
    assert!(html[map..].contains(&format!("\"/assets/label.js\":\"/assets/{}\"", bundled.manifest.get("label.js").unwrap())));
    assert!(map < html.find("<script type=\"module\"").unwrap());
    assert!(!bundled.out.join("index.html.partial").exists());
    // A second bundle of the same app gives the same page.
    run::bundle(&app, None).unwrap();
    assert_eq!(fs::read_to_string(bundled.out.join("index.html")).unwrap(), html);
}

/// A connection whose request is `input` and whose response goes to `output`.
struct Duplex {
    input: Cursor<Vec<u8>>,
    output: Vec<u8>,
}

impl Read for Duplex {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.input.read(buf)
    }
}

impl Write for Duplex {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn get(router: &http::router::Router<server::Handler>, path: &str) -> String {
    let request = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    let mut stream = Duplex { input: Cursor::new(request.into_bytes()), output: Vec::new() };
    server::handle(&mut stream, router).unwrap();
    String::from_utf8_lossy(&stream.output).into_owned()
}

#[test]
fn serve_answers_a_folder_with_its_index_and_leaves_the_rest_to_files() {
    let dir = folder("serve");
    fs::write(dir.join("index.html"), "top page").unwrap();
    fs::create_dir(dir.join("docs")).unwrap();
    fs::write(dir.join("docs/index.html"), "docs page").unwrap();
    fs::create_dir(dir.join("empty")).unwrap();
    fs::write(dir.join(".secret"), "hidden").unwrap();
    let router = run::router(&dir).unwrap();
    let top = get(&router, "/");
    let tag = watch::script_tag(&watch::mark(&run::snapshot(&dir)));
    assert!(top.starts_with("HTTP/1.1 200") && top.ends_with(&format!("top page{tag}")), "{top}");
    let docs = get(&router, "/docs/");
    assert!(docs.starts_with("HTTP/1.1 200") && docs.ends_with(&format!("docs page{tag}")), "{docs}");
    assert!(get(&router, "/docs/index.html").ends_with(&format!("docs page{tag}")));
    // A browser is sure to ask for a file again after an edit only if it is told to.
    fs::write(dir.join("style.css"), "p {}").unwrap();
    let sheet = get(&router, "/style.css");
    assert!(sheet.starts_with("HTTP/1.1 200") && sheet.contains("\r\nCache-Control: no-cache\r\n") && sheet.contains("\r\nETag: "), "{sheet}");
    assert!(top.contains("\r\nCache-Control: no-store\r\n") && !top.contains("no-cache"), "{top}");
    for missing in ["/empty/", "/docs", "/nothing.html", "/.secret", "/../index.html", "/%2e%2e/"] {
        let answer = get(&router, missing);
        assert!(answer.starts_with("HTTP/1.1 404") || answer.starts_with("HTTP/1.1 400"), "{missing}: {answer}");
    }
    assert_eq!(page::with_index("/a/"), Some("/a/index.html".into()));
    assert_eq!(page::with_index("/a"), None);
}

fn hashes(name: &str) -> Option<String> {
    match name {
        "app.js" => Some("app.111.js".into()),
        "style.css" => Some("style.222.css".into()),
        "img/logo.png" => Some("img/logo.333.png".into()),
        _ => None,
    }
}

#[test]
fn only_the_src_and_href_that_name_an_asset_are_rewritten() {
    let html = concat!(
        "<link rel=stylesheet HREF=\"assets/style.css\">",
        "<img src='/assets/img/logo.png?v=1' alt=\"assets/app.js\" data-src=\"assets/app.js\">",
        "<a href=./assets/style.css#top>x</a>",
        "<a href=\"assetsx/app.js\">y</a><a href=\"other/assets/app.js\">z</a>",
        "<a href=\"https://example.com/assets/app.js\">w</a>",
        "<p>see assets/app.js or src=\"assets/app.js\" here</p>",
    );
    let out = page::rewrite(html, hashes, None).unwrap();
    assert_eq!(
        out,
        concat!(
            "<link rel=stylesheet HREF=\"assets/style.222.css\">",
            "<img src='/assets/img/logo.333.png?v=1' alt=\"assets/app.js\" data-src=\"assets/app.js\">",
            "<a href=./assets/style.222.css#top>x</a>",
            "<a href=\"assetsx/app.js\">y</a><a href=\"other/assets/app.js\">z</a>",
            "<a href=\"https://example.com/assets/app.js\">w</a>",
            "<p>see assets/app.js or src=\"assets/app.js\" here</p>",
        )
    );
}

#[test]
fn each_picture_of_a_srcset_and_a_poster_is_rewritten() {
    // Each `logo.png` below is one that a browser would load from `assets/`.
    for html in [
        "<img src=\"assets/img/logo.png\" srcset=\"assets/img/logo.png 1x, /assets/img/logo.png?v=2 2x\">",
        "<source SRCSET='\n  ./assets/img/logo.png 640w,assets/img/logo.png\t1280w ,\r\n  assets/img/logo.png\r\n2x,assets/img/logo.png\x0c3x'>",
        "<img srcset=\"assets/img/logo.png, assets/img/logo.png,, assets/img/logo.png 2x,\">",
        "<source srcset=assets/img/logo.png><video poster=\"assets/img/logo.png\"></video><video poster=assets/img/logo.png>",
        "<link rel=preload as=image imagesrcset=\"assets/img/logo.png 1x\" href=\"assets/img/logo.png\">",
        "<img srcset=\"data:image/png;base64,AAAA 1x, assets/img/logo.png 2x\">",
        "<video poster='  assets/img/logo.png?v=2\t'></video>",
        "<video poster='assets/img/logo.png '></video>",
    ] {
        assert_eq!(page::rewrite(html, hashes, None).unwrap(), html.replace("logo.png", "logo.333.png"));
    }
    // A comma with no blank after it is part of the URL, and other sites' files and other attributes stay.
    for html in [
        "<img srcset=\"data:image/svg+xml,assets/img/logo.png 1x\"><img srcset=\"https://example.com/w_2,assets/img/logo.png 2x\">",
        "<img srcset=\"\"><img srcset=\" , \"><img srcset><video poster=\"\"></video><video poster=\" \"></video>",
        "<img data-srcset=\"assets/img/logo.png 2x\" alt=\"assets/img/logo.png 1x, assets/img/logo.png 2x\">",
    ] {
        assert_eq!(page::rewrite(html, hashes, None).unwrap(), html);
    }
}

#[test]
fn each_file_that_a_style_of_the_page_names_is_rewritten() {
    // Each `logo.png` and `style.css` below is one that a browser would load from `assets/`.
    for html in [
        "<p style=\"color:red;background:url(assets/img/logo.png)\">x</p>",
        "<p STYLE='background:url( \"/assets/img/logo.png?v=2\" ), url(./assets/img/logo.png#a)'>x</p>",
        "<p style=background:url(assets/img/logo.png)>x</p>",
        "<p style=\"background:url(&quot;assets/img/logo.png&quot;),url(&#39;assets/img/logo.png&#39;)\">x</p>",
        "<p style='background:url(&#34;assets/img/logo.png&#34;),url(&apos;assets/img/logo.png&apos;)'>x</p>",
        "<p style=\"background:url(&#x22;assets/img/logo.png&#x22;),url(&#x27;assets/img/logo.png&#x27;)\">x</p>",
        "<style>@import \"assets/style.css\";\n@font-face { src: url('/assets/img/logo.png') }</style><p>\u{e9}</p>",
        "<Style media=print>/* \u{e9} */ p { background: image-set(\"assets/img/logo.png\" 1x, url(assets/img/logo.png) 2x) }</STYLE>",
        "<style>p { background: url(assets/img/logo.png) }",
    ] {
        let want = html.replace("logo.png", "logo.333.png").replace("style.css", "style.222.css");
        assert_eq!(page::rewrite(html, hashes, None).unwrap(), want);
    }
    // Names in a comment, a string or other attributes, files of other places, and a script's text stay.
    for html in [
        "<style>/* url(assets/gone.png) */ p::before { content: \"url(assets/gone.png)\" }</style>",
        "<p style=\"background:url(img/assets/gone.png),url(https://example.com/assets/gone.png),url(#a)\" data-style=\"background:url(assets/gone.png)\">",
        "<p style>x</p><p style=\"\">y</p><style>p { background: url(img/a\\ b.png) }</style><p>url(assets/gone.png)</p><style/>",
        "<script>const s = 'url(assets/gone.png)';</script>",
    ] {
        assert_eq!(page::rewrite(html, hashes, None).unwrap(), html);
    }
    let escaped = page::rewrite("<style>p { background: url(assets/img/l\\6fgo.png) }</style>", hashes, None).unwrap_err();
    assert!(escaped.contains("assets/img/logo.png in a style with an escape"), "{escaped}");
}

#[test]
fn an_address_names_the_file_that_a_browser_asks_for() {
    // Each address, and what it is in the bundled page.
    for (address, want) in [
        ("assets/img/../img/logo.png", "assets/img/logo.333.png"),
        ("/assets/./img/logo.png?v=../2#a%20b", "/assets/img/logo.333.png?v=../2#a%20b"),
        ("./assets/img/%6cogo.png", "./assets/img/logo.333.png"),
        ("assets/js/%2E%2e/img/logo.png", "assets/img/logo.333.png"),
        ("././assets/../%61ssets/img/logo.png", "./assets/img/logo.333.png"),
        ("img/../assets/style.css", "assets/style.222.css"),
        ("%61ssets/style.css", "assets/style.222.css"),
        (" \n/assets/style.css ", " \n/assets/style.222.css "),
        // Not files of `assets/`.
        ("../assets.png", "../assets.png"),
        ("img/%zz.png", "img/%zz.png"),
        ("//assets/style.css", "//assets/style.css"),
        ("https://example.com/assets/../assets/style.css", "https://example.com/assets/../assets/style.css"),
    ] {
        for around in [("<img src=\"", "\">"), ("<p style=\"background:url('", "')\">x</p>"), ("<style>p { background: url(\"", "\") }</style>")] {
            let page = |address: &str| format!("{}{address}{}", around.0, around.1);
            // A string of CSS has no line break.
            let line = |text: &str| if around.0.starts_with("<img") { text.to_owned() } else { text.replace('\n', " ") };
            assert_eq!(page::rewrite(&page(&line(address)), hashes, None).unwrap(), page(&line(want)), "{address}");
        }
    }
}

#[test]
fn a_page_that_names_a_missing_asset_is_an_error() {
    let error = page::rewrite("<script src=\"assets/gone.js\"></script>", hashes, None).unwrap_err();
    assert!(error.contains("assets/gone.js"), "{error}");
    assert!(page::rewrite("<img src=/assets/gone.png>", hashes, None).is_err());
    assert!(page::rewrite("<img srcset=\"assets/img/logo.png 1x, assets/gone.png 2x\">", hashes, None).is_err());
    assert!(page::rewrite("<video poster=assets/gone.png>", hashes, None).is_err());
    assert!(page::rewrite("<p style=\"background:url(assets/gone.png)\">", hashes, None).is_err());
    let error = page::rewrite("<p style=\"background:url('assets/&quot;\u{e9}\u{e9}\u{e9}\u{e9}.png')\">", hashes, None).unwrap_err();
    assert!(error.contains("assets/&quot;\u{e9}\u{e9}\u{e9}\u{e9}.png, which"), "{error}");
    assert!(page::rewrite("<style>@import url(assets/gone.css);</style>", hashes, None).is_err());
    for folder in ["assets/", "assets/.", "assets/img/..", "/assets/img/%2e%2E#a"] {
        let page = format!("<a href=\"{folder}\">folder</a>");
        assert_eq!(page::rewrite(&page, hashes, None).unwrap(), page);
    }
    // What the error names is the file that a browser would ask for.
    for (address, named) in [
        ("assets/img/../gone.png", "assets/gone.png"),
        ("assets/img/%67one.png", "assets/img/gone.png"),
        ("assets//style.css", "assets//style.css"),
        ("assets/style.css/", "assets/style.css/"),
        ("assets/style.css/.", "assets/style.css/"),
        ("assets/style.css/x/..", "assets/style.css/"),
        ("assets/style.css/x/%2e.?a", "assets/style.css/"),
        ("assets/js/../style.css/%2e", "assets/style.css/"),
        ("assets/%zz.png", "assets/%zz.png"),
        ("assets/../logo.png?a", "assets/../logo.png"),
        ("assets/../../logo.png", "assets/../../logo.png"),
        ("assets/caf\u{e9}.png", "assets/caf\u{e9}.png"),
        ("assets/caf%C3%A9.png", "assets/caf\u{e9}.png"),
    ] {
        for page in [format!("<img src={address}>"), format!("<style>p {{ background: url({address}) }}</style>")] {
            let error = page::rewrite(&page, hashes, None).unwrap_err();
            assert_eq!(error, format!("the page names {named}, which is not in assets/"), "{address}");
        }
    }
}

#[test]
fn serve_names_the_address_that_is_taken_and_the_folder_that_is_not_there() {
    let dir = folder("serve-names");
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let error = run::serve(&dir, port).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
    assert!(error.to_string().starts_with(&format!("cannot listen on 127.0.0.1:{port}: ")), "{error}");
    let gone = dir.join("gone");
    let error = run::serve(&gone, port).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(error.to_string().starts_with(&format!("{}: ", gone.display())), "{error}");
}

#[test]
fn comments_declarations_and_script_text_are_left_alone() {
    let html = concat!(
        "<!DOCTYPE html><!-- <img src=\"assets/gone.png\"> -->",
        "<script>if (a < b) { x = '<img src=\"assets/gone.png\">'; }</script>",
        "<STYLE>p::before { content: \"<a href='assets/gone.css'>\" }</style>",
        "<script src=\"assets/app.js\"></script>",
    );
    let out = page::rewrite(html, hashes, None).unwrap();
    assert!(out.ends_with("<script src=\"assets/app.111.js\"></script>"), "{out}");
    assert!(out.contains("<!-- <img src=\"assets/gone.png\"> -->"));
    assert!(out.contains("'<img src=\"assets/gone.png\">'"));

    // Only a delimited end tag ends the text: `</scripture>` does not.
    let script = "<script>const x = '</scripture><img src=\"assets/gone.png\">';</script>";
    assert_eq!(page::rewrite(script, hashes, None).unwrap(), script);

    let style = "<style>p::before { content: '</styleguide><a href=\"assets/gone.css\">'; }</style>";
    assert_eq!(page::rewrite(style, hashes, None).unwrap(), style);

    for end in ["</script>", "</script >", "</script/>", "</ScRiPt>"] {
        let html = format!("<script>1</scripture><img src=\"assets/gone.png\">;2{end}<img src=\"assets/app.js\">");
        let expected = format!("<script>1</scripture><img src=\"assets/gone.png\">;2{end}<img src=\"assets/app.111.js\">");
        assert_eq!(page::rewrite(&html, hashes, None).unwrap(), expected, "{end}");
    }
}

#[test]
fn a_script_in_a_textarea_is_text() {
    let sample = r#"<textarea><script src="assets/app.js"></script></textarea>"#;
    let html = format!(r#"{sample}<script type=module src="assets/app.js"></script>"#);
    let map = r#"{"imports":{}}"#;
    assert_eq!(
        page::rewrite(&html, hashes, Some(map)).unwrap(),
        format!("{sample}<script type=\"importmap\">{map}</script>\n<script type=module src=\"assets/app.111.js\"></script>")
    );
}

#[test]
fn a_tag_in_a_title_is_text() {
    for (sample, after) in [
        ("<title>Using <textarea></title>", ""),
        ("<title>Without an end, and another <title>", ""),
        ("<svg><title/></svg>", ""),
        ("<svg><title/></svg>", "<svg><title>x</title></svg>"),
        ("<svg/><SVG><svg></svg><title class='a' /></SVG>", "<title>x</title>"),
        // Outside of a drawing the slash means nothing.
        ("<svg><title/></svg><title/> <script src=assets/none.js></title>", "<title>x</title>"),
        ("<svg/><title/> <script src=assets/none.js></title>", ""),
        // Nor in the HTML inside of a drawing.
        ("<svg><foreignObject><title/> <script src=assets/none.js></title></foreignObject><title/></svg>", "<title>x</title>"),
        ("<svg><desc><title/> <script src=assets/none.js></title></desc></svg>", "<title>x</title>"),
        ("<svg><foreignObject><svg><title/></svg></foreignObject></svg>", "<title>x</title>"),
        // Only an end tag closes a drawing.
        ("<svg><!svg><?svg><title/></svg>", "<title>x</title>"),
        // A text area in a drawing is no text area, and one in the HTML inside of it is.
        ("<svg><textarea/></svg>", ""),
        ("<svg><foreignObject><textarea/> <script src=assets/none.js></textarea></foreignObject></svg>", ""),
    ] {
        let html = format!(r#"{sample}<script type=module src="assets/app.js"></script>{after}"#);
        let map = r#"{"imports":{}}"#;
        assert_eq!(
            page::rewrite(&html, hashes, Some(map)).unwrap(),
            format!("{sample}<script type=\"importmap\">{map}</script>\n<script type=module src=\"assets/app.111.js\"></script>{after}")
        );
    }
}

#[test]
fn the_import_map_goes_once_before_the_first_script() {
    let map = "{\"imports\":{}}";
    let html = "<head><title>t</title><Script type=module src=\"assets/app.js\"></script><script>1</script></head>";
    let out = page::rewrite(html, hashes, Some(map)).unwrap();
    assert_eq!(
        out,
        "<head><title>t</title><script type=\"importmap\">{\"imports\":{}}</script>\n<Script type=module src=\"assets/app.111.js\"></script><script>1</script></head>"
    );
    assert_eq!(page::rewrite("<p>no scripts</p>", hashes, Some(map)).unwrap(), "<p>no scripts</p>");
    assert_eq!(page::rewrite("<!-- <script> --><p>x</p>", hashes, Some(map)).unwrap(), "<!-- <script> --><p>x</p>");
}

#[test]
fn bundle_refuses_the_apps_own_folder_and_writes_no_page_when_one_is_broken() {
    let parent = folder("bundle-refuses");
    let app = run::create(&parent, "site").unwrap();
    assert!(run::bundle(&app, Some(&app)).is_err());
    assert!(run::bundle(&app, Some(&parent)).is_err());
    assert_eq!(fs::read_to_string(app.join("README.md")).unwrap(), template::files("site").unwrap()[4].1);
    // It sorts after index.html, so index.html is ready before it fails.
    // Not UTF-8, so it cannot be read as a page.
    fs::write(app.join("zz.html"), b"<p>\xff</p>").unwrap();
    let out = parent.join("out");
    let error = run::bundle(&app, Some(&out)).unwrap_err();
    assert!(error.contains("zz.html"), "{error}");
    assert!(!out.join("index.html").exists(), "a page was written though another is broken");
    assert!(!out.join("zz.html").exists());
}

fn stamps(pairs: &[(&str, u64)]) -> watch::Snapshot {
    pairs.iter().map(|(name, n)| (name.to_string(), (*n, 0))).collect()
}

#[test]
fn a_change_is_a_style_swap_a_page_patch_or_a_reload() {
    use watch::Change::*;
    let old = stamps(&[("index.html", 1), ("assets/style.css", 1), ("assets/app.js", 1)]);
    assert!(watch::changes(&old, &old).is_empty());
    let style = stamps(&[("index.html", 1), ("assets/style.css", 2), ("assets/app.js", 1)]);
    assert_eq!(watch::changes(&old, &style), vec![Style("assets/style.css".into())]);
    let page = stamps(&[("index.html", 2), ("assets/style.css", 1), ("assets/app.js", 1)]);
    assert_eq!(watch::changes(&old, &page), vec![Markup("index.html".into())]);
    let script = stamps(&[("index.html", 2), ("assets/style.css", 1), ("assets/app.js", 2)]);
    assert_eq!(watch::changes(&old, &script), vec![Reload]);
    let added = stamps(&[("index.html", 1), ("assets/style.css", 1), ("assets/app.js", 1), ("new.css", 1)]);
    assert_eq!(watch::changes(&old, &added), vec![Reload]);
    let gone = stamps(&[("index.html", 1), ("assets/style.css", 1)]);
    assert_eq!(watch::changes(&old, &gone), vec![Reload]);
    assert_eq!(watch::events(&[Style("a.css".into()), Markup("b.html".into())]), "event: style\ndata: a.css\n\nevent: markup\ndata: b.html\n\n");
    assert_eq!(watch::events(&[Style("a\nb.css".into())]), "event: reload\ndata: \n\n");
    assert_eq!(watch::events(&[]), "");
}

#[test]
fn the_reload_script_goes_before_the_last_body_end() {
    let tag = "<script src=\"/__app/reload.js\" data-seen=\"12ab\"></script>";
    assert_eq!(watch::inject("<body>a</body><!--</BODY>--></BODY>", "12ab"), format!("<body>a</body><!--</BODY>-->{tag}</BODY>"));
    assert_eq!(watch::inject("bare", "12ab"), format!("bare{tag}"));
}

/// As much of a browser as the reload script asks for: a page at `address`
/// whose body is one text, with four style sheets. `tell` is the server's event.
const BROWSER: &str = r#"
const links = ["/assets/style.css?t=1", "/assets/my%20style.css", "/assets/100%.css", "/assets/%C3%A9t%C3%A9.css"].map((path) => ({ href: "http://127.0.0.1" + path }));
const said = [];
const heard = {};
let text = "one";
globalThis.Node = { TEXT_NODE: 3, ELEMENT_NODE: 1 };
const body = (data) => ({ nodeType: 3, nodeName: "text", childNodes: [], data });
globalThis.document = { currentScript: { dataset: { seen: "12ab" } }, body: body(text), querySelectorAll: () => links };
globalThis.location = { pathname: address, reload: () => said.push("reload") };
globalThis.fetch = async () => ({ text: async () => text });
globalThis.DOMParser = class { parseFromString(data) { return { body: body(data) }; } };
globalThis.EventSource = class { addEventListener(type, listener) { heard[type] = listener; } };
const settle = () => new Promise((done) => setTimeout(done, 5));
const tell = async (type, data) => {
  const before = links.map((link) => link.href);
  text = "two";
  await heard[type]({ data });
  links.forEach((link, i) => link.href !== before[i] && said.push("swap " + new URL(link.href).pathname));
  if (document.body.data === "two") said.push("patch");
  console.log(`${type} ${data}: ${said.splice(0).join(", ") || "nothing"}`);
  document.body.data = "one";
};
"#;

/// Runs the reload script in Node.
fn told(address: &str, events: &[(&str, &str)]) -> String {
    let dir = folder("told");
    let mut program = format!("const address = {address:?};\n{BROWSER}{}(async () => {{\nawait settle();\n", watch::RELOAD_JS);
    for (event, path) in events {
        program.push_str(&format!("await tell({event:?}, {path:?});\n"));
    }
    program.push_str("})();\n");
    fs::write(dir.join("told.js"), program).unwrap();
    let run = std::process::Command::new("node").arg(dir.join("told.js")).output().expect("node runs (the stack tests need Node.js)");
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    String::from_utf8(run.stdout).unwrap()
}

#[test]
fn an_edited_sheet_or_page_shows_whatever_its_name_and_however_it_is_loaded() {
    let events = [
        ("style", "assets/style.css"),
        ("style", "assets/my style.css"),
        ("style", "assets/100%.css"),
        // On the disk of a Mac an accent can be a character of its own; the address has `é` as one.
        ("style", "assets/e\u{301}te\u{301}.css"),
        // No link names it: another sheet may import it.
        ("style", "assets/base.css"),
        ("markup", "index.html"),
        ("markup", "our team.html"),
    ];
    let shown = told("/our%20team.html", &events);
    let want = [
        "style assets/style.css: swap /assets/style.css",
        "style assets/my style.css: swap /assets/my%20style.css",
        "style assets/100%.css: swap /assets/100%.css",
        "style assets/e\u{301}te\u{301}.css: swap /assets/%C3%A9t%C3%A9.css",
        "style assets/base.css: reload",
        "markup index.html: nothing",
        "markup our team.html: patch",
    ];
    assert_eq!(shown.lines().collect::<Vec<_>>(), want);
    for (address, file) in [("/%C3%A9quipe.html", "e\u{301}quipe.html"), ("/e%CC%81quipe.html", "\u{e9}quipe.html")] {
        let shown = told(address, &[("markup", file), ("markup", "equipe.html")]);
        assert_eq!(shown, format!("markup {file}: patch\nmarkup equipe.html: nothing\n"));
    }
}

#[test]
fn serve_streams_each_change_and_never_watches_dot_files_or_dist() {
    let dir = folder("watch");
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::create_dir_all(dir.join("dist")).unwrap();
    fs::write(dir.join("assets/style.css"), "a{}").unwrap();
    fs::write(dir.join("index.html"), "x").unwrap();
    let shot = run::snapshot(&dir);
    assert_eq!(shot.keys().cloned().collect::<Vec<_>>(), ["assets/style.css", "index.html"]);
    let stream = run::changes(dir.clone(), std::time::Duration::from_millis(20), None);
    assert!(stream.headers().iter().any(|(n, v)| n == "Content-Type" && v == "text/event-stream"));
    assert_eq!(stream.next_piece().unwrap().unwrap(), b": watching\n\n");
    fs::write(dir.join("dist/x.css"), "ignored").unwrap();
    fs::write(dir.join(".hidden"), "ignored").unwrap();
    fs::write(dir.join("assets/style.css"), "a{color:red}").unwrap();
    assert_eq!(stream.next_piece().unwrap().unwrap(), b"event: style\ndata: assets/style.css\n\n");
    fs::write(dir.join("index.html"), "yy").unwrap();
    assert_eq!(stream.next_piece().unwrap().unwrap(), b"event: markup\ndata: index.html\n\n");
    let router = run::router(&dir).unwrap();
    let js = get(&router, "/__app/reload.js");
    assert!(js.starts_with("HTTP/1.1 200") && js.ends_with(watch::RELOAD_JS), "{js}");
    let page = get(&router, "/");
    assert!(page.contains("no-store") && !page.to_ascii_lowercase().contains("etag"), "{page}");
}

/// An edit can land after the page was read and before its script asks for the changes.
#[test]
fn an_edit_before_the_page_asks_for_changes_reloads_it() {
    let dir = folder("early-edit");
    fs::write(dir.join("index.html"), "old").unwrap();
    let router = run::router(&dir).unwrap();
    let page = get(&router, "/");
    let mark = page.split("data-seen=\"").nth(1).unwrap().split('"').next().unwrap();
    let first = |mark: &str| {
        let head = format!("GET /__app/changes?seen={mark} HTTP/1.1\r\nHost: localhost\r\n\r\n");
        let Ok(Parsed::Done(request, _)) = parse(head.as_bytes()) else { panic!("not a request") };
        let Found::Route(handler, params) = router.find("GET", &request.path) else { panic!("no such route") };
        let stream = handler(&server::Call { request: &request, params, body: b"", peer: None });
        String::from_utf8(stream.next_piece().unwrap().unwrap()).unwrap()
    };
    assert_eq!(first(mark), ": watching\n\n");
    fs::write(dir.join("index.html"), "edited").unwrap();
    assert_eq!(first(mark), "event: reload\ndata: \n\n");
}

/// A connection that closes once the stream of changes, which has no end, has begun.
struct Closing(Duplex);

impl Closing {
    fn begun(&self) -> io::Result<()> {
        let begun = self.0.output.windows(8).any(|w| w == b"watching");
        if begun { Err(io::ErrorKind::BrokenPipe.into()) } else { Ok(()) }
    }
}

impl Read for Closing {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl Write for Closing {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.begun()?;
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.begun()
    }
}

#[test]
fn serve_answers_for_this_machine_only() {
    let dir = folder("serve-host");
    fs::write(dir.join("index.html"), "<p>mine</p>").unwrap();
    let router = run::router(&dir).unwrap();
    let ask = |host: &str, path: &str| {
        let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        let mut stream = Closing(Duplex { input: Cursor::new(request.into_bytes()), output: Vec::new() });
        let _ = server::handle(&mut stream, &router);
        String::from_utf8_lossy(&stream.0.output).into_owned()
    };
    for host in ["localhost", "localhost:8000", "LOCALHOST:8000", "shop.localhost:8000", "127.0.0.1:8000", "127.0.0.2", "[::1]:8000", "[::1]"] {
        assert!(ask(host, "/").contains("mine"), "{host}");
        assert!(ask(host, "/__app/changes").contains("watching"), "{host}");
    }
    // A page of evil.example, whose name points at 127.0.0.1, asks with its own name.
    for host in ["evil.example:8000", "localhost.evil.example", "evillocalhost", "127.0.0.1.evil.example:8000", "10.0.0.1", "[::2]:8000", "[::1]evil.example"] {
        for path in ["/", "/index.html", "/__app/changes", "/__app/reload.js"] {
            let answer = ask(host, path);
            assert!(answer.starts_with("HTTP/1.1 4") && !answer.contains("mine") && !answer.contains("watching"), "{host} {path}: {answer}");
        }
    }
}

#[test]
fn package_builder_options_keep_dash_prefixed_values_attached() {
    assert_eq!(
        run::option_with_value("--key-alias", std::ffi::OsStr::new("-shop")),
        std::ffi::OsString::from("--key-alias=-shop"),
    );
    assert_eq!(
        run::option_with_value("--keystore", std::ffi::OsStr::new("-release.p12")),
        std::ffi::OsString::from("--keystore=-release.p12"),
    );
}

#[test]
fn android_builder_output_is_safe_when_its_name_starts_with_a_dash() {
    let mut command = std::process::Command::new("python");
    run::append_builder_output(&mut command, std::path::Path::new("-dist"));
    assert_eq!(
        command.get_args().collect::<Vec<_>>(),
        vec![
            std::ffi::OsStr::new("--"),
            std::ffi::OsStr::new("-dist"),
        ],
    );
}

#[test]
fn a_package_command_names_one_program() {
    let plain = Command::Package { program: "shop".into(), config: "app.json".into(), out: "dist".into(), sign: None, dmg: false };
    assert_eq!(parsed("package shop"), Ok(plain));
    let full = Command::Package { program: "shop".into(), config: "a.json".into(), out: "o".into(), sign: Some("Me".into()), dmg: true };
    assert_eq!(parsed("package --dmg --config a.json shop --sign Me --out o"), Ok(full));
    let apk = Command::Apk {
        program: "shop.wasm".into(), config: "app.json".into(), out: "dist".into(),
        keystore: None, keystore_type: "PKCS12".into(), key_alias: None,
        ks_pass_env: None, key_pass_env: None,
    };
    assert_eq!(parsed("package shop.wasm --apk"), Ok(apk));
    let release = Command::Apk {
        program: "shop.wasm".into(), config: "app.json".into(), out: "build".into(),
        keystore: Some("release.jks".into()), keystore_type: "JKS".into(),
        key_alias: Some("shop".into()), ks_pass_env: Some("STORE".into()),
        key_pass_env: Some("KEY".into()),
    };
    assert_eq!(parsed(
        "package shop.wasm --apk --out build --keystore release.jks --keystore-type JKS --key-alias shop --ks-pass-env STORE --key-pass-env KEY",
    ), Ok(release));
    for refused in ["package", "package --dmg", "package a b", "package a --dmg --dmg", "package a --sign", "package a --out x --out y",
                    "package a --icon i.png", "package a --config",
                    "package shop.wasm --apk --keystore release.p12",
                    "package shop.wasm --apk --keystore-type JKS",
                    "package shop.wasm --apk --key-alias shop",
                    "package shop.wasm --keystore release.p12",
                    "package shop.wasm --apk --keystore release.p12 --key-alias shop --ks-pass-env STORE --key-pass-env KEY --sign Apple",
                    "package shop.wasm --apk --keystore release.p12 --key-alias shop --ks-pass-env STORE --key-pass-env KEY --keystore-type BKS",
                    ] {
        assert!(parsed(refused).is_err(), "{refused:?} was taken");
    }
}

/// A square PNG's first 24 bytes and something after them.
fn png(width: u32, height: u32) -> Vec<u8> {
    [&b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR"[..], &width.to_be_bytes(), &height.to_be_bytes(), b"rest"].concat()
}

const SHOP: &str = r#"{"name": "Shop & <Co>", "id": "com.example.shop", "version": "1.4.2"}"#;

#[test]
fn android_settings_leave_android_metadata_validation_to_the_builder() {
    let text = SHOP.replace("com.example.shop", "com.my_shop");
    let settings = package::config_android(&text).unwrap();
    assert_eq!(settings.id, "com.my_shop");
    assert!(package::config(&text).is_err());
    for id in ["shop", "com.1shop", "com.Example", "com.my-shop", "com..shop", "com.shop."] {
        let text = SHOP.replace("com.example.shop", id);
        assert_eq!(package::config_android(&text).unwrap().id, id);
    }
    let too_long_id = format!("a.{}", "a".repeat(154));
    let text = SHOP.replace("com.example.shop", &too_long_id);
    assert_eq!(package::config_android(&text).unwrap().id, too_long_id);

    let text = SHOP.replace("Shop & <Co>", "Shop/Android");
    assert_eq!(package::config_android(&text).unwrap().name, "Shop/Android");
    assert!(package::config(&text).is_err());

    let text = SHOP.replace("Shop & <Co>", "bad\\u0085name");
    assert_eq!(package::config_android(&text).unwrap().name, "bad\u{0085}name");
    assert!(package::config(&text).is_err());

    let text = SHOP.replace("1.4.2", "01.4.2");
    assert_eq!(package::config_android(&text).unwrap().version, "01.4.2");
    assert!(package::config(&text).is_err());
}

#[test]
fn the_android_builder_is_found_above_the_working_directory() {
    let root = folder("android-builder");
    let script = root.join("stack/ui-web/android/build.py");
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(&script, "pass").unwrap();
    let start = root.join("projects/shop");
    fs::create_dir_all(&start).unwrap();
    assert_eq!(run::android_builder_from(&start), Some(script.clone()));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn an_apps_settings_are_taken_whole_or_refused_with_the_key_at_fault() {
    assert!(package::valid_app_name("Café Shop"));
    assert!(package::valid_app_name(&"é".repeat(64)));
    assert!(!package::valid_app_name(&"é".repeat(65)));
    assert!(!package::valid_app_name("Shop "));

    assert!(package::valid_id("com.Ex-1.shop2"));
    assert!(!package::valid_id("com..shop"));
    let at_limit = format!("com.{}", "a".repeat(151));
    assert!(package::valid_id(&at_limit));
    assert!(!package::valid_id(&format!("{at_limit}a")));

    for good in ["1.4.2", "0", "1.0.9999"] {
        assert!(package::valid_version(good), "{good:?} was refused");
    }
    for bad in ["1.2.3.4", "1.01", "1.0.10000"] {
        assert!(!package::valid_version(bad), "{bad:?} was taken");
    }

    for good in ["Example <shop@example.com>", "Café Shop <team+app@example.org>"] {
        assert!(package::valid_maintainer(good), "{good:?} was refused");
    }
    for bad in ["Example <@example.com>", "Example <shop@>", " Example <shop@example.com>"] {
        assert!(!package::valid_maintainer(bad), "{bad:?} was taken");
    }

    let config = package::config(SHOP).unwrap();
    assert_eq!((config.name.as_str(), config.id.as_str(), config.version.as_str()), ("Shop & <Co>", "com.example.shop", "1.4.2"));
    assert_eq!((config.icon, config.resources, config.macos, config.copyright), (None, None, None, None));
    assert_eq!((config.maintainer, config.description, config.depends, config.camera, config.microphone), (None, None, None, None, None));
    let with = |key: &str, value: &str| {
        let mut fields = vec![("name", "Shop"), ("id", "com.example.shop"), ("version", "1.0")];
        fields.retain(|(k, _)| *k != key);
        fields.push((key, value));
        let fields = fields.iter().map(|(k, v)| (k.to_string(), json::Value::String(v.to_string()))).collect();
        package::config(&json::encode(&json::Value::Object(fields)))
    };
    let long = "é".repeat(package::MAX_NAME);
    for (key, good) in [("name", "Shop"), ("name", "Tea & co."), ("name", &long), ("id", "a.b"), ("id", "com.Ex-1.shop2"),
                        ("version", "0"), ("version", "10.0.9999"), ("macos", "13.3"), ("copyright", "© 2026 A <b>"), ("maintainer", "Tea é Co. <a.b+c@example.com>"),
                        ("description", "Sells tea: 3 \\ cup"), ("camera", "To scan a <code>"), ("microphone", "Pour parler à l'équipe"), ("depends", "libc6"), ("depends", "libc6 (>= 2.34), libssl3|libssl1.1 (<< 1:2~rc1)")] {
        let good = good.trim_end_matches('.');
        assert!(with(key, good).is_ok(), "{key} {good:?} was refused");
    }
    let longer = "a".repeat(package::MAX_NAME + 1);
    for (key, bad) in [("name", ""), ("name", ".Shop"), ("name", "Shop."), ("name", " Shop"), ("name", "a/b"), ("name", "a:b"), ("name", "..\\\\x"), ("name", "\\\\b"), ("name", "a\nb"),
                       ("name", ".."), ("name", &longer), ("id", "shop"), ("id", ""), ("id", "com..shop"), ("id", "com.shop."), ("id", "com.my_shop"),
                       ("id", "com.é"), ("version", ""), ("version", "1.2.3.4"), ("version", "1."), ("version", "v1"), ("version", "01"),
                       ("version", "1-beta"), ("macos", "11.x"), ("copyright", "a\0"), ("nmae", "Shop"),
                       ("maintainer", ""), ("maintainer", "Shop"), ("maintainer", "<a@b>"), ("maintainer", "A <a>"), ("maintainer", "A <a@b> c"),
                       ("maintainer", "A <a@b>, B <a@b>"), ("maintainer", "A\nDepends: x <a@b>"), ("maintainer", "A <a@b@c>"), ("maintainer", "A <a @b>"),
                       ("camera", ""), ("camera", " "), ("camera", "a\nb"), ("microphone", ""), ("microphone", "a\0"),
                       ("description", ""), ("description", " a"), ("description", "a\nPriority: required"),
                       ("depends", ""), ("depends", "libc6,"), ("depends", "Libc6"), ("depends", "libc6 (2.34)"), ("depends", "libc6 (>= 2.34"),
                       ("depends", "libc6 (~> 2)"), ("depends", "a b"), ("depends", "a\nEssential: yes")] {
        let error = with(key, bad).expect_err(&format!("{key} {bad:?} was taken"));
        assert!(error.contains(key), "{key} {bad:?}: {error}");
    }
    for (text, fault) in [(r#"{"name": "Shop", "version": "1.0"}"#, "id: missing"), ("[]", "object"), ("{", "not JSON"),
                          (r#"{"name": "Shop", "id": "a.b", "version": 1.0}"#, "version: not a string")] {
        let error = package::config(text).expect_err(text);
        assert!(error.contains(fault), "{text}: {error}");
    }
}

#[test]
fn the_property_list_names_the_program_and_escapes_what_it_is_given() {
    let mut config = package::config(SHOP).unwrap();
    let plain = package::info_plist(&config, "shop");
    let has = |plist: &str, key: &str, value: &str| plist.contains(&format!("<key>{key}</key>\n  <string>{value}</string>\n"));
    assert!(has(&plain, "CFBundleName", "Shop &amp; &lt;Co&gt;"), "{plain}");
    assert!(has(&plain, "CFBundleExecutable", "shop") && has(&plain, "CFBundleShortVersionString", "1.4.2"), "{plain}");
    assert!(has(&plain, "LSMinimumSystemVersion", "11.0") && plain.contains("<key>NSHighResolutionCapable</key>\n  <true/>"), "{plain}");
    assert!(!plain.contains("CFBundleIconFile") && !plain.contains("Copyright"), "{plain}");
    assert_eq!(package::plist_id(&plain), Some("com.example.shop"));
    (config.icon, config.macos, config.copyright) = (Some("i.png".into()), Some("13.3".into()), Some("© A".into()));
    let full = package::info_plist(&config, "shop");
    assert!(has(&full, "CFBundleIconFile", "AppIcon.icns") && has(&full, "LSMinimumSystemVersion", "13.3") && has(&full, "NSHumanReadableCopyright", "© A"), "{full}");
}

#[test]
fn a_declared_permission_is_in_the_property_list_and_the_entitlements() {
    let mut config = package::config(SHOP).unwrap();
    assert!(!package::info_plist(&config, "shop").contains("UsageDescription"));
    assert_eq!(package::entitlements(&config), None);
    config.camera = Some("To scan a <code>".into());
    let plist = package::info_plist(&config, "shop");
    assert!(plist.contains("<key>NSCameraUsageDescription</key>\n  <string>To scan a &lt;code&gt;</string>\n"), "{plist}");
    assert!(!plist.contains("NSMicrophone"), "{plist}");
    let entitlements = package::entitlements(&config).unwrap();
    assert!(entitlements.contains("<key>com.apple.security.device.camera</key>\n  <true/>\n"), "{entitlements}");
    assert!(entitlements.ends_with("</dict>\n</plist>\n") && !entitlements.contains("audio-input"), "{entitlements}");
    config.microphone = Some("To talk".into());
    let plist = package::info_plist(&config, "shop");
    assert!(plist.contains("<key>NSMicrophoneUsageDescription</key>\n  <string>To talk</string>\n"), "{plist}");
    assert!(package::entitlements(&config).unwrap().contains("<key>com.apple.security.device.audio-input</key>\n  <true/>\n"));
}

#[test]
fn an_icon_is_one_png_of_a_size_macos_knows() {
    for (side, kind) in [(128, b"ic07"), (256, b"ic08"), (512, b"ic09"), (1024, b"ic10")] {
        let png = png(side, side);
        let icon = package::icns(&png).unwrap();
        let length = |at: usize| u32::from_be_bytes(icon[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!((&icon[..4], length(4)), (&b"icns"[..], icon.len()));
        assert_eq!((&icon[8..12], length(12)), (&kind[..], icon.len() - 8));
        assert_eq!(icon[16..], png);
    }
    assert!(package::icns(&png(512, 256)).unwrap_err().contains("512 by 256"));
    assert!(package::icns(&png(64, 64)).is_err());
    assert!(package::icns(&png(512, 512)[..23]).is_err());
    assert!(package::icns(b"GIF89a, and more than twenty-four bytes").is_err());
}

/// This test program, as the program to package: signing needs a real one.
fn program() -> PathBuf {
    std::env::current_exe().unwrap()
}

/// A folder with `app.json`, an icon and resources.
fn settings(name: &str) -> PathBuf {
    let dir = folder(name);
    fs::write(dir.join("app.json"), r#"{"name": "My Shop", "id": "com.example.shop", "version": "1.0", "icon": "i.png", "resources": "files"}"#).unwrap();
    fs::write(dir.join("i.png"), png(512, 512)).unwrap();
    fs::create_dir_all(dir.join("files/deep")).unwrap();
    fs::write(dir.join("files/deep/prices.txt"), "tea 3").unwrap();
    fs::write(dir.join("files/.DS_Store"), "x").unwrap();
    dir
}

fn names(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn a_packaged_app_has_the_program_its_icon_and_its_files() {
    let dir = settings("package-app");
    let ask = run::Package { program: &program(), config: &dir.join("app.json"), out: &dir.join("out"), sign: None, dmg: false };
    let packaged = run::package(&ask).unwrap();
    let app = dir.join("out/My Shop.app");
    assert_eq!(packaged, run::Packaged { app: app.clone(), dmg: None, signed: cfg!(target_os = "macos") });
    assert_eq!(names(&dir.join("out")), ["My Shop.app"], "something was left beside the app");
    assert_eq!(names(&app.join("Contents/Resources")), ["AppIcon.icns", "deep"]);
    assert_eq!(fs::read_to_string(app.join("Contents/Resources/deep/prices.txt")).unwrap(), "tea 3");
    let inside = app.join("Contents/MacOS").join(program().file_name().unwrap());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&inside).unwrap().permissions().mode() & 0o777, 0o755);
        // (A test beside this one that starts a program just now holds the copy open for writing until that program runs,
        // and Linux doesn't start a file that is open for writing.)
        let start = || match std::process::Command::new(&inside).arg("--list").output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
                None
            }
            ran => Some(ran.unwrap()),
        };
        let ran = (0..500).find_map(|_| start()).expect("the copy stays open for writing");
        assert!(ran.status.success(), "the packaged program does not start");
    }
    let plist = fs::read_to_string(app.join("Contents/Info.plist")).unwrap();
    assert!(plist.contains(&format!("<string>{}</string>", inside.file_name().unwrap().to_str().unwrap())));
}

#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "only a Mac has these marks")]
fn the_marks_and_the_lock_that_finder_puts_on_a_file_stay_out_of_the_app() {
    let dir = settings("package-marks");
    let prices = dir.join("files/deep/prices.txt");
    let program_file = dir.join("shop");
    fs::copy(program(), &program_file).unwrap();
    let run_tool = |tool: &str, args: &[&str], path: &std::path::Path| {
        assert!(std::process::Command::new(tool).args(args).arg(path).status().unwrap().success(), "{tool} {args:?}");
    };
    let marks = |path: &std::path::Path| String::from_utf8(std::process::Command::new("/usr/bin/xattr").arg(path).output().unwrap().stdout).unwrap();
    // "Hide extension" in Finder's window about a file: the byte 0x10 of its flags.
    let hidden = format!("{}10{}", "00".repeat(8), "00".repeat(23));
    for path in [&prices, &program_file] {
        run_tool("/usr/bin/xattr", &["-wx", "com.apple.FinderInfo", &hidden], path);
        assert!(marks(path).contains("com.apple.FinderInfo"));
    }
    run_tool("/usr/bin/chflags", &["uchg"], &prices);
    let (config, out) = (dir.join("app.json"), dir.join("out"));
    let ask = run::Package { program: &program_file, config: &config, out: &out, sign: None, dmg: false };
    let packaged = run::package(&ask).and_then(|_| run::package(&ask)); // the second one replaces the first
    run_tool("/usr/bin/chflags", &["-R", "nouchg"], &dir); // so that the folder can go
    let app = packaged.unwrap().app;
    assert_eq!(names(&out), ["My Shop.app"], "something was left beside the app");
    for copy in ["Contents/Resources/deep/prices.txt", "Contents/MacOS/shop"] {
        assert!(!marks(&app.join(copy)).contains("com.apple.FinderInfo"), "{copy}");
    }
}

#[test]
#[cfg(unix)]
fn a_resource_that_can_be_run_can_be_run_in_the_app() {
    use std::os::unix::fs::PermissionsExt;
    let dir = settings("package-modes");
    for (name, mode) in [("tool.sh", 0o755), ("read-only.txt", 0o444)] {
        fs::write(dir.join("files").join(name), "x").unwrap();
        fs::set_permissions(dir.join("files").join(name), fs::Permissions::from_mode(mode)).unwrap();
    }
    let ask = run::Package { program: &program(), config: &dir.join("app.json"), out: &dir.join("out"), sign: None, dmg: false };
    let resources = run::package(&ask).unwrap().app.join("Contents/Resources");
    for (name, mode) in [("tool.sh", 0o755), ("read-only.txt", 0o444)] {
        assert_eq!(fs::metadata(resources.join(name)).unwrap().permissions().mode() & 0o777, mode, "{name}");
    }
}

#[test]
fn packaging_again_replaces_only_the_same_app_and_a_failure_leaves_it() {
    let dir = settings("package-again");
    let (config, out, program) = (dir.join("app.json"), dir.join("out"), program());
    let ask = run::Package { program: &program, config: &config, out: &out, sign: None, dmg: false };
    let app = run::package(&ask).unwrap().app;
    fs::remove_file(dir.join("files/deep/prices.txt")).unwrap();
    fs::write(dir.join("files/new.txt"), "").unwrap();
    run::package(&ask).unwrap();
    assert_eq!(names(&app.join("Contents/Resources")), ["AppIcon.icns", "deep", "new.txt"]);
    assert_eq!(names(&app.join("Contents/Resources/deep")), [""; 0], "a file of the earlier app is still there");

    fs::write(dir.join("i.png"), "no picture").unwrap();
    assert!(run::package(&ask).unwrap_err().contains("i.png"));
    assert_eq!(names(&app.join("Contents/Resources")), ["AppIcon.icns", "deep", "new.txt"]);
    assert_eq!(names(&out), ["My Shop.app"], "a failure left its work behind");

    fs::write(dir.join("i.png"), png(512, 512)).unwrap();
    let text = fs::read_to_string(&config).unwrap();
    fs::write(&config, text.replace("com.example.shop", "com.example.other")).unwrap();
    assert!(run::package(&ask).unwrap_err().contains("move it away first"));
    assert_eq!(names(&app.join("Contents/Resources")), ["AppIcon.icns", "deep", "new.txt"]);
}

#[test]
fn an_app_is_never_copied_into_itself_or_given_a_link() {
    let dir = settings("package-links");
    let config = dir.join("app.json");
    let ask = run::Package { program: &program(), config: &config, out: &dir.join("files/out"), sign: None, dmg: false };
    assert!(run::package(&ask).unwrap_err().contains("into itself"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc/hosts", dir.join("files/hosts")).unwrap();
        let ask = run::Package { out: &dir.join("out"), ..ask };
        assert!(run::package(&ask).unwrap_err().contains("only files and folders"));
        assert_eq!(names(&dir.join("out")), [""; 0]);
    }
}

#[test]
fn signing_and_disk_images_are_refused_away_from_macos() {
    assert!(package::tools_here(false, true).unwrap_err().contains("need macOS"));
    for (mac, asked) in [(false, false), (true, false), (true, true)] {
        assert_eq!(package::tools_here(mac, asked), Ok(()));
    }
}

#[test]
fn the_completions_offer_just_what_the_command_line_takes() {
    let told: Vec<&str> = args::USAGE.lines().map(|line| line.split("app ").nth(1).unwrap()).collect();
    let mut names: Vec<&str> = told.iter().map(|usage| usage.split(' ').next().unwrap()).collect();
    names.dedup();
    assert_eq!(names, complete::COMMANDS.iter().map(|command| command.name).collect::<Vec<_>>());
    for command in complete::COMMANDS {
        // A command has a line of usage for each way to call it.
        let mut offered = BTreeSet::new();
        for usage in told.iter().filter(|usage| usage.split(' ').next() == Some(command.name)) {
            let mut line = command.name.to_string();
            line.push_str(match command.takes {
                complete::Value::Nothing => "",
                complete::Value::Shell => " bash",
                _ => " shop",
            });
            let mut here = 0;
            for (option, value, about) in command.options.iter().filter(|(option, _, _)| usage.contains(option)) {
                here += 1;
                assert!(!about.contains(['\'', '"', ':', '[', ']']), "{about}");
                offered.insert(*option);
                // "--deb|--rpm" takes one of the two.
                if usage.contains(&format!("|{option}")) {
                    let other = format!("{} shop {option}", command.name);
                    assert!(parsed(&other).is_ok(), "{other:?} was refused");
                    continue;
                }
                // A flag stands alone; the others take a value.
                line.push_str(&format!(" {option}"));
                if *value != complete::Value::Nothing {
                    line.push_str(if *option == "--keystore-type" { " JKS" } else { " 80" });
                }
            }
            assert_eq!(usage.matches("--").count(), here, "{usage}");
            assert!(parsed(&line).is_ok(), "{line:?} was refused");
        }
        assert_eq!(offered.len(), command.options.len(), "{} has an option its usage lacks", command.name);
        assert!(!command.about.contains(['\'', '"', ':', '[', ']']), "{}", command.about);
        for &(_, shell) in complete::SHELLS {
            let script = complete::script(shell);
            assert!(script.contains(command.name), "{shell:?} lacks {}", command.name);
            for (option, _, _) in command.options {
                assert!(script.contains(option.trim_start_matches('-')), "{shell:?} lacks {option}");
            }
        }
    }
}

/// What a shell prints for `script`, run in `dir`.
fn shell_says(shell: &str, options: &[&str], script: &str, dir: &PathBuf) -> String {
    let mut run = std::process::Command::new(shell);
    let out = run.args(options).arg("-c").arg(script).current_dir(dir).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{shell}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
#[cfg_attr(windows, ignore = "the bash there may be another system's")]
fn bash_completes_commands_options_folders_and_shells() {
    let dir = folder("bash");
    fs::create_dir(dir.join("shop")).unwrap();
    fs::create_dir(dir.join("show room")).unwrap();
    fs::write(dir.join("shot.txt"), "").unwrap();
    // The words of the line, the last of which is being typed, and what is offered.
    for (words, offered) in [
        ("''", "new|serve|bundle|package|completions|doctor|help|"),
        ("se", "serve|"),
        ("x", ""),
        ("new sh", ""),
        ("serve sh", "shop|show room|"),
        ("serve -", "--port|"),
        ("serve --port ''", ""),
        ("serve --port sh", ""),
        ("serve --port 80 shop", "shop|"),
        ("bundle shop --", "--out|"),
        ("bundle --out show", "show room|"),
        ("package sh", "shop|show room|shot.txt|"),
        ("package shop --", "--config|--out|--sign|--dmg|--deb|--rpm|--msi|--apk|--keystore|--keystore-type|--key-alias|--ks-pass-env|--key-pass-env|"),
        ("package shop --dmg --", "--config|--out|--sign|--dmg|--deb|--rpm|--msi|--apk|--keystore|--keystore-type|--key-alias|--ks-pass-env|--key-pass-env|"),
        ("package --dmg sho", "shop|show room|shot.txt|"),
        ("package shop --config shot", "shot.txt|"),
        ("package shop --out show", "show room|"),
        ("package shop --sign sh", ""),
        ("package shop --dmg ''", "shop|show room|shot.txt|"),
        ("completions ''", "bash|zsh|fish|"),
        ("completions z", "zsh|"),
        ("doctor ''", ""),
        ("help ''", ""),
    ] {
        // Outside a completion compopt fails, as it does in the bash that lacks it.
        for (compopt, offered) in [("compopt() { :; }", offered.to_string()), ("", offered.replace("w r", "w\\ r"))] {
            let script = format!(
                "{}\n{compopt}\nCOMP_WORDS=(app {words}); COMP_CWORD=$((${{#COMP_WORDS[@]}} - 1)); _app; for it in \"${{COMPREPLY[@]}}\"; do printf '%s|' \"$it\"; done",
                complete::script(complete::Shell::Bash),
            );
            // (folders come in the order of the disk)
            let sorted = |text: &str| text.split_terminator('|').map(String::from).collect::<BTreeSet<_>>();
            assert_eq!(sorted(&shell_says("bash", &["--norc"], &script, &dir)), sorted(&offered), "app {words}");
        }
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// Only what the script asks of zsh's own functions, as they need a terminal.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "only macOS is sure to have zsh")]
fn zsh_is_asked_for_the_right_words() {
    let dir = folder("zsh");
    let start = "compdef() { print -r -- compdef $@; }; _describe() { print -r -- $1 ${(P)#2}; }; _arguments() { print -rl -- $words[1] $CURRENT $@; }\n";
    for (words, asked) in [
        ("''", "command 7\n"),
        ("new ''", "new\n2\n1:name: \n"),
        ("serve ''", "serve\n2\n--port[the port to listen on]:port: \n1:folder:_files -/\n"),
        ("bundle --out ''", "bundle\n3\n--out[the folder to write]:folder:_files -/\n1:folder:_files -/\n"),
        ("package ''", "package\n2\n--config[the settings file]:file:_files\n--out[the folder to write]:folder:_files -/\n--sign[the identity to sign with]:identity: \n--dmg[also write a disk image]\n--deb[make a package for Debian and Ubuntu instead]\n--rpm[make a package for Fedora and openSUSE instead]\n--msi[make a package for Windows instead]\n--apk[make a package for Android instead]\n--keystore[the keystore for release signing]:file:_files\n--keystore-type[the keystore format JKS or PKCS12]:type: \n--key-alias[the release key alias]:alias: \n--ks-pass-env[the keystore password environment variable]:name: \n--key-pass-env[the key password environment variable]:name: \n1:file:_files\n"),
        ("package --dmg ''", "package\n3\n--config[the settings file]:file:_files\n--out[the folder to write]:folder:_files -/\n--sign[the identity to sign with]:identity: \n--dmg[also write a disk image]\n--deb[make a package for Debian and Ubuntu instead]\n--rpm[make a package for Fedora and openSUSE instead]\n--msi[make a package for Windows instead]\n--apk[make a package for Android instead]\n--keystore[the keystore for release signing]:file:_files\n--keystore-type[the keystore format JKS or PKCS12]:type: \n--key-alias[the release key alias]:alias: \n--ks-pass-env[the keystore password environment variable]:name: \n--key-pass-env[the key password environment variable]:name: \n1:file:_files\n"),
        ("completions ''", "completions\n2\n1:shell:(bash zsh fish)\n"),
        ("doctor ''", ""),
        ("help ''", ""),
    ] {
        let script = format!("{start}{}\nwords=(app {words}); CURRENT=${{#words}}; _app", complete::script(complete::Shell::Zsh));
        assert_eq!(shell_says("zsh", &["-f"], &script, &dir), format!("compdef _app app\n{asked}"), "app {words}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// What fish offers for each line, as it prints it: one word to a line, then a tab and what it is for.
#[test]
#[ignore = "needs fish, which not every system has: run with --ignored"]
fn fish_offers_commands_options_folders_and_shells() {
    let dir = folder("fish");
    fs::create_dir(dir.join("shop")).unwrap();
    fs::create_dir(dir.join("show room")).unwrap();
    fs::write(dir.join("shot.txt"), "").unwrap();
    for (line, offered) in [
        ("", "new|serve|bundle|package|completions|doctor|help"),
        ("se", "serve"),
        ("x", ""),
        ("serve --", "--port"),
        ("bundle --", "--out"),
        ("bundle sh", "shop/|show room/"),
        ("package --", "--config|--out|--sign|--dmg|--deb|--rpm|--msi|--apk|--keystore|--keystore-type|--key-alias|--ks-pass-env|--key-pass-env"),
        ("package shop --dmg --", "--config|--out|--sign|--dmg|--deb|--rpm|--msi|--apk|--keystore|--keystore-type|--key-alias|--ks-pass-env|--key-pass-env"),
        ("package sh", "shop/|show room/|shot.txt"),
        ("completions ", "bash|zsh|fish"),
        ("completions z", "zsh"),
        ("help ", ""),
    ] {
        let script = format!("{}\ncomplete -C 'app {line}'", complete::script(complete::Shell::Fish));
        let said = shell_says("fish", &["--no-config"], &script, &dir);
        let words: BTreeSet<&str> = said.lines().map(|row| row.split('\t').next().unwrap()).collect();
        let wanted: BTreeSet<&str> = offered.split('|').filter(|word| !word.is_empty()).collect();
        assert_eq!(words, wanted, "app {line}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// A machine with everything, but for what `differs` answers.
fn machine(system: System, chrome: Option<&str>, differs: impl Fn(&Ask) -> Option<Answer>) -> Vec<doctor::Finding> {
    doctor::examine(system, chrome, &mut |ask| {
        differs(ask).unwrap_or_else(|| {
            Answer::Said(match ask.program {
                "rattle" => "usage: rattle COMMAND\n".into(),
                "python3" => "Python 3.14.2\n".into(),
                _ => "Chromium 140.0.1\n".into(),
            })
        })
    })
}

fn finding<'a>(findings: &'a [doctor::Finding], name: &str) -> &'a doctor::Finding {
    findings.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("no {name} in {findings:?}"))
}

fn is_missing(finding: &doctor::Finding) -> bool {
    matches!(&finding.state, State::Missing { fix } if !fix.is_empty())
}

#[test]
fn doctor_passes_a_machine_with_every_tool() {
    for system in [System::Mac, System::Windows, System::Other] {
        let findings = machine(system, None, |_| None);
        assert!(doctor::healthy(&findings), "{findings:?}");
        assert!(findings.iter().all(|f| f.state == State::Ready), "{findings:?}");
        assert_eq!(findings.iter().any(|f| f.name == "Chrome"), system != System::Windows);
    }
    let text = doctor::report(&machine(System::Mac, None, |_| None));
    assert!(text.starts_with("ok        Rattle  the compiler is on the path\nok        Python  Python 3.14.2\n"), "{text}");
    assert!(text.ends_with("This machine can build an app.\n"), "{text}");
}

#[test]
fn doctor_says_how_to_get_what_is_missing() {
    let findings = machine(System::Other, None, |ask| (ask.program == "rattle").then_some(Answer::Absent));
    assert!(is_missing(finding(&findings, "Rattle")) && !doctor::healthy(&findings));
    let text = doctor::report(&findings);
    assert!(text.starts_with("missing   Rattle  not found\n") && text.contains("put the Rattle compiler on the path"), "{text}");
    assert!(!text.contains("can build an app"), "{text}");
    // The compiler ends badly when it is asked for nothing it knows: it is there.
    let findings = machine(System::Other, None, |ask| (ask.program == "rattle").then(|| Answer::Failed("usage".into())));
    assert_eq!(finding(&findings, "Rattle").state, State::Ready);
    // A tool that is there and does not run: the line that says why.
    let findings = machine(System::Other, None, |ask| (ask.program == "python3").then(|| Answer::Failed("note: hm\nerror: no library\n".into())));
    let python = finding(&findings, "Python");
    assert!(is_missing(python) && python.detail == "python3 does not run: error: no library", "{python:?}");
}

#[test]
fn doctor_refuses_a_tool_that_is_too_old_or_has_no_version() {
    for (said, good) in [
        ("Python 3.9.0", true),
        ("Python 3.8.20", false),
        ("Python 3.100.0rc1", true),
        ("Python 4.0", true),
        ("Python 2.7.18", false),
        ("Python", false),
        ("", false),
    ] {
        let findings = machine(System::Other, None, |ask| (ask.program == "python3").then(|| Answer::Said(said.into())));
        assert_eq!(finding(&findings, "Python").state == State::Ready, good, "{said:?}");
        assert_eq!(doctor::healthy(&findings), good, "{said:?}");
    }
    // On Windows `python3` may be a stand-in that only names a shop; `python` is the real one.
    let stand_in = |ask: &Ask| match ask.program {
        "python3" => Some(Answer::Failed("Python was not found".into())),
        "python" => Some(Answer::Said("Python 3.12.1".into())),
        _ => None,
    };
    assert_eq!(finding(&machine(System::Windows, None, stand_in), "Python").detail, "Python 3.12.1");
    let python = machine(System::Other, None, stand_in);
    assert!(is_missing(finding(&python, "Python")) && finding(&python, "Python").detail.contains("Python was not found"));
}

#[test]
fn doctor_can_do_without_chrome_and_takes_the_one_it_is_given() {
    let findings = machine(System::Mac, None, |ask| (!["rattle", "python3"].contains(&ask.program)).then_some(Answer::Absent));
    assert!(is_missing(finding(&findings, "Chrome")) && doctor::healthy(&findings));
    assert!(doctor::report(&findings).contains("\noptional  Chrome "));
    // CHROME that names nothing is not passed over for another, as in the tests.
    let findings = machine(System::Mac, Some("/no/chrome"), |ask| (ask.program == "/no/chrome").then_some(Answer::Absent));
    assert!(is_missing(finding(&findings, "Chrome")));
    let findings = machine(System::Mac, Some("/my/chrome"), |ask| (ask.program == "/my/chrome").then(|| Answer::Said("Mine 1.0\u{1b}[2J".into())));
    assert_eq!(finding(&findings, "Chrome").detail, "Mine 1.0[2J", "a control character went to the terminal");
}

#[test]
fn resources_and_icon_stay_inside_the_folder_of_the_settings() {
    let with = |key: &str, value: &str| {
        package::config(&format!(r#"{{"name": "Shop", "id": "com.example.shop", "version": "1.0", "{key}": {}}}"#, json::encode(&json::Value::String(value.to_string()))))
    };
    for key in ["resources", "icon"] {
        for bad in ["", "/home/me/.ssh", "\\x", "../files", "files/../../x", "a\\..\\b", "C:\\Users", "C:files", ".."] {
            let error = with(key, bad).unwrap_err();
            assert!(error.starts_with(key), "{key} {bad:?}: {error}");
        }
        for good in ["files", "./files", "files/deep", "a..b", "icon.png"] {
            assert!(with(key, good).is_ok(), "{key} {good:?}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_link_in_the_place_of_the_resources_is_refused() {
    let dir = settings("package-link");
    let secret = dir.join("secret");
    fs::create_dir_all(&secret).unwrap();
    fs::write(secret.join("key"), "private").unwrap();
    fs::remove_dir_all(dir.join("files")).unwrap();
    std::os::unix::fs::symlink(&secret, dir.join("files")).unwrap();
    let ask = run::Package { program: &program(), config: &dir.join("app.json"), out: &dir.join("out"), sign: None, dmg: false };
    let error = run::package(&ask).unwrap_err();
    assert!(error.contains("not a link"), "{error}");
    assert!(!dir.join("out/My Shop.app").exists());
    let error = run::deb(&program(), &dir.join("app.json"), &dir.join("out")).unwrap_err();
    assert!(error.contains("not a link"), "{error}");
}

#[cfg(unix)]
#[test]
fn no_part_of_the_way_to_the_resources_or_the_icon_may_be_a_link() {
    use std::os::unix::fs::symlink;
    let dir = settings("package-way");
    let outside = folder("package-way-outside");
    fs::create_dir(outside.join("private")).unwrap();
    fs::write(outside.join("private/key"), "private").unwrap();
    fs::write(outside.join("i.png"), png(512, 512)).unwrap();
    symlink(&outside, dir.join("way")).unwrap();
    symlink(outside.join("i.png"), dir.join("link.png")).unwrap();
    let program = dir.join("shop");
    fs::write(&program, [&b"\x7fELF\x02\x01"[..], &[0; 12], &[62, 0], &[0; 44]].concat()).unwrap();
    let (config, out) = (dir.join("app.json"), dir.join("out"));
    for (key, place, fine) in [("resources", "way/private", false), ("icon", "way/i.png", false), ("icon", "link.png", false), ("icon", "./i.png", true), ("resources", "files/deep", true)] {
        let text = format!(r#"{{"name": "Shop", "id": "com.example.shop", "version": "1.0", "maintainer": "Example <shop@example.com>", "description": "Sells tea", "{key}": "{place}"}}"#);
        fs::write(&config, text).unwrap();
        let ask = run::Package { program: &program, config: &config, out: &out, sign: None, dmg: false };
        // On a Mac this program, a header alone, cannot be signed.
        if !(fine && cfg!(target_os = "macos")) {
            assert_eq!(run::package(&ask).is_ok(), fine, "{key} {place}");
        }
        assert_eq!(run::deb(&program, &config, &out).is_ok(), fine, "{key} {place}");
        assert_eq!(out.join("com.example.shop_1.0_amd64.deb").exists(), fine, "{key} {place}");
    }
}

#[cfg(unix)]
#[test]
fn a_bundle_takes_no_file_through_a_link() {
    use std::os::unix::fs::symlink;
    let parent = folder("bundle-way");
    let outside = parent.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("notes.txt"), "private").unwrap();
    // The folder of the assets is a link.
    let app = parent.join("one");
    fs::create_dir(&app).unwrap();
    fs::write(app.join("index.html"), "<p>hi</p>").unwrap();
    symlink(&outside, app.join("assets")).unwrap();
    assert!(run::bundle(&app, None).is_err());
    // One file of them is.
    let app = run::create(&parent, "two").unwrap();
    symlink(outside.join("notes.txt"), app.join("assets/notes.txt")).unwrap();
    assert!(run::bundle(&app, None).is_err());
    fs::remove_file(app.join("assets/notes.txt")).unwrap();
    assert!(run::bundle(&app, None).is_ok());
}
