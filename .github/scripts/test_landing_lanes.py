"""antt/devloop.sh: a lane fails when any of its steps fails, one lane at a time or all at once."""
import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / "antt/devloop.sh"
LANES = """
passes() { echo first; true; echo last; }
fails_midway() { echo first; false; echo last; }
fails_at_the_end() { echo first; return 7; }
"""


def new_enough_bash():
    bash = shutil.which("bash")
    said = subprocess.run([bash, "--version"], capture_output=True, text=True).stdout if bash else ""
    version = re.search(r"version (\d+)\.", said)
    return bool(version) and int(version[1]) >= 4


def function(name):
    """The text of one of devloop.sh's functions, as it stands there."""
    found = re.search(rf"^{name}\(\) \{{\n.*?^\}}\n", SCRIPT.read_text(encoding="utf-8"), re.M | re.S)
    assert found, f"devloop.sh has no function {name}"
    return found[0]


@unittest.skipUnless(new_enough_bash(), "devloop.sh needs bash 4")
class LandingLanes(unittest.TestCase):
    def run_lane(self, step, serial):
        with tempfile.TemporaryDirectory() as folder:
            script = "\n".join([
                "set -euo pipefail", "declare -A LANE_PID=()", "declare -A LANE_STATUS=()",
                function("lane"), function("join"), LANES,
                f"lane one {step}", "echo started", "join one", "echo went on"])
            env = dict(os.environ, ISOLATED=folder, DEVLOOP_SERIAL="1" if serial else "")
            return subprocess.run(["bash", "-c", script], env=env, capture_output=True, text=True, timeout=60)

    def test_a_lane_whose_steps_pass_lets_the_gate_go_on(self):
        for serial in (True, False):
            with self.subTest(serial=serial):
                done = self.run_lane("passes", serial)
                self.assertEqual((done.returncode, done.stdout), (0, "started\nfirst\nlast\nwent on\n"), done.stderr)

    def test_a_step_that_fails_midway_fails_the_gate(self):
        for serial in (True, False):
            with self.subTest(serial=serial):
                done = self.run_lane("fails_midway", serial)
                self.assertEqual(done.returncode, 1, done.stdout)
                self.assertIn("the step above failed (lane one, status 1)", done.stdout)
                self.assertNotIn("last", done.stdout)
                self.assertNotIn("went on", done.stdout)

    def test_the_lanes_own_status_is_kept(self):
        for serial in (True, False):
            with self.subTest(serial=serial):
                self.assertEqual(self.run_lane("fails_at_the_end", serial).returncode, 7)


if __name__ == "__main__":
    unittest.main()
