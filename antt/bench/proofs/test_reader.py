# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of antt/bench/proofs/reader.py.

The reports in fixtures/ are what AnTT wrote (README.md says how to make them again). A test that
needs a case AnTT does not produce on so small a project (a document past a budget, a term table
that AnTT cut, a contradiction) edits a copy of one of them in memory and says what it changed.

The tests through the MCP SDK's own stdio client skip where the `mcp` package is not installed."""

import asyncio
import copy
import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import reader
from reader import Refused

HERE = Path(__file__).resolve().parent
FIXTURES = HERE / "fixtures"
READER = HERE / "reader.py"
HAVE_MCP = importlib.util.find_spec("mcp") is not None

# The exit status of the antt run that wrote each report.
STATUS = {"primer": 0, "dependency": 0, "faces": 0, "swap-starter": 1, "swap-wrong": 1}


def raw(name: str) -> bytes:
    return (FIXTURES / f"{name}.json").read_bytes()


def doc(name: str) -> dict:
    return json.loads(raw(name))


def encode(document: dict) -> bytes:
    return json.dumps(document, ensure_ascii=False).encode("utf-8")


def snapshot(name: str):
    return reader.load(raw(name), STATUS[name])


def every_row(snap) -> list[dict]:
    rows, offset = [], 0
    while True:
        page = snap.diagnostics(snap.handle, offset, reader.PAGE_LIMIT)
        rows += page["entries"]
        if page["next_offset"] is None:
            return rows
        offset = page["next_offset"]


def the_row(snap, code: str) -> dict:
    (row,) = [row for row in every_row(snap) if row["code"] == code]
    return row


def wide(count: int) -> dict:
    """swap-wrong's document with `count` copies of its one error, each named and placed with
    long texts of 4-byte characters, so that a page of 25 rows is far over the response budget."""
    document = doc("swap-wrong")
    module = document["modules"][0]
    decl = module["declaration_reports"][0]
    error = decl["errors"][0]
    module["name"] = "𝓜" * 300
    decl["name"] = "𝓝" * 300
    error["kind"] = "𝓚" * 300
    error["summary"] = "𝓢" * 300
    error["span"]["file"] = "𝓕" * 300
    decl["errors"] = [copy.deepcopy(error) for _ in range(count)]
    return document


class PrimerTest(unittest.TestCase):
    """The RFC's acceptance case: docs/primer checked with holes allowed."""

    def test_summary(self):
        summary = snapshot("primer").summary()
        self.assertEqual(summary["verdict"], "accepted:with-holes")
        self.assertTrue(summary["verdict_known"])
        self.assertEqual(summary["status"], 0)
        self.assertIs(summary["trust_clean"], False)
        self.assertEqual(summary["entries"], 3)
        self.assertEqual(summary["entries_by_kind"]["goal"], 3)
        self.assertEqual(summary["goals_without_detail"], 0)
        self.assertEqual(summary["modules"], 90)
        self.assertIn("fabricated", summary["caveat"])

    def test_unit_right2_in_detail_with_unicode(self):
        snap = snapshot("primer")
        row = the_row(snap, "unit_right₂/?0")
        self.assertEqual(row["kind"], "goal")
        self.assertEqual(row["module"], "toy.Holes")
        self.assertEqual(row["preview"], "u ⊓ a ≡ a")
        self.assertEqual(
            row["location"], {"file": "docs/primer/src/Holes.antt", "line": 15, "column": 39}
        )
        detail = snap.detail(snap.handle, row["id"])
        goal = detail["native"]
        self.assertEqual(goal["goal"], {"glued": "u ⊓ a ≡ a"})
        self.assertEqual(
            [entry["name"] for entry in goal["context"]], ["A", "◌⊓◌", "𝓜", "u", "hu", "a"]
        )
        self.assertEqual(goal["context"][2]["type"], {"glued": "IsMeet A ◌⊓◌"})
        self.assertIsNone(detail["term_table"])
        # The native object is the report's own, whole.
        at = doc("primer")["modules"][87]["declaration_reports"][1]["goals"][0]
        self.assertEqual(row["pointer"], "/modules/87/declaration_reports/1/goals/0")
        self.assertEqual(goal, at)

    def test_two_pages(self):
        snap = snapshot("primer")
        first = snap.diagnostics(snap.handle, 0, 2)
        self.assertEqual([row["id"] for row in first["entries"]], [0, 1])
        self.assertEqual(first["next_offset"], 2)
        self.assertEqual(first["total"], 3)
        second = snap.diagnostics(snap.handle, first["next_offset"], 2)
        self.assertEqual([row["id"] for row in second["entries"]], [2])
        self.assertIsNone(second["next_offset"])
        whole = snap.diagnostics(snap.handle, 0, 25)["entries"]
        self.assertEqual(first["entries"] + second["entries"], whole)
        self.assertEqual(
            [row["code"] for row in whole], ["unit_right₁/?0", "unit_right₂/?0", "unit_right₃/?0"]
        )


