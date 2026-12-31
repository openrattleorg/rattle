// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! The request loop and the open-document store.

use crate::framing::{read_message, write_message};
use crate::position::LineIndex;
use antt_ide::{Analysis, DefSite, FrontEnd, ReadFile, Severity, TokenKind};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};

/// JSON-RPC error codes the server uses.
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_REQUEST: i64 = -32600;
const INVALID_PARAMS: i64 = -32602;
const SERVER_NOT_INITIALIZED: i64 = -32002;
const INTERNAL_ERROR: i64 = -32603;
const REQUEST_FAILED: i64 = -32803;

/// A request's failure: the JSON-RPC error code and message.
type RpcError = (i64, String);

/// Why a document's text arrives ([`Server::update`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cause {
    Opened,
    Changed,
    Saved,
}

/// One open document: the editor's text and what the front end made of it.
struct Document {
    /// Own the text and positions together so replacing a document invalidates its index.
    index: LineIndex<'static>,
    analysis: Option<Box<dyn Analysis>>,
    /// The analysis that was made for the last hover or jump which `analysis` could not answer.
    asked: Option<Box<dyn Analysis>>,
    /// The files the analysis read that the last published diagnostics said had changed on disk,
    /// each as the message named it ([`describe`]).
    said_changed: Vec<String>,
    /// Whether the text has changed since the document was opened or last saved. An edited
    /// document's text was analyzed when the edit arrived, so its save analyzes it again only if a
    /// file it read has changed since; the save of an unedited one always asks for a reload.
    edited: bool,
}

pub struct Server<'f> {
    front_ends: &'f [&'f dyn FrontEnd],
    docs: HashMap<String, Document>,
    initialized: bool,
    plain_hover: bool,
    shutdown: bool,
    /// When the files the open documents' analyses read were last checked for changes on disk.
    looked: Option<std::time::Instant>,
    /// The least time between two such checks ([`Server::stale_imports`]): an editor sends a
    /// message at every keystroke, and a document can read hundreds of files.
    look_every: std::time::Duration,
}

/// Writes `line` and a newline on standard error (the editor's output pane) in one write.
/// `eprintln!` panics if that write fails, which would end the session, so
/// `clippy::print_stderr` denies it outside tests. A failure here is dropped: the log is an aside.
fn log(line: std::fmt::Arguments<'_>) {
    let _ = std::io::stderr()
        .lock()
        .write_all(format!("{line}\n").as_bytes());
}

/// [`FrontEnd::analyze_near`], unless the `last` analysis was long. A panic (a bug in a front end) must not end the session or leave the document unregistered: it becomes the document's one diagnostic.
fn analyzed(
    f: &dyn FrontEnd,
    (path, text): (&str, &str),
    near: (u32, bool),
    last: Option<&dyn Analysis>,
) -> Box<dyn Analysis> {
    let analyze = || match last.is_some_and(|it| it.is_long_again(near.1)) {
        true => f.analyze(path, text),
        false => f.analyze_near(path, text, near.0, near.1),
    };
    let failed = |payload: Box<dyn std::any::Any + Send>| {
        let what = (payload.downcast_ref::<String>().map(String::as_str))
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("(no message)");
        let name = f.name();
        log(format_args!(
            "antt lsp: {path}: the {name} front end panicked: {what}"
        ));
        Box::new(Failed(format!(
            "internal error while analyzing this file ({name} front end): {what}"
        ))) as Box<dyn Analysis>
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(analyze)).unwrap_or_else(failed)
}

/// Serve until `exit` (or end of input). `Ok(true)` if `shutdown` preceded `exit` — the
/// process exit code the protocol prescribes follows from it.
pub fn run(
    input: &mut impl BufRead,
    output: &mut impl Write,
    front_ends: &[&dyn FrontEnd],
) -> io::Result<bool> {
    let mut server = Server::new(front_ends);
    while let Some(body) = read_message(input)? {
        let msg: Value = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => {
                let err = error_response(Value::Null, -32700, &format!("parse error: {e}"));
                write_message(output, &err)?;
                continue;
            }
        };
        if msg.get("method").and_then(Value::as_str) == Some("exit") {
            return Ok(server.shutdown);
        }
        // one message's failure — a panic anywhere below, the checker included — costs that
        // message, not the editor session: a request gets InternalError; a notification has nothing to
        // answer, so the editor is asked to show the words
        let id = msg.get("id").cloned();
        let outs = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            server.handle(msg)
        })) {
            Ok(outs) => outs,
            Err(p) => {
                let what = p
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| p.downcast_ref::<&str>().copied())
                    .unwrap_or("(no message)");
                log(format_args!("antt lsp: internal error (panic): {what}"));
                match id {
                    Some(id) => vec![error_response(
                        id,
                        INTERNAL_ERROR,
                        &format!("internal error: {what}"),
                    )],
                    None => vec![show_error(&format!(
                        "antt lsp: internal error: {what}. That is a bug in the tool, not a mistake in your source. What the editor shows of the file may be out of date until its next change"
                    ))],
                }
            }
        };
        for out in outs {
            write_message(output, &out)?;
        }
    }
    Ok(server.shutdown)
}

