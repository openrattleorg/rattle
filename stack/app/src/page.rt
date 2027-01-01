// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! A page pointed at the hashed assets, and the index of a folder. Pure.
//!
//! The scan knows as much HTML as it needs to find attributes and no more:
//! tags, their quoted and unquoted attribute values, comments and
//! declarations (`<!...>`), and the raw text of `script` and `style`, where
//! a `<` starts no tag. A name with a character reference (`&amp;`) is not
//! looked up, and so is reported as missing rather than guessed at.

use assets::Target;

/// The folder under an app's folder that `bundle` hashes.
pub const ASSETS: &str = "assets";

/// Whether the `Host` of a request names this machine: `localhost`, a name
/// under it, or a loopback address, each with any port.
///
/// `serve` listens on 127.0.0.1, but a web page can reach that too: its owner
/// lets a name of their own point at 127.0.0.1, and then the browser lets the
/// page read what answers there (DNS rebinding). The browser still sends that
/// name as the `Host`.
pub fn is_local(host: &str) -> bool {
    let name = match host.strip_prefix('[').and_then(|rest| rest.split_once(']')) {
        Some((address, port)) if port.is_empty() || port.starts_with(':') => {
            return address.parse::<std::net::Ipv6Addr>().is_ok_and(|a| a.is_loopback());
        }
        Some(_) => return false,
        None => host.split_once(':').map_or(host, |(name, _)| name).to_ascii_lowercase(),
    };
    name == "localhost" || name.ends_with(".localhost") || name.parse::<std::net::Ipv4Addr>().is_ok_and(|a| a.is_loopback())
}

/// The path to serve for a request of `path` when it names a folder: its
/// `index.html`. `None` for a path that names a file.
pub fn with_index(path: &str) -> Option<String> {
    path.ends_with('/').then(|| format!("{path}index.html"))
}

/// `html` with each `src`, `href`, `poster`, URL of a `srcset`, and `url(...)`
/// or `@import` of a `style` attribute or element that names a file of
/// `assets/` sent to its hashed name, which `hashed` gives (a name
/// relative to `assets/` in, the hashed one out), and `import_map` (the text of
/// a `<script type="importmap">`) put before the first script, if there is one.
/// An error names an asset the page wants and `hashed` does not know.
pub fn rewrite(html: &str, hashed: impl Fn(&str) -> Option<String>, import_map: Option<&str>) -> Result<String, String> {
    let bytes = html.as_bytes();
    let mut out = String::with_capacity(html.len() + 256);
    let mut copied = 0;
    let mut map = import_map;
    let mut at = 0;
    while let Some(offset) = html[at..].find('<') {
        let start = at + offset;
        let rest = &html[start..];
        if rest.starts_with("<!--") {
            at = rest.find("-->").map_or(html.len(), |end| start + end + 3);
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") || rest.starts_with("</") {
            at = rest.find('>').map_or(html.len(), |end| start + end + 1);
            continue;
        }
        let name_end = tag_name_end(bytes, start + 1);
        if name_end == start + 1 {
            // A `<` that starts no tag, as in `a < b`.
            at = start + 1;
            continue;
        }
        let tag = html[start + 1..name_end].to_ascii_lowercase();
        if tag == "script" {
            if let Some(text) = map.take() {
                out.push_str(&html[copied..start]);
                out.push_str("<script type=\"importmap\">");
                out.push_str(text);
                out.push_str("</script>\n");
                copied = start;
            }
        }
        let mut found = |value_start: usize, value_end: usize| {
            let value = &html[value_start..value_end];
            let Some((lead, name, tail)) = asset_reference(value) else { return Ok(()) };
            let Some(new) = hashed(&name) else {
                return Err(format!("the page names {ASSETS}/{name}, which is not in {ASSETS}/"));
            };
            out.push_str(&html[copied..value_start]);
            out.push_str(lead);
            out.push_str(ASSETS);
            out.push('/');
            out.push_str(&new);
            out.push_str(&tail);
            copied = value_end;
            Ok(())
        };
        at = attributes(html, name_end, &mut found)?;
        if tag == "textarea" {
            // Markup in the initial value is text until the matching end tag.
            at = find_raw_text_end(html, at, &tag).unwrap_or(html.len());
            continue;
        }
        if tag == "style" {
            let end = find_raw_text_end(html, at, &tag).unwrap_or(html.len());
            styles(html, at, end, &[], &mut found)?;
        }
        if tag == "script" || tag == "style" {
            // Raw text: nothing in it is a tag until its own end tag.
            at = find_raw_text_end(html, at, &tag).unwrap_or(html.len());
        }
    }
    out.push_str(&html[copied..]);
    Ok(out)
}