class EntriesTest(unittest.TestCase):
    def test_strict_starter_lists_its_goal(self):
        snap = snapshot("swap-starter")
        summary = snap.summary()
        self.assertEqual(
            (summary["verdict"], summary["status"], summary["trust_clean"]),
            ("rejected:user", 1, True),
        )
        (row,) = every_row(snap)
        self.assertEqual((row["kind"], row["code"], row["preview"]), ("goal", "swap/?0", "B × A"))

    def test_refused_proof_is_retrieved(self):
        # A refusal is a valid observation: its retrieval succeeds.
        snap = snapshot("swap-wrong")
        (row,) = every_row(snap)
        self.assertEqual((row["kind"], row["code"]), ("error", "TypeMismatch"))
        detail = snap.detail(snap.handle, 0)
        self.assertEqual(detail["native"]["matter"]["code"], "type-of-a-term")
        self.assertEqual(detail["term_table"], {"listed": 2, "omitted": 0, "cut": 0})

    def test_unreachable_goal(self):
        snap = snapshot("faces")
        goal, note = every_row(snap)
        self.assertEqual((goal["kind"], goal["code"]), ("goal", "stuck/?0"))
        self.assertEqual(
            goal["preview"], "(unreachable: it stands where `i = 0 ∧ i = 1` would have to hold)"
        )
        native = snap.detail(snap.handle, goal["id"])["native"]
        self.assertIsNone(native["goal"])
        self.assertEqual(native["unreachable"], "i = 0 ∧ i = 1")
        self.assertEqual(native["context"], [])
        # The note beside it is longer than a preview: cut, and marked.
        self.assertEqual((note["kind"], note["code"]), ("note", "never-holds"))
        self.assertEqual(len(note["preview"]), reader.PREVIEW_CHARS)
        self.assertTrue(note["preview"].endswith("…"))
        self.assertEqual(note["shortened"], ["preview"])
        whole = snap.detail(snap.handle, note["id"])["native"]["message"]
        self.assertTrue(whole.startswith(note["preview"][:-1]))
        self.assertGreater(len(whole), reader.PREVIEW_CHARS)

    def test_dependency_with_counts_only(self):
        # app/src checked alone: the module `dep` is reached by import, so its hole is counted only.
        document = doc("dependency")
        (pick,) = document["modules"][0]["declaration_reports"]
        self.assertEqual((pick["name"], pick["goal_count"], "goals" in pick), ("pick", 1, False))
        snap = snapshot("dependency")
        summary = snap.summary()
        self.assertEqual(summary["goals_without_detail"], 1)
        self.assertEqual(summary["entries"], 1)
        (row,) = every_row(snap)
        self.assertEqual((row["module"], row["code"], row["preview"]), ("app", "flip/?0", "Flag"))

    def test_order_and_kinds_of_entries(self):
        # Edited: swap-wrong with a caught fault, a stop, an obligation and a note added.
        document = doc("swap-wrong")
        document["caught"] = [
            {"module": "swap", "declaration": "swap", "during": "its-own-run", "what": "a panic"}
        ]
        module = document["modules"][0]
        module["stopped"] = {"kind": "Parse", "message": "it stops here", "summary": "it stops"}
        decl = module["declaration_reports"][0]
        decl["obligations"] = [{"id": "swap/?1", "type": {"glued": "Type 0"}}]
        decl["notes"] = [{"kind": "some-note", "message": "a note"}]
        rows = every_row(reader.load(encode(document), 1))
        self.assertEqual(
            [(row["kind"], row["code"], row["preview"]) for row in rows],
            [
                ("caught", "its-own-run", "a panic"),
                ("stop", "Parse", "it stops"),
                ("error", "TypeMismatch", "expected type `B × A`, but this has type `A × B`"),
                ("obligation", "swap/?1", "Type 0"),
                ("note", "some-note", "a note"),
            ],
        )
        self.assertEqual(rows[0]["pointer"], "/caught/0")
        self.assertEqual(rows[1]["pointer"], "/modules/0/stopped")

    def test_unicode_preview_is_cut_by_characters(self):
        document = doc("swap-starter")
        goal = document["modules"][0]["declaration_reports"][0]["goals"][0]
        goal["goal"] = {"glued": "𝓜 ≡ " * 100}
        (row,) = every_row(reader.load(encode(document), 1))
        self.assertEqual(len(row["preview"]), reader.PREVIEW_CHARS)
        self.assertEqual(row["preview"], ("𝓜 ≡ " * 100)[: reader.PREVIEW_CHARS - 1] + "…")
        self.assertEqual(row["shortened"], ["preview"])