impl<'f> Server<'f> {
    pub fn new(front_ends: &'f [&'f dyn FrontEnd]) -> Server<'f> {
        Server {
            front_ends,
            docs: HashMap::new(),
            initialized: false,
            plain_hover: false,
            shutdown: false,
            looked: None,
            look_every: std::time::Duration::from_secs(1),
        }
    }

    /// Sets the least time between two checks of the files the open documents read (one second by
    /// default).
    pub fn looking_every(mut self, d: std::time::Duration) -> Server<'f> {
        self.look_every = d;
        self
    }

    /// One incoming message; the messages to send in reply (a response, notifications, both or
    /// neither).
    pub fn handle(&mut self, msg: Value) -> Vec<Value> {
        let method = msg.get("method").and_then(Value::as_str).map(str::to_owned);
        // a save has just written a file, so the check below does not wait out its interval
        let saved = method.as_deref() == Some("textDocument/didSave");
        let id = msg.get("id").cloned();
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let mut out = match (method, id) {
            (Some(m), Some(id)) => self.request(&m, id, params),
            (Some(m), None) => self.notification(&m, params),
            // a response to something we sent (we send no requests) or junk: ignore
            (None, _) => Vec::new(),
        };
        // no file is watched, so every message is a chance to check the files the documents read
        if self.initialized && !self.shutdown {
            out.extend(self.stale_imports(saved));
        }
        out
    }

    fn request(&mut self, method: &str, id: Value, params: Value) -> Vec<Value> {
        if !self.initialized && method != "initialize" {
            return vec![error_response(
                id,
                SERVER_NOT_INITIALIZED,
                "not initialized",
            )];
        }
        if self.shutdown {
            return vec![error_response(id, INVALID_REQUEST, "shut down")];
        }
        let result = match method {
            "initialize" if self.initialized => Err((
                INVALID_REQUEST,
                "initialize was already received".to_owned(),
            )),
            "initialize" => {
                self.initialized = true;
                // The client lists formats in order of preference. Keep Markdown as the default.
                let formats = &params["capabilities"]["textDocument"]["hover"]["contentFormat"];
                self.plain_hover = formats
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find_map(|format| match format.as_str()? {
                        "plaintext" => Some(true),
                        "markdown" => Some(false),
                        _ => None,
                    })
                    .unwrap_or(false);
                Ok(self.capabilities())
            }
            "shutdown" => {
                self.shutdown = true;
                Ok(Value::Null)
            }
            "textDocument/semanticTokens/full" => self.semantic_tokens(&params),
            "textDocument/hover" => self.hover(&params),
            "textDocument/definition" => self.definition(&params),
            "textDocument/formatting" => self.formatting(&params),
            _ => Err((METHOD_NOT_FOUND, format!("no such method: {method}"))),
        };
        vec![match result {
            Ok(v) => json!({"jsonrpc": "2.0", "id": id, "result": v}),
            Err((code, msg)) => error_response(id, code, &msg),
        }]
    }

    fn notification(&mut self, method: &str, params: Value) -> Vec<Value> {
        // Ignore notifications outside the session. The run loop handles `exit` separately.
        if !self.initialized || self.shutdown {
            return Vec::new();
        }
        match method {
            "textDocument/didOpen" => {
                let doc = &params["textDocument"];
                match (doc["uri"].as_str(), doc["text"].as_str()) {
                    (Some(uri), Some(text)) => self.update(uri, text.to_owned(), Cause::Opened),
                    _ => Vec::new(),
                }
            }
            // full-document sync: the last change carries the whole text
            "textDocument/didChange" => {
                let uri = params["textDocument"]["uri"].as_str();
                let text = params["contentChanges"]
                    .as_array()
                    .and_then(|cs| cs.last())
                    .and_then(|c| c["text"].as_str());
                match (uri, text) {
                    (Some(uri), Some(text)) => self.update(uri, text.to_owned(), Cause::Changed),
                    _ => Vec::new(),
                }
            }
            "textDocument/didSave" => {
                let uri = params["textDocument"]["uri"].as_str();
                // with includeText the editor sends the saved text; otherwise re-run on ours
                let text = params["text"].as_str().map(str::to_owned).or_else(|| {
                    uri.and_then(|u| self.docs.get(u))
                        .map(|d| d.index.text().to_owned())
                });
                match (uri, text) {
                    (Some(uri), Some(text)) => self.update(uri, text, Cause::Saved),
                    _ => Vec::new(),
                }
            }
            "textDocument/didClose" => match params["textDocument"]["uri"].as_str() {
                Some(uri) => {
                    self.docs.remove(uri);
                    vec![publish_diagnostics(uri, Vec::new())]
                }
                None => Vec::new(),
            },
            // initialized, $/cancelRequest, $/setTrace, workspace/didChangeConfiguration, …
            _ => Vec::new(),
        }
    }

    fn capabilities(&self) -> Value {
        let legend: Vec<&str> = TokenKind::ALL.iter().map(|k| token_type_name(*k)).collect();
        json!({
            "capabilities": {
                "positionEncoding": "utf-16",
                // `save` is what makes an editor send didSave at all
                "textDocumentSync": {"openClose": true, "change": 1, "save": true},
                "hoverProvider": true,
                "definitionProvider": true,
                "documentFormattingProvider": true,
                "semanticTokensProvider": {
                    "legend": {"tokenTypes": legend, "tokenModifiers": []},
                    "full": true
                }
            },
            "serverInfo": {"name": "antt", "version": env!("CARGO_PKG_VERSION")}
        })
    }

    /// Store the text, analyze it with the front end that handles this path, publish what it
    /// found. A file no front end handles is stored (so later requests do not fail) but not
    /// analyzed.
    fn update(&mut self, uri: &str, text: String, cause: Cause) -> Vec<Value> {
        // the same text as last analyzed: nothing to do, unless this is a save that reloads (of an
        // unedited document, or of one that read a file which has changed on disk since)
        let reuse = if let Some(d) = self.docs.get_mut(uri)
            && d.index.text() == text
        {
            let reload = cause == Cause::Saved
                && (!d.edited
                    || (d.analysis.as_mut()).is_some_and(|a| !a.changed_files().is_empty()));
            if cause == Cause::Saved {
                d.edited = false;
            }
            if !reload {
                return Vec::new();
            }
            true
        } else {
            false
        };
        let path = uri_to_path(uri);
        let front_end = self.front_ends.iter().find(|f| f.handles(&path, &text));
        if !self.docs.contains_key(uri) {
            // one line per document on stderr (the editor's output pane), so that "why is this
            // file not analyzed" has an answer
            match front_end {
                Some(f) => log(format_args!("antt lsp: {path}: {} front end", f.name())),
                None => log(format_args!(
                    "antt lsp: {path}: no front end reads this file"
                )),
            }
        }
        let at = if reuse {
            text.len()
        } else {
            let before = self.docs.get(uri).map_or("", |it| it.index.text());
            before
                .bytes()
                .zip(text.bytes())
                .take_while(|(a, b)| a == b)
                .count()
        };
        let last = self.docs.get(uri).and_then(|it| it.analysis.as_deref());
        let analysis = front_end.map(|f| analyzed(*f, (&path, &text), (at as u32, false), last));
        // Prepare diagnostics before replacing the document: the front end can panic here.
        let publish = |index: &LineIndex<'_>| match &analysis {
            Some(a) => vec![publish_diagnostics(
                uri,
                diagnostics_json(uri, index, a.as_ref(), &[]),
            )],
            None => Vec::new(),
        };
        if reuse {
            let doc = self.docs.get_mut(uri).expect("reloading an open document");
            let out = publish(&doc.index);
            doc.analysis = analysis;
            doc.asked = None;
            doc.said_changed.clear();
            return out;
        }
        let index = LineIndex::owned(text);
        let out = publish(&index);
        self.docs.insert(
            uri.to_owned(),
            Document {
                index,
                analysis,
                asked: None,
                said_changed: Vec::new(),
                edited: cause == Cause::Changed,
            },
        );
        out
    }

    /// Publishes again the diagnostics of each open document for which a file has changed on disk
    /// since it was analyzed, with the entries that [`diagnostics_json`] adds for such files.
    /// Analyses nothing, and sends nothing for a document whose changed files are the ones last
    /// reported. Does nothing within `look_every` of the last check, unless `whatever_the_interval`.
    fn stale_imports(&mut self, whatever_the_interval: bool) -> Vec<Value> {
        let now = std::time::Instant::now();
        if !whatever_the_interval
            && (self.looked).is_some_and(|at| now.duration_since(at) < self.look_every)
        {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut poll = antt_ide::FilePoll::default();
        for (uri, doc) in &mut self.docs {
            doc.asked
                .take_if(|it| !it.changed_files_in(&mut poll).is_empty());
            let Some(a) = &mut doc.analysis else { continue };
            let changed = a.changed_files_in(&mut poll);
            // compared in the message's own words, so a changed file that is then deleted, or comes
            // back, is reported again
            let paths: Vec<String> = changed.iter().map(describe).collect();
            if paths != doc.said_changed {
                out.push(publish_diagnostics(
                    uri,
                    diagnostics_json(uri, &doc.index, a.as_ref(), &changed),
                ));
                doc.said_changed = paths;
            }
        }
        // (taken after the check, which reads every file: one that takes longer than the interval is still followed by a pause)
        self.looked = Some(std::time::Instant::now());
        out
    }

    /// A document that is open and merely not analyzed (no front end reads it) is `None` —
    /// "no answer" — rather than a failed request the editor would report.
    fn doc_or_none(&self, params: &Value) -> Result<Option<(&Document, &dyn Analysis)>, RpcError> {
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or((INVALID_PARAMS, "missing textDocument.uri".to_owned()))?;
        match self.docs.get(uri) {
            None => Err((INVALID_REQUEST, format!("{uri} is not open"))),
            Some(doc) => Ok(doc.analysis.as_ref().map(|a| (doc, a.as_ref()))),
        }
    }

    /// As [`Server::doc_or_none`], with the request's place and an analysis that has the answers there.
    /// A place that the text does not have is `None` too.
    fn doc_at(
        &mut self,
        params: &Value,
    ) -> Result<Option<(&Document, &dyn Analysis, u32)>, RpcError> {
        let Some((doc, analysis)) = self.doc_or_none(params)? else {
            return Ok(None);
        };
        let Some(at) = Self::offset(doc, params)? else {
            return Ok(None);
        };
        let far = !analysis.answers_at(at);
        let uri = params["textDocument"]["uri"].as_str().expect("it is open");
        let doc = self.docs.get_mut(uri).expect("it is open");
        if far && !doc.asked.as_ref().is_some_and(|it| it.answers_at(at)) {
            let path = uri_to_path(uri);
            let f = (self.front_ends.iter()).find(|f| f.handles(&path, doc.index.text()));
            let last = doc.analysis.as_deref();
            doc.asked = f.map(|f| analyzed(*f, (&path, doc.index.text()), (at, true), last));
        }
        let analysis = if far { &doc.asked } else { &doc.analysis };
        Ok(analysis.as_deref().map(|it| (&*doc, it, at)))
    }

    /// The byte offset of the request's position. `None` if the text has no such line, or a number does not fit in 32 bits,
    /// which the protocol never sends. A character past the line's end is that end, as the protocol has it.
    fn offset(doc: &Document, params: &Value) -> Result<Option<u32>, RpcError> {
        let p = &params["position"];
        let (Some(line), Some(character)) = (p["line"].as_u64(), p["character"].as_u64()) else {
            return Err((INVALID_PARAMS, "missing position".to_owned()));
        };
        let (Ok(line), Ok(character)) = (u32::try_from(line), u32::try_from(character)) else {
            return Ok(None);
        };
        let idx = &doc.index;
        let last = idx.line_of(idx.text().len());
        Ok((line as usize <= last).then(|| idx.offset(line, character) as u32))
    }

    /// The tokens, in the protocol's relative encoding: five integers per token (line delta,
    /// start delta — from the previous token on the same line — length, type index, modifier
    /// bits), lengths in UTF-16 units. A token spanning lines (a block comment) is split per
    /// line, since clients need not support multi-line tokens.
    fn semantic_tokens(&self, params: &Value) -> Result<Value, RpcError> {
        let (doc, analysis) = match self.doc_or_none(params)? {
            Some(x) => x,
            // a document nobody analyzes has no tokens rather than an error
            None => return Ok(json!({"data": []})),
        };
        let idx = &doc.index;
        let text = idx.text();
        let mut data: Vec<u32> = Vec::new();
        let (mut prev_line, mut prev_col) = (0u32, 0u32);
        // a cursor so that columns are counted incrementally along a line, not from its start
        // for every token (a printed core file has very long lines)
        let (mut cur_off, mut cur_col, mut cur_line) = (0usize, 0u32, 0u32);
        let mut col_at = |line: u32, line_start: usize, off: usize| -> u32 {
            if line != cur_line || off < cur_off {
                (cur_off, cur_col, cur_line) = (line_start, 0, line);
            }
            cur_col += text[cur_off..off]
                .chars()
                .map(|c| c.len_utf16() as u32)
                .sum::<u32>();
            cur_off = off;
            cur_col
        };
        let mut tokens = analysis.tokens();
        tokens.sort_by_key(|t| t.span.start);
        let mut prev_end = 0u32;
        for t in tokens {
            // the front end promises disjoint tokens; one that breaks the promise is dropped
            // rather than encoded into a negative delta
            debug_assert!(t.span.start >= prev_end, "overlapping token {t:?}");
            if t.span.is_empty() || t.span.start < prev_end {
                continue;
            }
            prev_end = t.span.end;
            let l0 = idx.line_of(t.span.start as usize) as u32;
            // the last line the token has text on: a token ending exactly at a line start does
            // not reach into that line
            let mut l1 = idx.line_of(t.span.end as usize) as u32;
            if l1 > l0 && idx.line_span(l1 as usize).0 == t.span.end as usize {
                l1 -= 1;
            }
            for line in l0..=l1 {
                let (ls, le) = idx.line_span(line as usize);
                let s = (t.span.start as usize).max(ls);
                let e = (t.span.end as usize).min(le);
                if e <= s || !text.is_char_boundary(s) || !text.is_char_boundary(e) {
                    continue;
                }
                let c0 = col_at(line, ls, s);
                let c1 = col_at(line, ls, e);
                let dl = line - prev_line;
                let dc = if dl == 0 { c0 - prev_col } else { c0 };
                data.extend([dl, dc, c1 - c0, t.kind.index(), 0]);
                prev_line = line;
                prev_col = c0;
            }
        }
        Ok(json!({"data": data}))
    }

    fn hover(&mut self, params: &Value) -> Result<Value, RpcError> {
        let (kind, open, close) = if self.plain_hover {
            ("plaintext", "", "")
        } else {
            ("markdown", "```antt\n", "\n```")
        };
        let Some((doc, analysis, offset)) = self.doc_at(params)? else {
            return Ok(Value::Null);
        };
        let Some(h) = analysis.hover(offset) else {
            return Ok(Value::Null);
        };
        let idx = &doc.index;
        let (declared, instantiated) = h.shown();
        let mut value = format!("{open}{declared}{close}");
        if let Some(inst) = &instantiated {
            value += &format!("\n\nat this use:\n{open}{inst}{close}");
        }
        if let Some(cx) = &h.context {
            value += &format!("\n\ncontext:\n{open}{cx}{close}");
        }
        if let Some(doc) = &h.doc {
            value += &format!("\n\n{doc}");
        }
        Ok(json!({
            "contents": {"kind": kind, "value": value},
            "range": idx.range_json(h.span.start as usize, h.span.end as usize),
        }))
    }

    fn definition(&mut self, params: &Value) -> Result<Value, RpcError> {
        let Some((doc, analysis, offset)) = self.doc_at(params)? else {
            return Ok(Value::Null);
        };
        let uri = params["textDocument"]["uri"]
            .as_str()
            .expect("checked by doc_at()");
        // Location[]: one per candidate site (an overloaded constructor has several until the
        // elaborator picks one); null when there is none
        let idx = &doc.index;
        let locations: Vec<Value> = (analysis.definition(offset).into_iter())
            .filter_map(|site| match site {
                DefSite::ThisFile(span) => Some(
                    json!({"uri": uri, "range": idx.range_json(span.start as usize, span.end as usize)}),
                ),
                DefSite::OtherFile { path, span } => {
                    // another file's positions need its text: read it, best effort
                    let range = match std::fs::read_to_string(&path) {
                        Ok(text) => {
                            LineIndex::new(&text).range_json(span.start as usize, span.end as usize)
                        }
                        Err(_) => {
                            json!({"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}})
                        }
                    };
                    Some(json!({"uri": path_to_uri(&path), "range": range}))
                }
                // (there is no file for an editor to open)
                DefSite::BuiltIn { .. } | DefSite::Built { .. } => None,
            })
            .collect();
        if locations.is_empty() {
            return Ok(Value::Null);
        }
        Ok(Value::Array(locations))
    }

    /// `textDocument/formatting`: the front end's canonical form of the whole document as one edit
    /// replacing all of it — or no edits when the text is already canonical, and `null` when the
    /// front end has no formatter or the text does not parse (the editor then leaves the buffer
    /// alone; the parse error is already a diagnostic). Any other refusal is an error that says why.
    /// The request's options are ignored: the canonical form has none (`docs/tooling.md`, "The formatter").
    fn formatting(&self, params: &Value) -> Result<Value, RpcError> {
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or((INVALID_PARAMS, "missing textDocument.uri".to_owned()))?;
        let doc = self
            .docs
            .get(uri)
            .ok_or((INVALID_REQUEST, format!("{uri} is not open")))?;
        let path = uri_to_path(uri);
        let text = doc.index.text();
        let Some(front_end) = self.front_ends.iter().find(|f| f.handles(&path, text)) else {
            return Ok(Value::Null);
        };
        let formatted = (front_end.format(&path, text))
            .map_err(|why| (REQUEST_FAILED, format!("not formatted: {why}")))?;
        Ok(match formatted {
            None => Value::Null,
            Some(out) if out == text => json!([]),
            Some(out) => {
                json!([{"range": doc.index.range_json(0, text.len()), "newText": out}])
            }
        })
    }
}

/// The diagnostics of `analysis` as the protocol wants them; then an entry `Caught` for each panic that the front end caught
/// and went on from ([`Analysis::caught`]), at the top of the document, since it has no place of its own; then the entries for
/// `changed` ([`Analysis::changed_files`]). `ImportChanged`: one at each import, and one shared entry for the
/// modules with no import there. `ProjectChanged`: the project file.
fn diagnostics_json(
    uri: &str,
    idx: &LineIndex<'_>,
    analysis: &dyn Analysis,
    changed: &[ReadFile],
) -> Vec<Value> {
    let mut diags: Vec<Value> = analysis
        .diagnostics()
        .into_iter()
        .map(|d| {
            let mut j = json!({
                "range": idx.range_json(d.span.start as usize, d.span.end as usize),
                "severity": match d.severity {
                    Severity::Error => 1,
                    Severity::Warning => 2,
                    Severity::Information => 3,
                },
                "source": "antt",
                "code": d.kind,
                "message": d.message,
            });
            // LSP's DiagnosticRelatedInformation: places in this same document
            if !d.related.is_empty() {
                j["relatedInformation"] = (d.related.iter())
                    .map(|r| {
                        json!({
                            "location": {
                                "uri": uri,
                                "range": idx.range_json(
                                    r.span.start as usize,
                                    r.span.end as usize,
                                ),
                            },
                            "message": r.message,
                        })
                    })
                    .collect::<Vec<_>>()
                    .into();
            }
            j
        })
        .collect();
    let entry = |span: antt_ide::Span, code: &str, message: String| {
        json!({
            "range": idx.range_json(span.start as usize, span.end as usize),
            "severity": 3,
            "source": "antt",
            "code": code,
            "message": message,
        })
    };
    let top = antt_ide::Span::visible(idx.text(), 0, 0);
    for c in analysis.caught() {
        let mut caught = entry(
            top,
            "Caught",
            format!(
                "an internal check of the tool failed while this file was analyzed, and the analysis went on: some of its answers may be missing. That is a bug in the tool, not a mistake in your source. Please report it, with the file, to the tool's owners. In `{}` of module `{}`, during `{}`: {}",
                c.declaration, c.module, c.during, c.what
            ),
        );
        caught["severity"] = 2.into();
        diags.push(caught);
    }
    let mut through: Vec<&ReadFile> = Vec::new();
    for f in changed {
        match f {
            ReadFile::Module { import: None, .. } => through.push(f),
            ReadFile::Module {
                import: Some(at), ..
            } => {
                let message = import_changed_message(&describe(f), 0);
                diags.push(entry(*at, "ImportChanged", message));
            }
            ReadFile::Project { .. } => {
                diags.push(entry(top, "ProjectChanged", project_changed_message(f)));
            }
        }
    }
    // the modules with no import here: one entry for them all, at
    // the top of the document, naming the first few
    if !through.is_empty() {
        let mut named: Vec<String> = through.iter().take(3).map(|f| describe(f)).collect();
        if through.len() > named.len() {
            named.push(format!("{} more", through.len() - named.len()));
        }
        let message = import_changed_message(&named.join(", "), through.len());
        diags.push(entry(top, "ImportChanged", message));
    }
    diags
}

/// A changed file as a message names it: its module or that it is the project file, its path, and
/// whether it is still there.
fn describe(f: &ReadFile) -> String {
    let gone = |path: &str| match std::path::Path::new(path).exists() {
        true => "",
        false => ", no longer on disk",
    };
    match f {
        ReadFile::Module { name, path, .. } => format!("`{name}` ({path}{})", gone(path)),
        // ("now": it need not be the file that the analysis read)
        ReadFile::Project { path: Some(path) } => match gone(path) {
            "" => format!("the project file (now {path}), or one that it mounts,"),
            gone => format!("the project file ({path}{gone})"),
        },
        ReadFile::Project { path: None } => "the project file".to_owned(),
    }
}

/// What a document is told about files it read that no longer hold what was read: `which` names
/// them ([`describe`]); `through`: how many they are when the document does not import them itself
/// (0 for the one module at an import).
fn import_changed_message(which: &str, through: usize) -> String {
    let what = match through {
        0 => format!("module {which} has"),
        1 => format!("module {which}, which this document depends on, has"),
        _ => format!("modules that this document depends on, {which}, have"),
    };
    out_of_date(&format!(
        "{what} changed on disk since this document was analyzed"
    ))
}

/// What a document is told about its project file `f`, which has changed.
fn project_changed_message(f: &ReadFile) -> String {
    out_of_date(&format!(
        "{} has changed since this document was analyzed",
        describe(f)
    ))
}

/// `what` has happened; what follows from it for the document, and what to do.
fn out_of_date(what: &str) -> String {
    format!(
        "{what}, so the errors, hovers and definitions shown here may be out of date: save the document, even unchanged, to analyze it again"
    )
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// Asks the editor to show `message` as an error: for what has no request to answer and no document to mark.
fn show_error(message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "window/showMessage",
        "params": {"type": 1, "message": message}
    })
}

fn publish_diagnostics(uri: &str, diagnostics: Vec<Value>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": {"uri": uri, "diagnostics": diagnostics}
    })
}

