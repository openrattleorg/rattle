# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

import json
from contextlib import redirect_stderr
from io import StringIO
from pathlib import Path
import subprocess
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from fresh_emitted import EXPECTED, RACE, SENTINEL, MatrixFixture, expected_result, main, run_matrix


class FreshEmittedTest(unittest.TestCase):
    def test_a_clean_launch_requires_success_and_the_right_output(self):
        success = {"ok": True, "events": 9, "buffers": EXPECTED}
        self.assertTrue(expected_result("clean", outcome(0, success)))
        self.assertFalse(expected_result("clean", outcome(1, success)))
        self.assertFalse(expected_result("clean", outcome(0, {**success, "buffers": []})))
        self.assertFalse(expected_result("clean", outcome(0, {**success, "events": 8})))

    def test_an_answer_that_is_not_an_object_is_a_failed_check(self):
        for text in ("", "not JSON", "[]"):
            with self.subTest(text=text):
                self.assertFalse(expected_result("clean", subprocess.CompletedProcess([], 0, text, "")))
                self.assertFalse(expected_result("race", subprocess.CompletedProcess([], 1, text, "")))

    def test_a_race_requires_refusal_and_both_threads(self):
        refusal = {"ok": False, "error": RACE}
        self.assertTrue(expected_result("race", outcome(1, refusal)))
        self.assertFalse(expected_result("race", outcome(0, refusal)))
        self.assertFalse(expected_result("race", outcome(1, {**refusal, "error": "race at address 768"})))

    def test_an_unrecognized_instruction_is_a_failed_check(self):
        refusal = {"ok": False, "error": "unsupported instruction: mov.b64"}
        self.assertFalse(expected_result("clean", outcome(1, refusal)))
        self.assertFalse(expected_result("race", outcome(1, refusal)))

    def test_an_abi_refusal_is_not_a_race(self):
        refusal = {"ok": False, "error": "wrong parameters: expected the declared entry ABI"}
        self.assertFalse(expected_result("race", outcome(1, refusal)))

    def test_the_driver_fails_if_the_model_passes_the_planted_race(self):
        success = {"ok": True, "events": 9, "buffers": EXPECTED}
        argv = ["fresh_emitted.py", "--rattle", "unused", "--emit-ptx", "unused"]
        with patch("sys.argv", argv), patch("fresh_emitted.compile_core"), redirect_stderr(StringIO()) as errors:
            with patch("fresh_emitted.simulate", side_effect=[outcome(0, success), outcome(0, success)]):
                self.assertEqual(main(), 1)
            self.assertIn("race: unexpected verdict", errors.getvalue())

    def test_matmul_checks_products_and_planted_failures(self):
        left = ["3f800000", "40000000"]
        right = ["3f800000", "40000000", "40400000"]
        product = ["3f800000", "40000000", "40400000", "40000000", "40800000", "40c00000"]
        fixtures = (
            f"2 3 1 {','.join(left)} {','.join(right)} {','.join(product)}\n"
            "1 1 1 40000000 40400000 40c00000\n"
        )
        swapped = [product[index] for index in (0, 3, 1, 4, 2, 5)]
        verdicts = [
            outcome(0, {"ok": True, "events": 18, "buffers": [left, right, [*product, SENTINEL]]}),
            outcome(0, {"ok": True, "events": 3, "buffers": [["40000000"], ["40400000"], ["40c00000", SENTINEL]]}),
            outcome(0, {"ok": True, "events": 18, "buffers": [left, right, [*swapped, SENTINEL]]}),
            outcome(1, {"ok": False, "error": RACE}),
            outcome(1, {"ok": False, "error": "unmapped global address 788"}),
        ]
        argv = ["fresh_emitted.py", "matmul", "--rattle", "rattle", "--emit-ptx", "emit",
                "--model", "model", "--reference", "reference"]
        with (patch("sys.argv", argv), patch("fresh_emitted.compile_core"),
              patch("fresh_emitted.emit", side_effect=["clean.ptx", "swapped.ptx", "racy.ptx"]) as emit,
              patch("fresh_emitted.subprocess.check_output", return_value=fixtures) as reference,
              patch("fresh_emitted.subprocess.run", side_effect=verdicts) as model,
              patch("sys.stdout", new_callable=StringIO)):
            self.assertEqual(main(), 0)

        self.assertEqual(reference.call_args.args, ([Path("reference").resolve()],))
        self.assertGreater(reference.call_args.kwargs["timeout"], 0)
        self.assertEqual([call.args[2] for call in emit.call_args_list], ["clean", "swapped", "racy"])
        commands = [call.args[0] for call in model.call_args_list]
        self.assertEqual([command[2:4] for command in commands],
                         [[ptx, "matmul"] for ptx in ("clean.ptx", "clean.ptx", "swapped.ptx", "racy.ptx", "clean.ptx")])
        self.assertEqual(commands[0][4:], [
            "3", "4", "2048", "u64:256,u64:512,u64:768,u32:2,u32:3",
            "256:" + ",".join(left), "512:" + ",".join(right), "768:" + ",".join([SENTINEL] * 7),
        ])
        self.assertEqual(commands[-1][-1], "768:" + ",".join([SENTINEL] * 5))
        for call in model.call_args_list:
            self.assertGreater(call.kwargs["timeout"], 0)

    def test_matmul_refuses_malformed_json_and_non_objects(self):
        args = SimpleNamespace(model="model")
        fixture = MatrixFixture(1, 1, 1, ["3f800000"], ["3f800000"], ["3f800000"])
        for text, message in (("not JSON", "model output is not valid JSON"),
                              ("[]", "expected a JSON object from the model"),
                              ("null", "expected a JSON object from the model")):
            with (self.subTest(text=text), patch("sys.stdout", new_callable=StringIO),
                  patch("fresh_emitted.subprocess.run", return_value=subprocess.CompletedProcess([], 0, text, "")),
                  self.assertRaisesRegex(SystemExit, f"product: {message}")):
                run_matrix(args, Path("work"), "clean.ptx", fixture, 2, "product")


def outcome(status, response):
    return subprocess.CompletedProcess([], status, json.dumps(response), "")
