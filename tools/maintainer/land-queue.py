#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Land every open pull request that is ready, in one pass, and say what each of the others waits for.

    python3 -B tools/maintainer/land-queue.py --clone DIR          # what waits, and for whom
    python3 -B tools/maintainer/land-queue.py --clone DIR --land   # the same, and land what is ready

A landing used to live in the session that started it: one loop waited for one
pull request, and the ready ones behind it waited too (MISTAKES:
landing-lived-in-a-session). A pass waits for nothing. What is not ready is
named with its reason and left for the next pass, and so is a pull request that
lacks a proof: the pass starts the proof run, once for each commit.

Ready means: not a draft and not on hold, no conflict, no standing request for
changes, no open conversation, ci-ok and every check beside it green, and the
owner's account has approved exactly this commit or opened the pull request.
The pass approves nothing itself. land-pr.sh makes every landing, and it asks
all of this once more.

DIR is a clone of its own for landings, never a checkout that somebody works in.
"""
import argparse
import fcntl
import json
import os
import pathlib
import re
import shlex
import signal
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / ".github/scripts"))
import red_runs  # noqa: E402

REPO = "openrattleorg/rattle"
OWNER = "noler-projects"
ACTIONS = 15368  # the GitHub Actions app
APPROVAL = "owner-approved"  # the status by which land-pr.sh records the owner's word on a commit that it pushed
LANDING = 20 * 60  # seconds one landing may take; land-pr.sh itself would wait hours for a check
QUICK = 10 * 60  # seconds any other command may take, so that none of them holds the pass
PARKED = {"hold", "do-not-merge", "blocked"}
QUESTION = """query($owner: String!, $name: String!, $after: String) {
  repository(owner: $owner, name: $name) { pullRequests(states: OPEN, first: 25, after: $after) {
    pageInfo { hasNextPage endCursor }
    nodes { number title isDraft mergeable headRefOid reviewDecision body createdAt
      commits(last: 1) { nodes { commit { oid status { context(name: "owner-approved") { state creator { login } } } } } }
      author { login } labels(first: 20) { nodes { name } }
      reviews(last: 60, states: APPROVED) { nodes { author { login } commit { oid } } }
      reviewThreads(first: 100) { pageInfo { hasNextPage }
        nodes { isResolved comments(first: 1) { nodes { author { login } } } } } } } } }"""
START = re.compile(r"gh workflow run prove-crates\.yml -R " + re.escape(REPO)
                   + r' -f commit=[0-9a-f]{40} -f crates="(?P<crates>[\w/ ,.-]+)"( --ref prove-[0-9a-f]{9})?')
BRANCH = re.compile(r"gh api repos/" + re.escape(REPO)
                    + r"/git/refs -f ref=refs/heads/prove-[0-9a-f]{9} -f sha=[0-9a-f]{40}")


# How a line of landing_proofs.py begins that says how the newest run of some crates stands (STATES there), and what
# the queue says of it. The first that is met is said.
STATES = {"failed: ": "a proof run failed; read it", "going: ": "a proof run is going",
          "passed, and does not count yet: ": "the runs passed and still do not count; read them"}


def gh(*args):
    out = subprocess.run(["gh", *args], capture_output=True, text=True, timeout=120)
    if out.returncode:
        raise OSError(out.stderr.strip())
    return out.stdout


def open_pulls(ask=gh):
    """Every open pull request, each read once, oldest first."""
    found, after = [], None
    owner, name = REPO.split("/")
    while True:
        more = ["-f", f"after={after}"] if after else []
        page = json.loads(ask("api", "graphql", "-f", f"query={QUESTION}", "-f", f"owner={owner}",
                              "-f", f"name={name}", *more))["data"]["repository"]["pullRequests"]
        found += page["nodes"]
        if not page["pageInfo"]["hasNextPage"]:
            return sorted(found, key=lambda pull: pull["number"])
        after = page["pageInfo"]["endCursor"]


def login(node):
    return (node.get("author") or {}).get("login", "ghost")


def approved(pull):
    """Whether the owner's account said yes to exactly this commit: in a review, or in the status that land-pr.sh sets.

    A landing that had to push made a new commit, which no review names.
    """
    head = pull["headRefOid"]
    if any(login(review) == OWNER and (review["commit"] or {}).get("oid") == head for review in pull["reviews"]["nodes"]):
        return True
    for node in pull["commits"]["nodes"]:
        status = (node["commit"]["status"] or {}).get("context") or {}
        if node["commit"]["oid"] == head and status.get("state") == "SUCCESS":
            return (status.get("creator") or {}).get("login") == OWNER
    return False


def waits_for_a_person(pull):
    """What only a person can settle, or None."""
    if pull["isDraft"]:
        return "parked: a draft"
    held = PARKED & {label["name"].lower() for label in pull["labels"]["nodes"]}
    if held:
        return f"parked: labelled {', '.join(sorted(held))}"
    if pull["mergeable"] == "CONFLICTING":
        return "conflict: main has to be merged in"
    if pull["reviewDecision"] == "CHANGES_REQUESTED":
        return "person: a request for changes stands"
    if login(pull) != OWNER and not approved(pull):
        return "person: nobody has approved this commit for the owner"
    threads = pull["reviewThreads"]
    asking = [login((thread["comments"]["nodes"] or [{}])[0]) for thread in threads["nodes"] if not thread["isResolved"]]
    if asking:
        return f"person: {len(asking)} open conversation(s), by {', '.join(sorted(set(asking)))}"
    if threads["pageInfo"]["hasNextPage"]:
        return "person: more conversations than one reading shows"
    return None


def waits_for_ci(runs):
    """What the checks of a commit still lack, or None. The newest check of a name counts.

    trusted-base is left to land-pr.sh: it can be red until the owner's approval is on the commit.
    The landing check is left to land-pr.sh too: only the changed paths decide whether it applies.
    """
    newest = {}
    ignored = {"trusted-base", red_runs.LANDING, *red_runs.ADVISORY}
    for run in sorted(runs, key=lambda run: run["id"]):
        if run["app"]["id"] == ACTIONS and run["name"] not in ignored:
            newest[run["name"]] = run
    red = sorted(name for name, run in newest.items() 
                 if run["status"] == "completed" and run["conclusion"] not in red_runs.PASSING)
    if red:
        return f"ci: red: {', '.join(red[:3])}" + (f" and {len(red) - 3} more" if len(red) > 3 else "")
    going = [name for name, run in newest.items() if run["status"] != "completed"]
    if going:
        return f"ci: {len(going)} check(s) not ended"
    if "ci-ok" not in newest or newest["ci-ok"]["conclusion"] != "success":
        return "ci: ci-ok has not run"
    return None


def checks(head, ask=gh):
    pages = json.loads(ask("api", "--paginate", "--slurp", f"repos/{REPO}/commits/{head}/check-runs?per_page=100"))
    return [run for page in pages for run in page["check_runs"]]


def changed_files(number, ask=gh):
    pages = json.loads(ask("api", "--paginate", "--slurp", f"repos/{REPO}/pulls/{number}/files?per_page=100"))
    return [file for page in pages for file in page]


def waits_for_landing(runs, files):
    """The landing hold, or None. Only a change that needs the gate is held, and it does not wait."""
    needs = red_runs.needs_landing(
        path for file in files for path in (file.get("filename"), file.get("previous_filename")) if path
    )
    if not needs:
        return None
    landing = [run for run in runs
               if (run.get("app") or {}).get("id") == ACTIONS and run.get("name") == red_runs.LANDING]
    newest = max(landing, key=lambda run: run["id"], default=None)
    if newest and newest.get("status") == "completed" and newest.get("conclusion") == "success":
        return None
    return "landing: the gate has not passed"


class Clone:
    """The landing clone: the only place that merges."""

    def __init__(self, folder, ask=gh):
        self.folder, self.ask = folder, ask

    def run(self, *command, limit=QUICK, **env):
        """The command's end and all it said. After `limit` seconds it is stopped with everything it started."""
        with subprocess.Popen(command, cwd=self.folder, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              env={**os.environ, **env}, start_new_session=True) as going:
            try:
                said, _ = going.communicate(timeout=limit)
            except BaseException:  # the limit, or a person who stops the pass
                os.killpg(going.pid, signal.SIGKILL)
                raise
        return subprocess.CompletedProcess(command, going.returncode, said)

    def must(self, *command, **more):
        done = self.run(*command, **more)
        if done.returncode:
            raise OSError(f"{' '.join(command)}: {done.stdout.strip()}")
        return done.stdout.strip()

    def recover(self):
        """Undo what a killed landing left half done: git's locks, and a tree between two branches.

        Only where a landing was: on a land-N branch, or behind a lock. The caller holds the clone's lock, and
        a landing is killed with all it started, so no git still writes here.
        """
        git = pathlib.Path(self.must("git", "rev-parse", "--absolute-git-dir"))
        locks = [*git.glob("*.lock"), *(git / "refs").rglob("*.lock")]
        if not locks and not self.must("git", "branch", "--show-current").startswith("land-"):
            return
        for lock in locks:
            lock.unlink(missing_ok=True)
        self.must("git", "reset", "-q", "--hard")  # ends a merge that was under way, too
        self.must("git", "clean", "-qfd")

    def base(self):
        """main as GitHub has it now: a proof that ran from a newer main than this clone knows would not count."""
        self.must("git", "fetch", "-q", "origin", "main")

    def fresh(self):
        """main as it is now, with nothing left of a landing that was stopped. The caller holds the lock."""
        self.recover()
        self.base()
        self.must("git", "switch", "-q", "main")
        self.must("git", "merge", "-q", "--ff-only", "origin/main")
        for branch in self.run("git", "for-each-ref", "--format=%(refname:short)", "refs/heads/land-*").stdout.split():
            self.run("git", "branch", "-qD", branch)

    def proofs(self, pull, start=False):
        """What the change's proofs still lack, or None. With `start`, a run that nobody has started for this commit starts."""
        number, head = pull["number"], pull["headRefOid"]
        # Never under refs/remotes/origin: a fork's commit would then look like one on a branch of
        # this repository, and landing_proofs.py would leave out the branch that its run needs.
        fetched = self.run("git", "fetch", "-q", "origin", f"+refs/pull/{number}/head:refs/pull/{number}/head")
        if fetched.returncode:
            return "proofs: the commit could not be fetched"
        done = self.run("python3", "-B", ".github/scripts/landing_proofs.py", REPO, "main", "origin/main", head,
                        PR_BODY=pull["body"] or "")
        if done.returncode == 0:
            return None
        lines = [line.strip() for line in done.stdout.replace("%0A", "\n").splitlines()]
        starts = [line for line in lines if START.fullmatch(line)]
        # landing_proofs.py is the one finder of a proof run (newest() there): it gives a command only for crates that no
        # run at this commit names, and says of the others how their newest run stands. Nothing here asks GitHub again.
        met = {state for state in STATES for line in lines if line.startswith(state)}
        if not starts and not met:
            return f"proofs: {(lines or ['no answer'])[0][:200]}"
        wanted = starts
        if wanted and not start:
            return f"proofs: {len(wanted)} proof run(s) to start"
        for line in (*(line for line in lines if wanted and BRANCH.fullmatch(line)), *wanted):
            try:
                self.ask(*shlex.split(line)[1:])
            except OSError as error:
                # The branch is there when an earlier pass made it and could not start the run after it.
                if not (BRANCH.fullmatch(line) and "already exists" in str(error)):
                    raise
        if wanted:
            return f"proofs: started {len(wanted)} proof run(s)"
        return f"proofs: {next(said for state, said in STATES.items() if state in met)}"

    def land(self, pull):
        """One landing, by land-pr.sh alone. None when it merged. One that still waits is left for the next pass."""
        self.fresh()
        try:
            done = self.run("bash", "tools/maintainer/land-pr.sh", str(pull["number"]), "--reviewed", pull["headRefOid"],
                            limit=LANDING)
        except subprocess.TimeoutExpired:
            if json.loads(self.ask("pr", "view", str(pull["number"]), "-R", REPO, "--json", "state"))["state"] != "MERGED":
                raise
            return self.publish()
        if done.returncode == 0:
            return None
        return "not landed: " + (done.stdout.strip().splitlines() or ["no output"])[-1][:1000]


    def publish(self):
        """The web page once more, after a landing that merged and was stopped before its end. No later pass sees it."""
        failed = "LANDED, but the site did not publish; run tools/maintainer/deploy-site.sh"
        try:
            self.fresh()
            return failed if self.run("bash", "tools/maintainer/deploy-site.sh").returncode else None
        except (OSError, subprocess.SubprocessError):
            return failed


