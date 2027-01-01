#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""stack/GUIDE.md, checked against the real program: test.py OUT, where OUT is the STACK_OUT of a run of test.sh
that built the guide. test.sh calls it at its end.

1. Every code block marked `<!-- file: PATH -->` is a piece of that file, and
   together the blocks cover every line of the app's source (not its tests).
2. The first page of the guide (`examples/hello.rt`) answers, when the run built it: it stands on http and server,
   so test.sh asks for it only in a run that has both.
3. The finished program runs the steps of part 3:
   the page, the API, the form, a sign-up, a login, a wrong password, a post
   from another site, a sign-out.
4. An app of your own, made with the commands of part 7 in a copy of stack/, builds, passes its tests and runs the steps of part 3.
5. With `PGHOST` set (and `PGUSER`, `PGPASSWORD`, `PGDATABASE`), it runs the
   steps of part 4 as well: data and accounts survive a restart, the table
   keeps the newest 100 notes, and a wrong password stops the program at the
   start. Without it, that part is skipped and says so. It adds one user and
   about 106 notes to the database it is given.
6. With `PGSSLMODE=verify-full` and `PGSSLROOTCERT` as well (a server that
   does TLS, and the root of its certificate), part 4 runs over TLS, and the
   program refuses a root that is not the server's, a host name that the
   certificate is not for, and the weaker modes. With `GUIDE_OTHER_ROOT`
   (another root, PEM) and `GUIDE_SERVER_ENDS_IDLE` (set when the server ends
   idle sessions within 30 seconds, `idle_session_timeout`) it also checks
   that the app goes on after the server ended its idle session, as a hosted
   database does when it sleeps; that check waits 35 seconds.
