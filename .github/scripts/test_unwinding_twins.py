"""The files that stand in for others in an unwinding build (NAME.unwind.rt)."""

import pathlib
import re
import unittest

STD = pathlib.Path(__file__).resolve().parents[2] / "rattle/library/std/src"
SILENT = re.compile(r"(?<![\w:!])(?:panic|assert|assert_eq|assert_ne|unreachable)!\s*[(\[{]")


def silent_panics(text):
    """The lines that call `core`'s macro, which ends the program without a word."""
    return [
        number
        for number, line in enumerate(text.splitlines(), 1)
        if SILENT.search(line.split("//")[0])
    ]


class Twins(unittest.TestCase):
    @unittest.skipUnless(STD.is_dir(), "a copy without the library")
    def test_a_twin_in_std_panics_so_that_it_can_be_caught(self):
        twins = sorted(STD.rglob("*.unwind.rt"))
        self.assertTrue(twins)
        found = [
            f"{twin.relative_to(STD)}:{line}: write crate::panic!, an unqualified one is core's and can't be caught"
            for twin in twins
            for line in silent_panics(twin.read_text(encoding="utf-8"))
        ]
        self.assertEqual(found, [])

    def test_only_the_unqualified_macro_counts(self):
        text = 'panic!("a")\ncrate::panic!("b")\n// panic!("c")\n    unreachable!()\n'
        self.assertEqual(silent_panics(text), [1, 4])


if __name__ == "__main__":
    unittest.main()
