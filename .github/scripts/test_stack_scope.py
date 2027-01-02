# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""stack_scope.py: a pull request runs the stack controls its change can break, and no fewer."""
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import stack_scope as S

ROOT = Path(__file__).resolve().parents[2]
TEST_SH = '''CRATES=(
  "log:rattle_log:"
  "http:rattle_http:rattle_log"
  "ws:rattle_ws:rattle_http"
  "server:rattle_server:rattle_ws,rattle_log"
  "tls:rattle_tls:"
  "docs:rattle_docs:"
)
'''
GRAPH = S.crates(TEST_SH)
PER = {"log": 10, "http": 20, "ws": 10, "server": 40, "tls": 20}
EACH = 20  # controls a part takes in these tests


class Graph(unittest.TestCase):
    def test_crates_maps_folders_to_dependency_folders(self):
        self.assertEqual(GRAPH, {"log": set(), "http": {"log"}, "ws": {"http"},
                                 "server": {"ws", "log"}, "tls": set(), "docs": set()})

    def test_the_real_test_sh_holds_every_crate_with_controls(self):
        graph = S.crates((ROOT / "stack/test.sh").read_text(encoding="utf-8"))
        self.assertGreater(len(graph), 20)
        for folder, deps in graph.items():
            self.assertLessEqual(deps, set(graph), folder)
        self.assertLessEqual(set(S.counts(S.load_controls(ROOT / "stack/controls.py"))), set(graph))

    def test_the_links_out_of_stack_are_the_external_inputs(self):
        # Read from the folder, since the copy in which bugs are planted is no Git checkout. Build output may be in a
        # hidden folder and has links of its own.
        targets = set()
        for folder, folders, files in os.walk(ROOT / "stack"):
            folders[:] = [name for name in folders if not name.startswith(".")]
            for link in (Path(folder, name) for name in folders + files):
                if link.is_symlink():
                    target = os.path.relpath(os.path.normpath(link.parent / os.readlink(link)), ROOT).replace(os.sep, "/")
                    if target.split("/")[0] != "stack":
                        targets.add(target)
        self.assertEqual(targets, set(S.EXTERNAL_INPUTS))


class Scope(unittest.TestCase):
    def test_a_crate_change_reaches_every_crate_built_on_it(self):
        self.assertEqual(S.scope(["stack/log/src/lib.rt"], GRAPH), {"log", "http", "ws", "server"})
        self.assertEqual(S.scope(["stack/http/src/lib.rt"], GRAPH), {"http", "ws", "server"})

    def test_a_leaf_change_stays_in_its_crate(self):
        self.assertEqual(S.scope(["stack/server/src/a.rs", "stack/tls/tests/t.rs"], GRAPH), {"server", "tls"})

    def test_the_try_it_page_runs_its_browser_test_and_no_control(self):
        files = ["stack/playground/page.js", "stack/playground/examples/hello/src/main.rt"]
        self.assertEqual(S.plan(files, GRAPH, PER), ([], False, [1]))
        self.assertEqual(S.browser_plan(files, GRAPH, {"playground/test.py": {"playground"}, "docs/test.py": {"docs"}}),
                         ["playground/test.py"])

    def test_files_outside_stack_reach_nothing(self):
        self.assertEqual(S.scope(["antt/src/lib.rs", "README.md"], GRAPH), set())

    def test_embedded_ptx_reaches_gpu_and_every_crate_built_on_it(self):
        target = next(path for path, folder in S.EXTERNAL_INPUTS.items() if folder == "gpu")
        graph = {"gpu-core": set(), "gpu": {"gpu-core"}, "app": {"gpu"}, "shell": {"app"}}
        self.assertEqual(S.scope([target], graph), {"gpu", "app", "shell"})
        self.assertEqual(S.scope([Path(target).with_name("group.ptx").as_posix()], graph), set())

    def test_shared_files_and_the_runner_run_everything(self):
        for f in ("stack/test.sh", "stack/controls.py", "stack/rattle.sh", "stack/assets/x.css",
                  ".github/workflows/antt.yml", ".github/scripts/stack_scope.py", ".github/scripts/stack_browser.py",
                  ".github/scripts/rattle_compiler.py", ".github/rattle-compiler.json", "rattle/bazel/harness/plain.rt"):
            self.assertIsNone(S.scope(["stack/log/src/lib.rt", f], GRAPH), f)

    def test_every_real_control_is_in_scope_when_its_planted_file_changes(self):
        # A control may plant its bug in a crate its tests' crate depends on;
        # the dependents rule must still pick it.
        graph = S.crates((ROOT / "stack/test.sh").read_text(encoding="utf-8"))
        for control in S.load_controls(ROOT / "stack/controls.py"):
            self.assertIn(control[0], S.scope(["stack/" + control[1]], graph), control[:2])


