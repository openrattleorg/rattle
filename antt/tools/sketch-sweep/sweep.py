#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
# Modified by the Open Rattle contributors, 2026.

"""Makes each clause of antt's accept fixtures a hole in turn, and compares two builds of antt on every such sketch.

README.md beside this file says what the tool is for, when to run it, and how to read its last line.

usage: sweep.py --base PROGRAM --head PROGRAM --work DIR [--tree TREE] [--jobs N] [--only GLOB] [--every K]
                [--text PATH]... [--timeout S] [--memory GB] [--words]
       sweep.py --cases

A sketch is a text with one clause's whole right-hand side replaced by the hole '?'.
Both programs run 'report --no-cache --allow-holes' on each sketch, and the two reports are compared.
TREE is an antt tree (the folder that holds Cargo.toml and fixtures/). It is only read.
Everything is written under DIR, which must lie outside TREE. A run first empties DIR/sketches and DIR/out.
--cases runs this tool's own cases, which need no antt.

Exit status: 0 SAME, 1 DIFFERS, 3 COULD NOT RUN. The last line of standard output says which, in one line.
It needs Python 3.10 or later.
"""

import argparse
import concurrent.futures
import contextlib
import fnmatch
import fractions
import importlib
import io
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import traceback
import typing

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True  # nothing is written into the tree that holds this tool
sys.path.insert(0, os.path.join(os.path.dirname(HERE), "paste-back"))
# how an antt text is read without antt: tokens, brackets, definitions and their clauses (no import statement can name a folder with a dash)
paste_back = importlib.import_module("paste_back")

FIXTURES = "fixtures/surface/accept"
# A whole sweep that makes fewer sketches than this did not see the fixtures: COULD NOT RUN.
FLOOR = 6000
# A sketch counts as dearer (or cheaper) if its steps are a tenth more (or less) and differ by at least SMALL.
# Keep the cutoff exact: 1.1 * 11000 rounds above 12100.
TENTH, SMALL = fractions.Fraction(11, 10), 1000
# The last line names at most this many sketches in one list. DIR/out/rows.tsv has them all.
NAMED = 12
SCRATCH_PROJECT = '{"name": "scratch", "src": "."}\n'

ALIKE, ENDS, GOALS, INTERNAL, BOTH_INTERNAL, BOTH_TIMED_OUT, BOTH_RAN_OUT, DEARER = (
    "alike",
    "verdict-or-status",
    "goals-or-obligations",
    "internal-on-the-head-alone",
    "internal-on-both",
    "timed-out-on-both",
    "out-of-memory-or-stack-on-both",
    "dearer",
)
TIMEOUT, NO_REPORT = "timeout", "no-report"
# What a report says where memory or the stack stopped a declaration: the error's 'limit' (the term arena is sized from
# the address space), and the verdict if nothing else is wrong with the text. Such a declaration's steps say only how far
# it got, which is not the same from run to run (README.md, 'The last line and the exit status').
RAN_OUT_LIMITS = ("memory", "term-arena", "stack")
RAN_OUT_VERDICTS = ("out-of-memory", "out-of-stack")


class CouldNotRun(Exception):
    pass


# ---------------------------------------------------------------- find the clauses and make the sketches


class Sketch(typing.NamedTuple):
    path: str  # the text that it was made from, below TREE
    name: str  # FILE:LINE, as the last line names it
    text: str
    alone: bool  # the text imports nothing but Prim, so it can be checked as a project of its own


def holes_of(source):
    """For each clause of the text: (the line on which it begins, the text with its right-hand side made a hole).

    None if the text's brackets do not pair up. README.md, 'How a clause is found', says what counts as a clause.
    """
    text = paste_back.Text(source)
    if text.pairs is None:
        return None
    found = []
    clauses = [c for c, _, _ in paste_back.every_clause(paste_back.outline(text))]
    for clause in sorted(clauses, key=lambda c: c.lo):
        if clause.equals + 1 >= clause.body_end:
            continue
        first, last = text.toks[clause.equals + 1], text.toks[clause.body_end - 1]
        if first is last and first.text.startswith("?"):
            continue  # a hole already: the sketch would be the text itself
        line = text.toks[clause.lo].line + 1  # (no two clauses begin on one line)
        found.append((line, source[: first.start] + "?" + source[last.end :]))
    return found


def imports_nothing(source):
    """Whether no 'use', 'from' or 'mod' line of the text names something other than Prim. (A line 'mod M … where' counts, since the file must then be called M.)"""
    text = paste_back.Text(source)
    toks = text.toks
    for k, t in enumerate(toks):
        if t.first:
            after = (j for j in range(k + 1, len(toks)) if toks[j].first and toks[j].column <= t.column)  # fmt: skip
            hi = next(after, len(toks))
            head = paste_back.past_marks(toks, k, hi)
            if paste_back.first_word(text, head, hi) in ("use", "mod") and not any(
                it.text.split(".")[0] == "Prim" for it in toks[head + 1 : head + 2]
            ):
                return False
    return True


def texts_under(tree, only, more):
    """The texts to sweep, as paths below TREE: the accept fixtures and those given by name, less what --only leaves out."""
    found = []
    for folder, _, names in os.walk(os.path.join(tree, FIXTURES)):
        found += [
            os.path.relpath(os.path.join(folder, n), tree)
            for n in names
            if n.endswith(".antt") and not n.endswith(".core.antt")
        ]
    for path in more:
        below = os.path.normpath(path)
        if os.path.isabs(below) or below.split(os.sep)[0] == os.pardir:
            raise CouldNotRun("--text %s: give its path below TREE" % path)
        if not os.path.isfile(os.path.join(tree, path)):
            raise CouldNotRun("--text %s: TREE has no such file" % path)
    found = sorted(set(found) | {os.path.normpath(p) for p in more})
    return [p for p in found if only is None or fnmatch.fnmatch(p, only)]


def short(path):
    """A text's name in the last line: its path below the accept fixtures, or below TREE, without '.antt'."""
    below = path[len(FIXTURES) + 1 :] if path.startswith(FIXTURES + os.sep) else path
    return below[: -len(".antt")]


def sketches_of(tree, paths):
    """Every sketch of the texts, and the texts that could not be read."""
    made, unread = [], []
    for path in paths:
        source = open(os.path.join(tree, path), encoding="utf-8").read()
        holes = holes_of(source)
        if holes is None:
            unread.append(path)
            continue
        alone = imports_nothing(source)
        made += [
            Sketch(path, "%s:%d" % (short(path), line), text, alone)
            for line, text in holes
        ]
    return made, unread


# ---------------------------------------------------------------- lay a sketch out as a project, and run a program on it


def project_of(tree, path):
    at = os.path.dirname(path)
    while not os.path.exists(os.path.join(tree, at, "antt-project.json")):
        if at in ("", "."):
            raise CouldNotRun("no antt-project.json stands above %s, below TREE" % path)
        at = os.path.dirname(at) or "."
    return at


