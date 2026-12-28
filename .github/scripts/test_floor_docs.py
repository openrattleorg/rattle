import tempfile
import unittest
from pathlib import Path

import floor_docs

GOOD = """schema: cicd
document: CICD
enforcement:
  a-rule:
  - gate:check.sh
body:
  a-rule: Words.
"""


def tree(text):
    d = Path(tempfile.mkdtemp())
    (d / "check.sh").write_text("")
    (d / "CICD.yaml").write_text(text)
    return d


class FloorDocs(unittest.TestCase):
    def test_the_real_files_pass(self):
        root = Path(__file__).resolve().parents[2]
        if not (root / "DOCUMENTATION.yaml").is_file():
            self.skipTest("a copy of .github alone (ci_controls); floor_docs.py runs on the checkout in CI")
        self.assertEqual(floor_docs.check(root), [])

    def test_a_bound_rule_passes(self):
        self.assertEqual(floor_docs.check(required=(), root=tree(GOOD)), [])

    def test_a_rule_held_only_by_a_step_that_needs_a_secret_is_refused(self):
        workflow = "jobs:\n  a:\n    steps:\n      - name: Publish\n        env:\n          T: ${{ secrets.%s }}\n      - name: Build\n        run: b\n"
        def said(refs, secret="DEPLOY"):
            root = tree("enforcement:\n  a-rule:\n" + "".join(f"  - {r}\n" for r in refs) + "body:\n  a-rule: Words.\n")
            (root / "w.yml").write_text(workflow % secret)
            return floor_docs.check(required=(), root=root)
        self.assertEqual(said(["workflow:w.yml::Publish"]),
                         ["CICD.yaml: a-rule: its only check is a workflow step that needs a secret, and is skipped without it"])
        self.assertEqual(said(["workflow:w.yml::Publish", "gate:check.sh"]), [])
        self.assertEqual(said(["workflow:w.yml::Build"]), [])
        self.assertEqual(said(["workflow:w.yml::Publish"], "GITHUB_TOKEN"), [])

    def test_a_secret_from_the_env_of_the_job_or_the_workflow_counts(self):
        secret, plain = "${{ secrets.DEPLOY }}", "words"
        def said(top="words", job="words", own="", name="Publish", ref="Publish"):
            root = tree("enforcement:\n  a-rule:\n  - workflow:w.yml::" + ref + "\nbody:\n  a-rule: Words.\n")
            (root / "w.yml").write_text(
                f"on: push\nenv:\n  TOP: {top}\n\njobs:\n  other:\n    env:\n      JOB: {secret}\n    steps:\n      - name: Else\n        run: x\n"
                f"  a:\n    env:\n      JOB: {job}\n    steps:\n      - id: p\n        name: {name}\n{own}        run: put $TOP $JOB\n")
            return floor_docs.check(required=(), root=root)
        self.assertEqual(said(), [])
        self.assertEqual(len(said(top=secret)), 1)
        self.assertEqual(len(said(job=secret)), 1)
        self.assertEqual(len(said(job=secret, name='"Publish: it"', ref="Publish: it")), 1)
        self.assertEqual(len(said(job="${{ secrets['DEPLOY'] }}")), 1)
        self.assertEqual(said(job=secret, own=f"        env:\n          JOB: {plain}\n"), [])

    def test_the_nearest_env_decides_and_an_input_of_the_step_is_none(self):
        secret = "${{ secrets.DEPLOY }}"
        def said(job, own):
            root = tree("enforcement:\n  a-rule:\n  - workflow:w.yml::Publish\nbody:\n  a-rule: Words.\n")
            (root / "w.yml").write_text(
                f"on: push\nenv:\n  KEY: {secret}\n\njobs:\n  a:\n    env:\n      {job}: words\n    steps:\n"
                f"      - name: Publish\n{own}        run: put $KEY\n")
            return floor_docs.check(required=(), root=root)
        self.assertEqual(said("KEY", ""), [])
        self.assertEqual(len(said("OTHER", "")), 1)
        self.assertEqual(len(said("OTHER", "        with:\n          KEY: words\n")), 1)
        self.assertEqual(said("OTHER", "        env:\n          KEY: words\n"), [])

    def test_a_rule_with_no_check_is_refused(self):
        p = floor_docs.check(required=(), root=tree(GOOD + "  other: More words.\n"))
        self.assertEqual(len(p), 1)
        self.assertIn("other: a rule with no check", p[0])

    def test_a_ref_that_does_not_resolve_is_refused(self):
        p = floor_docs.check(required=(), root=tree(GOOD.replace("gate:check.sh", "gate:gone.sh")))
        self.assertEqual(len(p), 1)
        self.assertIn("no such file", p[0])

    def test_a_check_with_no_rule_is_refused(self):
        p = floor_docs.check(required=(), root=tree(GOOD.replace("body:\n  a-rule: Words.\n", "body:\n")))
        self.assertIn("checks with no rule", p[0])

    def test_a_missing_required_document_is_refused(self):
        d = tree(GOOD)
        p = floor_docs.check(d, required=("CICD", "FIXLOG"))
        self.assertEqual(p, ["FIXLOG.yaml: missing, and every checkout holds it"])

    def test_a_required_document_that_names_another_is_refused(self):
        d = tree(GOOD)
        (d / "FIXLOG.yaml").write_text("schema: fixlog\ndocument: CICD\nbody: {}\n")
        p = floor_docs.check(d, required=("FIXLOG",))
        self.assertEqual(p, ["FIXLOG.yaml: has no 'document: FIXLOG' line"])

    def test_a_retired_document_that_comes_back_is_refused(self):
        d = tree(GOOD)
        (d / "AUDIT-LOCK.yaml").write_text("schema: audit-lock\ndocument: AUDIT-LOCK\n")
        self.assertEqual(floor_docs.check(d, required=()), ["AUDIT-LOCK.yaml: retired; AUDIT.yaml holds its subject"])

    def scripts_tree(self, listed):
        d = tree(GOOD)
        (d / ".github" / "scripts").mkdir(parents=True)
        for n in ("gate.py", "build.sh", "test_gate.py"):
            (d / ".github" / "scripts" / n).write_text("")
        body = "".join(f"  {n}: Words.\n" for n in listed)
        (d / "DEVELOPMENT-CHECKS.yaml").write_text(f"document: DEVELOPMENT-CHECKS\nscripts:\n{body}other:\n  x.py: not a script row\n")
        return floor_docs.check(d, required=())

    def test_every_check_script_listed_passes(self):
        self.assertEqual(self.scripts_tree(["gate.py", "build.sh"]), [])

    def test_a_check_script_missing_from_the_list_is_refused(self):
        self.assertEqual(self.scripts_tree(["gate.py"]),
                         ["DEVELOPMENT-CHECKS.yaml: build.sh is a check script but is not listed"])

    def test_a_listed_script_that_is_gone_is_refused(self):
        self.assertEqual(self.scripts_tree(["gate.py", "build.sh", "gone.py"]),
                         ["DEVELOPMENT-CHECKS.yaml: gone.py is listed but is not in .github/scripts"])

    def documents_tree(self, listed, files=("A.yaml", "B.md", "LICENSE")):
        d = tree(GOOD)
        for n in files:
            (d / n).write_text("")
        rows = "".join(f"    {n}: Words.\n" for n in listed)
        (d / "DOCUMENTATION.yaml").write_text(f"document: DOCUMENTATION\nbody:\n  ownership:\n{rows}  other:\n    X.yaml: not a row\n")
        return floor_docs.check(d, required=())

    def test_every_root_document_listed_once_passes(self):
        self.assertEqual(self.documents_tree(["A.yaml", "B.md", "CICD.yaml", "DOCUMENTATION.yaml", "LICENSE"]), [])

    def test_a_root_document_missing_from_the_list_is_refused(self):
        self.assertEqual(self.documents_tree(["A.yaml", "CICD.yaml", "DOCUMENTATION.yaml"]),
                         ["DOCUMENTATION.yaml: the root document B.md is not listed"])

    def test_a_document_listed_twice_or_gone_is_refused(self):
        self.assertEqual(self.documents_tree(["A.yaml", "A.yaml", "B.md", "CICD.yaml", "DOCUMENTATION.yaml", "gone/"]),
                         ["DOCUMENTATION.yaml: A.yaml is listed twice",
                          "DOCUMENTATION.yaml: gone/ is listed but does not exist"])


if __name__ == "__main__":
    unittest.main()
