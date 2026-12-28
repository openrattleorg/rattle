// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! A page pointed at the hashed assets, and the index of a folder. Pure.
//!
//! The scan knows as much HTML as it needs to find attributes and no more:
//! tags, their quoted and unquoted attribute values, comments and
//! declarations (`<!...>`), and the raw text of `script` and `style`, where
//! a `<` starts no tag. Values are taken as written: a name with a character
//! reference (`&amp;`) or a percent escape is not looked up, and so is
//! reported as missing rather than guessed at.

/// The folder under an app's folder that `bundle` hashes.
pub const ASSETS: &str = "assets";

/// The path to serve for a request of `path` when it names a folder: its
/// `index.html`. `None` for a path that names a file.
pub fn with_index(path: &str) -> Option<String> {
    path.ends_with('/').then(|| format!("{path}index.html"))
}

/// `html` with each `src` and `href` that names a file of `assets/` sent to
/// its hashed name, which `hashed` gives (a name relative to `assets/` in,
/// the hashed one out), and `import_map` (the text of a
/// `<script type="importmap">`) put before the first script, if there is one.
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
        let end = attributes(html, name_end, |value_start, value_end| {
            let value = &html[value_start..value_end];
            let Some((lead, name, tail)) = asset_reference(value) else { return Ok(()) };
            let Some(new) = hashed(name) else {
                return Err(format!("the page names {ASSETS}/{name}, which is not in {ASSETS}/"));
            };
            out.push_str(&html[copied..value_start]);
            out.push_str(lead);
            out.push_str(ASSETS);
            out.push('/');
            out.push_str(&new);
            out.push_str(tail);
            copied = value_end;
            Ok(())
        })?;
        at = end;
        if tag == "script" || tag == "style" {
            // Raw text: nothing in it is a tag until its own end tag.
            at = find_raw_text_end(html, at, &tag).unwrap_or(html.len());
        }
    }
    out.push_str(&html[copied..]);
    Ok(out)
}

/// For a value that names a file of `assets/`: what comes before `assets/`
/// (`""`, `"/"` or `"./"`), the file's name, and its `?query` or `#part`.
fn asset_reference(value: &str) -> Option<(&str, &str, &str)> {
    let (lead, rest) = ["/", "./", ""].iter().find_map(|lead| {
        let rest = value.strip_prefix(lead)?.strip_prefix(ASSETS)?.strip_prefix('/')?;
        Some((*lead, rest))
    })?;
    let split = rest.find(['?', '#']).unwrap_or(rest.len());
    let (name, tail) = rest.split_at(split);
    (!name.is_empty()).then_some((lead, name, tail))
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
/// of the value of each `src` and `href`, quoted or not. Gives the place just
/// after the tag's `>`.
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
            at = (value_end + 1).min(html.len());
        } else {
            let value_start = at;
            while at < bytes.len() && !bytes[at].is_ascii_whitespace() && bytes[at] != b'>' {
                at += 1;
            }
            if name == "src" || name == "href" {
                found(value_start, at)?;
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