def one_pass(pulls, clone, checks=checks, land=False, file_list=changed_files):
    """[(number, title, what came of it)]. No pull request keeps the next one waiting."""
    rows = []
    for pull in pulls:
        try:
            runs = checks(pull["headRefOid"])
            state = waits_for_a_person(pull) or waits_for_ci(runs)
            if state is None and land:
                state = waits_for_landing(runs, file_list(pull["number"]))
            if state is None:
                state = clone.proofs(pull, start=land) or ((clone.land(pull) or "LANDED") if land else "ready")
        except subprocess.TimeoutExpired as late:
            state = f"too slow: stopped after {late.timeout:.0f} seconds; the next pass goes on"
        except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
            state = f"unread: {error}"
        rows.append((pull["number"], pull["title"], state))
        print(f"#{pull['number']}  {state}  ({pull['title'][:60]})", flush=True)
    return rows


def main(argv):
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("--clone", required=True, help="a clone of its own for landings")
    ask.add_argument("--land", action="store_true", help="land what is ready; without it, only say what waits")
    ask.add_argument("numbers", nargs="*", type=int, help="only these pull requests")
    args = ask.parse_args(argv)
    folder = os.path.abspath(args.clone)
    with open(folder + ".lock", "w") as lock:
        try:
            if args.land:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print("land-queue: another landing has the clone; the next pass goes on")
            return 0
        clone = Clone(folder)
        try:
            clone.fresh() if args.land else clone.base()
        except (OSError, subprocess.SubprocessError) as error:
            print(f"land-queue: the clone cannot be used: {error}")
            return 1
        pulls = [pull for pull in open_pulls() if not args.numbers or pull["number"] in args.numbers]
        one_pass(pulls, clone, land=args.land)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