def lay_out(tree, sketch, folder):
    """Writes the sketch into the folder as a project that antt can check, and returns the file to name to antt.

    A text that imports nothing becomes Lib.antt of a project of its own. Any other text is replaced in a copy of its
    project, which shares the tree's files by hard links, so the new text is put in the old one's place, never written into it.
    """
    os.makedirs(folder)
    if sketch.alone:
        open(os.path.join(folder, "Lib.antt"), "w", encoding="utf-8").write(sketch.text)
        open(os.path.join(folder, "antt-project.json"), "w").write(SCRATCH_PROJECT)
        return "Lib.antt"
    project = project_of(tree, sketch.path)
    need = {
        *paste_back.projects_of(tree, project),
        *paste_back.library_folders(tree, project),
    }
    if any(
        os.path.isabs(f) or f in ("", os.curdir) or f.split(os.sep)[0] == os.pardir
        for f in need
    ):
        # (joined to the sketch's folder, a path out of TREE would lead out of DIR, and the copy would be made over its own
        # source; a copy of TREE itself would stand beside the reports, which would then be written through its hard links)
        raise CouldNotRun(
            "a library of %s's project lies outside TREE, or is TREE itself"
            % sketch.path
        )
    for f in sorted(need):
        if not any(other != f and paste_back.inside(other, f) for other in need):
            paste_back.linked_copy(
                os.path.join(tree, f), os.path.normpath(os.path.join(folder, f))
            )
    target = os.path.join(folder, sketch.path)
    if not os.path.realpath(os.path.dirname(target)).startswith(
        os.path.realpath(folder) + os.sep
    ):
        # (the copy keeps a symbolic link as a link, and os.replace would put the sketch in the place of the file it leads to)
        raise CouldNotRun(
            "%s lies behind a symbolic link: give its real path below TREE"
            % sketch.path
        )
    new = os.path.join(folder, "the-sketch")
    open(new, "w", encoding="utf-8").write(sketch.text)
    os.replace(new, target)
    return sketch.path