CONTROLS = '''"""Doc."""
LIVE = ("a_live_test",)
CONTROLS = [
    ("log", "log/src/lib.rt", "a", "b", "t"),
    ("http", "http/src/lib.rt", "a", "b", LIVE[0]),
]


def run():
    return 1
'''
NEW_ROW = '    ("ws", "ws/src/lib.rt", "a", "b", ("t", "u")),\n]\n'


class SharedFiles(unittest.TestCase):
    """controls.py and test.sh hold one row for each control and each crate: a new row is not a new runner."""

    def controls(self, new):
        return S.changed_controls(CONTROLS, new)

    def test_only_the_crates_of_changed_controls_count(self):
        self.assertEqual(self.controls(CONTROLS), set())
        self.assertEqual(self.controls(CONTROLS.replace("\n]\n", "\n" + NEW_ROW)), {"ws"})
        self.assertEqual(self.controls(CONTROLS.replace('lib.rt", "a", "b", "t"', 'lib.rt", "a", "c", "t"')), {"log"})
        self.assertEqual(self.controls(CONTROLS.replace("CONTROLS = [\n", "CONTROLS = [\n    # A comment.\n")), set())

    def test_a_removed_control_counts(self):
        self.assertEqual(self.controls(CONTROLS.replace('    ("log", "log/src/lib.rt", "a", "b", "t"),\n', "")), {"log"})

    def test_a_change_to_the_runner_beside_a_new_control_runs_everything(self):
        for old, new in (("return 1", "return 0"), ('("a_live_test",)', '("b",)'), ("\n\n\ndef", "\nCONTROLS = CONTROLS[:1]\n\n\ndef")):
            text = CONTROLS.replace(old, new)
            self.assertNotEqual(text, CONTROLS)
            try:
                self.assertIsNone(self.controls(text), new)
            except ValueError as e:  # compare() runs everything for this too
                self.assertIn("assigns CONTROLS 2 times", str(e))

    def test_only_the_changed_rows_of_test_sh_count(self):
        row = '  "tls:rattle_tls:"\n'
        self.assertEqual(S.changed_crates(TEST_SH, TEST_SH), set())
        self.assertEqual(S.changed_crates(TEST_SH, TEST_SH.replace(row, row + '  # New.\n  "x509:x509:rattle_tls"\n')), {"x509"})
        self.assertEqual(S.changed_crates(TEST_SH, TEST_SH.replace(row, '  "tls:rattle_tls:rattle_log"\n')), {"tls"})
        self.assertIsNone(S.changed_crates(TEST_SH, TEST_SH + "echo\n"))
        self.assertIsNone(S.changed_crates(TEST_SH, TEST_SH.replace(row, row + "  $(ls)\n")))

    def test_only_the_changed_names_of_the_host_images_count(self):
        old = 'set -u\nHOST_IMAGE="rattle_log rattle_tls"\n\nCRATES=()\n'
        self.assertEqual(S.changed_images(old, old, TEST_SH), set())
        # The list has names of crates and the answer has their folders.
        self.assertEqual(S.changed_images(old, old.replace(" rattle_tls", ""), TEST_SH), {"tls"})
        self.assertEqual(S.changed_images(old.replace(" rattle_tls", ""), old, TEST_SH), {"tls"})
        self.assertIsNone(S.changed_images(old, old.replace("rattle_log", "rattle_log unknown"), TEST_SH))
        self.assertIsNone(S.changed_images(old, old.replace(" rattle_tls", "") + "echo\n", TEST_SH))
        # A name that no crate has, though it is in both.
        unknown = old.replace("rattle_log", "unknown")
        self.assertIsNone(S.changed_images(unknown, unknown.replace(" rattle_tls", ""), TEST_SH))
        # The list moved to the empty line below it, so what stands between may read it too early.
        self.assertIsNone(S.changed_images(old, 'set -u\n\nHOST_IMAGE="rattle_log rattle_tls"\nCRATES=()\n', TEST_SH))
        # No list on one side, a second one, or one that the shell would work out.
        self.assertIsNone(S.changed_images("set -u\nCRATES=()\n", old, TEST_SH))
        self.assertIsNone(S.changed_images(old, old + 'HOST_IMAGE="rattle_log"\n', TEST_SH))
        self.assertIsNone(S.changed_images(old, old.replace("rattle_log", "$(ls)"), TEST_SH))

    def test_a_new_host_image_reaches_what_is_built_on_the_crate(self):
        files = ["stack/log/a.rs", "stack/rattle.sh"]
        self.assertEqual(S.scope(["stack/rattle.sh"], GRAPH, {"stack/rattle.sh": {"http"}}), {"http", "ws", "server"})
        self.assertIsNone(S.scope(files, GRAPH, {"stack/rattle.sh": None}))
        self.assertIsNone(S.scope(files, GRAPH))

    def test_a_control_adds_its_crate_and_a_crate_row_adds_its_dependents(self):
        files = ["stack/tls/src/lib.rs", "stack/controls.py", "stack/test.sh"]
        self.assertEqual(S.scope(files, GRAPH, {"stack/controls.py": {"http"}, "stack/test.sh": set()}), {"tls", "http"})
        self.assertEqual(S.scope(files, GRAPH, {"stack/controls.py": set(), "stack/test.sh": {"http"}}),
                         {"tls", "http", "ws", "server"})
        self.assertIsNone(S.scope(files, GRAPH, {"stack/controls.py": {"http"}, "stack/test.sh": None}))
        self.assertIsNone(S.scope(files, GRAPH, {"stack/controls.py": {"http"}}))

    def test_a_base_that_cannot_be_read_runs_everything(self):
        with mock.patch("sys.stderr"):
            found = S.compare("no-such-commit", ["stack/controls.py", "stack/test.sh", "stack/rattle.sh", "stack/log/a.rs"])
        self.assertEqual(found, {"stack/controls.py": None, "stack/test.sh": None, "stack/rattle.sh": None})

    def test_the_real_files_can_be_compared(self):
        controls = (ROOT / "stack/controls.py").read_text(encoding="utf-8")
        self.assertEqual(S.changed_controls(controls, controls), set())
        test_sh = (ROOT / "stack/test.sh").read_text(encoding="utf-8")
        self.assertEqual(S.changed_crates(test_sh, test_sh), set())
        rattle_sh = (ROOT / "stack/rattle.sh").read_text(encoding="utf-8")
        self.assertEqual(S.changed_images(rattle_sh, rattle_sh.replace(" linux\"\n", "\"\n"), test_sh), {"linux"})

    def test_no_crate_reads_what_no_control_can_notice(self):
        self.assertEqual(S.scope(["stack/cargo-rattle/cargo-rattle", "stack/db-proofs/BUILD.bazel", "stack/README.md"], GRAPH), set())
        graph = S.crates((ROOT / "stack/test.sh").read_text(encoding="utf-8"))
        self.assertNotIn("cargo-rattle", graph)
        self.assertNotIn("db-proofs", graph)
        readers = [ROOT / "stack/test.sh"]
        readers += [f for folder in graph for f in (ROOT / "stack" / folder).rglob("*") if f.suffix in (".rs", ".rt")]
        for f in readers:
            self.assertNotRegex(f.read_text(encoding="utf-8"), r"cargo-rattle/|db-proofs/|\.\./\.\./README", str(f))


