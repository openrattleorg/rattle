// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
//
// The editor's side of the Rattle language server: starts the program that the
// user's own settings name, and shows its errors, hovers, definitions,
// references, completions, renames and the parameters of a call. It has no other parts, downloads nothing and
// sends nothing.
"use strict";

const vscode = require("vscode");
const {Client} = require("./client.js");

const FILES = {language: "rattle", scheme: "file"};

let log, problems, hints;
// The server that runs now, and whether it knows the open files.
let client = null, isReady = false;
// The end of the last start or stop, so that two never overlap.
let last = Promise.resolve();

// What the server says, and why it stopped, can quote the project's files and what the
// compiler wrote. VS Code makes a link, to a command too, of `[words](target)` in a
// message, so no `](` is left in one.
const plain = (text) => text.replace(/\s+/g, " ").replaceAll("](", "] (");

function activate(context) {
    log = vscode.window.createOutputChannel("Rattle language server");
    problems = vscode.languages.createDiagnosticCollection("rattle-lsp");
    hints = new vscode.EventEmitter();
    const {workspace, languages} = vscode;
    context.subscriptions.push(
        log,
        problems,
        hints,
        vscode.commands.registerCommand("rattle-lsp.restart", restart),
        workspace.onDidChangeConfiguration((change) => change.affectsConfiguration("rattle-lsp") && restart()),
        workspace.onDidChangeWorkspaceFolders(restart),
        workspace.onDidGrantWorkspaceTrust(restart),
        workspace.onDidOpenTextDocument(opened),
        workspace.onDidChangeTextDocument(({document}) => tell("didChange", document, {
            textDocument: {uri: document.uri.toString(), version: document.version},
            contentChanges: [{text: document.getText()}],
        })),
        workspace.onDidSaveTextDocument((document) => tell("didSave", document)),
        workspace.onDidCloseTextDocument((document) => tell("didClose", document)),
        languages.registerDocumentSymbolProvider(FILES, {provideDocumentSymbols: symbols}),
        languages.registerWorkspaceSymbolProvider({provideWorkspaceSymbols: workspaceSymbols}),
        languages.registerHoverProvider(FILES, {provideHover: hover}),
        languages.registerInlayHintsProvider(FILES, {onDidChangeInlayHints: hints.event, provideInlayHints: inlayHints}),
        languages.registerDefinitionProvider(FILES, {provideDefinition: definition}),
        languages.registerReferenceProvider(FILES, {provideReferences: references}),
        languages.registerCompletionItemProvider(FILES, {provideCompletionItems: completion}, ".", ":"),
        languages.registerRenameProvider(FILES, {prepareRename, provideRenameEdits: rename}),
        languages.registerSignatureHelpProvider(FILES, {provideSignatureHelp: signature}, "(", ","),
    );
    return restart();
}

function deactivate() {
    giveUpWaiting();
    return next(stop);
}

// A program that has not answered `initialize` yet would hold up each step
// behind it for good, so a start that waits for it is ended first.
function giveUpWaiting() {
    if (!isReady) client?.abort();
}

function restart() {
    giveUpWaiting();
    const queued = next(async () => {
        await stop();
        // A later restart or deactivation could not abort a server we hadn't started yet.
        if (last === queued) await start();
    });
    return queued;
}

function next(step) {
    last = last.then(step).catch((error) => log.appendLine(String(error)));
    return last;
}

async function stop() {
    const old = client;
    client = null;
    isReady = false;
    problems.clear();
    hints.fire();
    await old?.stop();
}

// A setting from the user's own settings: a workspace never chooses what runs.
function setting(name) {
    const found = vscode.workspace.getConfiguration("rattle-lsp").inspect(name);
    return found?.globalValue ?? found?.defaultValue;
}

async function start() {
    const program = setting("path"), check = setting("check") ?? [];
    if (!program || !vscode.workspace.isTrusted) {
        log.appendLine(program ? "No server: the workspace is not trusted." : "No server: rattle-lsp.path is empty.");
        return;
    }
    if (typeof program !== "string" || !Array.isArray(check) || !check.every((word) => typeof word === "string")) {
        vscode.window.showErrorMessage("Rattle: rattle-lsp.path must be a text and rattle-lsp.check a list of texts.");
        return;
    }
    const started = new Client(program, check.length ? ["--", ...check] : [], {
        onNotice: notice,
        onText: (text) => log.append(text),
        onEnd: (why) => ended(started, why),
    });
    client = started;
    const folders = (vscode.workspace.workspaceFolders ?? []).map(({uri, name}) => ({uri: uri.toString(), name}));
    const answer = await started.ask("initialize", {
        processId: process.pid,
        rootUri: folders[0]?.uri ?? null,
        workspaceFolders: folders,
        capabilities: {
            textDocument: {documentSymbol: {hierarchicalDocumentSymbolSupport: true}},
            workspace: {inlayHint: {refreshSupport: true}},
        },
    });
    if (!answer || client !== started) return;
    started.hasHints = !!answer.capabilities?.inlayHintProvider;
    started.tell("initialized", {});
    isReady = true;
    vscode.workspace.textDocuments.forEach(opened);
}

function ended(which, why) {
    if (client !== which) return;
    client = null;
    isReady = false;
    problems.clear();
    hints.fire();
    vscode.window.showErrorMessage(plain(`The Rattle language server stopped: ${why}`), "Restart")
        .then((pressed) => pressed && restart());
}

function opened(document) {
    tell("didOpen", document, {textDocument: {
        uri: document.uri.toString(),
        languageId: document.languageId,
        version: document.version,
        text: document.getText(),
    }});
}

