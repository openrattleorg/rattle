import tempfile
import unittest
from pathlib import Path

import workflow_limits

ROOT = Path(__file__).resolve().parents[2]

GOOD = """\
name: x
on:
  push:
concurrency:
  group: x
jobs:
  build:
    runs-on: ubuntu-latest
    timeout-minutes: 10
    steps:
      - run: echo hi
  reuse:
    uses: ./.github/workflows/other.yml
"""


CODEQL = """\
name: CodeQL
on:
  push:
    branches: [main]
  schedule:
    - cron: "41 3 * * 0"
concurrency:
  group: codeql
jobs:
  analyze:
    runs-on: ubuntu-latest
    timeout-minutes: 120
    strategy:
      matrix:
        language: [actions, javascript-typescript, python]
"""
CODEQL_RUST = CODEQL.replace("[actions, javascript-typescript, python]", "[rust]")


def codeql_root(tmp, text, rust=CODEQL_RUST):
    wf = Path(tmp) / ".github" / "workflows"
    wf.mkdir(parents=True)
    if text is not None:
        (wf / "codeql.yml").write_text(text)
    if rust is not None:
        (wf / "codeql-rust.yml").write_text(rust)
    return Path(tmp)


class WorkflowLimits(unittest.TestCase):
    def test_codeql_on_main_and_a_schedule_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(workflow_limits.codeql_problems(codeql_root(tmp, CODEQL)), [])

    def test_a_missing_codeql_workflow_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(
                workflow_limits.codeql_problems(codeql_root(tmp, None)),
                ["codeql.yml: missing; code scanning must be a workflow in the repo"],
            )

    def test_every_language_is_scanned_somewhere(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(
                workflow_limits.codeql_problems(codeql_root(tmp, CODEQL.replace(", python", ""), rust=None)),
                ["codeql.yml: must scan actions, javascript-typescript, python, in its line language: [...]",
                 "codeql-rust.yml: missing; code scanning must be a workflow in the repo"],
            )

    def test_codeql_on_pull_requests_is_refused(self):
        text = CODEQL.replace("  schedule:", "  pull_request:\n  schedule:")
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(
                workflow_limits.codeql_problems(codeql_root(tmp, text)),
                ["codeql.yml: runs on pull_request; scan main and a schedule only"],
            )

    def test_the_repository_follows_the_rule(self):
        self.assertEqual(workflow_limits.check(ROOT), [])

    def test_a_job_with_a_limit_and_a_group_passes(self):
        self.assertEqual(workflow_limits.problems("x.yml", GOOD), [])

    def test_a_job_without_a_timeout_is_refused(self):
        text = GOOD.replace("    timeout-minutes: 10\n", "")
        self.assertEqual(
            workflow_limits.problems("x.yml", text),
            ["x.yml: job `build` has no timeout-minutes"],
        )

    def test_a_timeout_on_a_step_does_not_count_for_the_job(self):
        text = GOOD.replace(
            "    timeout-minutes: 10\n    steps:\n      - run: echo hi\n",
            "    steps:\n      - run: echo hi\n        timeout-minutes: 10\n",
        )
        self.assertIn("x.yml: job `build` has no timeout-minutes",
                      workflow_limits.problems("x.yml", text))

    def test_a_workflow_without_concurrency_is_refused(self):
        text = GOOD.replace("concurrency:\n  group: x\n", "")
        self.assertEqual(
            workflow_limits.problems("x.yml", text),
            ["x.yml: no concurrency group, at the top or on every job"],
        )

    def test_concurrency_on_every_job_is_enough(self):
        text = GOOD.replace("concurrency:\n  group: x\n", "").replace(
            "    timeout-minutes: 10\n",
            "    timeout-minutes: 10\n    concurrency:\n      group: b\n",
        ).replace(
            "    uses: ./.github/workflows/other.yml\n",
            "    uses: ./.github/workflows/other.yml\n    concurrency:\n      group: r\n",
        )
        self.assertEqual(workflow_limits.problems("x.yml", text), [])

    def test_concurrency_on_only_some_jobs_is_refused(self):
        text = GOOD.replace("concurrency:\n  group: x\n", "").replace(
            "    timeout-minutes: 10\n",
            "    timeout-minutes: 10\n    concurrency:\n      group: b\n",
        )
        self.assertIn("x.yml: no concurrency group, at the top or on every job",
                      workflow_limits.problems("x.yml", text))

    def test_a_gate_that_an_earlier_failure_skips_is_refused(self):
        text = (ROOT / ".github/workflows/trusted-base.yml").read_text()
        self.assertEqual(workflow_limits.judges_problems("trusted-base.yml", text), [])
        scan = "      - name: No key, token or key file in any commit of the PR\n        if: ${{ !cancelled() }}\n"
        self.assertIn(scan, text)
        skipped = text.replace(scan, scan.split("        if:")[0])
        self.assertEqual(
            workflow_limits.judges_problems("trusted-base.yml", skipped),
            ["trusted-base.yml: the step that runs no_secrets.py is skipped when an earlier gate "
             "fails; give it `if: ${{ !cancelled() }}`"],
        )

    def test_the_first_gate_needs_no_condition_and_other_steps_none(self):
        text = GOOD.replace(
            "      - run: echo hi\n",
            "      - run: echo hi\n      - run: python3 .github/scripts/a.py\n"
            "      - run: echo between\n"
            "      - name: second\n        if: always()\n        run: python3 -B .github/scripts/b.py\n",
        )
        self.assertEqual(workflow_limits.judges_problems("x.yml", text), [])
        self.assertEqual(
            workflow_limits.judges_problems("x.yml", text.replace("        if: always()\n", "")),
            ["x.yml: the step that runs b.py is skipped when an earlier gate fails; give it `if: ${{ !cancelled() }}`"],
        )


if __name__ == "__main__":
    unittest.main()