class Plan(unittest.TestCase):
    def test_everything_runs_all_parts_with_no_crate_filter(self):
        self.assertEqual(S.plan([], GRAPH, PER, everything=True, per_part=EACH), ([], True, [1, 2, 3, 4, 5]))
        self.assertEqual(S.plan(["stack/test.sh"], GRAPH, PER, per_part=EACH), ([], True, [1, 2, 3, 4, 5]))

    def test_parts_follow_the_number_of_controls(self):
        # log reaches 80 controls: 4 parts of 20.
        self.assertEqual(S.plan(["stack/log/a.rs"], GRAPH, PER, per_part=EACH),
                         (["http", "log", "server", "ws"], True, [1, 2, 3, 4]))
        # server alone is 40: 2 parts; 41 would need 3.
        self.assertEqual(S.plan(["stack/server/a.rs"], GRAPH, PER, per_part=EACH), (["server"], True, [1, 2]))
        self.assertEqual(S.plan(["stack/server/a.rs"], GRAPH, {**PER, "server": 41}, per_part=EACH)[2], [1, 2, 3])
        # a few controls still get one part.
        self.assertEqual(S.plan(["stack/ws/a.rs"], GRAPH, {**PER, "ws": 1, "server": 0}, per_part=EACH),
                         (["ws"], True, [1]))

    def test_no_control_in_scope_runs_the_tests_on_one_part(self):
        self.assertEqual(S.plan(["stack/docs/a.md"], GRAPH, PER, per_part=EACH), ([], False, [1]))
        self.assertEqual(S.plan(["antt/x.rs"], GRAPH, PER, per_part=EACH), ([], False, [1]))