function tell(what, document, params = {textDocument: {uri: document.uri.toString()}}) {
    if (isReady && document.languageId === FILES.language && document.uri.scheme === FILES.scheme) {
        client.tell(`textDocument/${what}`, params);
    }
}

function ask(what, document, {line, character}, context) {
    if (!isReady) return null;
    return client.ask(`textDocument/${what}`, {textDocument: {uri: document.uri.toString()}, position: {line, character}, context});
}

async function hover(document, position) {
    const found = await ask("hover", document, position);
    // Not trusted, so that a link in a doc comment can't run an editor command.
    return found && new vscode.Hover(new vscode.MarkdownString(found.contents.value));
}

async function definition(document, position) {
    return (await ask("definition", document, position))?.map(place);
}

async function references(document, position, {includeDeclaration}) {
    return (await ask("references", document, position, {includeDeclaration}))?.map(place);
}

async function prepareRename(document, {line, character}) {
    if (!isReady) return null;
    const found = await client.askResult("textDocument/prepareRename", {
        textDocument: {uri: document.uri.toString()},
        position: {line, character},
    });
    return found && range(found);
}

async function rename(document, {line, character}, newName) {
    if (!isReady) return null;
    const versions = new Map((vscode.workspace.textDocuments ?? []).map((doc) => [doc.uri.toString(), doc.version]));
    const found = await client.askResult("textDocument/rename", {
        textDocument: {uri: document.uri.toString()},
        position: {line, character},
        newName,
    });
    if (!found) return null;
    const edit = new vscode.WorkspaceEdit();
    if (found.changes) {
        const current = new Map((vscode.workspace.textDocuments ?? []).map((doc) => [doc.uri.toString(), doc.version]));
        for (const uri of Object.keys(found.changes)) {
            if ((versions.has(uri) || current.has(uri)) && current.get(uri) !== versions.get(uri)) {
                throw new Error("The document changed while renaming.");
            }
        }
        for (const [uri, edits] of Object.entries(found.changes)) {
            const file = vscode.Uri.parse(uri);
            for (const {range: where, newText} of edits) edit.replace(file, range(where), newText);
        }
    }
    return edit;
}

async function completion(document, position) {
    const found = await ask("completion", document, position);
    if (!found) return null;
    const items = found.items.map(({label, kind, sortText, detail}) => {
        // The protocol counts kinds from 1, the editor from 0.
        const item = new vscode.CompletionItem(label, kind - 1);
        return Object.assign(item, {sortText, detail});
    });
    return new vscode.CompletionList(items, found.isIncomplete);
}

async function inlayHints(document, {start, end}, token) {
    if (!isReady || !client.hasHints || token.isCancellationRequested) return null;
    const server = client, version = document.version;
    const position = ({line, character}) => ({line, character});
    const found = await server.ask("textDocument/inlayHint", {
        textDocument: {uri: document.uri.toString()}, range: {start: position(start), end: position(end)},
    }, token);
    if (server !== client || version !== document.version || token.isCancellationRequested) return null;
    return found?.map(({position: {line, character}, label}) =>
        new vscode.InlayHint(new vscode.Position(line, character), label, vscode.InlayHintKind.Type));
}

async function workspaceSymbols(query, token) {
    if (!isReady || token.isCancellationRequested) return null;
    const found = await client.ask("workspace/symbol", {query}, token);
    if (token.isCancellationRequested) return null;
    return found?.map(({name, kind, containerName, location}) =>
        new vscode.SymbolInformation(name, kind - 1, containerName ?? "", place(location)));
}

async function symbols(document) {
    if (!isReady) return null;
    const found = await client.ask("textDocument/documentSymbol", {textDocument: {uri: document.uri.toString()}});
    return found?.map(symbol);
}

function symbol({name, kind, range: whole, selectionRange, children = []}) {
    const item = new vscode.DocumentSymbol(name, "", kind - 1, range(whole), range(selectionRange));
    item.children = children.map(symbol);
    return item;
}

async function signature(document, position) {
    const found = await ask("signatureHelp", document, position);
    if (!found) return null;
    const signatures = found.signatures.map(({label, documentation, parameters}) => {
        const one = new vscode.SignatureInformation(label, documentation && new vscode.MarkdownString(documentation.value));
        return Object.assign(one, {parameters: parameters.map((it) => new vscode.ParameterInformation(it.label))});
    });
    const {activeSignature, activeParameter} = found;
    return Object.assign(new vscode.SignatureHelp(), {signatures, activeSignature, activeParameter});
}

function notice(method, params) {
    if (method === "textDocument/publishDiagnostics") {
        problems.set(vscode.Uri.parse(params.uri), params.diagnostics.map(problem));
    } else if (method === "workspace/inlayHint/refresh") {
        hints.fire();
    } else if (method === "window/showMessage") {
        vscode.window.showErrorMessage(plain(`Rattle: ${params.message}`));
    } else if (method === "window/logMessage") {
        log.appendLine(params.message);
    }
}

function problem({range: where, severity, source, message, code, relatedInformation = []}) {
    const {Diagnostic, DiagnosticRelatedInformation} = vscode;
    // The protocol counts severities from 1, the editor from 0.
    return Object.assign(new Diagnostic(range(where), message, severity - 1), {
        source,
        code,
        relatedInformation: relatedInformation.map((note) => new DiagnosticRelatedInformation(place(note.location), note.message)),
    });
}

function place({uri, range: where}) {
    return new vscode.Location(vscode.Uri.parse(uri), range(where));
}

function range({start, end}) {
    return new vscode.Range(start.line, start.character, end.line, end.character);
}

module.exports = {activate, deactivate};
