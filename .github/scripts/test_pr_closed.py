"""A closed pull request's runs are stopped without waiting for a runner.

pr-closed.yml joins the gate's group for the pull request, which cancels the
gate run at once, and starts ci-sweep.yml, which cancels every other run of
it. No list of workflows to keep in step: the sweep reads the runs themselves.
"""
import re
import unittest

import automerge_gate as G
import ci_queue as Q
from test_ci_queue import concurrency, event, group_of, jobs, pull, triggers, workflow_texts


class Groups(unittest.TestCase):
    def test_each_group_is_stopped(self):
        texts = workflow_texts()
        closed = texts["pr-closed.yml"]
        self.assertEqual(list(triggers(closed)), ["pull_request"])
        self.assertEqual(triggers(closed)["pull_request"].strip(), "types: [closed]")
        # The closed event lands in the group antt.yml gave the pull request,
        # whether the ref is the merge ref or, once merged, the base branch.
        gate = group_of(texts["antt.yml"], pull(7))
        for ref in ("refs/pull/7/merge", "refs/heads/main"):
            self.assertEqual(group_of(closed, pull(7, "closed", ref)), gate)
        self.assertTrue(gate[1])
        # ...and in no group that a run on main uses.
        for main in (event("push"), event("workflow_dispatch")):
            self.assertNotEqual(group_of(texts["antt.yml"], main)[0], gate[0])
        # No job of it ever runs, so it waits for no runner; and none is
        # named after a required check, since a skipped job reads as passed.
        self.assertIn("permissions: {}\n", closed)
        stop = jobs(closed)
        self.assertTrue(stop)
        for name, body in stop.items():
            self.assertIn("    if: github.event.action != 'closed'\n", body, name)
            shown = re.search(r"^    name: (.+)$", body, re.M)
            self.assertFalse({name, shown[1] if shown else name} & set(G.REQUIRED_CHECKS))
        # Every workflow that runs on pull requests is within the sweep's reach.
        for name, text in texts.items():
            if "pull_request" in triggers(text):
                self.assertIsNotNone(concurrency(text), name)
        self.assertEqual(Q.kind({"event": "pull_request", "head_branch": "any"}, "o/r"), "pull")

    def test_the_sweep_starts_when_a_pull_request_closes(self):
        texts = workflow_texts()
        sweep = texts["ci-sweep.yml"]
        on = triggers(sweep)
        name = re.search(r"^name: (.+)$", texts["pr-closed.yml"], re.M)[1]
        self.assertRegex(on["workflow_run"], rf"workflows: \[{name}[,\]]")
        self.assertIn("types: [requested, completed]", on["workflow_run"])
        # Of the four pairs only two sweep: pr-closed starting, a test run ending.
        self.assertIn("(github.event.workflow_run.name == 'pr-closed') == (github.event.action == 'requested')",
                      jobs(sweep)["sweep"])
        self.assertIn("schedule", on)
        # It can cancel, it reads main's files only, and a pull request cannot start it with its own files.
        self.assertFalse({"pull_request", "pull_request_target"} & set(on))
        job = jobs(sweep)["sweep"]
        self.assertIn("      actions: write\n", job)
        self.assertIn("          ref: main\n", job)
        self.assertIn("python3 -B .github/scripts/ci_queue.py sweep", job)
        self.assertRegex(job, r"(?m)^    timeout-minutes: \d+$")
        # One sweep runs and one waits: the sweep cannot fill the queue itself.
        for how in (event("schedule"), event("workflow_run"), event("workflow_dispatch")):
            self.assertEqual(group_of(sweep, how), ("ci-sweep", False))


if __name__ == "__main__":
    unittest.main()