class Browser(unittest.TestCase):
    TESTS = {"ws/test.py": {"ws"}, "docs/test.py": {"docs"}, "tls/test_b.py": {"tls", "server"}}

    def picked(self, *files, **kw):
        return S.browser_plan(files, GRAPH, self.TESTS, **kw)

    def test_a_browser_test_runs_for_its_crate_and_all_that_it_builds_on(self):
        self.assertEqual(self.picked("stack/docs/src/lib.rt"), ["docs/test.py"])
        self.assertEqual(self.picked("stack/log/src/lib.rt"), ["ws/test.py", "tls/test_b.py"])
        self.assertEqual(self.picked("stack/server/src/lib.rs"), ["tls/test_b.py"])
        self.assertEqual(self.picked("antt/src/lib.rs", "stack/README.md"), [])

    def test_a_shared_file_and_a_run_on_main_open_the_browser_for_every_test(self):
        self.assertEqual(self.picked("stack/chrome.py"), list(self.TESTS))
        self.assertEqual(self.picked(everything=True), list(self.TESTS))

    def test_a_new_control_opens_no_browser(self):
        shared = {"stack/controls.py": {"ws"}}
        self.assertEqual(self.picked("stack/controls.py", shared=shared), [])
        self.assertEqual(self.picked("stack/controls.py", "stack/docs/a.rs", shared=shared), ["docs/test.py"])

    def test_a_row_beside_a_crate_runs_that_crate_alone_and_opens_no_browser(self):
        own = "stack/log/controls.txt"
        self.assertEqual(S.scope([own], GRAPH), {"log"})
        self.assertEqual(S.scope([own, "stack/ws/src/lib.rt"], GRAPH), {"log", "ws", "server"})
        self.assertIsNone(S.scope(["stack/controls.txt"], GRAPH))
        self.assertEqual(self.picked("stack/ws/controls.txt", "stack/docs/controls.txt"), [])
        self.assertEqual(self.picked(own, "stack/docs/a.rs"), ["docs/test.py"])

    def test_the_browser_tests_are_found_by_what_they_say(self):
        texts = {"ws/test.py": "from chrome import Chrome\n", "ws/build.py": 'for folder in ["log", "nothing"]: pass\n',
                 "http/browser/test_a.py": 'subprocess.run([browser(), "--headless"])\n', "tls/test.py": "print('no page')\n",
                 "docs/tool.py": "from chrome import Chrome\n"}
        with tempfile.TemporaryDirectory() as tmp:
            for name, text in texts.items():
                (Path(tmp) / name).parent.mkdir(parents=True, exist_ok=True)
                (Path(tmp) / name).write_text(text, encoding="utf-8")
            found = S.browser_tests(Path(tmp), GRAPH)
        self.assertEqual(found, {"http/browser/test_a.py": {"http"}, "ws/test.py": {"ws", "log"}})

    def test_no_script_that_speaks_of_chrome_is_overlooked(self):
        graph = S.crates((ROOT / "stack/test.sh").read_text(encoding="utf-8"))
        found = S.browser_tests(ROOT / "stack", graph)
        for path in (ROOT / "stack").rglob("*.py"):
            name = path.relative_to(ROOT / "stack").as_posix()
            if name in ("chrome.py", "controls.py"):
                continue
            if re.search("chrome|chromium", path.read_text(encoding="utf-8"), re.I):
                self.assertIn(name, found, "name it test*.py and open Chrome with stack/chrome.py")