/// For a value that names a file of `assets/`: what comes before `assets/`
/// (blanks, and `/` or `./`), the file's name, and what comes after it (its
/// `?query` or `#part`, and blanks). A browser drops the blanks. The name is
/// found as `assets` does in a style sheet, so `assets/a/../%62.png` is
/// `b.png`. A value that starts with `assets/` and leads out of it keeps its
/// name as written, and no file has that one.
fn asset_reference(value: &str) -> Option<(&str, String, String)> {
    let (url, blanks) = value.split_at(value.trim_ascii_end().len());
    let start = url.trim_ascii_start();
    let path = ["/", "./"].into_iter().find_map(|lead| start.strip_prefix(lead)).unwrap_or(start);
    let lead = &url[..url.len() - path.len()];
    let in_assets = |path: &str| Some(path.strip_prefix(ASSETS)?.strip_prefix('/')?.to_owned());
    // The pages are at the top of the app's folder, beside `assets/`.
    let resolved = match assets::target("index.html", path) {
        Ok(Target::File { path, rest }) => in_assets(&path).map(|name| (name, rest)),
        _ => None,
    };
    let (name, tail) = resolved.or_else(|| {
        let (path, tail) = path.split_at(path.find(['?', '#']).unwrap_or(path.len()));
        Some((in_assets(path)?, tail.to_owned()))
    })?;
    (!name.is_empty()).then(|| (lead, name, tail + blanks))
}

fn tag_name_end(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    if i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') {
            i += 1;
        }
    }
    i
}

/// Walks the attributes of a tag from `at`, calling `found` with the bounds
/// of the value of each `src` and `href`, quoted or not, and of each URL that
/// `pictures` finds. Gives the place just after the tag's `>`.
fn attributes(html: &str, mut at: usize, mut found: impl FnMut(usize, usize) -> Result<(), String>) -> Result<usize, String> {
    let bytes = html.as_bytes();
    loop {
        while at < bytes.len() && (bytes[at].is_ascii_whitespace() || bytes[at] == b'/') {
            at += 1;
        }
        if at >= bytes.len() {
            return Ok(at);
        }
        if bytes[at] == b'>' {
            return Ok(at + 1);
        }
        let name_start = at;
        while at < bytes.len() && !bytes[at].is_ascii_whitespace() && !matches!(bytes[at], b'=' | b'>' | b'/') {
            at += 1;
        }
        let name = html[name_start..at].to_ascii_lowercase();
        let mut look = at;
        while look < bytes.len() && bytes[look].is_ascii_whitespace() {
            look += 1;
        }
        if look >= bytes.len() || bytes[look] != b'=' {
            continue;
        }
        at = look + 1;
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if at < bytes.len() && matches!(bytes[at], b'"' | b'\'') {
            let quote = bytes[at];
            let value_start = at + 1;
            let value_end = html[value_start..].find(quote as char).map_or(html.len(), |end| value_start + end);
            if name == "src" || name == "href" {
                found(value_start, value_end)?;
            }
            pictures(html, &name, value_start, value_end, &mut found)?;
            at = (value_end + 1).min(html.len());
        } else {
            let value_start = at;
            while at < bytes.len() && !bytes[at].is_ascii_whitespace() && bytes[at] != b'>' {
                at += 1;
            }
            if name == "src" || name == "href" {
                found(value_start, at)?;
            }
            pictures(html, &name, value_start, at, &mut found)?;
        }
    }
}