"""

import http.client
import os
from pathlib import Path
import re
import secrets
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.parse

HERE = Path(__file__).resolve().parent
STACK = HERE.parent
GUIDE = STACK / "GUIDE.md"


def fail(message):
    print(f"FAIL: {message}")
    sys.exit(1)


def check(condition, message):
    if not condition:
        fail(message)


def check_text():
    """Part 1 of the docstring."""
    text = GUIDE.read_text()
    check("\r" not in text, "GUIDE.md has a carriage return")
    blocks = re.findall(r"<!-- file: (\S+) -->\n```rust\n(.*?)\n```", text, re.S)
    check(blocks, "no code blocks marked with a file")
    covered = {}
    for path, code in blocks:
        source = (STACK.parent / path).read_text()
        at = source.find(code)
        check(at >= 0, f"a block of {path} is not in the file:\n{code[:200]}")
        first = source.count("\n", 0, at)
        covered.setdefault(path, set()).update(range(first, first + code.count("\n") + 1))
    wanted = [str(p.relative_to(STACK.parent)).replace(os.sep, "/") for p in sorted((HERE / "src").glob("*.rt"))]
    wanted = [p for p in wanted if not p.endswith("/tests.rt")] + ["stack/guide/examples/hello.rt"]
    for path in wanted:
        lines = (STACK.parent / path).read_text().split("\n")
        missing = [i + 1 for i, line in enumerate(lines) if line.strip() and i not in covered.get(path, set())]
        check(not missing, f"{path}: lines {missing[:10]} are not in GUIDE.md")
    tests = (HERE / "src/tests.rt").read_text().count("#[test]")
    check(f"the {tests} tests" in text, f"GUIDE.md does not say there are {tests} tests")
    # every link to a file of the stack points at a file
    for target in re.findall(r"\]\(([^)#]+)\)", text):
        if "://" not in target:
            check((STACK / target).exists(), f"GUIDE.md links to {target}, which is not there")
    print("ok: the guide's code is the code, all of it")


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Program:
    """A started program, stopped at the end."""

    def __init__(self, command, env=None):
        self.port = free_port()
        self.process = subprocess.Popen([*command, f"127.0.0.1:{self.port}"], env=env, stderr=subprocess.PIPE, text=True)

    def wait(self):
        for _ in range(300):
            if self.process.poll() is not None:
                fail(f"the program ended: {self.process.stderr.read()}")
            try:
                if self.get("/health")[0] == 200:
                    return self
            except OSError:
                pass
            time.sleep(0.1)
        fail("the program did not start")

    def request(self, method, path, body="", headers=None):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        connection.request(method, path, body=body, headers=headers or {})
        response = connection.getresponse()
        data = response.read().decode()
        connection.close()
        return response.status, dict((k.lower(), v) for k, v in response.getheaders()), data

    def get(self, path, headers=None):
        return self.request("GET", path, headers=headers)

    def post(self, path, fields, headers=None):
        body = urllib.parse.urlencode(fields) if isinstance(fields, dict) else fields
        return self.request("POST", path, body, headers)

    def stop(self):
        self.process.terminate()
        self.process.wait(10)
        return self.process.stderr.read()


def cookie_of(headers):
    return headers["set-cookie"].split(";")[0]


def hello(program):
    """Part 1: the first page."""
    if not program.is_file():
        print("skipped: part 1 (this run did not build hello: it needs http and server)")
        return
    process = subprocess.Popen([program], stderr=subprocess.DEVNULL)
    try:
        for _ in range(100):
            try:
                with socket.create_connection(("127.0.0.1", 8080), timeout=1):
                    break
            except OSError:
                time.sleep(0.1)
        connection = http.client.HTTPConnection("127.0.0.1", 8080, timeout=10)
        connection.request("GET", "/")
        answer = connection.getresponse()
        first = (answer.status, answer.read())
        check(first == (200, b"hello\n"), f"hello does not say hello: {first}")
        connection.request("GET", "/nothing")
        answer = connection.getresponse()
        check((answer.status, answer.read()) == (404, b"not found"), "hello does not say 404")
    finally:
        process.terminate()
        process.wait(10)
    print("ok: part 1, hello")


def own_app(out, work):
    """Part 7: the app under a name of your own, with the guide's own commands. The crates come from this run."""
    commands = re.search(r"```sh\n(cp -r stack/guide stack/myapp\n.*?stack/test.sh myapp\n)", GUIDE.read_text(), re.S).group(1)
    (work / "stack").mkdir()
    for path in STACK.iterdir():
        if path != HERE:  # (cp -r copies a link as a link)
            (work / "stack" / path.name).symlink_to(path)
    shutil.copytree(HERE, work / "stack/guide")
    for name in ("test.sh", "rattle.sh", "reach.sh", "compiler.sh"):
        (work / "stack" / name).unlink()
        shutil.copy2(STACK / name, work / "stack" / name)
    for name in ("rattle", ".github"):
        (work / name).symlink_to(STACK.parent / name)
    mine = work / "out"
    env = {**os.environ, "STACK_OUT": str(mine), "STACK_REUSE": str(out), "STACK_DIRTY": "myapp"}
    env.pop("STACK_PROGRAMS", None)
    ran = subprocess.run(["bash", "-e"], input=commands, text=True, cwd=work, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    check(ran.returncode == 0, f"the commands of part 7 failed:\n{ran.stdout[-3000:]}")
    print("ok: part 7, an app of your own")
    return mine / "myapp"


def memory(program, part):
    """Part 3, which the app of part 7 has to pass as well."""
    env = {k: v for k, v in os.environ.items() if k not in ("PGHOST", "PGSSLMODE", "PGSSLROOTCERT")}
    app = Program([program], {**env, "GUIDE_PLAIN_HTTP": "1"}).wait()
    try:
        check(app.get("/api/notes")[0::2] == (200, '{"notes":[]}'), "the list is not empty")
        status, _, body = app.post("/api/notes", '{"text": "hello"}')
        check((status, body) == (401, "sign in first"), "the API let an anonymous post in")
        status, headers, _ = app.post("/signup", {"name": "ann", "password": "correct horse"})
        check(status == 303 and headers["location"] == "/", "sign-up did not go to /")
        cookie = headers["set-cookie"]
        check(cookie.startswith("sid=") and "HttpOnly" in cookie and "SameSite=Lax" in cookie and "Max-Age=3600" in cookie, cookie)
        mine = {"Cookie": cookie_of(headers)}
        check(app.post("/api/notes", '{"text": "hello from the API"}', mine)[0::2] == (201, '{"count":1}'), "the API refused a note")
        status, headers, _ = app.post("/notes", {"text": "hello from the form"}, mine)
        check(status == 303 and headers["location"] == "/", "the form did not go to /")
        check(app.get("/api/notes")[2] == '{"notes":["hello from the API","hello from the form"]}', "the notes are wrong")
        page = app.get("/")[2]
        check("<li>hello from the API</li><li>hello from the form</li>" in page and "Signed in" not in page, page)
        check("Signed in as ann." in app.get("/", mine)[2], "the signed-in page does not know ann")
        status, _, body = app.post("/login", {"name": "ann", "password": "wrong password"})
        check(status == 401 and "wrong name or password" in body, "a wrong password was let in")
        status, headers, _ = app.post("/login", {"name": "ann", "password": "correct horse"})
        check(status == 303 and "set-cookie" in headers, "a right password was refused")
        status, _, body = app.post("/notes", {"text": "x"}, {**mine, "Origin": "http://evil.test"})
        check((status, body) == (403, "cross-site request"), "a post from another site was let in")
        status, headers, _ = app.post("/logout", "", mine)
        check(status == 303 and "Max-Age=0" in headers["set-cookie"], "sign-out does not delete the cookie")
        check(len(re.findall(r"<li>", app.get("/")[2])) == 2, "a refused post changed the list")
    finally:
        app.stop()
    print(f"ok: {part}, a page, an API, a form, a login")


def postgres(program):
    """Part 4."""
    if "PGHOST" not in os.environ:
        print("skipped: part 4 (set PGHOST, PGUSER, PGPASSWORD and PGDATABASE to run it)")
        return
    # Names that no earlier run used, so that the tables need not be empty.
    token = secrets.token_hex(6)
    user = f"user_{token}"
    note = f"kept in PostgreSQL {token}"
    env = {**os.environ, "GUIDE_PLAIN_HTTP": "1"}
    app = Program([program], env).wait()
    try:
        signed_up = app.post("/signup", {"name": user, "password": "correct horse"})
        check(signed_up[0] == 303, f"sign-up failed on PostgreSQL: {signed_up[0]} {signed_up[2][:100]}")
        status, headers, _ = app.post("/login", {"name": user, "password": "correct horse"})
        check(status == 303, "login failed on PostgreSQL")
        mine = {"Cookie": cookie_of(headers)}
        check(app.post("/api/notes", f'{{"text": "{note}"}}', mine)[0] == 201, "a note was refused")
        check(app.post("/signup", {"name": user, "password": "other password"})[0] == 409, "a taken name was let in")
    finally:
        log = app.stop()
        if log.strip().count("\n"):
            print(log)
    app = Program([program], env).wait()
    try:
        check(f'"{note}"' in app.get("/api/notes")[2], "the note did not survive a restart")
        status, headers, _ = app.post("/login", {"name": user, "password": "correct horse"})
        check(status == 303, "the account did not survive a restart")
        for i in range(105):
            check(app.post("/notes", {"text": f"n{i}"}, {"Cookie": cookie_of(headers)})[0] == 303, "a note was refused")
        listed = app.get("/api/notes")[2]
        check(listed.count('","') == 99 and '"n104"' in listed and '"n4"' not in listed and '"n5"' in listed, "the table keeps more or less than 100")
    finally:
        app.stop()
    wrong = subprocess.run([program, f"127.0.0.1:{free_port()}"], env={**env, "PGPASSWORD": "wrong"}, capture_output=True, text=True, timeout=60)
    check(wrong.returncode == 1 and "28P01" in wrong.stderr, f"a wrong password did not stop the program: {wrong}")
    print("ok: part 4, PostgreSQL")


def tls(program):
    """Part 4 over TLS: what the program refuses."""
    if os.environ.get("PGSSLMODE") != "verify-full" or "PGSSLROOTCERT" not in os.environ:
        print("skipped: part 4 over TLS (set PGSSLMODE=verify-full and PGSSLROOTCERT as well)")
        return

    def refused(env, *words):
        run = subprocess.run([program, f"127.0.0.1:{free_port()}"], env={**os.environ, "GUIDE_PLAIN_HTTP": "1", **env},
                             capture_output=True, text=True, timeout=60)
        check(run.returncode == 1, f"{env} was not refused: {run.stderr}")
        check(all(word in run.stderr for word in words), f"{env}: the refusal does not say {words}: {run.stderr}")
        check(os.environ.get("PGPASSWORD", "\0") not in run.stderr, "the password is in the message")
        return run.stderr

    guide_text = GUIDE.read_text()
    refused({"PGSSLMODE": "require"}, "PGSSLMODE=require is not supported", "verify-full")
    refused({"PGCHANNELBINDING": "require"}, "PGCHANNELBINDING=require is not supported", "no channel binding")
    refused({"PGSSLMODE": "disable"}, "PGSSLMODE=disable is not supported")
    refused({"PGSSLROOTCERT": ""}, "needs PGSSLROOTCERT")
    refused({"PGSSLROOTCERT": "/nonexistent/root.pem"}, "cannot read /nonexistent/root.pem")
    # the name checked is PGHOST: the certificate names localhost, not this address
    refused({"PGHOST": "127.0.0.1"}, "certificate")
    other = os.environ.get("GUIDE_OTHER_ROOT")
    if other:
        said = refused({"PGSSLROOTCERT": other}, "certificate").strip()
        check(said in guide_text, f"the guide does not show what the program says for another root: {said}")
    print("ok: part 4 over TLS, the refusals")


def idle(program):
    """A database that sleeps ends the app's idle session: the next request must still be answered."""
    if "PGHOST" not in os.environ or "GUIDE_SERVER_ENDS_IDLE" not in os.environ:
        print("skipped: the idle session (set GUIDE_SERVER_ENDS_IDLE for a server that ends idle sessions)")
        return
    app = Program([program], {**os.environ, "GUIDE_PLAIN_HTTP": "1"}).wait()
    try:
        check(app.get("/api/notes")[0] == 200, "the list failed before anything")
        time.sleep(35)
        check(app.get("/api/notes")[0] == 200, "the first request after the server ended the idle session failed")
        check(app.get("/api/notes")[0] == 200, "the second request failed")
    finally:
        app.stop()
    print("ok: the app goes on after the server ended its idle session")


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: stack/guide/test.py OUT (the STACK_OUT of a run of stack/test.sh that built the guide)")
    out = Path(sys.argv[1]).resolve()
    program = out / "guide"
    check_text()
    hello(out / "asked/hello")
    memory(program, "part 3")
    postgres(program)
    tls(program)
    idle(program)
    with tempfile.TemporaryDirectory() as tmp:
        memory(own_app(out, Path(tmp)), "part 7")


if __name__ == "__main__":
    main()
