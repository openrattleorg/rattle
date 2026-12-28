#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Say which merge tier of #2118 a pull request would get, and whether it would have merged without a person.

    python3 -B tools/maintainer/merge_tier.py 2116 2114            # as they are now
    python3 -B tools/maintainer/merge_tier.py 1974 --head SHA --at 2026-12-26T21:10:00Z   # as it was then
    (--json for one JSON object on each line)

It is a dry run. It reads, with `gh` and `git fetch`, and prints. It merges nothing, marks nothing, and runs no file of
a pull request. The fetch brings this clone's `origin/main` up to date and stores the commits that it judges. The rules
on owners, files, checks and holds are automerge_gate.py's own functions.

    0  no path has an owner: the merge bot decides, as today
    1  the only path with an owner is stack/controls.py, and planted bugs are only added to it
    2  another path has an owner: a core maintainer decides, as today
    3  the proof tool, axioms, what only the owner may change, licences and releases: people only

What can't be told gets the higher tier. Tier 1 needs three things more than tier 0:
- controls.py is compared as data. Every row on main is still there, in its order and unchanged, all outside the list is
  the same, and a new row is five plain texts of the usual shape (the fifth may be several) with a bug of its own,
  planted in code: no module on the way to it is only there for tests, and nothing above it in its file is.
- The controls ran at this very commit: each part of the job, and in it the step that plants the bugs.
- That step's log names each new row as caught. A row whose test waits for Rattle isn't named, so it doesn't count.

The answer is yes, no or unknown, and unknown is no yes. It leaves out what passes by itself: whether main is green, the
daily limits and the waiting time. Tiers 2 and 3 are always "no", since a person decides. With --at, the pull request is
judged by what GitHub still tells about that moment. Two things it doesn't tell, and each makes the answer unknown: when
a conversation that is resolved today was resolved, and why a trusted-base that was running then failed. The rules and
the list of owners are always today's.

A limit of this and of every check in CI: the tests of a pull request run on the machine that reports about them.
"""
import argparse
import ast
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / ".github/scripts"))
import automerge_gate as gate  # noqa: E402
import review_hold  # noqa: E402
import stack_scope  # noqa: E402

REPO = "openrattleorg/rattle"
CONTROLS = "stack/controls.py"
PEOPLE = ("antt/", "rattle/logic/", "RELEASE_NOTES.yaml")  # with an owner: the proof tool, its axioms, a release
LICENCE = re.compile(r"(^|/)(LICEN[CS]E|NOTICE|COPYING)(?![^/]*\.(antt|lean|rs|rt)$)", re.I)  # with an owner or without
TEST = re.compile(r"[a-z_][a-z0-9_]*(::[a-z_][a-z0-9_]*)*")
MOD = r"(?:pub(?:\([^)]*\))?\s+)?mod\s+"
# A test, or something that is only there for tests, but for a module in a file of its own.
FOR_TESTS = re.compile(r"#\[(?:\w+::)*test\b|#!?\[\s*cfg(?:_attr)?\s*\([^\]]*\btest\b[^\]]*\]"
                       r"(?!(?:\s|//[^\n]*|#\[[^\]]*\])*" + MOD + r"\w+\s*;)")
NO_CODE = re.compile(r"""//[^\n]*|/\*.*?\*/|\br(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'""", re.S)
PART = re.compile(r"stack library tests \(part (\d+)\)")
STEP = "Negative controls (each planted bug must be caught)"
STAMP = re.compile(r"^\S+Z ", re.M)


class Unknown(Exception):
    """GitHub or git didn't say."""


# ---------- controls.py, before and after ----------

def the_list(text):
    """(the lines before the rows, those of the rows, those after, the rows) of a text of controls.py."""
    if "\r" in text:
        raise ValueError("unusual line ends")
    lists = [n for n in ast.parse(text).body if isinstance(n, ast.Assign)
             and [getattr(t, "id", None) for t in n.targets] == ["CONTROLS"]]
    if len(lists) != 1 or not isinstance(lists[0].value, ast.List):
        raise ValueError("CONTROLS is not one list")
    lines, first, last = text.split("\n"), lists[0].lineno, lists[0].end_lineno
    return lines[:first], lines[first:last - 1], lines[last - 1:], lists[0].value.elts


