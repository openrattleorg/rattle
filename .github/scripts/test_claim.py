"""claim.py: /claim and /release keep the per-person limit and report what they did."""
import json
import pathlib
import re
import threading
import unittest

import claim

REPO = "openrattle/rattle"
WORKFLOW = pathlib.Path(__file__).resolve().parents[1] / "workflows" / "claim.yml"
SCRIPT = pathlib.Path(__file__).resolve().parent / "claim.py"


class FakeGitHub:
    """An in-memory issue store that answers claim.py's API calls."""

    def __init__(self, issues=None):
        self.issues = {}
        for issue in issues or []:
            number = issue["number"]
            stored = {
                "number": number,
                "state": issue.get("state", "OPEN"),
                "labels": list(issue.get("labels", [])),
                "assignees": list(issue.get("assignees", [])),
                "comments": list(issue.get("comments", [])),
            }
            if issue.get("pull_request") is not None:
                stored["pull_request"] = issue["pull_request"]
            self.issues[number] = stored
        self.calls = []
        self.reads = []
        self.lock = threading.Lock()
        self.fail_call = None
        self.fail_read = None
        self.after_call = None

    def issue(self, number):
        return self.issues[number]

    def writes(self):
        return [(args, fields) for args, fields in self.calls if args and args[0] == "-X"]

    def open_claims(self, who):
        return claim.open_claims(who, REPO, read=self.read)

    def _api_issue(self, issue):
        out = {
            "number": issue["number"],
            "state": issue["state"],
            "labels": [{"name": name} for name in issue["labels"]],
            "assignees": [{"login": who} for who in issue["assignees"]],
        }
        if issue.get("pull_request") is not None:
            out["pull_request"] = issue["pull_request"]
        return out

    def call(self, *args, **fields):
        if self.fail_call and self.fail_call(args, fields):
            with self.lock:
                self.calls.append((args, fields))
            raise RuntimeError("GitHub refused %s" % (args,))
        with self.lock:
            self.calls.append((args, fields))
            if len(args) == 1:
                match = re.fullmatch(r"repos/[^/]+/[^/]+/issues/(\d+)", args[0])
                if not match:
                    raise AssertionError("unexpected GET %r" % (args,))
                out = json.dumps(self._api_issue(self.issues[int(match.group(1))]))
            else:
                if len(args) != 3 or args[0] != "-X":
                    raise AssertionError("unexpected call %r" % (args,))
                method, url = args[1], args[2]
                match = re.fullmatch(r"repos/[^/]+/[^/]+/issues/(\d+)(/.*)?", url)
                if not match:
                    raise AssertionError("unexpected URL %r" % (url,))
                issue = self.issues[int(match.group(1))]
                rest = match.group(2) or ""
                if rest == "/assignees" and method == "POST":
                    for who in fields["assignees"]:
                        if who not in issue["assignees"]:
                            issue["assignees"].append(who)
                elif rest == "/assignees" and method == "DELETE":
                    for who in fields["assignees"]:
                        if who in issue["assignees"]:
                            issue["assignees"].remove(who)
                elif rest == "/labels" and method == "POST":
                    for name in fields["labels"]:
                        if name not in issue["labels"]:
                            issue["labels"].append(name)
                elif rest == "/labels/claimed" and method == "DELETE":
                    if "claimed" in issue["labels"]:
                        issue["labels"].remove("claimed")
                elif rest == "/comments" and method == "POST":
                    issue["comments"].append(fields["body"])
                else:
                    raise AssertionError("unexpected call %s %s" % (method, url))
                out = ""
        if self.after_call:
            self.after_call(args, fields)
        return out

    def read(self, path):
        with self.lock:
            self.reads.append(path)
        if self.fail_read and self.fail_read(path):
            raise RuntimeError("GitHub refused %s" % path)
        match = re.search(r"[?&]assignee=([^&]+)", path)
        who = match.group(1) if match else None
        with self.lock:
            out = []
            for issue in self.issues.values():
                if issue["state"].upper() != "OPEN":
                    continue
                if who is not None and who not in issue["assignees"]:
                    continue
                if "labels=claimed" in path and "claimed" not in issue["labels"]:
                    continue
                out.append(self._api_issue(issue))
            return out


def seed(number, who=None, labels=(), state="OPEN", pull_request=None):
    data = {
        "number": number,
        "state": state,
        "labels": list(labels),
        "assignees": [who] if who else [],
    }
    if pull_request is not None:
        data["pull_request"] = pull_request
    return data