class RangeTest(unittest.TestCase):
    def test_out_of_range_ids(self):
        snap = snapshot("primer")
        for entry in (3, 10**9):
            with self.assertRaisesRegex(
                Refused, f"no entry {entry}: this snapshot has 3 entries, 0 to 2"
            ):
                snap.detail(snap.handle, entry)
        for entry in (-1, True, 1.0, "1", None):
            with self.assertRaisesRegex(Refused, "entry should be a nonnegative integer"):
                snap.detail(snap.handle, entry)

    def test_invalid_ranges(self):
        snap = snapshot("primer")
        with self.assertRaisesRegex(Refused, "offset 3 is past the last entry"):
            snap.diagnostics(snap.handle, 3, 1)
        for offset in (-1, False, 0.0):
            with self.assertRaisesRegex(Refused, "offset should be a nonnegative integer"):
                snap.diagnostics(snap.handle, offset, 1)
        for limit in (0, 26, True, 2.0):
            with self.assertRaisesRegex(Refused, "limit should be an integer from 1 to 25"):
                snap.diagnostics(snap.handle, 0, limit)

    def test_no_entries(self):
        # Edited: swap-wrong without its error.
        document = doc("swap-wrong")
        document["modules"][0]["declaration_reports"] = []
        snap = reader.load(encode(document), 1)
        self.assertEqual(snap.diagnostics(snap.handle, 0, 1)["entries"], [])
        with self.assertRaisesRegex(Refused, "offset 1 is past the last entry"):
            snap.diagnostics(snap.handle, 1, 1)
        with self.assertRaisesRegex(Refused, "there is no entry 0: this snapshot has 0 entries$"):
            snap.detail(snap.handle, 0)


class HandleTest(unittest.TestCase):
    def test_stale_handles(self):
        old, new = snapshot("primer"), snapshot("primer")
        self.assertNotEqual(old.handle, new.handle)
        self.assertNotEqual(old.summary()["snapshot"], new.summary()["snapshot"])
        for handle in (old.handle, new.handle + "x", "", None, 7, "antt-report-é"):
            with self.assertRaisesRegex(Refused, "not this reader's"):
                new.diagnostics(handle, 0, 1)
            with self.assertRaisesRegex(Refused, "not this reader's"):
                new.detail(handle, 0)
        self.assertEqual(new.detail(new.handle, 0)["snapshot"], new.handle)

    def test_input_is_read_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "report.json"
            path.write_bytes(raw("swap-wrong"))
            snap = reader.load(reader.read_report(str(path)), 1)
            path.write_bytes(raw("primer"))
            self.assertEqual(snap.summary()["verdict"], "rejected:user")
            self.assertEqual(every_row(snap)[0]["code"], "TypeMismatch")