def added(old, new):
    """What `new` has besides `old`, or None when an item of `old` is gone, changed or in another place."""
    more, left = [], iter(old)
    wanted = next(left, None)
    for item in new:
        if wanted is not None and item == wanted:
            wanted = next(left, None)
        else:
            more.append(item)
    return None if wanted is not None else more


def is_code(path, source):
    """Whether each module on the way to this file of stack/ is declared, and never only for tests."""
    crate, _, rest = path.partition("/src/")
    name = re.fullmatch(r"(.+)\.r[st]", rest)
    parts = name[1].removesuffix("/mod").split("/") if name else []
    if parts in (["lib"], ["main"]):
        return True
    for depth, part in enumerate(parts):
        up = "/".join([crate, "src", *parts[:depth]])
        ends = ("", "/mod") if depth else ("/lib", "/main")
        parents = [source(up + end + kind) for end in ends for kind in (".rs", ".rt")]
        above = []  # of each `mod part;`, all that stands before it
        for text in filter(None, parents):
            text = NO_CODE.sub(" ", text)
            above += [text[:m.start()] for m in re.finditer(r"\b" + MOD + re.escape(part) + r"\s*;", text)]
        # Its marks begin after the last `;` or `}`. In braces, a macro may say when it is there.
        if not above or any(re.search(r"\btest\b", re.split("[;}]", text)[-1]) or text.count("{") != text.count("}")
                            or re.search(r"#!\[\s*cfg\s*\([^\]]*\btest\b", text) for text in above):
            return False
    return bool(parts)


def plain_row(row, crates, source):
    """A new row as (crate, path, old, new, tests); ValueError when it isn't one of the usual shape.

    source(path): the text of a file of stack/ with the change, or None."""
    texts = [e.value if isinstance(e, ast.Constant) and isinstance(e.value, str) else None
             for e in (row.elts if isinstance(row, ast.Tuple) else [])]
    if len(texts) == 5 and texts[4] is None and isinstance(row.elts[4], ast.Tuple) and row.elts[4].elts:
        texts[4] = tuple(e.value if isinstance(e, ast.Constant) else None for e in row.elts[4].elts)
    elif len(texts) == 5:
        texts[4] = (texts[4],)
    if len(texts) != 5 or None in texts:
        raise ValueError("a new row is not made of plain texts")
    crate, path, old, new, tests = texts
    parts = path.split("/")
    if not {crate, parts[0]} <= set(crates) or len(parts) < 3 or not gate.PLAIN_PATH.match(path) \
            or {"", ".", ".."} & set(parts):
        raise ValueError("a new row names no file of a crate in stack/")
    if not old or old == new:
        raise ValueError("a new row plants no bug")
    if any(ord(c) < 32 and c not in "\n\t" or c in "\x7f\x85\u2028\u2029" for text in (old, new) for c in text):
        raise ValueError("a new row holds a control character")
    text = source(path)
    if text is None or text.count(old) != 1:
        raise ValueError("a new row's old text isn't in its file exactly once")
    if not is_code(path, source) or FOR_TESTS.search(text[:text.index(old) + len(old)]):
        raise ValueError("a new row may plant its bug in a test")
    if gate.UNSAFE.search(new):
        raise ValueError("a new row plants unsafe code")
    if not all(isinstance(t, str) and TEST.fullmatch(t) for t in tests):
        raise ValueError("a new row names a test that need not fail, or none")
    return crate, path, old, new, tests


