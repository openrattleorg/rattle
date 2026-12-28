# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

import json
from contextlib import redirect_stderr
from io import StringIO
import subprocess
import unittest
from unittest.mock import patch

from fresh_emitted import EXPECTED, RACE, expected_result, main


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


def outcome(status, response):
    return subprocess.CompletedProcess([], status, json.dumps(response), "")