class RefusedInputTest(unittest.TestCase):
    def test_invalid_json(self):
        primer = raw("primer")
        cases = {
            b"{": "not valid JSON",
            b"report": "not valid JSON",
            primer[: len(primer) // 2]: "not valid JSON",
            b'{"verdict": "accepted", "verdict": "rejected:user"}': "'verdict' appears twice",
            b'{"x": NaN}': "NaN is not JSON",
            b"\xff\xfe{}": "not UTF-8",
            # a Python whose JSON reader has no depth limit takes the array, and the reader then refuses it as an array
            b"[" * 100000 + b"]" * 100000: "nested too deeply|not valid JSON|the saved report should be an object, not an array",
            # the same inside an object: without a limit the document parses and lacks what a report has
            b'{"x": ' + b"[" * 100000 + b"]" * 100000 + b"}": "nested too deeply|not valid JSON|the saved report has no ",
            b'{"x": ' + b"[" * 100000: "nested too deeply|not valid JSON",
            b"[]": "the saved report should be an object, not an array",
        }
        for data, words in cases.items():
            with self.subTest(data=data[:40]), self.assertRaisesRegex(Refused, words):
                reader.load(data, 0)

    def test_a_document_that_is_deep_inside_an_object_is_never_a_crash_even_where_the_parser_takes_it(self):
        # A parser with no depth limit hands over a value 100,000 deep: the reader must refuse or accept it in a sentence, not fail.
        deep = []
        for _ in range(100000):
            deep = [deep]
        for key in ("x", "antt", "limits", "verdict", "modules"):
            report = json.loads(raw("primer"))
            report[key] = deep
            with self.subTest(key=key), mock.patch.object(reader.json, "loads", return_value=report):
                try:
                    snap = reader.load(b"{}", 0)
                except Refused as refusal:
                    self.assertNotIn("Traceback", str(refusal))
                else:
                    snap.summary()

    def test_missing_reports(self):
        for data in (b"", b" \n"):
            with self.assertRaisesRegex(Refused, "empty: antt wrote no document"):
                reader.load(data, 2)
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaisesRegex(Refused, "there is no saved report at"):
                reader.read_report(str(Path(tmp) / "absent.json"))
            with self.assertRaisesRegex(Refused, "no regular file"):
                reader.read_report(tmp)

    def test_not_a_project_document(self):
        # A file's report (`antt report FILE`) has no exit status and no libraries.
        document = doc("faces")
        for key in ("exit_status", "libraries", "modules", "trust"):
            edited = dict(document)
            del edited[key]
            with self.subTest(key=key), self.assertRaisesRegex(Refused, f"no '{key}'"):
                reader.load(encode(edited), 0)

    def test_malformed_shapes(self):
        def edited(change):
            document = doc("swap-starter")
            change(document)
            return encode(document)

        def decl(document):
            return document["modules"][0]["declaration_reports"][0]

        cases = [
            (lambda d: d.update(verdict=1), "/verdict should be a string"),
            (
                lambda d: d.update(exit_status=True),
                "/exit_status should be an integer, not a boolean",
            ),
            (lambda d: d["trust"].update(clean="yes"), "/trust/clean should be a boolean"),
            (lambda d: d.update(caught={}), "/caught should be an array"),
            (lambda d: d["modules"].append(3), "/modules/1 should be an object"),
            (
                lambda d: d["modules"][0].update(stopped="no"),
                "/modules/0/stopped should be an object",
            ),
            (lambda d: decl(d).update(goals=[1]), "/goals/0 should be an object"),
            (lambda d: decl(d).update(goal_count=0), "lists 1 goals but counts 0"),
        ]
        for change, words in cases:
            with self.subTest(words=words), self.assertRaisesRegex(Refused, words):
                reader.load(edited(change), 1)

    def test_contradictory_statuses(self):
        with self.assertRaisesRegex(
            Refused, "recorded with the report is 1, but the report says antt ended with 0"
        ):
            reader.load(raw("primer"), 1)
        with self.assertRaisesRegex(
            Refused, "recorded with the report is 0, but the report says antt ended with 1"
        ):
            reader.load(raw("swap-starter"), 0)
        passing, failing = doc("primer"), doc("swap-starter")
        for verdict in ("rejected:user", "step-limit", "no-module", "accepted:by-decree", "passed"):
            with (
                self.subTest(verdict=verdict),
                self.assertRaisesRegex(Refused, "never stands beside a passing status"),
            ):
                reader.load(encode(dict(passing, verdict=verdict)), 0)
        for verdict in ("accepted", "accepted:with-holes", "accepted:by-decree"):
            with (
                self.subTest(verdict=verdict),
                self.assertRaisesRegex(Refused, "and yet the verdict"),
            ):
                reader.load(encode(dict(failing, verdict=verdict)), 1)
        with self.assertRaisesRegex(Refused, "ends with 0, 1, 2 or 3"):
            reader.load(encode(dict(failing, exit_status=7)), 7)
        for status in (True, -1, 256, "1"):
            with (
                self.subTest(status=status),
                self.assertRaisesRegex(Refused, "integer from 0 to 255"),
            ):
                reader.load(raw("swap-starter"), status)

    def test_unknown_verdict_never_passes(self):
        summary = reader.load(
            encode(dict(doc("swap-starter"), verdict="out-of-patience")), 1
        ).summary()
        self.assertEqual(
            (summary["verdict"], summary["verdict_known"], summary["status"]),
            ("out-of-patience", False, 1),
        )
        long = reader.load(encode(dict(doc("swap-starter"), verdict="w" * 1000)), 1).summary()
        self.assertEqual(
            (len(long["verdict"]), long["verdict_shortened"]), (reader.PREVIEW_CHARS, True)
        )


class BudgetTest(unittest.TestCase):
    def test_input_budget(self):
        primer = raw("primer")
        padded = primer + b" " * (reader.INPUT_BUDGET - len(primer))
        self.assertEqual(reader.load(padded, 0).summary()["entries"], 3)
        with self.assertRaisesRegex(Refused, "over the 16777216-byte input budget"):
            reader.load(padded + b" ", 0)

    def test_read_report_stops_past_the_budget(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "big.json"
            path.write_bytes(b" " * (reader.INPUT_BUDGET + 100))
            data = reader.read_report(str(path))
            self.assertEqual(len(data), reader.INPUT_BUDGET + 1)
            with self.assertRaisesRegex(Refused, "input budget"):
                reader.load(data, 0)

    def test_pages_stay_within_the_response_budget(self):
        snap = reader.load(encode(wide(60)), 1)
        page = snap.diagnostics(snap.handle, 0, 25)
        rows = page["entries"]
        self.assertLess(len(rows), 25)
        self.assertLessEqual(reader._size(page), reader.RESPONSE_BUDGET)
        self.assertEqual(page["next_offset"], len(rows))
        for row in rows:
            self.assertEqual(
                set(row["shortened"]), {"code", "module", "declaration", "location", "preview"}
            )
            self.assertEqual(len(row["preview"]), reader.PREVIEW_CHARS)
            self.assertEqual(len(row["location"]["file"]), reader.PREVIEW_CHARS)
        # Walking every page lists each entry once, in order, each page within the budget.
        seen, offset = [], 0
        while offset is not None:
            page = snap.diagnostics(snap.handle, offset, 25)
            self.assertLessEqual(reader._size(page), reader.RESPONSE_BUDGET)
            seen += [row["id"] for row in page["entries"]]
            offset = page["next_offset"]
        self.assertEqual(seen, list(range(60)))

    def test_oversized_detail_is_a_refusal(self):
        # Edited: swap-wrong's error with a message of 70,000 characters.
        document = doc("swap-wrong")
        document["modules"][0]["declaration_reports"][0]["errors"][0]["message"] = "m" * 70000
        snap = reader.load(encode(document), 1)
        with self.assertRaises(Refused) as refused:
            snap.detail(snap.handle, 0)
        words = str(refused.exception)
        self.assertRegex(words, r"entry 0 \(error\) takes \d+ bytes, over the 65536-byte budget")
        self.assertIn("none of it is sent", words)
        self.assertIn("Its term table lists 2 terms: 0 left out by antt for size, 0 cut.", words)
        self.assertIn("/modules/0/declaration_reports/0/errors/0", words)
        self.assertIn("jq '.modules[0].declaration_reports[0].errors[0]' REPORT.json", words)
        # The list still shows it, shortened.
        (row,) = every_row(snap)
        self.assertEqual(row["shortened"], [])
        self.assertEqual(
            row["preview"], document["modules"][0]["declaration_reports"][0]["errors"][0]["summary"]
        )

    def test_refusal_that_omits_values(self):
        # Edited: swap-wrong's error as AnTT writes one whose term table ran out of room: a term cut
        # to its beginning, one listed with an empty text so that the count holds, and a value of the
        # matter that AnTT did not write out (s7 §7.2).
        document = doc("swap-wrong")
        error = document["modules"][0]["declaration_reports"][0]["errors"][0]
        error["terms"] = [
            {"in": "finding", "text": "B × A"},
            {"in": "finding", "text": "A × ", "cut": True},
            {"in": "matter", "text": ""},
        ]
        error["matter"]["reason"] = [{"not_written": "too-many-steps"}, {"term": 2}, {"term": None}]
        snap = reader.load(encode(document), 1)
        detail = snap.detail(snap.handle, 0)
        self.assertEqual(detail["native"], error)
        self.assertEqual(detail["term_table"], {"listed": 3, "omitted": 1, "cut": 1})
        # Past the budget, the refusal still gives the counts.
        error["terms"] = [{"in": "finding", "text": "x" * 16384, "cut": True}] * 4 + [
            {"in": "finding", "text": ""}
        ] * 2
        snap = reader.load(encode(document), 1)
        with self.assertRaisesRegex(Refused, "lists 6 terms: 2 left out by antt for size, 4 cut"):
            snap.detail(snap.handle, 0)


def run_reader(
    *args: str, executable: str = sys.executable, flags=("-B",)
) -> subprocess.CompletedProcess:
    return subprocess.run(
        [executable, *flags, str(READER), *args],
        check=False,
        capture_output=True,
        timeout=120,
        stdin=subprocess.DEVNULL,
    )


class CommandLineTest(unittest.TestCase):
    """Refusals at startup: before any protocol, with nothing on standard output."""

    def assert_refused(self, done, words):
        self.assertEqual(done.returncode, 2)
        self.assertEqual(done.stdout, b"")
        self.assertIn(words, done.stderr.decode())

    def test_refusals(self):
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad.json"
            bad.write_bytes(b"{")
            empty = Path(tmp) / "empty.json"
            empty.write_bytes(b"")
            self.assert_refused(
                run_reader("--status", "0", str(Path(tmp) / "absent.json")), "no saved report at"
            )
            self.assert_refused(run_reader("--status", "0", str(bad)), "not valid JSON")
            self.assert_refused(
                run_reader("--status", "2", str(empty)), "empty: antt wrote no document"
            )
            self.assert_refused(
                run_reader("--status", "1", str(FIXTURES / "primer.json")), "contradict"
            )
        self.assert_refused(run_reader(str(FIXTURES / "primer.json")), "--status")

    def test_help_goes_to_standard_error(self):
        done = run_reader("--help")
        self.assertEqual((done.returncode, done.stdout), (0, b""))
        self.assertIn(b"--status", done.stderr)

    def test_without_the_sdk(self):
        # -S leaves site-packages out, so `mcp` cannot be imported whether or not it is installed.
        done = run_reader("--status", "0", str(FIXTURES / "primer.json"), flags=("-B", "-S"))
        self.assert_refused(done, f"the MCP SDK is not installed; install mcp=={reader.TESTED_MCP}")


def tool_text(result) -> str:
    return "".join(block.text for block in result.content)


@unittest.skipUnless(HAVE_MCP, "the MCP SDK (`mcp`) is not installed: README.md says how")
class StdioClientTest(unittest.IsolatedAsyncioTestCase):
    """The reader as a client sees it: a subprocess on stdio, through the SDK's own client."""

    async def asyncSetUp(self):
        # (the test loop runs in debug mode, which warns of each slow step: starting a process is one)
        asyncio.get_running_loop().slow_callback_duration = 10

    def connect(self, report: Path, status: int):
        from mcp import Client
        from mcp.client.stdio import StdioServerParameters

        params = StdioServerParameters(
            command=sys.executable, args=["-B", str(READER), "--status", str(status), str(report)]
        )
        return Client(params)

    async def call(self, client, tool: str, arguments: dict):
        result = await client.call_tool(tool, arguments)
        if not result.is_error:
            self.assertLessEqual(reader._size(result.structured_content), reader.RESPONSE_BUDGET)
        return result

    async def test_three_read_only_tools_that_take_no_path(self):
        async with self.connect(FIXTURES / "primer.json", 0) as client:
            tools = {tool.name: tool for tool in (await client.list_tools()).tools}
        self.assertEqual(set(tools), {"summary", "diagnostics", "detail"})
        inputs = {
            name: set(tool.input_schema.get("properties", {})) for name, tool in tools.items()
        }
        self.assertEqual(
            inputs,
            {
                "summary": set(),
                "diagnostics": {"snapshot", "offset", "limit"},
                "detail": {"snapshot", "entry"},
            },
        )
        limit = tools["diagnostics"].input_schema["properties"]["limit"]
        self.assertEqual((limit["type"], limit["minimum"], limit["maximum"]), ("integer", 1, 25))
        for tool in tools.values():
            self.assertTrue(tool.annotations.read_only_hint)
            self.assertFalse(tool.annotations.open_world_hint)
            self.assertIsNotNone(tool.output_schema)

    async def test_primer_session(self):
        async with self.connect(FIXTURES / "primer.json", 0) as client:
            summary = (await self.call(client, "summary", {})).structured_content
            self.assertEqual(
                (summary["verdict"], summary["status"], summary["entries"]),
                ("accepted:with-holes", 0, 3),
            )
            handle = summary["snapshot"]
            first = (
                await self.call(
                    client, "diagnostics", {"snapshot": handle, "offset": 0, "limit": 2}
                )
            ).structured_content
            second = (
                await self.call(
                    client, "diagnostics", {"snapshot": handle, "offset": 2, "limit": 2}
                )
            ).structured_content
            self.assertEqual((first["next_offset"], second["next_offset"]), (2, None))
            (row,) = [
                row
                for row in first["entries"] + second["entries"]
                if row["code"] == "unit_right₂/?0"
            ]
            result = await self.call(client, "detail", {"snapshot": handle, "entry": row["id"]})
            self.assertFalse(result.is_error)
            goal = result.structured_content["native"]
            self.assertEqual(goal["goal"]["glued"], "u ⊓ a ≡ a")
            self.assertEqual(len(goal["context"]), 6)
            self.assertEqual(goal["context"][2]["name"], "𝓜")
            # The text block says the same, for a client that reads only that.
            self.assertEqual(json.loads(tool_text(result)), result.structured_content)

    async def test_stale_handle_from_another_run(self):
        async with self.connect(FIXTURES / "primer.json", 0) as old:
            stale = (await self.call(old, "summary", {})).structured_content["snapshot"]
        async with self.connect(FIXTURES / "primer.json", 0) as new:
            fresh = (await self.call(new, "summary", {})).structured_content["snapshot"]
            self.assertNotEqual(stale, fresh)
            for tool, arguments in (
                ("diagnostics", {"offset": 0, "limit": 1}),
                ("detail", {"entry": 0}),
            ):
                result = await self.call(new, tool, {"snapshot": stale, **arguments})
                self.assertTrue(result.is_error)
                self.assertIn("not this reader's", tool_text(result))

    async def test_invalid_ranges_and_unknown_arguments(self):
        async with self.connect(FIXTURES / "primer.json", 0) as client:
            handle = (await self.call(client, "summary", {})).structured_content["snapshot"]
            refused = [
                (
                    "diagnostics",
                    {"snapshot": handle, "offset": 0, "limit": 26},
                    "less than or equal to 25",
                ),
                (
                    "diagnostics",
                    {"snapshot": handle, "offset": 0, "limit": 0},
                    "greater than or equal to 1",
                ),
                (
                    "diagnostics",
                    {"snapshot": handle, "offset": -1, "limit": 1},
                    "greater than or equal to 0",
                ),
                ("diagnostics", {"snapshot": handle, "offset": True, "limit": 1}, "valid integer"),
                (
                    "diagnostics",
                    {"snapshot": handle, "offset": 3, "limit": 1},
                    "past the last entry",
                ),
                ("detail", {"snapshot": handle, "entry": 3}, "no entry 3"),
                (
                    "detail",
                    {"snapshot": handle, "entry": 0, "path": "/etc/passwd"},
                    "takes no 'path'",
                ),
                ("summary", {"command": "antt check ."}, "takes no 'command'"),
            ]
            for tool, arguments, words in refused:
                with self.subTest(tool=tool, arguments=arguments):
                    result = await self.call(client, tool, arguments)
                    self.assertTrue(result.is_error)
                    self.assertIn(words, tool_text(result))

    async def test_output_limits_and_refused_proof(self):
        with tempfile.TemporaryDirectory() as tmp:
            report = Path(tmp) / "wide.json"
            document = wide(60)
            document["modules"][0]["declaration_reports"][0]["errors"][5]["message"] = "m" * 70000
            report.write_bytes(encode(document))
            async with self.connect(report, 1) as client:
                handle = (await self.call(client, "summary", {})).structured_content["snapshot"]
                page = (
                    await self.call(
                        client, "diagnostics", {"snapshot": handle, "offset": 0, "limit": 25}
                    )
                ).structured_content
                self.assertLess(len(page["entries"]), 25)
                self.assertEqual(page["next_offset"], len(page["entries"]))
                big = await self.call(client, "detail", {"snapshot": handle, "entry": 5})
                self.assertTrue(big.is_error)
                self.assertIn("over the 65536-byte budget", tool_text(big))
                self.assertIn("jq '.modules[0].declaration_reports[0].errors[5]'", tool_text(big))
                small = await self.call(client, "detail", {"snapshot": handle, "entry": 4})
                self.assertFalse(small.is_error)
                self.assertEqual(
                    small.structured_content["native"]["matter"]["code"], "type-of-a-term"
                )

    def test_only_protocol_on_standard_output(self):
        from mcp_types.version import LATEST_HANDSHAKE_VERSION

        process = subprocess.Popen(
            [sys.executable, "-B", str(READER), "--status", "1", str(FIXTURES / "swap-wrong.json")],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        lines = []

        def send(message):
            process.stdin.write(json.dumps(message).encode() + b"\n")
            process.stdin.flush()

        def answer():
            line = process.stdout.readline()
            lines.append(line)
            return json.loads(line)

        try:
            send(
                {
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "initialize",
                    "params": {
                        "protocolVersion": LATEST_HANDSHAKE_VERSION,
                        "capabilities": {},
                        "clientInfo": {"name": "test_reader", "version": "0"},
                    },
                }
            )
            self.assertIn("result", answer())
            send({"jsonrpc": "2.0", "method": "notifications/initialized"})
            send(
                {
                    "jsonrpc": "2.0",
                    "id": 2,
                    "method": "tools/call",
                    "params": {"name": "summary", "arguments": {}},
                }
            )
            handle = answer()["result"]["structuredContent"]["snapshot"]
            send(
                {
                    "jsonrpc": "2.0",
                    "id": 3,
                    "method": "tools/call",
                    "params": {"name": "detail", "arguments": {"snapshot": handle, "entry": 0}},
                }
            )
            self.assertEqual(
                answer()["result"]["structuredContent"]["native"]["kind"], "TypeMismatch"
            )
        finally:
            process.stdin.close()
            rest = process.stdout.read()
            process.stdout.close()
            process.stderr.close()
            process.wait(timeout=60)
        self.assertEqual(process.returncode, 0)
        for line in lines + rest.splitlines():
            self.assertEqual(json.loads(line)["jsonrpc"], "2.0")


if __name__ == "__main__":
    unittest.main()