def run(program, folder, file, seconds, gigabytes):
    """One run of 'PROGRAM report': (exit status or TIMEOUT, standard output, standard error, seconds)."""
    began = time.monotonic()
    child = subprocess.Popen(
        [
            "sh",
            "-c",
            # (macOS refuses a limit on address space, so there the run has none)
            'if [ "$(uname)" != Darwin ]; then ulimit -v %d || exit 1; fi; exec "$@"' % (gigabytes * 10**9 // 1024),
            "sh",
            program,
            "report",
            "--no-cache",
            "--allow-holes",
            file,
        ],
        cwd=folder,
        env=dict(
            os.environ, ANTT_CACHE_DIR=os.path.join(folder, "no-cache-is-written")
        ),
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,  # so that a run that is out of time can be ended with all that it started
    )
    try:
        out, err = child.communicate(timeout=seconds)
        status = child.returncode
    except subprocess.TimeoutExpired:
        with contextlib.suppress(ProcessLookupError):
            os.killpg(child.pid, signal.SIGKILL)
        out, err = child.communicate()
        status = TIMEOUT
    return status, out, err, time.monotonic() - began


class Seen(typing.NamedTuple):
    """What one run showed, as far as two runs are compared."""

    exit: object
    verdict: str
    # for each declaration: (name, status, how many goals, its errors' kinds, its goals and obligations as text, how many obligations)
    rows: list
    internal: list  # the signs of a fault of antt's own
    elaboration: int
    kernel: int
    ran_out: bool  # memory or stack stopped some declaration


def read(status, out, err):
    """A run as a Seen. A run without a report that can be read has the verdict NO_REPORT and no rows."""
    internal = []
    if b"panicked at" in out + err:
        internal.append("panic")
    if isinstance(status, int) and status < 0:
        internal.append("signal-%d" % -status)
    try:
        report = json.loads(out)
        verdict = report["verdict"]
        rows = [
            (
                d["name"],
                d["status"],
                len(d["goals"]),
                # (a ResourceLimit with the limit that raised it, as in 'ResourceLimit:memory')
                sorted(
                    str(e["kind"]) + (":%s" % e["limit"] if "limit" in e else "")
                    for e in d["errors"]
                ),
                json.dumps(
                    [d["goals"], d["obligations"]], sort_keys=True, ensure_ascii=False
                ),
                # (an obligation that hangs on a hole stands with that hole's goal, under 'decides')
                len(d["obligations"])
                + sum(len(g.get("decides", [])) for g in d["goals"]),
            )
            for d in report["declarations"]
        ]
        steps = [d["steps"] for d in report["declarations"]]
        notes = [n for d in report["declarations"] for n in d["notes"]]
        ran_out = verdict in RAN_OUT_VERDICTS or any(
            e.get("limit") in RAN_OUT_LIMITS
            for d in report["declarations"]
            for e in d["errors"]
        )
    except (ValueError, KeyError, TypeError):
        if status != TIMEOUT:
            internal.append(NO_REPORT)
        return Seen(status, NO_REPORT, [], internal, 0, 0, False)
    if verdict == "rejected:elaborator-bug":
        internal.append("elaborator-bug")
    if any(n.get("kind") == "internal" for n in notes):
        internal.append("internal-note")
    return Seen(
        status,
        verdict,
        rows,
        internal,
        sum(s["elaboration"] for s in steps),
        sum(s["kernel"] for s in steps),
        ran_out,
    )


# ---------------------------------------------------------------- judge


def judge(base, head, words):
    """How the head's run differs from the base's: (the classes that apply, what differs in words). No class: they are alike.

    Steps are not judged here: Score.add() does that, for the sketches that end in one verdict on both sides.
    """
    if base.exit == head.exit == TIMEOUT:
        return [BOTH_TIMED_OUT], []
    ends, goals = [], []
    if base.exit != head.exit:
        ends.append("exit %s>%s" % (base.exit, head.exit))
    if base.verdict != head.verdict:
        ends.append("verdict %s>%s" % (base.verdict, head.verdict))
    if [r[0] for r in base.rows] != [r[0] for r in head.rows]:
        ends.append("other declarations")
    else:
        for b, h in zip(base.rows, head.rows, strict=True):
            if b[1] != h[1]:
                ends.append("%s: status %s>%s" % (b[0], b[1], h[1]))
            if b[3] != h[3]:
                ends.append(
                    "%s: errors %s>%s"
                    % (b[0], ",".join(b[3]) or "none", ",".join(h[3]) or "none")
                )
            if b[2] != h[2]:
                goals.append("%s: goals %d>%d" % (b[0], b[2], h[2]))
            if b[5] != h[5]:
                goals.append("%s: obligations %d>%d" % (b[0], b[5], h[5]))
            if words and (b[2], b[5]) == (h[2], h[5]) and b[4] != h[4]:
                goals.append("%s: a goal's or an obligation's words" % b[0])
    alone = head.internal if not base.internal else []
    both = (
        [
            "on both: base %s, head %s"
            % tuple("+".join(s.internal) for s in (base, head))
        ]
        if base.internal and head.internal
        else []
    )
    ran_out = ["on both: out of memory or stack"] * (base.ran_out and head.ran_out)
    classes = (
        [ENDS] * bool(ends)
        + [GOALS] * bool(goals)
        + [INTERNAL] * bool(alone)
        + [BOTH_INTERNAL] * bool(both)
        + [BOTH_RAN_OUT] * bool(ran_out)
    )
    return classes, ends + goals + ["head: " + sign for sign in alone] + both + ran_out


def tenth_more(more, fewer):
    """Whether more is at least a tenth above fewer. Exact, as TENTH is: as a float, 1.1 * 11000 is 12100.000000000002."""
    return more >= TENTH * fewer


class Score:
    """What a run found, as far as it got: the last line and the exit status are made from it."""

    def __init__(self):
        self.texts, self.sketches, self.alike, self.why = 0, 0, 0, ""
        self.listed, self.unread = 0, []  # the texts looked at; those not read
        self.by = {
            c: []
            for c in (
                ENDS,
                GOALS,
                INTERNAL,
                BOTH_INTERNAL,
                BOTH_TIMED_OUT,
                BOTH_RAN_OUT,
            )
        }
        self.base_steps, self.head_steps, self.compared = 0, 0, 0
        self.dearer, self.cheaper = [], 0  # dearer: (ratio, name, base, head)
        self.base_goals = 0  # every sketch holds a hole, so antt shows a goal in it

    def add(self, name, base, head, classes):
        """Counts one sketch, and returns its classes with DEARER added if its steps rose."""
        self.sketches += 1
        self.base_goals += any(r[2] for r in base.rows)
        for c in classes:
            self.by[c].append(name)
        if base.verdict == head.verdict != NO_REPORT and not (
            base.ran_out or head.ran_out
        ):
            b, h = base.elaboration + base.kernel, head.elaboration + head.kernel
            self.base_steps, self.head_steps = self.base_steps + b, self.head_steps + h
            self.compared += 1
            if h - b >= SMALL and tenth_more(h, b):
                self.dearer.append((h / max(b, 1), name, b, h))
                classes = classes + [DEARER]
            self.cheaper += b - h >= SMALL and tenth_more(b, h)
        self.alike += not classes
        return classes

    def word(self):
        if self.why:
            return "COULD NOT RUN", 3
        if self.by[ENDS] or self.by[GOALS] or self.by[INTERNAL] or self.dearer:
            return "DIFFERS", 1
        return "SAME", 0

    def line(self):
        def listed(names):
            more = " and %d more" % (len(names) - NAMED) if len(names) > NAMED else ""
            return "%d (%s%s)" % (len(names), " ".join(names[:NAMED]) or "none", more)

        worst = max(self.dearer, default=None)
        return (
            "SKETCH-SWEEP %s: %stexts %d of %d; not read %s; sketches %d; the base shows a goal in %d; alike %d; "
            "verdict or status differs %s; goals or obligations differ %s; "
            "internal errors or panics on the head alone %s; internal errors or panics on both %s; timed out on both %s; "
            "out of memory or stack on both %s; "
            "steps, on the %d sketches with one verdict on both builds and neither out of memory or stack: "
            "base %d, head %d (x%.3f); "
            "up by x%s or more %d, the worst %s; down by as much %d"
        ) % (
            self.word()[0],
            self.why + "; " if self.why else "",
            self.texts,
            self.listed,
            listed(self.unread),
            self.sketches,
            self.base_goals,
            self.alike,
            listed(self.by[ENDS]),
            listed(self.by[GOALS]),
            listed(self.by[INTERNAL]),
            listed(self.by[BOTH_INTERNAL]),
            listed(self.by[BOTH_TIMED_OUT]),
            listed(self.by[BOTH_RAN_OUT]),
            self.compared,
            self.base_steps,
            self.head_steps,
            self.head_steps / self.base_steps if self.base_steps else 1.0,
            float(TENTH),
            len(self.dearer),
            "x%.2f (%s)" % worst[:2] if worst else "none",
            self.cheaper,
        )


# ---------------------------------------------------------------- a whole sweep

HEADINGS = (
    "sketch\ttext\tclasses\texit base\texit head\tverdict base\tverdict head\telaboration base\tkernel base\t"
    "elaboration head\tkernel head\tseconds base\tseconds head\twhat differs\n"
)


def folder_name(sketch):
    return sketch.name.replace(os.sep, "__")


def one(a, sketch):
    """Both programs on one sketch: what each showed, the classes, and what differs. The folder stays for sweep() to keep or remove."""
    folder = os.path.join(a.work, "sketches", folder_name(sketch))
    file = lay_out(a.tree, sketch, folder)
    seen, seconds = [], []
    for side, program in (("base", a.base), ("head", a.head)):
        status, out, err, took = run(program, folder, file, a.timeout, a.memory)
        open(os.path.join(folder, side + ".json"), "wb").write(out)
        open(os.path.join(folder, side + ".stderr"), "wb").write(err)
        seen.append(read(status, out, err))
        seconds.append(took)
    return seen, seconds, judge(seen[0], seen[1], a.words)


def ending_early(pool, work, jobs):
    """pool.map(work, jobs), but after a failure the jobs that have not begun are dropped, not run to no purpose."""
    try:
        yield from pool.map(work, jobs)
    except BaseException:
        pool.shutdown(wait=False, cancel_futures=True)
        raise


def sweep(a, score):
    for side, program in (("--base", a.base), ("--head", a.head)):
        if not (os.path.isfile(program) and os.access(program, os.X_OK)):
            raise CouldNotRun("%s %s is no program that can be run" % (side, program))
    paths = texts_under(a.tree, a.only, a.text)
    sketches, unread = sketches_of(a.tree, paths)
    score.listed, score.unread = len(paths), [short(p) for p in unread]
    whole = a.only is None and a.every == 1
    sketches = sketches[:: a.every]
    score.texts = len({s.path for s in sketches})
    if whole and len(sketches) < FLOOR:
        raise CouldNotRun(
            "only %d sketches were made; a whole sweep needs %d (README, The controls)"
            % (len(sketches), FLOOR)
        )
    if not sketches:
        raise CouldNotRun("no sketch was made: the texts that are left have no clause")
    # Only now: a run that cannot begin, as after a mistyped --head, leaves the last run's rows and folders as they were.
    for made in ("sketches", "out"):
        shutil.rmtree(os.path.join(a.work, made), ignore_errors=True)
    kept = os.path.join(a.work, "out", "differs")
    os.makedirs(kept)
    os.makedirs(os.path.join(a.work, "sketches"))
    print(
        "sketch-sweep: %d sketches of %d texts" % (len(sketches), score.texts),
        flush=True,
    )
    with (
        open(os.path.join(a.work, "out", "rows.tsv"), "w", encoding="utf-8") as rows,
        concurrent.futures.ThreadPoolExecutor(a.jobs) as pool,
    ):
        rows.write(HEADINGS)
        for sketch, ((base, head), seconds, (classes, what)) in zip(
            sketches, ending_early(pool, lambda s: one(a, s), sketches), strict=True
        ):
            classes = score.add(sketch.name, base, head, classes)
            cells = [
                sketch.name,
                sketch.path,
                ",".join(classes) or ALIKE,
                base.exit,
                head.exit,
                base.verdict,
                head.verdict,
                base.elaboration,
                base.kernel,
                head.elaboration,
                head.kernel,
                "%.1f" % seconds[0],
                "%.1f" % seconds[1],
                "; ".join(what) or "-",
            ]
            rows.write("\t".join(str(c) for c in cells) + "\n")
            folder = os.path.join(a.work, "sketches", folder_name(sketch))
            if classes:
                os.replace(folder, os.path.join(kept, folder_name(sketch)))
            else:
                shutil.rmtree(folder)
            if score.sketches % 500 == 0:
                print(
                    "sketch-sweep: %d of %d" % (score.sketches, len(sketches)),
                    flush=True,
                )
    if score.base_goals * 10 < score.sketches * 9:
        raise CouldNotRun(
            "the base showed a goal in only %d of %d sketches: is it antt?"
            % (score.base_goals, score.sketches)
        )


# ---------------------------------------------------------------- this tool's own cases

CASE = """-- a comment: f x = y
data ℕ : Type where
  zero : ℕ
  suc : ℕ → ℕ

record P : Type where
  a : ℕ

add : ℕ → ℕ → ℕ
add zero n = n
add (suc m) n =
  suc
    (add m n)

pub abbrev two : ℕ
two = suc (suc zero)

g : ℕ → ℕ
g n = h n
  where
    h : ℕ → ℕ
    h k = elim k [ zero ↦ zero | suc m ↦ m ]

open-one : ℕ
open-one = ?

named : ℕ
named = ?later

mutual
  e : ℕ → ℕ
  e n = o n
  o : ℕ → ℕ
  o n = e n

bare = zero
"""

# A stand-in for antt. It reports one declaration, and ends otherwise where the hole stands on a line that its name lists:
# antt-flip-10 gives the verdict step-limit for a hole on line 10, antt-dear-12 ten times the steps, antt-panic-16 a panic,
# antt-owes-19 three obligations, antt-short-10 the verdict out-of-memory, antt-silent-10 no report, antt-blind-all a report
# without declarations for every hole.
STAND_IN = """#!/usr/bin/env python3
import json, os, sys
lines = open(sys.argv[-1], encoding="utf-8").read().split("\\n")
hole = str(1 + [n for n, l in enumerate(lines) if l.endswith("= ?") or l == "  ?"][0])
words = os.path.basename(sys.argv[0]).split("-")
on = {what for what, line in zip(words[1::2], words[2::2]) if line in (hole, "all")}
if "silent" in on:
    sys.exit(0)
if "blind" in on:
    print(json.dumps({"verdict": "no-module", "declarations": []}))
    sys.exit(3)
if "panic" in on:
    print("thread 'main' panicked at somewhere", file=sys.stderr)
steps = {"elaboration": 40000 if "dear" in on else 4000, "kernel": 100}
owed = [{"type": "U"}] * 3 if "owes" in on else []
d = {"name": "f", "status": "has-holes", "goals": [{"type": "T"}], "obligations": owed, "errors": [], "notes": [], "steps": steps}
verdict = "step-limit" if "flip" in on else "out-of-memory" if "short" in on else "accepted:with-holes"
print(json.dumps({"verdict": verdict, "declarations": [d]}))
sys.exit(3 if on & {"flip", "short"} else 0)
"""


def fake(verdict="accepted:with-holes", exit=0, err=b"", **declarations):
    """A run as read() sees it. A declaration is given as NAME=(status, goals, error kinds, notes, elaboration steps).

    A sixth part, if there is one, lists its obligations. A goal given as a pair has the second part under 'decides'.
    An error kind given as 'ResourceLimit:memory' has the part after the colon as its 'limit'.
    """
    rows = [
        {
            "name": name,
            "status": status,
            "goals": [
                {"type": g} if isinstance(g, str) else {"type": g[0], "decides": g[1]}
                for g in goals
            ],
            "obligations": [{"type": o} for o in owed for o in o],
            "errors": [
                dict(zip(("kind", "limit"), k.split(":"), strict=False)) for k in kinds
            ],
            "notes": notes,
            "steps": {"elaboration": steps, "kernel": 10},
        }
        for name, (status, goals, kinds, notes, steps, *owed) in declarations.items()
    ]
    report = json.dumps({"verdict": verdict, "declarations": rows})
    return read(exit, report.encode(), err)


def called(arguments):
    """main() on these arguments: (exit status, the last line of what it printed)."""
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        try:
            status = main(arguments)
        except SystemExit as e:
            status = e.code
    return status, printed.getvalue().rstrip("\n").split("\n")[-1]


def cases():
    wrong = []

    def expect(what, ok):
        if not ok:
            wrong.append(what)

    holes = dict(holes_of(CASE))
    expect(
        "a clause is found under its signature: in the file, in a where block and in a mutual block; "
        "not in a comment, a data type or a record, not where a hole stands already, and not without a signature",
        list(holes) == [10, 11, 16, 19, 22, 32, 34],
    )
    expect(
        "one clause alone is made a hole",
        all(t.count("= ?\n") + t.count("=\n  ?\n") == 2 for t in holes.values()),
    )
    expect(
        "a right-hand side of several lines goes as a whole",
        "add (suc m) n =\n  ?\n\npub abbrev" in holes[11],
    )
    expect(
        "a where block stays under the hole",
        "g n = ?\n  where\n    h : ℕ → ℕ\n    h k = elim" in holes[19],
    )
    expect("an elim's cases are no clauses", "    h k = ?\n\nopen-one" in holes[22])
    expect(
        "brackets that do not pair up: the text is not read",
        holes_of("f : A\nf = (a\n") is None,
    )
    expect(
        "a text that imports only Prim stands alone",
        imports_nothing("use Prim.{rw as r}\nf : A\n-- use lib.B\n")
        and not imports_nothing("pub use lib.B\n")
        and not imports_nothing("mod B\n"),
    )
    expect(
        "so does one that says so by a from line, or has a mod _ block or a name from",
        imports_nothing("from Prim use\n    rw as r\nmod _ (x : A) where\n  from : A\n")
        and not imports_nothing("unfoldable pub from lib.B t\n    use c\n")
        and not imports_nothing("mod _ (x : A) where\n  from lib.B x use c\n")
        and not imports_nothing("mod B {ℓ} where\n"),
    )
    expect(
        "a clause is found in a block, however the block is spelled",
        [
            list(dict(holes_of(word + " _ (x : A) where\n  f : A\n  f = x\n")))
            for word in ("module", "mod")
        ]
        == [[3], [3]],
    )
    expect(
        "a fixture is named below the accept folder, another text below the tree",
        short(FIXTURES + "/hits/A.antt") == "hits/A"
        and short("lib/src/B.antt") == "lib/src/B",
    )

    plain = ("has-holes", ["T"], [], [], 5000)
    same = fake(f=plain)
    expect(
        "two runs that show the same are alike",
        judge(same, fake(f=plain), True) == ([], []),
    )
    expect(
        "another verdict and exit",
        judge(same, fake("step-limit", 3, f=plain), False)
        == ([ENDS], ["exit 0>3", "verdict accepted:with-holes>step-limit"]),
    )
    expect(
        "another status, another error kind",
        judge(same, fake(f=("rejected", ["T"], ["Mismatch"], [], 5000)), False)
        == ([ENDS], ["f: status has-holes>rejected", "f: errors none>Mismatch"]),
    )
    expect(
        "another number of goals",
        judge(same, fake(f=("has-holes", ["T", "U"], [], [], 5000)), False)
        == ([GOALS], ["f: goals 1>2"]),
    )
    other_words = fake(f=("has-holes", ["U"], [], [], 5000))
    expect(
        "a goal's words count only with --words",
        judge(same, other_words, False) == ([], [])
        and judge(same, other_words, True)
        == ([GOALS], ["f: a goal's or an obligation's words"]),
    )
    owes = fake(f=("has-holes", ["T"], [], [], 5000, ["U", "V", "W"]))
    expect(
        "another number of obligations, among the declaration's own or under a goal's 'decides'",
        judge(same, owes, False) == ([GOALS], ["f: obligations 0>3"])
        and judge(same, fake(f=("has-holes", [("T", [{}])], [], [], 5000)), False)
        == ([GOALS], ["f: obligations 0>1"]),
    )
    expect(
        "an obligation's words count only with --words",
        judge(owes, fake(f=("has-holes", ["T"], [], [], 5000, ["U", "V", "X"])), False)
        == ([], [])
        and judge(
            owes, fake(f=("has-holes", ["T"], [], [], 5000, ["U", "V", "X"])), True
        )
        == ([GOALS], ["f: a goal's or an obligation's words"]),
    )
    expect(
        "another list of declarations", judge(same, fake(g=plain), False)[0] == [ENDS]
    )
    noted = fake(
        f=(
            "has-holes",
            ["T"],
            [],
            [{"kind": "internal", "message": "internal: x"}],
            5000,
        )
    )
    expect(
        "an internal note on the head alone, and on both",
        judge(same, noted, False) == ([INTERNAL], ["head: internal-note"])
        and judge(noted, noted, False)
        == ([BOTH_INTERNAL], ["on both: base internal-note, head internal-note"]),
    )
    expect(
        "two panics without a report, though they end alike, are not alike",
        judge(
            read(101, b"", b"thread 'main' panicked at a.rs:1"),
            read(101, b"", b"thread 'main' panicked at other.rs:9"),
            False,
        )
        == ([BOTH_INTERNAL], ["on both: base panic+no-report, head panic+no-report"])
        and judge(read(-11, b"", b""), read(-11, b"", b""), False)[0]
        == [BOTH_INTERNAL],
    )
    expect(
        "a panic, a signal, the verdict elaborator-bug and a run without a report are internal",
        fake(err=b"thread 'main' panicked at x", f=plain).internal == ["panic"]
        and fake(exit=-6, f=plain).internal == ["signal-6"]
        and fake("rejected:elaborator-bug", 3, f=plain).internal == ["elaborator-bug"]
        and read(1, b"not a report", b"").internal == [NO_REPORT],
    )
    expect(
        "an error that is no record, or has no kind, makes the report one that cannot be read",
        all(
            read(
                1,
                json.dumps(
                    {
                        "verdict": "rejected:user",
                        "declarations": [
                            {
                                "name": "f",
                                "status": "rejected",
                                "goals": [],
                                "obligations": [],
                                "errors": [error],
                                "notes": [],
                                "steps": {"elaboration": 1, "kernel": 1},
                            }
                        ],
                    }
                ).encode(),
                b"",
            ).internal
            == [NO_REPORT]
            for error in ({}, {"limit": "memory"}, "Mismatch", None)
        ),
    )
    late = read(TIMEOUT, b"", b"")
    expect(
        "out of time on both sides is a class of its own; on one side the exits differ",
        judge(late, late, False) == ([BOTH_TIMED_OUT], [])
        and judge(same, late, False)[0] == [ENDS]
        and late.internal == [],
    )

    stopped = ("rejected", ["T"], ["ResourceLimit:memory"], [], 5000)
    counted = ("rejected", ["T"], ["ResourceLimit:steps"], [], 5000)
    wrong_too = ("rejected", ["T"], ["Mismatch"], [], 10)
    full = fake("out-of-memory", 3, f=stopped)
    sooner = fake("out-of-memory", 3, f=stopped[:4] + (90,))
    expect(
        "out of memory or stack on both sides is a class of its own; on one side the verdicts and the errors differ",
        judge(full, sooner, False)
        == ([BOTH_RAN_OUT], ["on both: out of memory or stack"])
        and judge(
            full,
            fake(
                "out-of-stack", 3, f=stopped[:2] + (["ResourceLimit:stack"], [], 5000)
            ),
            False,
        )[0]
        == [ENDS, BOTH_RAN_OUT]
        and judge(fake("step-limit", 3, f=counted), full, False)
        == (
            [ENDS],
            [
                "verdict step-limit>out-of-memory",
                "f: errors ResourceLimit:steps>ResourceLimit:memory",
            ],
        ),
    )
    expect(
        "it is known by the verdict where no error names its limit",
        all(
            fake(verdict, 3, f=stopped[:2] + (["ResourceLimit"], [], 5000)).ran_out
            == ran_out
            for verdict, ran_out in (
                ("out-of-memory", True),
                ("out-of-stack", True),
                ("step-limit", False),
            )
        ),
    )
    expect(
        "it is known by the declaration's error where a mistake elsewhere in the text gives the verdict",
        all(
            fake(
                "rejected:user",
                1,
                f=stopped[:2] + (["ResourceLimit:" + limit], [], 5000),
                g=wrong_too,
            ).ran_out
            == ran_out
            for limit, ran_out in (
                ("memory", True),
                ("term-arena", True),
                ("stack", True),
                ("steps", False),
                ("memory-limit", False),
            )
        )
        and judge(
            fake("rejected:user", 1, f=stopped, g=wrong_too),
            fake("rejected:user", 1, f=stopped[:4] + (90,), g=wrong_too),
            False,
        )[0]
        == [BOTH_RAN_OUT]
        and judge(
            fake("rejected:user", 1, f=counted, g=wrong_too),
            fake("rejected:user", 1, f=stopped, g=wrong_too),
            False,
        )
        == ([ENDS], ["f: errors ResourceLimit:steps>ResourceLimit:memory"]),
    )

    score = Score()
    for name, steps in (
        ("a:1", 5000),
        ("a:2", 5600),
        ("a:3", 5400),
        ("a:4", 50),
        ("a:5", 90000),
    ):
        score.add(name, same, fake(f=("has-holes", ["T"], [], [], steps)), [])
    score.add(
        "a:6",
        fake(f=("has-holes", ["T"], [], [], 20)),
        fake(f=("has-holes", ["T"], [], [], 900)),
        [],
    )
    score.add(
        "a:7",
        same,
        fake("step-limit", 3, f=("has-holes", ["T"], [], [], 10**9)),
        [ENDS],
    )
    expect(
        "steps: a tenth more and 1,000 more is dearer; a sketch whose verdict moved is left out of the sums",
        [d[1:] for d in score.dearer] == [("a:5", 5010, 90010)]
        and score.cheaper == 1
        and score.compared == 6
        and score.base_steps == 5 * 5010 + 30
        and score.alike == 5,
    )
    expect(
        "the line",
        score.line()
        == "SKETCH-SWEEP DIFFERS: texts 0 of 0; not read 0 (none); sketches 7; the base shows a goal in 7; alike 5; "
        "verdict or status differs 1 (a:7); goals or obligations differ 0 (none); "
        "internal errors or panics on the head alone 0 (none); internal errors or panics on both 0 (none); timed out on both 0 (none); "
        "out of memory or stack on both 0 (none); "
        "steps, on the 6 sketches with one verdict on both builds and neither out of memory or stack: "
        "base 25080, head 107010 (x4.267); "
        "up by x1.1 or more 1, the worst x17.97 (a:5); down by as much 1",
    )

    def with_steps(total):
        # fake() adds ten kernel steps.
        return fake(f=("has-holes", ["T"], [], [], total - 10))

    for low, high, word, cheaper in (
        (11000, 12099, "SAME", 0),
        (11000, 12100, "DIFFERS", 1),
        (11000, 12101, "DIFFERS", 1),
        (9000, 9999, "SAME", 0),
        (9000, 10000, "DIFFERS", 1),
    ):
        up, down = Score(), Score()
        up.add("up", with_steps(low), with_steps(high), [])
        down.add("down", with_steps(high), with_steps(low), [])
        expect(
            f"steps from {low} to {high} and back: both thresholds are inclusive",
            up.word()[0] == word
            and down.cheaper == cheaper
            and [d[1:] for d in up.dearer] == [("up", low, high)] * cheaper,
        )

    many = Score()
    many.by[ENDS] = ["a:%d" % n for n in range(NAMED + 3)]
    expect(
        "a long list is cut, and says by how many", "a:11 and 3 more)" in many.line()
    )
    dear, faulty, failed = Score(), Score(), Score()
    dear.add("a:1", same, fake(f=("has-holes", ["T"], [], [], 90000)), [])
    faulty.add("a:1", noted, noted, [BOTH_INTERNAL])
    faulty.add("a:2", late, late, [BOTH_TIMED_OUT])
    faulty.add("a:3", sooner, full, [BOTH_RAN_OUT])
    failed.why = "WHY"
    expect(
        "the three words",
        Score().word() == ("SAME", 0)
        and score.word() == ("DIFFERS", 1)
        and many.word() == ("DIFFERS", 1)
        and failed.word() == ("COULD NOT RUN", 3),
    )
    expect("a sketch that only costs more: DIFFERS", dear.word() == ("DIFFERS", 1))
    expect(
        "a fault on both sides, no time on both, or no memory on both, moves no word, but is named and is not alike",
        faulty.word() == ("SAME", 0)
        and faulty.alike == 0
        and "on both 1 (a:1); timed out on both 1 (a:2); out of memory or stack on both 1 (a:3);"
        in faulty.line(),
    )
    cut = Score()
    cut.add("a:1", sooner, full, [BOTH_RAN_OUT])
    cut.add(
        "a:2",
        fake("rejected:user", 1, f=counted[:4] + (90,), g=wrong_too),
        fake("rejected:user", 1, f=stopped, g=wrong_too),
        [ENDS],
    )
    cut.add(
        "a:3",
        fake("rejected:user", 1, f=stopped[:4] + (90,), g=wrong_too),
        fake("rejected:user", 1, f=counted, g=wrong_too),
        [ENDS],
    )
    expect(
        "the steps of a sketch in which memory stopped a declaration, on either side, are neither summed nor compared",
        (cut.compared, cut.base_steps, cut.head_steps, cut.dearer) == (0, 0, 0, []),
    )
    expect(
        "after COULD NOT RUN the reason comes first",
        failed.line().startswith("SKETCH-SWEEP COULD NOT RUN: WHY; texts 0 of 0;"),
    )

    with tempfile.TemporaryDirectory() as top:
        tree, work = os.path.join(top, "tree"), os.path.join(top, "work")
        os.makedirs(os.path.join(tree, FIXTURES, "area"))
        os.makedirs(os.path.join(tree, "p", "src"))
        open(
            os.path.join(tree, FIXTURES, "area", "T.antt"), "w", encoding="utf-8"
        ).write(CASE)
        open(os.path.join(tree, FIXTURES, "area", "U.antt"), "w").write(
            "f : A\nf = (a\n"
        )
        open(os.path.join(tree, FIXTURES, "area", "V.antt"), "w").write(
            "data A : Type\n"
        )
        open(os.path.join(tree, "p", "antt-project.json"), "w").write('{"name": "p"}')
        open(os.path.join(tree, "p", "src", "Lib.antt"), "w").write("mod B\n")
        open(os.path.join(tree, "p", "src", "B.antt"), "w").write(
            "use p.C\nf : A\nf = a\n"
        )
        for name in (
            "antt",
            "antt-flip-10-dear-12-panic-16-owes-19",
            "antt-silent-10-silent-12-silent-16",
            "antt-panic-16",
            "antt-short-10",
            "antt-short-10-dear-10",
            "antt-blind-all",
        ):
            open(os.path.join(top, name), "w").write(STAND_IN)
            os.chmod(os.path.join(top, name), 0o755)
        base, head = (
            os.path.join(top, "antt"),
            os.path.join(top, "antt-flip-10-dear-12-panic-16-owes-19"),
        )
        usual = [
            "--tree",
            tree,
            "--work",
            work,
            "--jobs",
            "2",
            "--only",
            "*",
            "--text",
            "p/src/B.antt",
        ]
        status, line = called(["--base", base, "--head", base] + usual)
        expect(
            "a program against itself: SAME",
            status == 0
            and line.startswith(
                "SKETCH-SWEEP SAME: texts 2 of 4; not read 1 (area/U); sketches 8; the base shows a goal in 8; alike 8;"
            ),
        )
        expect(
            "and nothing is kept",
            os.listdir(os.path.join(work, "out", "differs")) == []
            and os.listdir(os.path.join(work, "sketches")) == [],
        )
        status, line = called(["--base", base, "--head", head] + usual)
        expect(
            "a head that differs: DIFFERS, with the names",
            status == 1
            and "alike 4; verdict or status differs 1 (area/T:10); goals or obligations differ 1 (area/T:19); "
            "internal errors or panics on the head alone 1 (area/T:16); internal errors or panics on both 0 (none);"
            in line
            and "up by x1.1 or more 1, the worst x9.78 (area/T:11)" in line,
        )
        kept = os.path.join(work, "out", "differs")
        expect(
            "each sketch that differs is kept as a project, with both reports",
            sorted(os.listdir(kept))
            == ["area__T:10", "area__T:11", "area__T:16", "area__T:19"]
            and sorted(os.listdir(os.path.join(kept, "area__T:10")))
            == [
                "Lib.antt",
                "antt-project.json",
                "base.json",
                "base.stderr",
                "head.json",
                "head.stderr",
            ]
            and "add zero n = ?\n"
            in open(
                os.path.join(kept, "area__T:10", "Lib.antt"), encoding="utf-8"
            ).read(),
        )
        rows = (
            open(os.path.join(work, "out", "rows.tsv"), encoding="utf-8")
            .read()
            .split("\n")
        )
        expect(
            "a row for each sketch, and the line in a file",
            len(rows) == 1 + 8 + 1
            and rows[1].startswith(
                "area/T:10\t" + FIXTURES + "/area/T.antt\tverdict-or-status\t0\t3\t"
            )
            and open(os.path.join(work, "out", "line.txt"), encoding="utf-8").read()
            == line + "\n",
        )
        expect(
            "the tree's own text is as it was, though the sketch's copy shared it",
            open(os.path.join(tree, "p", "src", "B.antt")).read()
            == "use p.C\nf : A\nf = a\n",
        )
        status, line = called(
            [
                "--base",
                base,
                "--head",
                head,
                "--tree",
                tree,
                "--work",
                work,
                "--only",
                "*T.antt",
                "--every",
                "3",
            ]
        )
        expect(
            "--only and --every",
            status == 1
            and "texts 1 of 1; not read 0 (none); sketches 3; the base shows a goal in 3; alike 1;"
            in line,
        )
        status, line = called(
            ["--base", base, "--head", base, "--tree", tree, "--work", work]
        )
        expect(
            "a whole sweep below the floor",
            status == 3
            and line.startswith(
                "SKETCH-SWEEP COULD NOT RUN: only 7 sketches were made; a whole sweep needs %d (README, The controls); texts 1 of 3;"
                % FLOOR
            ),
        )
        status, line = called(
            ["--base", base, "--head", base, "--tree", tree, "--work", work]
            + ["--only", "*V.antt"]
        )
        expect(
            "texts without a clause",
            status == 3 and "COULD NOT RUN: no sketch was made" in line,
        )
        status, line = called(
            ["--base", base, "--head", os.path.join(top, "none")] + usual
        )
        expect(
            "a program that does not exist",
            status == 3 and "is no program that can be run" in line,
        )
        expect(
            "a run that cannot begin leaves the last run's rows and folders",
            open(os.path.join(work, "out", "rows.tsv"), encoding="utf-8")
            .read()
            .count("\n")
            == 1 + 3
            and os.listdir(os.path.join(work, "out", "differs")) != [],
        )
        faulty = os.path.join(top, "antt-panic-16")
        status, line = called(["--base", faulty, "--head", faulty] + usual)
        expect(
            "a panic on both sides: SAME, but named, not alike, and kept",
            status == 0
            and "alike 7;" in line
            and "internal errors or panics on both 1 (area/T:16);" in line
            and os.listdir(os.path.join(work, "out", "differs")) == ["area__T:16"],
        )
        status, line = called(
            ["--base", os.path.join(top, "antt-short-10")]
            + ["--head", os.path.join(top, "antt-short-10-dear-10")]
            + usual
        )
        expect(
            "out of memory on both sides, after ten times the steps on the head: SAME, but named, not alike, and kept",
            status == 0
            and "alike 7;" in line
            and "out of memory or stack on both 1 (area/T:10);" in line
            and "steps, on the 7 sketches" in line
            and "up by x1.1 or more 0," in line
            and os.listdir(os.path.join(work, "out", "differs")) == ["area__T:10"],
        )
        blind = os.path.join(top, "antt-blind-all")
        status, line = called(["--base", blind, "--head", blind] + usual)
        expect(
            "two programs that report alike, but show no goal",
            status == 3
            and line.startswith(
                "SKETCH-SWEEP COULD NOT RUN: the base showed a goal in only 0 of 8 sketches: is it antt?;"
            ),
        )
        silent = os.path.join(top, "antt-silent-10-silent-12-silent-16")
        status, line = called(["--base", silent, "--head", silent] + usual)
        expect(
            "a base that gives too few reports",
            status == 3
            and "COULD NOT RUN: the base showed a goal in only 5 of 8 sketches: is it antt?;"
            in line,
        )
        open(os.path.join(tree, "p", "antt-project.json"), "w").write("not JSON")
        status, line = called(["--base", base, "--head", base] + usual)
        expect(
            "a failure of this script's own is never SAME",
            status == 3 and "COULD NOT RUN: this script failed" in line,
        )
        open(os.path.join(tree, "p", "antt-project.json"), "w").write('{"name": "p"}')
        os.makedirs(os.path.join(tree, "q", "src"))
        open(os.path.join(tree, "q", "antt-project.json"), "w").write(
            json.dumps({"name": "q", "src": os.path.join(tree, "p")})
        )
        open(os.path.join(tree, "q", "src", "D.antt"), "w").write(
            "use p.B\nf : A\nf = a\n"
        )
        for text, why in (
            (os.path.join(tree, "p", "src", "B.antt"), "give its path below TREE"),
            (os.path.join("..", "tree", "p", "src", "B.antt"), "below TREE"),
            (os.path.join("q", "src", "D.antt"), "project lies outside TREE"),
        ):
            status, line = called(
                ["--base", base, "--head", base] + usual + ["--text", text]
            )
            expect(
                "a text, or a project's library, that is not given by a path below TREE: "
                + text,
                status == 3
                and why in line
                and open(os.path.join(tree, "p", "src", "B.antt")).read()
                == "use p.C\nf : A\nf = a\n"
                and os.path.isfile(os.path.join(tree, "p", "antt-project.json")),
            )
        shutil.rmtree(os.path.join(tree, "q"))
        os.makedirs(os.path.join(tree, "r"))
        open(os.path.join(tree, "r", "E.antt"), "w").write("use p.B\nf : A\nf = a\n")
        os.symlink(os.path.join(tree, "r"), os.path.join(tree, "p", "src", "s"))
        status, line = called(
            ["--base", base, "--head", base]
            + usual
            + ["--text", os.path.join("p", "src", "s", "E.antt")]
        )
        expect(
            "a text behind a symbolic link to a folder is refused, and is not replaced",
            status == 3
            and "lies behind a symbolic link" in line
            and open(os.path.join(tree, "r", "E.antt")).read()
            == "use p.B\nf : A\nf = a\n",
        )
        os.remove(os.path.join(tree, "p", "src", "s"))
        open(os.path.join(tree, "antt-project.json"), "w").write(
            '{"name": "t", "src": "r"}'
        )
        open(os.path.join(tree, "base.json"), "w").write("kept")
        status, line = called(
            ["--base", base, "--head", base]
            + usual
            + ["--text", os.path.join("r", "E.antt")]
        )
        expect(
            "a project that is TREE itself is refused: the reports would be written through its hard links",
            status == 3
            and "or is TREE itself" in line
            and open(os.path.join(tree, "base.json")).read() == "kept",
        )
        shutil.rmtree(os.path.join(tree, "r"))
        os.remove(os.path.join(tree, "antt-project.json"))
        os.remove(os.path.join(tree, "base.json"))
        shutil.rmtree(os.path.join(work, "out"))
        os.symlink(os.path.join(tree, "p"), os.path.join(work, "out"))
        status, line = called(["--base", base, "--head", base] + usual)
        expect(
            "DIR/out a symbolic link: refused, and nothing is written where it leads",
            status == 3
            and "DIR/out is a symbolic link" in line
            and sorted(os.listdir(os.path.join(tree, "p")))
            == ["antt-project.json", "src"],
        )
        os.remove(os.path.join(work, "out"))
        for inside in (tree, os.path.join(tree, "w"), top, os.sep):
            status, line = called(
                ["--base", base, "--head", base, "--tree", tree, "--work", inside]
            )
            expect(
                "DIR in TREE, or TREE in DIR: " + inside,
                status == 3
                and line.startswith(
                    "SKETCH-SWEEP COULD NOT RUN: DIR must lie outside TREE"
                ),
            )
        expect(
            "and nothing was written into the tree",
            sorted(os.listdir(tree)) == ["fixtures", "p"],
        )
    for w in wrong:
        print("sweep.py --cases: WRONG: " + w)
    print(
        "   sweep.py: %s"
        % ("%d case(s) wrong" % len(wrong) if wrong else "its own cases pass")
    )
    return 1 if wrong else 0


# ---------------------------------------------------------------- the command


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        """argparse would exit with 2, which is no status of this tool's."""
        self.print_usage()
        print("SKETCH-SWEEP COULD NOT RUN: " + message)
        sys.exit(3)


def main(argv):
    p = Arguments(
        description="Compares two builds of antt on sketches made from the accept fixtures (README.md)."
    )
    p.add_argument("--base", help="the antt before the change")
    p.add_argument("--head", help="the antt with the change")
    p.add_argument(
        "--tree",
        default=os.path.dirname(os.path.dirname(HERE)),
        help="the antt tree whose texts are swept; default: the one that holds this tool",
    )
    p.add_argument(
        "--work",
        help="the folder that everything is written under, outside TREE; a run first empties DIR/sketches and DIR/out",
    )
    p.add_argument(
        "--jobs",
        type=int,
        default=4,
        help="how many sketches are worked on at a time; one program runs for each (default 4)",
    )
    p.add_argument(
        "--only",
        help="only the texts whose path below TREE fits this pattern, as in '*/hits/*'",
    )
    p.add_argument("--every", type=int, default=1, help="only every K-th sketch")
    p.add_argument(
        "--text",
        action="append",
        default=[],
        help="one more text, by its path below TREE, as in lib/src/Nat.antt; once for each; --only applies to it too",
    )
    p.add_argument(
        "--timeout",
        type=int,
        default=600,
        help="how many seconds one run of a program may take (default 600)",
    )
    p.add_argument(
        "--memory",
        type=int,
        default=8,
        help="how many GB of address space one run of a program may take (default 8)",
    )
    p.add_argument(
        "--words",
        action="store_true",
        help="compare the goals' and obligations' whole records too, not only how many there are",
    )
    p.add_argument(
        "--cases",
        action="store_true",
        help="run this tool's own cases, which need no antt",
    )
    a = p.parse_args(argv)
    if a.cases:
        return cases()
    for flag in ("base", "head", "work"):
        if not getattr(a, flag):
            p.error("--%s is needed" % flag)
    if min(a.every, a.jobs, a.timeout, a.memory) < 1:
        p.error("--every, --jobs, --timeout and --memory take a number from 1 up")
    real = os.path.realpath(a.work)
    for kept in (os.path.realpath(a.tree), os.path.realpath(HERE)):
        if (
            real == os.sep
            or real == kept
            or kept.startswith(real + os.sep)
            or real.startswith(kept + os.sep)
        ):
            p.error(
                "DIR must lie outside TREE and this tool: a run empties DIR/sketches and DIR/out"
            )
    for made in ("sketches", "out"):
        if os.path.islink(os.path.join(real, made)):
            p.error(
                "DIR/%s is a symbolic link: a run empties it and writes there, so it must be a folder"
                % made
            )
    a.tree, a.work, a.base, a.head = (
        os.path.abspath(x) for x in (a.tree, a.work, a.base, a.head)
    )
    score = Score()
    try:
        sweep(a, score)
    except CouldNotRun as e:
        score.why = str(e)
    except (
        Exception
    ):  # never a status of 0, and always the line, after a failure of this script's own
        traceback.print_exc(file=sys.stdout)
        score.why = "this script failed (the traceback above)"
    for ratio, name, b, h in sorted(score.dearer, reverse=True)[:NAMED]:
        print(
            "DEARER: x%.2f %s: %d steps on the base, %d on the head"
            % (ratio, name, b, h)
        )
    line = score.line()
    try:  # written last and whole: whoever reads the file never sees half a line
        out = os.path.join(a.work, "out")
        os.makedirs(out, exist_ok=True)
        open(os.path.join(out, "line.txt.part"), "w", encoding="utf-8").write(
            line + "\n"
        )
        os.replace(os.path.join(out, "line.txt.part"), os.path.join(out, "line.txt"))
    except OSError:
        traceback.print_exc(file=sys.stdout)
        score.why = (
            score.why or "DIR/out/line.txt could not be written (the traceback above)"
        )
        line = score.line()
    print(line, flush=True)
    return score.word()[1]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