def new_rows(before, after, crates, source):
    """The rows that `after` adds to `before`; ValueError when it changes anything else."""
    try:
        head, lines, tail, rows = the_list(before)
        head2, lines2, tail2, rows2 = the_list(after)
    except (SyntaxError, RecursionError, MemoryError):
        raise ValueError("controls.py can't be read") from None
    if (head, tail) != (head2, tail2):
        raise ValueError("controls.py changes outside its list")
    known = [ast.dump(row) for row in rows]
    more = added(known, [ast.dump(row) for row in rows2])
    if more is None or added(lines, lines2) is None:
        raise ValueError("a row that main has is gone, changed or in another place")
    fresh, left = [], iter(known + [None])
    wanted = next(left)
    for row in rows2:
        if ast.dump(row) == wanted:
            wanted = next(left)
        else:
            fresh.append(plain_row(row, crates, source))
    if not fresh:
        raise ValueError("controls.py changes, but gets no row")
    planted = {tuple(getattr(e, "value", None) for e in row.elts[1:4]) for row in rows
               if isinstance(row, ast.Tuple)}
    for row in fresh:
        if row[1:4] in planted:
            raise ValueError("a new row plants a bug that another row has already")
        planted.add(row[1:4])
    return fresh


# ---------- the tier and the answer ----------

def shown(paths):
    """A few paths; the name of a file is its author's text, so only a plain one is shown."""
    plain = [p for p in paths if gate.PLAIN_PATH.match(p.removeprefix("."))][:3]
    rest = len(paths) - len(plain)
    return ", ".join(plain + ([f"{rest} more"] if rest else []))


def tier(files, ctx, crates, source):
    """(tier, reasons, the new rows of controls.py). source: see plain_row()."""
    owned = [f["path"] for f in files if gate.owned(f["path"], ctx["owners"])]
    people = [p for p in owned if gate.owner_alone(p, ctx["owners"]) or p.startswith(PEOPLE)]
    people += [f["path"] for f in files if LICENCE.search(f["path"]) and f["path"] not in people]
    axioms = [f["path"] for f in files if "axiom" in gate.file_reasons(dict(f), ctx)]
    if people or axioms:
        return 3, [f"{what}: {shown(paths)}" for what, paths in (("people only", people), ("an axiom or `sorry`", axioms))
                   if paths], []
    if not owned:
        return 0, ["no path has an owner"], []
    if owned != [CONTROLS]:
        return 2, [f"with an owner: {shown(owned)}"], []
    file = next(f for f in files if f["path"] == CONTROLS)
    try:
        if file["status"] != "M" or file["data"] is None or file["old"] is None:
            raise ValueError("controls.py is new, gone or no file")
        rows = new_rows(file["old"].decode("utf-8"), file["data"].decode("utf-8"), crates, source)
    except ValueError as why:
        return 2, [f"{CONTROLS}: {'not UTF-8' if isinstance(why, UnicodeDecodeError) else why}"], []
    return 1, [f"{CONTROLS} gets {len(rows)} new row{'s' * (len(rows) != 1)} and no other change"], rows


def answer(level, pr, files, checks, ctx, ran=None, unknown=()):
    """("yes", "no" or "unknown", reasons): would it have merged without a person? Pure.

    ran: what controls_ran() says, for tier 1. unknown: what GitHub didn't tell."""
    if level > 1:
        return "no", ["a person decides"]
    if level == 1:  # for this file alone the owner is set aside; the gate's other rules stay
        ctx = {**ctx, "owners": [*ctx["owners"], ("/" + CONTROLS, ())]}
    holds = gate.judge({**pr, "approved_by_core": None}, files, checks, {**ctx, "switch": "on"})[1]
    if holds:
        return "no", [gate.REASONS.get(code, code) for code in holds]
    if level == 1 and ran[0] == "no":
        return ran
    unknown = [*unknown, *(ran[1] if level == 1 and ran[0] != "yes" else [])]
    return ("unknown", unknown) if unknown else ("yes", [])


# ---------- what GitHub says ----------

def read(path):
    """The pages of a GET."""
    return json.loads(gh("--method", "GET", "--paginate", "--slurp", path))


def gh(*args):
    done = subprocess.run(["gh", "api", *args], capture_output=True, text=True, errors="replace", timeout=300)
    if done.returncode and "--allow-escape-sequences" in done.stderr:  # a newer gh keeps back a log with colors
        return gh("--allow-escape-sequences", *args)
    if done.returncode:
        raise Unknown("GitHub did not answer")
    return done.stdout


def items(pages, key=None):
    return [item for page in pages for item in (page[key] if key else page)]