class ClaimLimit(unittest.TestCase):
    def test_open_claims_counts_only_open_claimed_issues_for_the_person(self):
        fake = FakeGitHub([
            seed(1, "ada", ["claimed"]),
            seed(2, "ada", []),
            seed(3, "ada", ["claimed"], state="CLOSED"),
            seed(4, "bob", ["claimed"]),
            seed(5, "ada", ["claimed"], pull_request={"url": "https://example.invalid/pr/5"}),
        ])
        self.assertEqual(fake.open_claims("ada"), 1)

    def test_documentation_issues_have_a_larger_limit_and_are_counted_apart(self):
        docs, full = [claim.DOCS, "claimed"], claim.DOCS_LIMIT
        self.assertGreater(full, claim.LIMIT)
        fake = FakeGitHub([seed(n, "ada", docs) for n in range(1, full)] + [seed(n, "ada", ["claimed"]) for n in range(1001, 1010)]
                          + [seed(2001, labels=[claim.DOCS]), seed(2002, labels=[claim.DOCS]), seed(2003), seed(2004)])
        results = [claim.claim(n, "ada", REPO, call=fake.call, read=fake.read) for n in (2001, 2002, 2003, 2004)]
        self.assertEqual(results, ["claimed", "limit", "claimed", "limit"])
        self.assertIn("already have %d open" % full, fake.issue(2002)["comments"][0])
        self.assertTrue(all("per_page=100" in path for path in fake.reads))
        # A second claim at the same moment is given back at the same limit.
        counts = iter([full - 1, full + 1])
        self.assertEqual(claim.claim(2002, "ada", REPO, call=fake.call, read=fake.read, count=lambda who, repo: next(counts)), "over-limit")
        self.assertIn("the limit of %d" % full, fake.issue(2002)["comments"][-1])

    def test_the_documents_name_the_limits_that_hold(self):
        """A reader of AGENTS.md and one of CONTRIBUTING.yaml are told the same numbers."""
        root = SCRIPT.parents[2]
        agents, contributing = [(root / name).read_text(encoding="utf-8") for name in ("AGENTS.md", "CONTRIBUTING.yaml")]
        pulls = [re.findall(r"up to (\d+) (?:pull requests open|open pull requests)", text) for text in (agents, contributing)]
        self.assertEqual(pulls, [["15"], ["15"]])
        for text in (agents, contributing):
            self.assertEqual(re.findall(r"(\d+) claimed issues at a\s+time, and besides them (\d+) with the label", text),
                             [(str(claim.LIMIT), str(claim.DOCS_LIMIT))])

    def test_open_claims_propagates_a_read_error(self):
        fake = FakeGitHub([seed(1, "ada", ["claimed"])])
        fake.fail_read = lambda path: True
        with self.assertRaises(RuntimeError):
            fake.open_claims("ada")

    def test_claim_assigns_labels_and_replies(self):
        fake = FakeGitHub([seed(1)])
        result = claim.claim(1, "ada", REPO, call=fake.call, read=fake.read)
        self.assertEqual(result, "claimed")
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], ["ada"])
        self.assertEqual(issue["labels"], ["claimed"])
        self.assertEqual(len(issue["comments"]), 1)
        self.assertIn("@ada claimed this issue.", issue["comments"][0])
        self.assertEqual(fake.calls[0][0], ("repos/%s/issues/1" % REPO,))

    def test_first_count_failure_aborts_before_writing(self):
        fake = FakeGitHub([seed(1)])
        fake.fail_read = lambda path: True
        with self.assertRaises(RuntimeError):
            claim.claim(1, "ada", REPO, call=fake.call, read=fake.read)
        issue = fake.issue(1)
        self.assertEqual((issue["assignees"], issue["labels"], issue["comments"]), ([], [], []))
        self.assertEqual(fake.writes(), [])

    def test_first_count_at_limit_refuses_before_assignment(self):
        fake = FakeGitHub([seed(1)])
        result = claim.claim(1, "ada", REPO, call=fake.call, read=fake.read, count=lambda w, r: claim.LIMIT)
        self.assertEqual(result, "limit")
        issue = fake.issue(1)
        self.assertEqual((issue["assignees"], issue["labels"]), ([], []))
        self.assertEqual(len(issue["comments"]), 1)
        self.assertIn("already have 10 open claimed issues", issue["comments"][0])
        self.assertFalse(any("assignees" in args[2] or args[2].endswith("/labels")
                             for args, _ in fake.writes() if len(args) == 3))

    def test_recount_failure_rolls_back_and_fails(self):
        fake = FakeGitHub([seed(1)])
        counts = iter([9])

        def count(who, repo):
            try:
                return next(counts)
            except StopIteration:
                raise RuntimeError("recount failed")

        with self.assertRaises(RuntimeError):
            claim.claim(1, "ada", REPO, call=fake.call, read=fake.read, count=count)
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], [])
        self.assertEqual(issue["labels"], [])
        self.assertEqual(len(issue["comments"]), 1)
        self.assertIn("not kept", issue["comments"][0])
        urls = [(args[1], args[2]) for args, _ in fake.writes()]
        self.assertIn(("DELETE", "repos/%s/issues/1/assignees" % REPO), urls)
        self.assertIn(("DELETE", "repos/%s/issues/1/labels/claimed" % REPO), urls)

    def test_over_limit_releases_only_what_this_request_added(self):
        seeds = [seed(n, "ada", ["claimed"]) for n in range(1, 11)]
        seeds.append(seed(11))
        fake = FakeGitHub(seeds)
        counts = iter([9, 11])
        result = claim.claim(11, "ada", REPO, call=fake.call, read=fake.read,
                             count=lambda who, repo: next(counts))
        self.assertEqual(result, "over-limit")
        issue = fake.issue(11)
        self.assertEqual(issue["assignees"], [])
        self.assertEqual(issue["labels"], [])
        self.assertEqual(len(issue["comments"]), 1)
        reply = issue["comments"][0]
        self.assertIn("released", reply)
        self.assertIn("limit of 10", reply)
        self.assertIn("`/release`", reply)
        self.assertIn("`/claim`", reply)
        self.assertNotIn("11", reply)
        self.assertLessEqual(fake.open_claims("ada"), claim.LIMIT)
        writes = [(args[1], args[2]) for args, _ in fake.writes()]
        self.assertIn(("DELETE", "repos/%s/issues/11/assignees" % REPO), writes)
        self.assertIn(("DELETE", "repos/%s/issues/11/labels/claimed" % REPO), writes)

    def test_over_limit_keeps_a_preexisting_assignment(self):
        fake = FakeGitHub([seed(1, "ada", [])])
        counts = iter([9, 11])
        result = claim.claim(1, "ada", REPO, call=fake.call, read=fake.read,
                             count=lambda who, repo: next(counts))
        self.assertEqual(result, "over-limit")
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], ["ada"])
        self.assertEqual(issue["labels"], [])
        writes = [(args[1], args[2]) for args, _ in fake.writes()]
        self.assertNotIn(("DELETE", "repos/%s/issues/1/assignees" % REPO), writes)
        self.assertIn(("DELETE", "repos/%s/issues/1/labels/claimed" % REPO), writes)

    def test_label_failure_undoes_only_a_new_assignment_and_replies(self):
        fake = FakeGitHub([seed(1)])
        fake.fail_call = lambda args, fields: (len(args) == 3 and args[0] == "-X" and args[1] == "POST"
                                               and args[2].endswith("/labels"))
        with self.assertRaises(RuntimeError):
            claim.claim(1, "ada", REPO, call=fake.call, read=fake.read)
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], [])
        self.assertEqual(issue["labels"], [])
        self.assertEqual(len(issue["comments"]), 1)
        self.assertIn("did not let us finish claiming", issue["comments"][0])
        writes = [(args[1], args[2]) for args, _ in fake.writes()]
        self.assertIn(("DELETE", "repos/%s/issues/1/assignees" % REPO), writes)
        self.assertNotIn(("DELETE", "repos/%s/issues/1/labels/claimed" % REPO), writes)

    def test_label_failure_keeps_a_preexisting_assignment(self):
        fake = FakeGitHub([seed(1, "ada", [])])
        fake.fail_call = lambda args, fields: (len(args) == 3 and args[0] == "-X" and args[1] == "POST"
                                               and args[2].endswith("/labels"))
        with self.assertRaises(RuntimeError):
            claim.claim(1, "ada", REPO, call=fake.call, read=fake.read)
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], ["ada"])
        self.assertEqual(issue["labels"], [])
        self.assertFalse(any(args[0] == "-X" and args[1] == "DELETE" for args, _ in fake.calls))

    def test_refuses_closed_and_tracking_issues(self):
        fake = FakeGitHub([seed(1, state="CLOSED"), seed(2, labels=["C-tracking-issue"])])
        def no_count(path):
            raise AssertionError("a refused claim must not be counted")
        self.assertEqual(claim.claim(1, "ada", REPO, call=fake.call, read=no_count), "closed")
        self.assertEqual(claim.claim(2, "ada", REPO, call=fake.call, read=no_count), "tracking")
        self.assertEqual(fake.issue(1)["assignees"], [])
        self.assertEqual(fake.issue(2)["assignees"], [])
        self.assertIn("closed", fake.issue(1)["comments"][0])
        self.assertIn("tracking issues are too big", fake.issue(2)["comments"][0])
        self.assertFalse(any(args[0] == "-X" and ("assignees" in args[2] or args[2].endswith("/labels"))
                             for args, _ in fake.calls))

    def test_release_removes_assignee_and_label_when_last_holder(self):
        fake = FakeGitHub([seed(1, "ada", ["claimed"])])
        result = claim.release(1, "ada", REPO, call=fake.call, read=fake.read)
        self.assertEqual(result, "released")
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], [])
        self.assertEqual(issue["labels"], [])
        self.assertIn("open for anyone to `/claim`", issue["comments"][0])
        delete_assignee = next(i for i, (args, _) in enumerate(fake.calls)
                               if args == ("-X", "DELETE", "repos/%s/issues/1/assignees" % REPO))
        read_again = next(i for i, (args, _) in enumerate(fake.calls)
                          if i > delete_assignee and args == ("repos/%s/issues/1" % REPO,))
        delete_label = next(i for i, (args, _) in enumerate(fake.calls)
                            if args == ("-X", "DELETE", "repos/%s/issues/1/labels/claimed" % REPO))
        self.assertLess(delete_assignee, read_again)
        self.assertLess(read_again, delete_label)

    def test_release_re_reads_assignees_before_removing_label(self):
        fake = FakeGitHub([seed(1, "ada", ["claimed"])])
        def add_holder_after_delete(args, fields):
            if args == ("-X", "DELETE", "repos/%s/issues/1/assignees" % REPO):
                with fake.lock:
                    fake.issues[1]["assignees"].append("bob")
        fake.after_call = add_holder_after_delete
        result = claim.release(1, "ada", REPO, call=fake.call, read=fake.read)
        self.assertEqual(result, "released")
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], ["bob"])
        self.assertEqual(issue["labels"], ["claimed"])
        self.assertIn("Still assigned: bob", issue["comments"][0])
        self.assertFalse(any(args == ("-X", "DELETE", "repos/%s/issues/1/labels/claimed" % REPO)
                             for args, _ in fake.calls))

    def test_release_by_someone_not_assigned_says_so(self):
        fake = FakeGitHub([seed(1, "ada", ["claimed"])])
        self.assertEqual(claim.release(1, "bob", REPO, call=fake.call, read=fake.read), "not-yours")
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], ["ada"])
        self.assertEqual(issue["labels"], ["claimed"])
        self.assertIn("aren't assigned", issue["comments"][0])
        self.assertFalse(any(args[0] == "-X" and args[1] == "DELETE" for args, _ in fake.calls))

    def test_dry_run_writes_nothing(self):
        fake = FakeGitHub([seed(1), seed(2, "ada", ["claimed"])])
        self.assertEqual(claim.claim(1, "ada", REPO, call=fake.call, read=fake.read, dry=True), "claimed")
        self.assertEqual(claim.release(2, "ada", REPO, call=fake.call, read=fake.read, dry=True), "released")
        self.assertEqual(fake.writes(), [])
        self.assertEqual(fake.issue(1)["assignees"], [])
        self.assertEqual(fake.issue(2)["assignees"], ["ada"])
        self.assertEqual(fake.issue(2)["labels"], ["claimed"])
        self.assertEqual(fake.issue(1)["comments"] + fake.issue(2)["comments"], [])

    def test_over_limit_rollback_failure_reports_and_raises(self):
        fake = FakeGitHub([seed(1)])
        counts = iter([9, 11])
        fake.fail_call = lambda args, fields: (
            len(args) == 3 and args[0] == "-X" and args[1] == "DELETE"
            and args[2].endswith("/assignees"))
        with self.assertRaises(RuntimeError):
            claim.claim(1, "ada", REPO, call=fake.call, read=fake.read,
                        count=lambda who, repo: next(counts))
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], ["ada"])
        self.assertEqual(len(issue["comments"]), 1)
        self.assertIn("releasing it automatically failed", issue["comments"][0])
        self.assertIn("`/release`", issue["comments"][0])

    def test_over_limit_label_cleanup_failure_reports_and_raises(self):
        fake = FakeGitHub([seed(1)])
        counts = iter([9, 11])
        fake.fail_call = lambda args, fields: (
            len(args) == 3 and args[0] == "-X" and args[1] == "DELETE"
            and args[2].endswith("/labels/claimed"))
        with self.assertRaises(RuntimeError):
            claim.claim(1, "ada", REPO, call=fake.call, read=fake.read,
                        count=lambda who, repo: next(counts))
        issue = fake.issue(1)
        self.assertEqual(issue["assignees"], [])
        self.assertEqual(issue["labels"], ["claimed"])
        self.assertEqual(len(issue["comments"]), 1)
        self.assertIn("assignment was removed", issue["comments"][0].lower() + issue["comments"][0])
        self.assertIn("label", issue["comments"][0].lower())


    def test_two_racing_claims_both_pass_the_first_count_before_assigning(self):
        seeds = [seed(n, "ada", ["claimed"]) for n in range(1, 10)]
        seeds += [seed(10), seed(11)]
        fake = FakeGitHub(seeds)
        both_counted = threading.Barrier(2, timeout=5)
        both_labeled = threading.Barrier(2, timeout=5)
        local = threading.local()

        def count(who, repo):
            if not getattr(local, "counted", False):
                local.counted = True
                seen = fake.open_claims(who)
                both_counted.wait()
                return seen
            return fake.open_claims(who)

        def after_call(args, fields):
            if (len(args) == 3 and args[0] == "-X" and args[1] == "POST"
                    and args[2].endswith("/labels")):
                both_labeled.wait()

        fake.after_call = after_call
        results, errors = {}, []

        def run(number):
            try:
                results[number] = claim.claim(number, "ada", REPO, call=fake.call,
                                              read=fake.read, count=count)
            except Exception as error:
                errors.append(error)

        threads = [threading.Thread(target=run, args=(number,)) for number in (10, 11)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join(timeout=10)
        self.assertFalse(any(thread.is_alive() for thread in threads))
        self.assertEqual(errors, [])
        self.assertEqual(set(results), {10, 11})
        self.assertIn("over-limit", results.values())
        self.assertLessEqual(fake.open_claims("ada"), claim.LIMIT)
        for number, status in results.items():
            issue = fake.issue(number)
            if status == "over-limit":
                self.assertNotIn("ada", issue["assignees"])
                self.assertNotIn("claimed", issue["labels"])
                self.assertIn("released to keep you within the limit of 10", issue["comments"][0])
            else:
                self.assertEqual(status, "claimed")
                self.assertIn("ada", issue["assignees"])
                self.assertIn("claimed", issue["labels"])
        self.assertEqual(fake.open_claims("ada"),
                         9 + sum(1 for status in results.values() if status == "claimed"))


class Wired(unittest.TestCase):
    def test_the_workflow_checks_out_the_script_on_main(self):
        text = WORKFLOW.read_text()
        self.assertIn("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1", text)
        self.assertIn("ref: main", text)
        self.assertIn("persist-credentials: false", text)
        self.assertIn("python3 -B .github/scripts/claim.py", text)
        self.assertRegex(text, r"permissions:\n  contents: read\n  issues: write")
        self.assertNotIn("Never checks out code", text)
        self.assertLess(text.index("actions/checkout"), text.index("python3 -B .github/scripts/claim.py"))
        self.assertTrue(SCRIPT.is_file())


class Commands(unittest.TestCase):
    def test_each_command_does_its_own_work_and_other_text_does_none(self):
        from unittest import mock
        with mock.patch.object(claim, "claim", lambda *a, **k: "claimed-it"), mock.patch.object(claim, "release", lambda *a, **k: "released-it"):
            done = [claim.handle({}, "someone", "o/r", body) for body in
                    ("/claim", "/claim please\nmore", "/release", "C:/Program Files/Git/release", "I would /claim this", "", None)]
        self.assertEqual(done, ["claimed-it", "claimed-it", "released-it", "released-it", "ignored", "ignored", "ignored"])


if __name__ == "__main__":
    unittest.main()
