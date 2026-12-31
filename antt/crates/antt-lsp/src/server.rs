// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! The request loop and the open-document store.

use crate::framing::{MAX_MESSAGE, read_message, write_message};
use crate::position::LineIndex;
use crate::symbols::Symbols;
use antt_ide::{Analysis, DefSite, FrontEnd, ReadFile, Severity, TokenKind};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

/// JSON-RPC error codes the server uses.
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_REQUEST: i64 = -32600;
const INVALID_PARAMS: i64 = -32602;
const SERVER_NOT_INITIALIZED: i64 = -32002;
const INTERNAL_ERROR: i64 = -32603;
const REQUEST_FAILED: i64 = -32803;
const CONTENT_MODIFIED: i64 = -32801;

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
    symbols: Symbols,
    /// Highest version received, including rejected edits. Only publish positions for
    /// this version when the buffer is in sync.
    version: i32,
    /// A rejected edit means the next range may refer to a different text.
    needs_full_text: bool,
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
    docs: BTreeMap<String, Document>,
    initialized: bool,
    plain_hover: bool,
    shutdown: bool,
    exited: bool,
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

fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("(no message)")
}

/// [`FrontEnd::analyze_near`], unless the `last` analysis was long. A panic (a bug in a front end) must not end the session or leave the document unregistered: it becomes the document's one diagnostic.
fn analyzed(
    f: &dyn FrontEnd,
    (path, text): (&str, &str),
    near: Option<(u32, bool)>,
    last: Option<&dyn Analysis>,
) -> Box<dyn Analysis> {
    let analyze = || match near {
        Some((at, asked)) if !last.is_some_and(|it| it.is_long_again(asked)) => {
            f.analyze_near(path, text, at, asked)
        }
        _ => f.analyze(path, text),
    };
    let failed = |payload: Box<dyn std::any::Any + Send>| {
        let what = panic_message(payload.as_ref());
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
        drop(body);
        // one message's failure — a panic anywhere below, the checker included — costs that
        // message, not the editor session: a request gets InternalError; a notification has nothing to
        // answer, so the editor is asked to show the words
        let id = msg.get("id").cloned();
        let outs = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            server.handle(msg)
        })) {
            Ok(outs) => outs,
            Err(p) => {
                let what = panic_message(p.as_ref());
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
        if server.exited {
            return Ok(server.shutdown);
        }
    }
    Ok(false)
}

fn integer(value: &Value) -> Option<i32> {
    i32::try_from(value.as_i64()?).ok()
}

// Some clients serialize the empty parameters of shutdown and exit as {}.
fn no_params(params: &Value) -> bool {
    params.is_null() || params.as_object().is_some_and(|obj| obj.is_empty())
}

/// Each range refers to the result of all earlier edits in this notification.
/// Apply to a private copy, analyze and publish only once for the entire version.
fn apply_changes(original: &LineIndex<'_>, changes: &[Value]) -> Option<String> {
    // Even an empty batch advances the version of an in-sync document.
    if changes.is_empty() {
        return Some(original.text().to_owned());
    }
    let mut text: Option<String> = None;
    for change in changes {
        let replacement = change["text"].as_str()?;
        let Some(range) = change.get("range") else {
            if change.get("rangeLength").is_some() || replacement.len() > MAX_MESSAGE {
                return None;
            }
            text = Some(replacement.to_owned());
            continue;
        };
        let updated;
        let index = match text.as_deref() {
            None => original,
            Some(t) => {
                updated = LineIndex::new(t);
                &updated
            }
        };
        let start = index.edit_offset(&range["start"])?;
        let end = index.edit_offset(&range["end"])?;
        // LSP deprecates rangeLength. Some clients count Unicode characters
        // there even though the range uses UTF-16. Only the range selects text.
        let removed = index.text().get(start..end)?;
        if index.text().len() - removed.len() > MAX_MESSAGE.checked_sub(replacement.len())? {
            return None;
        }
        text.get_or_insert_with(|| original.text().to_owned())
            .replace_range(start..end, replacement);
    }
    text
}