/// The LSP semantic-token type each kind is shown as: standard types where one fits (so every
/// theme colors them), antt-specific ones — declared in the extension's package.json with a
/// standard supertype — where none does.
pub fn token_type_name(k: TokenKind) -> &'static str {
    match k {
        TokenKind::Keyword => "keyword",
        TokenKind::Comment => "comment",
        TokenKind::Number => "number",
        TokenKind::String => "string",
        TokenKind::Variable => "variable",
        TokenKind::Binder => "parameter",
        TokenKind::Definition => "function",
        TokenKind::Constructor => "enumMember",
        TokenKind::DataType => "type",
        TokenKind::Record => "struct",
        TokenKind::Field => "property",
        TokenKind::Projection => "property",
        TokenKind::Level => "typeParameter",
        TokenKind::Dimension => "interval",
        TokenKind::Cofibration => "cofibration",
        TokenKind::Hole => "hole",
        TokenKind::OperatorPart => "operator",
        TokenKind::Module => "namespace",
        // (a set's name is replaced by its list before a tactic runs, as a macro is expanded)
        TokenKind::Ruleset => "macro",
    }
}

/// `file:///a/b%20c.antt` → `/a/b c.antt`, and the same for its other spellings, `file:/a/b%20c.antt` and
/// `file://localhost/a/b%20c.antt` (RFC 8089 §2); anything else, a file on another host too, is
/// returned unchanged (the front end only looks at the extension).
pub fn uri_to_path(uri: &str) -> String {
    let Some((scheme, rest)) = uri.split_once(':') else {
        return uri.to_owned();
    };
    if !scheme.eq_ignore_ascii_case("file") || !rest.starts_with('/') {
        return uri.to_owned();
    }
    let rest = if let Some(authority) = rest.strip_prefix("//") {
        let Some(end) = authority.find('/') else {
            return uri.to_owned();
        };
        let (host, path) = authority.split_at(end);
        if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
            return uri.to_owned();
        }
        path
    } else {
        rest
    };
    let bytes = rest.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
            && let Ok(h) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"),
                16,
            )
        {
            out.push(h);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    let path = String::from_utf8(out).unwrap_or_else(|_| rest.to_owned());
    // (on Windows the path of `file:///C:/dir/f.antt` is `C:/dir/f.antt`)
    match path.as_bytes() {
        [b'/', d, b':', b'/', ..] | [b'/', d, b':'] if cfg!(windows) && d.is_ascii_alphabetic() => {
            path[1..].to_owned()
        }
        _ => path,
    }
}