def by(moment, at):
    """Whether something had happened at `at`. at=None is now, when all that GitHub says has."""
    return at is None or (moment or "") <= at


def checks_at(runs, at):
    """(the checks as the gate wants them, what isn't known). One that ran on at `at` counts with its later result.
    Not trusted-base: it reads the reviews too, so a later red may say only what a person decided then."""
    newest, unknown = {}, []
    for r in sorted((r for r in runs if by(r["started_at"], at)), key=lambda r: r["started_at"] or ""):
        newest[r["name"], (r["app"] or {}).get("slug"), (r.get("check_suite") or {}).get("id")] = r
    out = []
    for (name, app, _), r in newest.items():
        if name == "trusted-base" and r["completed_at"] and not by(r["completed_at"], at) and r["conclusion"] != "success":
            unknown.append("trusted-base had not finished then")
            r = {**r, "conclusion": "success"}
        out.append({"name": name, "app": app, "status": r["status"], "conclusion": r["conclusion"],
                    "started": r["started_at"]})
    return gate.without_replaced(out), unknown


def threads_at(threads, at):
    """(how many conversations were open, what isn't known)."""
    there = [t for t in threads if t["comments"]["nodes"] and by(when_said(t["comments"]["nodes"][0]), at)]
    if any(not t["isResolved"] for t in there):
        return sum(not t["isResolved"] for t in there), []
    return 0, ["whether a conversation was open then"] if there and at else []


def when_said(comment):
    """A comment of a review is seen when the review is sent."""
    return (comment.get("pullRequestReview") or {}).get("submittedAt") or comment["createdAt"]


THREADS = """query($owner: String!, $name: String!, $number: Int!, $endCursor: String) {
  repository(owner: $owner, name: $name) { pullRequest(number: $number) { reviewThreads(first: 100, after: $endCursor) {
    nodes { isResolved comments(first: 1) { nodes { createdAt pullRequestReview { submittedAt } } } }
    pageInfo { hasNextPage endCursor } } } } }"""


def threads_of(repo, number):
    owner, name = repo.split("/")
    pages = json.loads(gh("graphql", "--paginate", "--slurp", "-f", "query=" + THREADS, "-f", "owner=" + owner,
                          "-f", "name=" + name, "-F", f"number={number}"))
    return [t for p in pages for t in p["data"]["repository"]["pullRequest"]["reviewThreads"]["nodes"]]


def was(events, on, off, at, today):
    """Whether something was so at `at`, from the events that switch it on and off."""
    if at is None:
        return today
    turns = [(e["created_at"], e["event"] == on) for e in events if e["event"] in (on, off)]
    before, after = [t for t in turns if t[0] <= at], [t for t in turns if t[0] > at]
    return before[-1][1] if before else not after[0][1] if after else today


def report(path, new, tests):
    """What controls.py prints for a row that is caught."""
    return f"ok   {path}: {new.strip() or '(deleted)'} -> {', '.join(tests)}"


def alike(row, rows):
    """How many of the list's rows may print the report of `row`, or a line of it: controls.py says neither the crate nor
    the old text, leaves out a test that waits, and prints the line breaks of a new text."""
    found, mine = 0, set(report(row[1], row[3], row[4]).split("\n"))
    for other in rows:
        path, _, new, tests = (ast.literal_eval(e) if isinstance(e, (ast.Constant, ast.Tuple)) else None
                               for e in other.elts[1:5])
        names = {tests} if isinstance(tests, str) else set(tests or row[4])
        same = report(path, new, "") == report(row[1], row[3], "") and {n.removeprefix("?") for n in names} >= set(row[4])
        lines = report(path, new, "").split("\n")
        found += same or bool(mine & set(lines[:-1]))
        found += any(line.startswith("ok ") for line in lines[1:])  # it could pass for any row's report
    return found


