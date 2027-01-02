// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
//
// Speaks the Language Server Protocol with a program that it starts, over the
// program's standard input and output.
"use strict";

const {spawn} = require("node:child_process");

// How long a server may take to end after it was asked to.
const FAREWELL = 2000;

class Client {
    // Calls `onNotice(method, params)` for each message that is no answer,
    // `onText(text)` for what the program writes to standard error, and
    // `onEnd(why)` once, unless `stop` was called before.
    constructor(program, args, {onNotice, onText, onEnd}) {
        this.onNotice = onNotice;
        this.onEnd = onEnd;
        this.waiting = new Map();
        this.failures = new Map();
        this.last = 0;
        this.unread = Buffer.alloc(0);
        // No shell: the words reach the program as they are.
        this.child = spawn(program, args, {stdio: "pipe", windowsHide: true});
        this.ended = new Promise((done) => {
            this.child.on("error", (error) => done(error.message));
            this.child.on("close", (code, signal) => done(`it ended with ${signal ?? code}`));
        });
        this.ended.then((why) => {
            for (const answer of this.waiting.values()) answer(null);
            this.waiting.clear();
            this.failures.clear();
            this.onEnd?.(why);
        });
        this.child.stdout.on("data", (bytes) => this.read(bytes));
        this.child.stderr.setEncoding("utf8").on("data", onText);
        // A program that ended can't be written to; `ended` reports it.
        this.child.stdin.on("error", () => {});
    }

    // The result, or null if the server refuses or ends.
    ask(method, params, token) {
        const id = ++this.last;
        const reply = new Promise((answer) => {
            this.waiting.set(id, answer);
            this.send({id, method, params});
        });
        if (!token) return reply;
        const listener = token.onCancellationRequested(() => this.tell("$/cancelRequest", {id}));
        return reply.finally(() => listener.dispose());
    }

    // The result, or null if the server ends; rejects with the server's message if it refuses.
    askResult(method, params) {
        const id = ++this.last;
        return new Promise((done, fail) => {
            this.waiting.set(id, done);
            this.failures.set(id, fail);
            this.send({id, method, params});
        });
    }

    tell(method, params) {
        this.send({method, params});
    }

    // Ends the program at once, without the farewell, and with no report.
    abort() {
        this.onEnd = null;
        this.child.kill();
    }

    async stop() {
        this.onEnd = null;
        const late = setTimeout(() => this.child.kill(), FAREWELL);
        this.ask("shutdown", null);
        this.tell("exit", null);
        this.child.stdin.end();
        await this.ended;
        clearTimeout(late);
    }

    send(message) {
        const body = Buffer.from(JSON.stringify({jsonrpc: "2.0", ...message}));
        this.child.stdin.write(`Content-Length: ${body.length}\r\n\r\n`);
        this.child.stdin.write(body);
    }

    read(bytes) {
        this.unread = Buffer.concat([this.unread, bytes]);
        for (;;) {
            const end = this.unread.indexOf("\r\n\r\n");
            if (end < 0) return;
            const length = /^content-length: *(\d+)$/im.exec(this.unread.toString("latin1", 0, end).replaceAll("\r", ""));
            if (!length) {
                // Nothing after this can be read.
                this.child.kill();
                return;
            }
            const start = end + 4, stop = start + Number(length[1]);
            if (this.unread.length < stop) return;
            const body = this.unread.toString("utf8", start, stop);
            this.unread = this.unread.subarray(stop);
            this.message(JSON.parse(body));
        }
    }

    message({id, method, params, result, error}) {
        if (method !== undefined) {
            this.onNotice(method, params);
            if (method === "workspace/inlayHint/refresh" && id != null) this.send({id, result: null});
        } else {
            const done = this.waiting.get(id), fail = this.failures.get(id);
            this.waiting.delete(id);
            this.failures.delete(id);
            if (error != null && fail) fail(new Error(error.message ?? String(error)));
            else done?.(result ?? null);
        }
    }
}

module.exports = {Client};