/// An editor knows a file by the text of its URI, so an absolute path loses its `.`, `..` and empty segments (RFC 3986,
/// section 5.2.4). Two leading slashes are kept: POSIX leaves `//` to the system (while three or more still collapse to
/// `/`), and on Windows `\\host\share\...` or `//host/share/...` puts the host in the URI's authority (RFC 8089 §E.3.2).
/// The file system is not asked: `/tmp` stays `/tmp` where it is a link.
pub fn path_to_uri(path: &str) -> String {
    path_to_uri_for(path, cfg!(windows))
}

pub(crate) fn path_to_uri_for(path: &str, windows: bool) -> String {
    // (a Windows path `C:\dir\f.antt` is `/C:/dir/f.antt` in a URI, and `\\host\share\f.antt` is `file://host/share/f.antt`)
    let drive = windows
        && matches!(path.as_bytes(), [d, b':', b'/' | b'\\', ..] if d.is_ascii_alphabetic());
    let share = windows
        && matches!(path.as_bytes(), [b'/' | b'\\', b'/' | b'\\', c, ..] if *c != b'/' && *c != b'\\');
    let path = &(if drive {
        format!("/{}", path.replace('\\', "/"))
    } else if share {
        path.replace('\\', "/")
    } else {
        path.to_owned()
    });
    let mut plain = path.to_owned();
    if share {
        // Keep the host (and share name, when present) out of reach of parent segments.
        let after = &path[2..];
        if let Some((host, tail)) = after.split_once('/') {
            let (root, rest) = match tail.split_once('/') {
                Some((share_name, rest)) if !matches!(share_name, "" | "." | "..") => {
                    (format!("{host}/{share_name}/"), rest)
                }
                _ => (format!("{host}/"), tail),
            };
            plain = format!("{root}{}", normalize_segments(rest).join("/"));
        } else {
            plain = after.to_owned();
        }
    } else if path.starts_with('/') {
        // Keep the drive root, or a POSIX leading `//` (exactly two slashes), out of reach of parent segments.
        let double_slash = !drive && !windows && path.starts_with("//") && !path.starts_with("///");
        let (root, rest) = path.split_at(if drive {
            4
        } else if double_slash {
            2
        } else {
            1
        });
        plain = format!("{root}{}", normalize_segments(rest).join("/"));
    }
    let mut s = String::from("file://");
    for b in plain.bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            s.push(b as char);
        } else {
            s += &format!("%{b:02X}");
        }
    }
    s
}

fn normalize_segments(rest: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    for segment in rest.split('/') {
        match segment {
            "" | "." => {}
            ".." => _ = segments.pop(),
            _ => segments.push(segment),
        }
    }
    segments
}

/// The analysis of a document whose front end panicked: one diagnostic, nothing else.
struct Failed(String);

impl Analysis for Failed {
    fn tokens(&self) -> Vec<antt_ide::Token> {
        Vec::new()
    }
    fn definition(&self, _offset: u32) -> Vec<antt_ide::DefSite> {
        Vec::new()
    }
    fn hover(&self, _offset: u32) -> Option<antt_ide::Hover> {
        None
    }
    fn diagnostics(&self) -> Vec<antt_ide::Diagnostic> {
        vec![antt_ide::Diagnostic {
            span: antt_ide::Span { start: 0, end: 0 },
            severity: Severity::Error,
            kind: "Internal".to_owned(),
            message: self.0.clone(),
            related: Vec::new(),
        }]
    }
}