class Workflow(unittest.TestCase):
    def test_main_prints_the_five_outputs(self):
        out = subprocess.run([sys.executable, "-B", str(ROOT / ".github/scripts/stack_scope.py"), "--all"],
                             input="", capture_output=True, text=True, check=True).stdout
        total = len(S.load_controls(ROOT / "stack/controls.py"))
        self.assertEqual(out, f"stack_crates=\nstack_planted=\nstack_controls=true\nstack_parts={S.parts(total)}\n".replace(" ", "")
                         + "stack_browser=\n", "a browser test runs, but Rattle has no target for the browser")

    def test_no_browser_test_runs_before_rattle_builds_for_the_browser(self):
        row = {"name": S.BROWSER, "state": "waiting"}
        self.assertTrue(S.browser_waits([row, {"name": "linux-x86-64", "state": "required"}]))
        self.assertTrue(S.browser_waits([]))
        self.assertFalse(S.browser_waits([dict(row, state="required")]))

    def test_a_stack_change_must_build_and_pass_with_rattle_before_it_merges(self):
        text = (ROOT / ".github/workflows/antt.yml").read_text(encoding="utf-8")
        job = text.split("\n  stack-rattle:\n")[1].split("\n  repo:\n")[0]
        self.assertIn("needs.changes.outputs.stack == 'true'", job)
        self.assertIn("STACK_RATTLE: ${{ runner.temp }}/rattle/package\n", job)
        self.assertIn("          stack/test.sh $CRATES\n", job)
        self.assertNotIn("continue-on-error", job)
        # A new compiler, or a new way to fetch it, is tried on the stack by the pull request that brings it.
        self.assertIn(r"rattle_compiler|subjects)\.py$|\.github/rattle-compiler\.json$|rattle/bazel/harness/)')", text)
        self.assertRegex(text.split("\n  ci-ok:\n")[1], r"needs: \[.*\bstack-rattle\b.*\]")

    def test_antt_yml_feeds_the_stack_job_from_the_scope(self):
        text = (ROOT / ".github/workflows/antt.yml").read_text(encoding="utf-8")
        job = text[text.index("\n  stack:\n"):text.index("\n  repo:\n")]
        self.assertIn("part: ${{ fromJSON(needs.changes.outputs.stack_parts) }}", job)
        self.assertIn("if: needs.changes.outputs.stack_controls == 'true'", job)
        self.assertRegex(job, r'controls\.py --shard "[^"]+" \$CRATES')
        crates = re.findall(r"CRATES: \$\{\{ needs\.changes\.outputs\.(\w+) \}\}", job)
        self.assertEqual(crates, ["stack_planted", "stack_crates"], "the planted bugs, then every test in scope")
        self.assertRegex(job, r"if: \$\{\{ !cancelled\(\) && strategy\.job-index == 0 && "
                              r"needs\.changes\.outputs\.stack_browser != '' \}\}\n"
                              r"\s+env:\n\s+TESTS: \$\{\{ needs\.changes\.outputs\.stack_browser \}\}\n")
        self.assertRegex(job, r"google-chrome --version\n(\s+#.*\n)?\s+python3 -B \.github/scripts/stack_browser\.py \$TESTS")
        changes = text[text.index("\n  changes:\n"):text.index("\n  antt:\n")]
        self.assertIn("stack_browser: ${{ steps.diff.outputs.stack_browser }}", changes)
        self.assertEqual(len(re.findall(r"stack_scope\.py", changes)), 3, "outputs comment, everything(), the diff")

    def changes_job(self):
        text = (ROOT / ".github/workflows/antt.yml").read_text(encoding="utf-8")
        return text, "\n".join(line for line in text[text.index("\n  changes:\n"):text.index("\n  antt:\n")].splitlines()
                               if not line.lstrip().startswith("#"))

    def test_the_timed_run_is_whole(self):
        # What the scope step does with the input is run for real in test_ci_queue.py (WhatAPushToMainStarts).
        text, changes = self.changes_job()
        timer = (ROOT / ".github/workflows/main-whole.yml").read_text(encoding="utf-8")
        self.assertRegex(timer, r'(?m)^  schedule:\n    - cron: "\d+ \d+ \* \* \*"$')
        self.assertRegex(timer, r"(?m)^        run: gh workflow run antt\.yml --ref main -f whole=true$")
        self.assertRegex(text, r"(?m)^  workflow_dispatch:\n    inputs:\n      whole:\n(        .*\n)*        type: boolean\n        default: false$")
        self.assertIn("          WHOLE: ${{ inputs.whole }}\n", changes)
        # No other run started by hand, and no push, waits in its group and takes its place.
        group = re.search(r"(?m)^  group: antt-\$\{\{ (.+) \}\}$", text)[1]
        self.assertRegex(group, r"github\.event_name == 'push' && 'main-push' \|\| inputs\.whole && format\('\{0\}-whole', github\.ref\) \|\| github\.ref$")


if __name__ == "__main__":
    unittest.main()
