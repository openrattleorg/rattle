# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Unit tests for antt/bench/proofs/exercise.py."""

from pathlib import Path
import tempfile
import unittest

import exercise


PROJECT_JSON = b'{"name": "trial", "mounts": {}}\n'
STARTER_LIB = (
    "-- Starter with Unicode signature\n"
    "swap : {A B : Type 0} → A × B → B × A\n"
    "swap p = ?answer\n"
).encode("utf-8")


def write_starter(
    root: Path,
    *,
    project_bytes: bytes | None = PROJECT_JSON,
    lib_bytes: bytes | None = STARTER_LIB,
    extra_files: dict[str, bytes] | None = None,
) -> Path:
    root.mkdir(parents=True, exist_ok=True)
    if project_bytes is not None:
        (root / "antt-project.json").write_bytes(project_bytes)
    if lib_bytes is not None:
        lib_path = root / "src" / "Lib.antt"
        lib_path.parent.mkdir(parents=True, exist_ok=True)
        lib_path.write_bytes(lib_bytes)
    if extra_files:
        for rel, data in extra_files.items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    return root


def relative_files(root: Path) -> set[str]:
    return {
        path.relative_to(root).as_posix()
        for path in root.rglob("*")
        if path.is_file()
    }


class PrepareExerciseTest(unittest.TestCase):
    def test_none_leaves_starter_intact_and_writes_only_two_files(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = write_starter(
                root / "starter",
                extra_files={
                    "README.md": b"do not copy\n",
                    "src/Extra.antt": b"extra = x\n",
                    ".antt-cache/entry": b"cached",
                },
            )
            dst = root / "trial"
            dst.mkdir()

            exercise.prepare(src, dst, None)

            self.assertEqual(relative_files(dst), {"antt-project.json", "src/Lib.antt"})
            self.assertEqual((dst / "antt-project.json").read_bytes(), PROJECT_JSON)
            self.assertEqual((dst / "src" / "Lib.antt").read_bytes(), STARTER_LIB)
            self.assertEqual((src / "src" / "Lib.antt").read_bytes(), STARTER_LIB)

    def test_valid_simple_terms_preserve_surrounding_bytes(self) -> None:
        valid_terms = [
            "x",
            "x'",
            "apply_pair",
            "x_1",
            "g (f x)",
            "(p.1, p.0)",
            "(p.1 , p.0)",
            "(x, x)",
            "p.0 p.1",
            "(p.0) (p.1)",
            "(p.0).1",
            "p.0.1",
            "((p.1, p.0))",
            "(f x, g (h y))",
            "(a, b, c)",
            "f (x, y)",
            "(x, y).0",
            " x ",
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = write_starter(root / "starter")
            before, after = STARTER_LIB.split(b"?answer", 1)

            for index, term in enumerate(valid_terms):
                with self.subTest(term=term):
                    dst = root / f"trial_{index}"
                    dst.mkdir()
                    exercise.prepare(src, dst, term)

                    self.assertEqual(
                        relative_files(dst), {"antt-project.json", "src/Lib.antt"}
                    )
                    self.assertEqual(
                        (dst / "antt-project.json").read_bytes(), PROJECT_JSON
                    )
                    self.assertEqual(
                        (dst / "src" / "Lib.antt").read_bytes(),
                        before + term.encode("utf-8") + after,
                    )
            self.assertEqual((src / "src" / "Lib.antt").read_bytes(), STARTER_LIB)

    def test_preserves_crlf_line_endings_outside_marker(self) -> None:
        crlf_lib = (
            "id : {A : Type 0} → A → A\r\n"
            "id x = ?answer\r\n"
        ).encode("utf-8")
        crlf_project = b'{"name": "crlf"}\r\n'
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = write_starter(
                root / "starter", project_bytes=crlf_project, lib_bytes=crlf_lib
            )
            dst = root / "trial"
            dst.mkdir()

            exercise.prepare(src, dst, "x")

            self.assertEqual((dst / "antt-project.json").read_bytes(), crlf_project)
            self.assertEqual(
                (dst / "src" / "Lib.antt").read_bytes(),
                crlf_lib.replace(b"?answer", b"x"),
            )

    def test_rejects_malformed_or_disallowed_candidates_without_writing(self) -> None:
        bad_terms: list[object] = [
            "",
            "   ",
            "x\ny = y",
            "x\ry",
            "x\n",
            "x\ty",
            "x\x00y",
            "x\x1fy",
            "x\x7fy",
            "x\u2028y",
            "x\u2029y",
            "x\u00a0y",
            "x -- comment",
            "-- comment",
            "x {- comment -}",
            "{- comment -} x",
            "?",
            "?answer",
            "?h",
            "f ?h",
            "{! x !}",
            "_",
            "f _",
            "x where y = x",
            "x where",
            "axiom bad",
            "data T",
            "record R",
            "pub x",
            "use Foo",
            "mod M",
            "let x",
            "do x",
            "elim x",
            "unfolding f",
            "abbrev f",
            "Type",
            "x = y",
            "x : A",
            "x; y",
            "λ x. x",
            "x → y",
            "x × y",
            "0",
            "1",
            "()",
            "( )",
            "(",
            ")",
            "(x",
            "x)",
            ")(",
            "(x))",
            "((x)",
            ",",
            "x, y",
            "(, x)",
            "(x,)",
            "(x, )",
            "(x, , y)",
            ".0",
            ".1",
            "p.",
            "p .0",
            "p .1",
            "(.0)",
            "(x, .0)",
            "p.2",
            "p.01",
            "p.0x",
            "p.foo",
            "p..0",
            "p.0.",
            "p-0",
            '"str"',
            123,
            b"x",
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = write_starter(root / "starter")

            for index, bad in enumerate(bad_terms):
                with self.subTest(term=bad):
                    dst = root / f"bad_{index}"
                    dst.mkdir()
                    with self.assertRaises(ValueError):
                        exercise.prepare(src, dst, bad)  # type: ignore[arg-type]
                    self.assertEqual(list(dst.iterdir()), [])

    def test_rejects_missing_repeated_or_misplaced_marker(self) -> None:
        bad_libs = [
            b"id : {A : Type 0} \xe2\x86\x92 A \xe2\x86\x92 A\nid x = x\n",
            b"id : {A : Type 0} \xe2\x86\x92 A \xe2\x86\x92 A\nid x = ?other\n",
            b"id x = ?answer\nother x = ?answer\n",
            b"-- fill ?answer\nid x = ?answer\n",
            b"id x = (?answer, ?answer)\n",
            b"id x = ?answer",
            b"id x = ?answer2\n",
            b"id x = (?answer)\n",
            b"id x = ?answer -- comment\n",
            b"-- id x = ?answer\n",
            b"\t-- id x = ?answer\n",
            b"= ?answer\n",
            b"\xff\xfe= ?answer\n",
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for index, lib_bytes in enumerate(bad_libs):
                for term in (None, "x"):
                    with self.subTest(index=index, term=term):
                        src = write_starter(
                            root / f"src_{index}_{term}", lib_bytes=lib_bytes
                        )
                        dst = root / f"dst_{index}_{term}"
                        dst.mkdir()
                        with self.assertRaises(ValueError):
                            exercise.prepare(src, dst, term)
                        self.assertEqual(list(dst.iterdir()), [])

    def test_rejects_invalid_source_or_destination(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            valid_src = write_starter(root / "valid_src")

            # Missing source directory.
            dst = root / "dst_missing_src"
            dst.mkdir()
            with self.assertRaises(ValueError):
                exercise.prepare(root / "nope", dst, "x")
            self.assertEqual(list(dst.iterdir()), [])

            # Missing antt-project.json.
            no_proj = write_starter(root / "no_proj", project_bytes=None)
            dst = root / "dst_no_proj"
            dst.mkdir()
            with self.assertRaises(ValueError):
                exercise.prepare(no_proj, dst, "x")
            self.assertEqual(list(dst.iterdir()), [])

            # Missing src/Lib.antt.
            no_lib = write_starter(root / "no_lib", lib_bytes=None)
            dst = root / "dst_no_lib"
            dst.mkdir()
            with self.assertRaises(ValueError):
                exercise.prepare(no_lib, dst, "x")
            self.assertEqual(list(dst.iterdir()), [])

            # Missing destination directory.
            with self.assertRaises(ValueError):
                exercise.prepare(valid_src, root / "does_not_exist", "x")

            # Destination is a file, not a directory.
            dst_file = root / "not_a_dir"
            dst_file.write_bytes(b"keep")
            with self.assertRaises(ValueError):
                exercise.prepare(valid_src, dst_file, "x")
            self.assertEqual(dst_file.read_bytes(), b"keep")

            # Non-empty destination directory is left untouched.
            non_empty = root / "non_empty"
            non_empty.mkdir()
            (non_empty / "existing.txt").write_bytes(b"keep")
            with self.assertRaises(ValueError):
                exercise.prepare(valid_src, non_empty, "x")
            self.assertEqual(relative_files(non_empty), {"existing.txt"})
            self.assertEqual((non_empty / "existing.txt").read_bytes(), b"keep")


if __name__ == "__main__":
    unittest.main()