impl<'f> Server<'f> {
    pub fn new(front_ends: &'f [&'f dyn FrontEnd]) -> Server<'f> {
        Server {
            front_ends,
            docs: BTreeMap::new(),
            initialized: false,
            plain_hover: false,
            shutdown: false,
            exited: false,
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
        let invalid = || {
            vec![error_response(
                Value::Null,
                INVALID_REQUEST,
                "invalid JSON-RPC request",
            )]
        };
        if self.exited {
            return Vec::new();
        }
        if msg["jsonrpc"] != "2.0" {
            return invalid();
        }
        let Some(method) = msg["method"].as_str() else {
            // We send no requests. Never answer a response with another response.
            if msg.get("method").is_none()
                && msg.get("id").is_some()
                && (msg.get("result").is_some() ^ msg.get("error").is_some())
            {
                return Vec::new();
            }
            return invalid();
        };
        if msg.get("result").is_some() || msg.get("error").is_some() {
            return invalid();
        }
        let params = &msg["params"];
        let id = msg.get("id");
        if id.is_none() && method == "exit" && no_params(params) {
            self.exited = true;
            return Vec::new();
        }
        let mut out = match id {
            Some(id) if id.is_string() || integer(id).is_some() => {
                self.request(method, id.clone(), params)
            }
            Some(_) => return invalid(),
            None if !self.initialized || self.shutdown => return Vec::new(),
            None => self.notification(method, params),
        };
        // A save has just written a file, so the check does not wait out its interval.
        if self.initialized && !self.shutdown {
            out.extend(self.stale_imports(id.is_none() && method == "textDocument/didSave"));
        }
        out
    }

    fn request(&mut self, method: &str, id: Value, params: &Value) -> Vec<Value> {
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
            "exit" => Err((INVALID_REQUEST, "exit is a notification".to_owned())),
            "shutdown" if !no_params(params) => {
                Err((INVALID_PARAMS, "shutdown takes no parameters".to_owned()))
            }
            _ if !params.is_null() && !params.is_object() => {
                Err((INVALID_PARAMS, "expected an object for params".to_owned()))
            }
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
            "textDocument/semanticTokens/full" => self.semantic_tokens(params),
            "textDocument/references" => self.references(params),
            "textDocument/completion" => self.completion(params),
            "textDocument/inlayHint" => self.inlay_hints(params),
            "textDocument/hover" => self.hover(params),
            "textDocument/definition" => self.definition(params),
            "textDocument/formatting" => self.formatting(params),
            "textDocument/documentSymbol" => self.symbols(params, false),
            "workspace/symbol" => self.symbols(params, true),
            _ => Err((METHOD_NOT_FOUND, format!("no such method: {method}"))),
        };
        vec![match result {
            Ok(v) => json!({"jsonrpc": "2.0", "id": id, "result": v}),
            Err((code, msg)) => error_response(id, code, &msg),
        }]
    }

    fn notification(&mut self, method: &str, params: &Value) -> Vec<Value> {
        let item = &params["textDocument"];
        let Some(uri) = item["uri"].as_str().filter(|u| !u.is_empty()) else {
            return Vec::new();
        };
        if method == "textDocument/didOpen" {
            if let (Some(text), Some(version)) = (item["text"].as_str(), integer(&item["version"]))
                && !self.docs.contains_key(uri)
            {
                return self.update(uri, text.to_owned(), version, Cause::Opened);
            }
            return Vec::new();
        }
        let Some(doc) = self.docs.get_mut(uri) else {
            return Vec::new();
        };
        match method {
            "textDocument/didChange" => {
                let version = integer(&item["version"]);
                if version.is_some_and(|v| v <= doc.version) {
                    return Vec::new();
                }
                // Block positions until the whole update succeeds, even if it panics.
                let needs_full_text = std::mem::replace(&mut doc.needs_full_text, true);
                let rejected = |reason: &str| {
                    if needs_full_text {
                        return Vec::new();
                    }
                    // Clear stale positions and warn once, not on every keystroke.
                    vec![
                        publish_diagnostics(uri, version, Vec::new()),
                        show_error(&format!(
                            "{reason} Save your changes, then close and reopen the document to restore diagnostics and navigation."
                        )),
                    ]
                };
                let invalid = || rejected("AnTT could not apply an edit.");
                let Some(version) = version else {
                    return invalid();
                };
                // A delayed full replacement must not resurrect an older version.
                doc.version = version;
                let Some(changes) = params["contentChanges"].as_array() else {
                    return invalid();
                };
                if needs_full_text && changes.first().is_none_or(|c| c.get("range").is_some()) {
                    return Vec::new();
                }
                let Some(text) = apply_changes(&doc.index, changes) else {
                    return invalid();
                };
                // If diagnostics panic before the new document is installed,
                // another ranged edit cannot recover it. Give the same recovery steps.
                let update = || self.update(uri, text, version, Cause::Changed);
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(update)).unwrap_or_else(|p| {
                    log(format_args!(
                        "antt lsp: internal error applying an edit: {}",
                        panic_message(p.as_ref())
                    ));
                    rejected("AnTT had an internal error applying an edit.")
                })
            }
            // A save carries no version. It cannot restore sync or replace a
            // newer buffer with an earlier snapshot of the same file.
            "textDocument/didSave" if !doc.needs_full_text => {
                if params
                    .get("text")
                    .is_some_and(|t| t.as_str() != Some(doc.index.text()))
                {
                    return Vec::new();
                }
                let text = doc.index.text().to_owned();
                let version = doc.version;
                self.update(uri, text, version, Cause::Saved)
            }
            "textDocument/didClose" => {
                self.docs.remove(uri);
                vec![publish_diagnostics(uri, None, Vec::new())]
            }
            _ => Vec::new(),
        }
    }

    fn capabilities(&self) -> Value {
        let legend: Vec<&str> = TokenKind::ALL.iter().map(|k| token_type_name(*k)).collect();
        json!({
            "capabilities": {
                "positionEncoding": "utf-16",
                // `save` is what makes an editor send didSave at all
                "textDocumentSync": {"openClose": true, "change": 2, "save": true},
                "hoverProvider": true,
                "referencesProvider": true,
                "completionProvider": {},
                "inlayHintProvider": true,
                "definitionProvider": true,
                "documentSymbolProvider": true,
                "workspaceSymbolProvider": true,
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
    fn update(&mut self, uri: &str, text: String, version: i32, cause: Cause) -> Vec<Value> {
        if text.len() > MAX_MESSAGE {
            return Vec::new();
        }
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
                // An editor may discard diagnostics for an older version even
                // when a batch of edits left the text unchanged.
                let mut out = Vec::new();
                if cause == Cause::Changed
                    && let Some(a) = d.analysis.as_mut()
                {
                    let changed = a.changed_files();
                    out.push(publish_diagnostics(
                        uri,
                        Some(version),
                        diagnostics_json(uri, &d.index, a.as_ref(), &changed),
                    ));
                    d.said_changed = changed.iter().map(describe).collect();
                }
                d.needs_full_text = false;
                d.version = version;
                return out;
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
            let common = before
                .bytes()
                .zip(text.bytes())
                .take_while(|(a, b)| a == b)
                .count();
            text.floor_char_boundary(common)
        };
        let last = self.docs.get(uri).and_then(|it| it.analysis.as_deref());
        let analysis =
            front_end.map(|f| analyzed(*f, (&path, &text), Some((at as u32, false)), last));
        // Prepare diagnostics before replacing the document: the front end can panic here.
        let publish = |index: &LineIndex<'_>| match &analysis {
            Some(a) => vec![publish_diagnostics(
                uri,
                Some(version),
                diagnostics_json(uri, index, a.as_ref(), &[]),
            )],
            None => Vec::new(),
        };
        if reuse {
            let doc = self.docs.get_mut(uri).expect("reloading an open document");
            let out = publish(&doc.index);
            doc.needs_full_text = false;
            doc.symbols = Symbols::default();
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
                symbols: Symbols::default(),
                version,
                needs_full_text: false,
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
            if doc.needs_full_text {
                continue;
            }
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
                    Some(doc.version),
                    diagnostics_json(uri, &doc.index, a.as_ref(), &changed),
                ));
                doc.said_changed = paths;
            }
        }
        // (taken after the check, which reads every file: one that takes longer than the interval is still followed by a pause)
        self.looked = Some(std::time::Instant::now());
        out
    }

    /// The workspace is exactly the open documents, in URI order. Use the
    /// same declaration index for a file's outline and a workspace search.
    fn symbols(&self, params: &Value, workspace: bool) -> Result<Value, RpcError> {
        let mut out = Vec::new();
        if workspace {
            let query = params["query"]
                .as_str()
                .ok_or_else(|| (INVALID_PARAMS, "expected a string query".to_owned()))?
                .to_lowercase();
            for (uri, doc) in &self.docs {
                if !doc.needs_full_text
                    && let Some(analysis) = doc.analysis.as_deref()
                {
                    doc.symbols
                        .append(uri, &doc.index, analysis, &query, &mut out);
                }
            }
        } else if let Some((doc, analysis)) = self.doc_or_none(params)? {
            let uri = params["textDocument"]["uri"]
                .as_str()
                .expect("open document");
            doc.symbols.append(uri, &doc.index, analysis, "", &mut out);
        }
        Ok(Value::Array(out))
    }

    /// An open document with no front end has no answer. A closed one is a request error.
    fn doc_or_none(&self, params: &Value) -> Result<Option<(&Document, &dyn Analysis)>, RpcError> {
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or((INVALID_PARAMS, "missing textDocument.uri".to_owned()))?;
        match self.docs.get(uri) {
            None => Err((INVALID_REQUEST, format!("{uri} is not open"))),
            Some(doc) => {
                doc.synced()?;
                Ok(doc.analysis.as_ref().map(|a| (doc, a.as_ref())))
            }
        }
    }

    /// As [`Server::doc_or_none`], with the request's place and an analysis that has the answers there.
    /// A place that the text does not have is `None` too.
    fn doc_at(
        &mut self,
        params: &Value,
        for_jump: bool,
    ) -> Result<Option<(&Document, &dyn Analysis, u32)>, RpcError> {
        let Some((doc, _)) = self.doc_or_none(params)? else {
            return Ok(None);
        };
        let Some(at) = Self::offset(doc, &params["position"])? else {
            return Ok(None);
        };
        let uri = params["textDocument"]["uri"].as_str().expect("it is open");
        let doc = self.docs.get_mut(uri).expect("it is open");
        // A jump will apply an imported byte offset to today's file. Refresh
        // stale answers even when the usual import poll has not run yet.
        let answers =
            |a: &mut dyn Analysis| a.answers_at(at) && (!for_jump || a.changed_files().is_empty());
        let far = !answers(doc.analysis.as_deref_mut().expect("checked by doc_or_none"));
        if far && !doc.asked.as_mut().is_some_and(|a| answers(a.as_mut())) {
            let path = uri_to_path(uri);
            let f = (self.front_ends.iter()).find(|f| f.handles(&path, doc.index.text()));
            let last = doc.analysis.as_deref();
            doc.asked = f.map(|f| analyzed(*f, (&path, doc.index.text()), Some((at, true)), last));
        }
        let analysis = if far { &doc.asked } else { &doc.analysis };
        Ok(analysis.as_deref().map(|it| (&*doc, it, at)))
    }

    /// The byte offset of the request's position. `None` if the text has no such line, or a number does not fit in 32 bits,
    /// which the protocol never sends. A character past the line's end is that end, as the protocol has it.
    fn offset(doc: &Document, p: &Value) -> Result<Option<u32>, RpcError> {
        let (Some(line), Some(character)) = (p["line"].as_u64(), p["character"].as_u64()) else {
            return Err((INVALID_PARAMS, "missing position".to_owned()));
        };
        let (Ok(line), Ok(character)) = (u32::try_from(line), u32::try_from(character)) else {
            return Ok(None);
        };
        Ok(doc
            .index
            .protocol_offset(line, character)
            .map(|at| at as u32))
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
            if t.span.is_empty()
                || t.span.start < prev_end
                || text
                    .get(t.span.start as usize..t.span.end as usize)
                    .is_none()
            {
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

    /// An imported span refers to the saved source. A single, synced and
    /// unedited buffer can represent it. Multiple spellings of a URI can
    /// hold different texts, so none of them is safe to choose in that case.
    fn saved_document(&self, target: &str, path: &str) -> Result<Option<(&str, &Document)>, ()> {
        let mut opened = None;
        for (uri, doc) in &self.docs {
            if navigation::source(uri) == target {
                if opened.is_some() || doc.edited || doc.needs_full_text {
                    return Err(());
                }
                opened = Some((uri.as_str(), doc));
            }
        }
        // didOpen can contain unsaved text, for example after an editor restart.
        if let Some((_, doc)) = opened
            && !navigation::matches_saved(path, doc.index.text())
        {
            return Err(());
        }
        Ok(opened)
    }

    fn definition(&mut self, params: &Value) -> Result<Value, RpcError> {
        let Some((_, analysis, offset)) = self.doc_at(params, true)? else {
            return Ok(Value::Null);
        };
        let uri = params["textDocument"]["uri"]
            .as_str()
            .expect("checked by doc_at()");
        // Location[]: one per candidate site (an overloaded constructor has several until the
        // elaborator picks one); null when there is none
        let sites = analysis.definition(offset);
        let locations: Vec<Value> = sites
            .into_iter()
            .filter_map(|site| {
                let (path, span) = match site {
                    DefSite::ThisFile(span) => {
                        return navigation::location(uri, &self.docs.get(uri)?.index, span);
                    }
                    DefSite::OtherFile { path, span } => (path, span),
                    DefSite::BuiltIn { .. } | DefSite::Built { .. } => return None,
                };
                // The import resolves a position in the saved text. Even a span
                // of the same length can name a different declaration after an edit.
                let target = path_to_uri(&path);
                if let Some((key, doc)) = self.saved_document(&target, &path).ok()? {
                    return navigation::location(key, &doc.index, span);
                }
                let text = navigation::saved_text(&path)?;
                navigation::location(&target, &LineIndex::new(&text), span)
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
        doc.synced()?;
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

/// Ask the editor to show an error when there is no request to answer.
fn show_error(message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "window/showMessage",
        "params": {"type": 1, "message": message}
    })
}

fn publish_diagnostics(uri: &str, version: Option<i32>, diagnostics: Vec<Value>) -> Value {
    let mut params = json!({"uri": uri, "diagnostics": diagnostics});
    if let Some(version) = version {
        params["version"] = version.into();
    }
    json!({"jsonrpc":"2.0", "method":"textDocument/publishDiagnostics", "params":params})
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

mod navigation {
    //! Semantic queries over the editor's current snapshots.

    use super::{
        CONTENT_MODIFIED, Document, INVALID_PARAMS, MAX_MESSAGE, RpcError, Server, analyzed,
        path_to_uri, uri_to_path,
    };
    use crate::LineIndex;
    use antt_ide::{Analysis, DefSite, FrontEnd, Hover, Span, TokenKind};
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use std::io::Read;

    /// Only inspect regular source files. Bound the actual read too, in case
    /// the file grows between checking its length and reading its contents.
    fn saved_file(path: &str) -> Option<std::fs::File> {
        let meta = std::fs::symlink_metadata(path).ok()?;
        if !meta.is_file() || meta.len() > MAX_MESSAGE as u64 {
            return None;
        }
        let file = std::fs::File::open(path).ok()?;
        file.metadata().ok()?.is_file().then_some(file)
    }

    pub(super) fn matches_saved(path: &str, text: &str) -> bool {
        let Some(mut file) = saved_file(path) else {
            return false;
        };
        let mut buf = [0; 8192];
        for chunk in text.as_bytes().chunks(buf.len()) {
            let part = &mut buf[..chunk.len()];
            if file.read_exact(part).is_err() || part != chunk {
                return false;
            }
        }
        matches!(file.read(&mut buf[..1]), Ok(0))
    }

    pub(super) fn saved_text(path: &str) -> Option<String> {
        let mut text = String::new();
        saved_file(path)?
            .take(MAX_MESSAGE as u64 + 1)
            .read_to_string(&mut text)
            .ok()?;
        (text.len() <= MAX_MESSAGE).then_some(text)
    }

    pub(super) fn source(uri: &str) -> String {
        let path = uri_to_path(uri);
        if path.starts_with('/') || std::path::Path::new(&path).is_absolute() {
            path_to_uri(&path)
        } else {
            uri.to_owned()
        }
    }

    impl Document {
        /// Keep the published analysis and its import watch intact. A partial
        /// analysis can list imports, but only a full one can list every use.
        /// Both lists can change when a project redirects an import.
        fn for_references(
            &mut self,
            uri: &str,
            fronts: &[&dyn FrontEnd],
            poll: &mut antt_ide::FilePoll,
            whole: bool,
        ) -> Option<&dyn Analysis> {
            let a = self.analysis.as_deref_mut()?;
            if (!whole || !a.is_partial()) && a.changed_files_in(poll).is_empty() {
                return Some(a);
            }
            if self
                .asked
                .as_mut()
                .is_none_or(|a| (whole && a.is_partial()) || !a.changed_files_in(poll).is_empty())
            {
                let path = uri_to_path(uri);
                let text = self.index.text();
                let front = fronts.iter().find(|f| f.handles(&path, text))?;
                self.asked = Some(analyzed(*front, (&path, text), None, None));
            }
            self.asked.as_deref()
        }

        pub(super) fn synced(&self) -> Result<(), RpcError> {
            if self.needs_full_text {
                Err((
                    CONTENT_MODIFIED,
                    "send the full document or reopen it".into(),
                ))
            } else {
                Ok(())
            }
        }
    }

    impl Server<'_> {
        pub(super) fn references(&mut self, params: &Value) -> Result<Value, RpcError> {
            let include = params["context"]["includeDeclaration"]
                .as_bool()
                .ok_or_else(|| {
                    (
                        INVALID_PARAMS,
                        "expected a boolean context.includeDeclaration".into(),
                    )
                })?;
            let Some((doc, _)) = self.doc_or_none(params)? else {
                return Ok(json!([]));
            };
            let Some(offset) = Self::offset(doc, &params["position"])? else {
                return Ok(json!([]));
            };
            let here = params["textDocument"]["uri"]
                .as_str()
                .expect("open document");
            let mut poll = antt_ide::FilePoll::default();
            let doc = self.docs.get_mut(here).expect("open document");
            let Some(analysis) = doc.for_references(here, self.front_ends, &mut poll, true) else {
                return Ok(json!([]));
            };
            let sites = analysis.definition(offset);
            let [site] = sites.as_slice() else {
                return Ok(json!([]));
            };
            let declaration = match site {
                DefSite::ThisFile(span) => Some((source(here), *span)),
                DefSite::OtherFile { path, span } => Some((path_to_uri(path), *span)),
                DefSite::BuiltIn { .. } | DefSite::Built { .. } => None,
            };
            // Imports read the saved file. An offset from that file cannot identify a
            // binding in an edited buffer (even when both offsets slice valid text).
            let local_only = declaration.as_ref().is_some_and(|(target, _)| {
                match site {
                    DefSite::OtherFile { path, .. } => self.saved_document(target, path).is_err(),
                    DefSite::ThisFile(_) => {
                        // Only inspect a file that an analysis actually imported.
                        let imported = self
                            .docs
                            .iter_mut()
                            .filter(|(uri, d)| *uri != here && !d.needs_full_text)
                            .filter_map(|(uri, d)| {
                                d.for_references(uri, self.front_ends, &mut poll, false)
                            })
                            .flat_map(|a| a.other_files())
                            .find(|p| path_to_uri(p) == *target);
                        imported.is_none_or(|p| self.saved_document(target, &p).is_err())
                    }
                    _ => false,
                }
            });
            let mut locations = BTreeMap::new();
            let mut opened = false;
            for (uri, doc) in &mut self.docs {
                if doc.needs_full_text || (local_only && uri != here) {
                    continue;
                }
                let own = source(uri);
                let local = declaration
                    .as_ref()
                    .filter(|(file, _)| {
                        file == &own && (!local_only || matches!(site, DefSite::ThisFile(_)))
                    })
                    .map(|(_, s)| *s);
                opened |= local.is_some();
                // Do not elaborate unrelated buffers just to look up a local variable.
                if local.is_none()
                    && uri != here
                    && let Some((file, _)) = &declaration
                    && let Some(a) = doc.for_references(uri, self.front_ends, &mut poll, false)
                    && !a.other_files().iter().any(|p| path_to_uri(p) == *file)
                {
                    continue;
                }
                let is_target = |candidate: &DefSite| match candidate {
                    DefSite::ThisFile(span) => local == Some(*span),
                    DefSite::OtherFile { path, span } => declaration
                        .as_ref()
                        .is_some_and(|(file, s)| s == span && *file == path_to_uri(path)),
                    _ => candidate == site,
                };
                let uses = doc
                    .for_references(uri, self.front_ends, &mut poll, true)
                    .map_or_else(Vec::new, |a| a.references(&is_target));
                for span in uses.into_iter().chain(local.filter(|_| include)) {
                    if let Some(location) = location(uri, &doc.index, span) {
                        locations.insert((uri.clone(), span), location);
                    }
                }
            }
            if include
                && !local_only
                && !opened
                && let DefSite::OtherFile { path, span } = site
                && let Some(text) = saved_text(path)
            {
                let uri = path_to_uri(path);
                if let Some(location) = location(&uri, &LineIndex::new(&text), *span) {
                    locations.insert((uri, *span), location);
                }
            }
            Ok(Value::Array(locations.into_values().collect()))
        }

        pub(super) fn completion(&mut self, params: &Value) -> Result<Value, RpcError> {
            let Some((_, analysis, offset)) = self.doc_at(params, false)? else {
                return Ok(json!([]));
            };
            let items =
                analysis
                    .completions(offset)
                    .into_iter()
                    .enumerate()
                    .map(|(i, (name, kind))| {
                        // CompletionItemKind. Keep the front end's scope order when clients sort.
                        let kind = match kind {
                            TokenKind::Definition | TokenKind::OperatorPart => 3,
                            TokenKind::Constructor => 4,
                            TokenKind::Field | TokenKind::Projection => 5,
                            TokenKind::Module => 9,
                            TokenKind::DataType => 13,
                            TokenKind::Keyword => 14,
                            TokenKind::Record => 22,
                            _ => 6,
                        };
                        json!({"label":name, "kind":kind, "sortText":format!("{i:010}")})
                    });
            Ok(Value::Array(items.collect()))
        }

        pub(super) fn hover(&mut self, params: &Value) -> Result<Value, RpcError> {
            let plain = self.plain_hover;
            let Some((doc, analysis, offset)) = self.doc_at(params, false)? else {
                return Ok(Value::Null);
            };
            let Some(h) = analysis.hover(offset) else {
                return Ok(Value::Null);
            };
            let (start, end) = (h.span.start as usize, h.span.end as usize);
            if doc.index.text().get(start..end).is_none() {
                return Ok(Value::Null);
            }
            Ok(json!({"contents": contents(&h, plain), "range":doc.index.range_json(start,end)}))
        }

        pub(super) fn inlay_hints(&self, params: &Value) -> Result<Value, RpcError> {
            let Some((doc, analysis)) = self.doc_or_none(params)? else {
                return Ok(json!([]));
            };
            let index = &doc.index;
            let range = &params["range"];
            let (Some(from), Some(to)) = (
                Self::offset(doc, &range["start"])?,
                Self::offset(doc, &range["end"])?,
            ) else {
                return Err((INVALID_PARAMS, "expected a valid text range".into()));
            };
            if from > to {
                return Err((INVALID_PARAMS, "range ends before it starts".into()));
            }
            let mut hints = BTreeMap::new();
            for (span, label) in analysis.goal_hints(Span {
                start: from,
                end: to,
            }) {
                let end = span.end;
                if end <= from
                    || end > to
                    || span.is_empty()
                    || index
                        .text()
                        .get(span.start as usize..end as usize)
                        .is_none()
                {
                    continue;
                }
                let Some(h) = analysis.hover(span.start).filter(|h| h.span == span) else {
                    continue;
                };
                hints.insert(
                    span,
                    json!({"position":index.position_json(end as usize), "kind":1,
                "label":label,"paddingLeft":true,"tooltip":contents(&h,self.plain_hover)}),
                );
            }
            Ok(Value::Array(hints.into_values().collect()))
        }
    }

    pub(super) fn location(uri: &str, index: &LineIndex<'_>, span: Span) -> Option<Value> {
        let (start, end) = (span.start as usize, span.end as usize);
        index.text().get(start..end)?;
        Some(json!({"uri":uri,"range":index.range_json(start,end)}))
    }

    fn contents(hover: &Hover, plain: bool) -> Value {
        let block = |text: &str| {
            if plain {
                return text.to_owned();
            }
            // Names and comments can themselves contain runs of backticks.
            let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
            let fence = "`".repeat(3.max(longest + 1));
            format!("{fence}antt\n{text}\n{fence}")
        };
        let (declared, instantiated) = hover.shown();
        let mut sections = Vec::new();
        if !declared.is_empty() {
            sections.push(block(&declared))
        }
        if let Some(inst) = instantiated.filter(|s| !s.is_empty() && *s != declared) {
            sections.push(format!("at this use:\n{}", block(&inst)));
        }
        if let Some(cx) = hover.context.as_deref().filter(|s| !s.is_empty()) {
            sections.push(format!("context:\n{}", block(cx)));
        }
        if let Some(doc) = &hover.doc {
            sections.push(doc.clone())
        }
        let kind = if plain { "plaintext" } else { "markdown" };
        json!({"kind":kind,"value":sections.join("\n\n")})
    }
}