/// The character references of a quote, as the common tools write them:
/// `&#x27;` is what Python's `html.escape` gives.
const QUOTES: &[(&str, u8)] =
    &[("&quot;", b'"'), ("&#34;", b'"'), ("&#x22;", b'"'), ("&apos;", b'\''), ("&#39;", b'\''), ("&#x27;", b'\'')];

/// Calls `found` with the bounds of each URL of a style that names a file of
/// `assets/`. `quotes` are the character references that stand for a quote: a
/// `style` attribute has them, as in `url(&quot;assets/a.png&quot;)`. A name
/// with an escape of CSS (`a\ b.png`) is an error, as its hashed name can't be
/// put in its place.
fn styles(html: &str, start: usize, end: usize, quotes: &[(&str, u8)], found: &mut impl FnMut(usize, usize) -> Result<(), String>) -> Result<(), String> {
    // The sheet, and where in the page each of its bytes comes from.
    let (mut sheet, mut from) = (Vec::new(), Vec::new());
    let mut at = start;
    while at < end {
        let quote = quotes.iter().find(|(name, _)| html.as_bytes()[at..end].starts_with(name.as_bytes()));
        sheet.push(quote.map_or(html.as_bytes()[at], |(_, byte)| *byte));
        from.push(at);
        at += quote.map_or(1, |(name, _)| name.len());
    }
    for reference in assets::css::references(&sheet) {
        let Ok(url) = std::str::from_utf8(&reference.value) else { continue };
        if asset_reference(url).is_none() {
            continue;
        }
        let written = &sheet[reference.start..reference.end];
        let Some(first) = written.windows(url.len()).position(|part| part == url.as_bytes()) else {
            return Err(format!("the page names {url} in a style with an escape: write it without one"));
        };
        let first = reference.start + first;
        found(from[first], from.get(first + url.len()).copied().unwrap_or(end))?;
    }
    Ok(())
}

/// Calls `found` with the bounds of each URL in a value that names pictures: a
/// `style`, a `poster`, or a `srcset` (`imagesrcset` on a preload). A `srcset` is split as
/// a browser does it: a URL ends at a blank, and the commas at its end aren't
/// part of it. A comma inside it is, as in `data:image/png;base64,AAAA`. The
/// next comma after the blank ends its `2x` or `640w` (one in parentheses too,
/// which no valid `srcset` has).
fn pictures(html: &str, name: &str, start: usize, end: usize, found: &mut impl FnMut(usize, usize) -> Result<(), String>) -> Result<(), String> {
    if name == "style" {
        return styles(html, start, end, QUOTES, found);
    }
    if name == "poster" {
        return found(start, end);
    }
    if name != "srcset" && name != "imagesrcset" {
        return Ok(());
    }
    let bytes = html.as_bytes();
    let mut at = start;
    loop {
        while at < end && (bytes[at].is_ascii_whitespace() || bytes[at] == b',') {
            at += 1;
        }
        if at == end {
            return Ok(());
        }
        let url = at;
        while at < end && !bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let mut url_end = at;
        while bytes[url_end - 1] == b',' {
            url_end -= 1;
        }
        found(url, url_end)?;
        if url_end == at {
            while at < end && bytes[at] != b',' {
                at += 1;
            }
        }
    }
}

/// Finds the end tag for raw text, requiring a delimiter after its name.
/// A prefix such as `</scripture>` is text, not an end tag.
fn find_raw_text_end(html: &str, from: usize, tag: &str) -> Option<usize> {
    let closing = format!("</{tag}");
    let haystack = html.as_bytes();
    let needle = closing.as_bytes();
    let last = haystack.len().checked_sub(needle.len())?;
    (from..=last).find(|&i| {
        haystack[i..i + needle.len()].eq_ignore_ascii_case(needle)
            && haystack.get(i + needle.len()).is_some_and(|byte| {
                byte.is_ascii_whitespace() || matches!(*byte, b'/' | b'>')
            })
    })
}
