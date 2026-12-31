"""model_hardware.py: a model passes only when the processor agrees with it and a planted error is found."""
import hashlib
import io
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import model_hardware as m


class Judge(unittest.TestCase):
    CLEAN = (0, "34 instructions compared")
    FOUND = (1, "DIFFERS  subsReg in 3 of 2000, first subsReg-7: nzcv")

    def judge(self, clean, planted):
        return m.judge("arm64", clean, planted, m.MODELS["arm64"][3])

    def test_agreement_and_a_found_error_pass(self):
        self.assertEqual(self.judge(self.CLEAN, self.FOUND), [])

    def test_each_model_has_its_own_place(self):
        found = {"x86": "DIFFERS  baseline ShiftImm Sar [49c1ff01] in 1 of 32, first at input 0: flags",
                 "arm64": self.FOUND[1]}
        for name, (*_, seen) in m.MODELS.items():
            self.assertEqual([other for other, line in found.items() if seen.search(line)], [name])

    def test_a_difference_fails(self):
        self.assertIn("differs from this processor", self.judge(self.FOUND, self.FOUND)[0])

    def test_an_error_that_is_not_found_fails(self):
        self.assertIn("did not find", self.judge(self.CLEAN, self.CLEAN)[0])

    def test_an_error_found_in_the_wrong_place_fails(self):
        self.assertIn("did not find", self.judge(self.CLEAN, (1, "DIFFERS  movZ in 1 of 2000"))[0])

    def test_a_comparison_that_crashes_finds_nothing(self):
        self.assertIn("did not find", self.judge(self.CLEAN, (134, self.FOUND[1]))[0])


@unittest.skipUnless((m.ROOT / "arm64-model").exists(), "ci_controls.py runs a copy of .github/ alone")
class Sources(unittest.TestCase):
    def test_every_plant_finds_its_line_once(self):
        for name, (_, _, (file, old, new), _) in m.MODELS.items():
            text = (m.ROOT / file).read_text(encoding="utf-8")
            self.assertNotEqual(m.plant(text, old, new), text, name)


class Arm64Generator(unittest.TestCase):
    def test_generate_only_uses_the_recorder_count_without_running_the_model(self):
        with mock.patch.object(m, "generate_arm64") as generate, mock.patch.object(m, "check") as compare:
            self.assertEqual(m.main(["arm64", "--generate", "inputs", "--compiler", "compiler"]), 0)
            generate.assert_called_once_with(Path("compiler"), 2000, Path("inputs"))
            compare.assert_not_called()

    def test_cannot_overwrite_the_inputs_to_be_recorded(self):
        with mock.patch("sys.stderr", new=io.StringIO()), self.assertRaises(SystemExit) as error:
            m.main(["arm64", "--generate", "inputs", "--compiler", "compiler", "--from-file", "inputs"])
        self.assertEqual(error.exception.code, 2)

    @mock.patch.object(m, "check", return_value=[])
    def test_from_file_cannot_be_a_recorder_output(self, check):
        for name in ("record", "records"):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp:
                work = Path(tmp)
                output = work / name
                output.write_bytes(b"keep these cases")
                hardlink = work / "hardlink"
                hardlink.hardlink_to(output)
                paths = [output, hardlink]
                if os.name == "posix":
                    symlink = work / "symlink"
                    symlink.symlink_to(output)
                    paths.append(symlink)
                for source in paths:
                    with mock.patch("sys.stderr", new=io.StringIO()), self.assertRaises(SystemExit) as error:
                        m.main(["arm64", "--from-file", str(source), "--work", tmp])
                    self.assertEqual(error.exception.code, 2)
                    check.assert_not_called()
                    self.assertEqual(output.read_bytes(), b"keep these cases")

    def test_a_file_named_dash_does_not_select_standard_input(self):
        with mock.patch.object(m, "run") as run:
            m.arm64(Path("work"), Path("-"))
        run.assert_called_with([Path("work/record"), Path.cwd() / "-", Path("work/records")])

    @unittest.skipUnless("RATTLE_HARDWARE_COMPILER" in os.environ, "model-hardware supplies the pinned compiler")
    def test_each_form_matches_the_previous_generator(self):
        # The old test compared case 5 of each form to itself. Check all six cases against
        # the Python output at 38a9fd54a26d with COUNT=6, including register order.
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / "inputs"
            m.generate_arm64(Path(os.environ["RATTLE_HARDWARE_COMPILER"]), 6, output)
            data = output.read_bytes()
        rows = data.splitlines()
        self.assertEqual(len(rows), 162 * 6)
        for row in rows:
            self.assertEqual(len(row.split(b"\t")), 7, row)
        self.assertEqual(hashlib.sha256(data).hexdigest(),
                         "6f083303977faabf4153437242bcb016c4222408a7d878b7278bf714b9d4f89c")


if __name__ == "__main__":
    unittest.main()
