# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of bench.py and of its workloads, with no Rattle compiler: a script stands for it. The workflow codegen-bench runs them.

    python3 -B -m unittest discover -s rattle/tests/codegen_bench
"""

import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import bench

MASK = (1 << 64) - 1

# Stands for the compiler: writes a program that prints the time and the checksum that the test asks for.
COMPILER = """#!%s
import json, os, sys
words = sys.argv[1:]
name, output = words[words.index("--crate-name") + 1], words[words.index("--output") + 1]
plan = json.loads(os.environ["FAKE_PLAN"])
if name not in plan:
    sys.exit("error: no " + name)
with open(output, "w") as f:
    f.write("#!/bin/sh\\necho '%%s'\\n" %% plan[name])
os.chmod(output, 0o755)
"""


@unittest.skipIf(sys.platform == "win32", "the stand-in programs are shell scripts")
class HarnessTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)
        (self.dir / "std").mkdir()
        (self.dir / "std" / "std.rti").write_text("")
        (self.dir / "rattle").write_text(COMPILER % sys.executable)
        (self.dir / "rattle").chmod(0o755)
        self.saved = self.dir / "saved.json"

    def bench(self, plan, *argv, code=0):
        lines = {}
        for name, (ns, sum_) in plan.items():
            _, turns, operations, expected, _, _ = bench.WORKLOADS[name]
            lines[name] = "%d %s" % (ns * turns * operations, expected if sum_ is None else sum_)
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.dict(os.environ, FAKE_PLAN=json.dumps(lines)), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            got = bench.main([str(self.dir), "--samples", "5", *argv])
        self.assertEqual(got, code, out.getvalue() + err.getvalue())
        return out.getvalue(), err.getvalue()

    def test_a_result_is_saved_and_the_same_one_is_no_regression(self):
        plan = {name: (100, None) for name in bench.WORKLOADS}
        self.bench(plan, "--save", str(self.saved), "--compiler", "one")
        saved = json.loads(self.saved.read_text())
        self.assertEqual(list(saved["workloads"]), list(bench.WORKLOADS))
        self.assertEqual(saved["workloads"]["router"], {"median": 100.0, "low": 100.0, "high": 100.0})
        self.assertEqual((saved["samples"], saved["compiler"], saved["flags"]),
                         (5, "one", ["--unproved", "-O3"]))
        out, _ = self.bench(plan, "--baseline", str(self.saved))
        self.assertEqual(out.count("+0.0%, same"), len(bench.WORKLOADS))

    def test_a_slower_workload_fails_and_is_named(self):
        self.bench({"router": (100, None), "scalar": (100, None)}, "router", "scalar",
                   "--save", str(self.saved))
        out, err = self.bench({"router": (120, None), "scalar": (80, None)}, "router", "scalar",
                              "--baseline", str(self.saved), code=1)
        self.assertIn("+20.0%, slower", out)
        self.assertIn("-20.0%, faster", out)
        self.assertIn("slower than the baseline: router\n", err)
        self.bench({"router": (120, None)}, "router", "--baseline", str(self.saved),
                   "--threshold", "25")

    def test_a_baseline_of_another_machine_is_not_compared(self):
        self.bench({"router": (100, None)}, "router", "--save", str(self.saved))
        for key, value in (("machine", "another"), ("system", "Another x"), ("flags", ["-O0"])):
            with self.subTest(key=key):
                data = json.loads(self.saved.read_text())
                data[key] = value
                other = self.dir / "other.json"
                other.write_text(json.dumps(data))
                out, _ = self.bench({"router": (900, None)}, "router", "--baseline", str(other))
                self.assertIn("nothing is compared", out)
                self.assertIn("not compared", out)

    def test_no_measurement_is_status_2_and_not_a_pass(self):
        _, err = self.bench({"router": (100, 7)}, "router", code=2)
        self.assertIn("gave the checksum 7", err)
        _, err = self.bench({"router": (100, "x y")}, "router", code=2)
        self.assertIn("not its time and checksum", err)
        _, err = self.bench({}, "router", code=2)
        self.assertIn("the build of router ended with status 1\nerror: no router", err)
        self.saved.write_text('{"format": 1, "machine": "x", "workloads": {"router": {}}}')
        _, err = self.bench({"router": (1, None)}, "router", "--baseline", str(self.saved), code=2)
        self.assertIn("is not a baseline", err)
        (self.dir / "std" / "std.rti").unlink()
        _, err = self.bench({"router": (1, None)}, "router", code=2)
        self.assertIn("has no std/std.rti", err)

    def test_the_first_round_is_thrown_away_and_the_order_changes(self):
        asked = []

        def sample(program, name):
            asked.append(name)
            return 1000.0 if asked.count(name) == 1 else 1.0

        with mock.patch.object(bench, "sample", sample):
            times = bench.measure({"a": 0, "b": 0, "c": 0}, 8, 1)
        self.assertEqual(times, {name: [1.0] * 8 for name in "abc"})
        rounds = [tuple(asked[i:i + 3]) for i in range(0, len(asked), 3)]
        self.assertTrue(all(sorted(it) == ["a", "b", "c"] for it in rounds))
        self.assertGreater(len(set(rounds)), 1)


class CompareTests(unittest.TestCase):
    def test_a_move_within_the_spread_is_inconclusive(self):
        old = {"median": 100, "low": 90, "high": 112}
        for new, verdict in (({"median": 109, "low": 108, "high": 110}, "same"),
                             ({"median": 120, "low": 111, "high": 130}, "inconclusive"),
                             ({"median": 120, "low": 113, "high": 130}, "slower"),
                             ({"median": 85, "low": 80, "high": 95}, "inconclusive"),
                             ({"median": 85, "low": 80, "high": 89}, "faster")):
            with self.subTest(new=new):
                self.assertEqual(bench.compare(new, old, 10)[1], verdict)

    def test_the_summary_is_the_median_and_the_middle_half(self):
        self.assertEqual(bench.summary([5, 1, 3, 2, 4]), {"median": 3, "low": 2, "high": 4})


class WorkloadTests(unittest.TestCase):
    def test_the_checksum_of_zlib_is_that_of_its_text(self):
        length, turns = 65536, bench.WORKLOADS["zlib"][1]
        state, text = 1, bytearray()
        while len(text) < length:
            state = (state * 1103515245 + 12345) & 0xFFFFFFFF
            draw = state >> 16
            text.append(32 if draw % 6 == 0 else 97 + draw // 6 % 12)
        total = 0
        for turn in range(turns):
            text[turn * 101 % length] = 65 + turn % 26
            for i in range(64):
                total = (total * 31 + text[(turn + i * 1021) % length]) & MASK
        self.assertEqual(total, bench.WORKLOADS["zlib"][3])

    def test_every_crate_comes_after_the_ones_that_it_needs(self):
        order = bench.crate_order(bench.WORKLOADS["zlib"][5])
        self.assertIn("//examples/zlib/deflate:deflate", order)
        for at, label in enumerate(order):
            folder = label[2:].partition(":")[0]
            self.assertTrue((bench.RATTLE / folder / "src" / "lib.rt").is_file(), label)
            for dep in bench.crate_deps(label):
                self.assertIn(dep, order[:at])

    def test_the_default_variant_of_the_codec_is_the_one_that_is_built(self):
        build = (bench.RATTLE / "examples" / "zlib" / "BUILD.bazel").read_text(encoding="utf-8")
        for label in bench.ALIASES.values():
            self.assertIn('"//conditions:default": "%s"' % label, build)


if __name__ == "__main__":
    unittest.main()