def caught(log, rows, every):
    """Whether the step that plants the bugs names each new row as caught. log: one of each part. every: the whole list."""
    said = ""
    for text in log:
        text = re.sub(r"\x1b\[[0-9;]*m", "", STAMP.sub("", text.lstrip("\ufeff")))
        steps = [s for s in re.split(r"^##\[group\](?=Run )", text, flags=re.M)
                 if "\npython3 -B stack/controls.py --shard " in s]
        if len(steps) != 1:
            return False
        said += "\n" + steps[0]
    said = said.replace("\n", "\n\n")  # so that each line has both its ends
    lines = ((row, report(row[1], row[3], row[4]).replace("\n", "\n\n")) for row in rows)
    return all(said.count("\n" + line + "\n") >= alike(row, every) for row, line in lines)


def controls_ran(repo, head, rows, every, at=None, get=read, log=gh):
    """("yes", "no" or "unknown", reasons): did CI plant these rows at this commit, and were they caught?"""
    pages = get(f"repos/{repo}/actions/workflows/antt.yml/runs?head_sha={head}&per_page=100")
    runs = [r for r in items(pages, "workflow_runs")
            if r["head_sha"] == head and r["event"] == "pull_request" and by(r["created_at"], at)]
    if not runs:
        return "no", ["the controls did not run at this commit"]
    newest = max(runs, key=lambda r: r["created_at"])
    jobs = items(get(f"repos/{repo}/actions/runs/{newest['id']}/jobs?per_page=100"), "jobs")
    parts = {int(m[1]): j for j in jobs if (m := PART.fullmatch(j["name"]))}
    if not parts or sorted(parts) != list(range(1, len(parts) + 1)):
        return "no", ["the controls did not run at this commit"]
    for job in parts.values():
        steps = [s["conclusion"] for s in job["steps"] if s["name"] == STEP]
        if job["conclusion"] != "success" or steps != ["success"]:
            return "no", ["a part of the controls did not run or did not pass"]
    try:
        logs = [log(f"repos/{repo}/actions/jobs/{job['id']}/logs") for _, job in sorted(parts.items())]
    except Unknown:
        return "unknown", ["the log of the controls is gone"]
    return ("yes", []) if caught(logs, rows, every) else ("unknown", ["the log does not name each new row as caught"])


def facts(repo, number, head, base, at):
    """(the gate's view of the pull request, its checks, what isn't known)."""
    pull = read(f"repos/{repo}/pulls/{number}")[0]
    events = items(read(f"repos/{repo}/issues/{number}/timeline?per_page=100"))
    labels = [x["name"] for x in pull["labels"] if x["name"].lower() != "hold"]
    held = [e for e in events if (e.get("label") or {}).get("name", "").lower() == "hold"]
    if was(held, "labeled", "unlabeled", at, len(labels) != len(pull["labels"])):
        labels.append("hold")
    roles = git("show", "origin/main:MAINTAINERS")
    asked, _ = review_hold.on_pull_request(repo, number, head, roles, lambda path: [
        [i for i in page if by(i.get("submitted_at") or i.get("created_at"), at)] if isinstance(page, list) else page
        for page in review_hold.pages(path)])
    compared = read(f"repos/{repo}/compare/{base}...{head}?per_page=100")
    commits = items(compared, "commits")
    runs = items(read(f"repos/{repo}/commits/{head}/check-runs?filter=all&per_page=100"), "check_runs")
    checks, unknown = checks_at(runs, at)
    opened, more = threads_at(threads_of(repo, number), at)
    if len(commits) != compared[0]["total_commits"]:
        more.append("who wrote each commit")
    return {"state": "open" if at else pull["state"], "base_ref": pull["base"]["ref"], "mergeable": True,
            "draft": was(events, "convert_to_draft", "ready_for_review", at, pull["draft"]), "labels": labels,
            "changes_requested": bool(asked), "open_threads": opened,
            "moved": not at and pull["head"]["sha"] != head, "author_id": pull["user"]["id"],
            "author_login": pull["user"]["login"], "author_type": pull["user"]["type"],
            "commit_author_ids": [(c["author"] or {}).get("id") for c in commits], "commits": len(commits),
            "age_minutes": float("inf")}, checks, unknown + more


def git(*args):
    return gate._git(["-c", "protocol.version=2", *args], text=True).strip()


def stack_file(tree):
    """source() for plain_row(): the files of stack/ in that tree."""
    def source(path):
        try:
            return gate._git(["show", f"{tree}:stack/{path}"]).decode("utf-8")
        except (subprocess.CalledProcessError, UnicodeDecodeError):
            return None
    return source


def main_at(at, head):
    """The newest commit of main at that moment that doesn't hold `head` yet: the clock of a merge is a little early."""
    for commit in git("rev-list", "-50", "--first-parent", *[f"--before={at}"] * bool(at), "origin/main").split():
        if git("merge-base", commit, head) != head:
            return commit
    raise Unknown("main had it long before")


def context():
    """What the gate compares with: today's main, its rules and its owners."""
    names, hosts = gate.tree_context("origin/main")
    return {"policy": gate.load_policy(git("show", "origin/main:.github/automerge.yaml")),
            "owners": gate.owner_rules(git("show", "origin/main:.github/CODEOWNERS")),
            "tree_lower": names, "known_hosts": hosts, "packages": gate.proved_packages("origin/main")}


def look(repo, number, ctx, head=None, at=None):
    """Everything about one pull request, as a dict."""
    head = head or read(f"repos/{repo}/pulls/{number}")[0]["head"]["sha"]
    said = {"pull_request": number, "head": head, "at": at or "now"}
    try:
        git("fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "origin", head)
        base = main_at(at, head)
        if gate.conflicts(base, head):
            return {**said, "tier": 3, "reasons": ["it conflicts with main, so its files are not judged"],
                    "would_merge": "no", "why": ["it conflicts with main"]}
        files = gate.collect(base, head, max_files=ctx["policy"]["max_files"])
        if not files:
            raise Unknown("it changes nothing that main does not have")
        if any("data" not in f for f in files):
            raise Unknown("too many files")
        merged = stack_file(git("merge-tree", "--write-tree", "--no-messages", base, head))
        level, reasons, rows = tier(files, ctx, stack_scope.crates(git("show", f"{base}:stack/test.sh")), merged)
        said |= {"tier": level, "reasons": reasons}
        if level > 1:
            would, why = answer(level, {}, files, [], ctx)
        else:
            pr, checks, unknown = facts(repo, number, head, base, at)
            every = the_list(merged(CONTROLS.removeprefix("stack/")))[3] if rows else []
            ran = controls_ran(repo, head, rows, every, at) if rows else None
            would, why = answer(level, pr, files, checks, ctx, ran, unknown)
    except (Unknown, subprocess.SubprocessError, OSError, ValueError, KeyError, TypeError, IndexError) as error:
        why = str(error) if isinstance(error, Unknown) else f"it could not be read ({type(error).__name__})"
        return {"tier": 3, "reasons": ["not known, so the highest"], **said, "would_merge": "unknown", "why": [why]}
    return {**said, "would_merge": would, "why": why}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("number", type=int, nargs="+")
    parser.add_argument("--repo", default=REPO)
    parser.add_argument("--head", help="judge this commit, with --at")
    parser.add_argument("--at", help="as it was then, such as 2026-12-26T21:10:00Z")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    if bool(args.head) != bool(args.at) or args.head and len(args.number) != 1:
        parser.error("--head and --at go together, for one pull request")
    if args.at and not re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", args.at) \
            or args.head and not re.fullmatch(r"[0-9a-f]{40}", args.head):
        parser.error("--head is a full commit and --at a time in UTC")
    try:
        git("fetch", "--quiet", "--no-tags", "origin", "+refs/heads/main:refs/remotes/origin/main")
        ctx = context()
    except (subprocess.SubprocessError, OSError, ValueError):
        print("merge_tier.py: today's main could not be read", file=sys.stderr)
        return 2
    for number in args.number:
        said = look(args.repo, number, ctx, args.head, args.at)
        if args.json:
            print(json.dumps(said), flush=True)
        else:
            why = f" ({'; '.join(said['why'])})" if said["why"] else ""
            print(f"#{number} at {said['head'][:12]}: tier {said['tier']} ({'; '.join(said['reasons'])}). "
                  f"Would have merged without a person: {said['would_merge']}{why}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
