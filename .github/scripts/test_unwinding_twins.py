"""The files that stand in for others in an unwinding build (NAME.unwind.rt), and what two parts of the compiler agree on."""

import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
STD = ROOT / "rattle/library/std/src"
WALK = ROOT / "rattle/compiler/elaborate/src/walk/unwinding.rt"  # writes how a body is left
PASS = ROOT / "rattle/compiler/backend/passes/unwinding/src/known.rt"  # removes tests that can't find a panic
SILENT = re.compile(r"(?<![\w:!])(?:panic|assert|assert_eq|assert_ne|unreachable)!\s*[(\[{]")


def silent_panics(text):
    """The lines that call `core`'s macro, which ends the program without a word."""
    return [
        number
        for number, line in enumerate(text.splitlines(), 1)
        if SILENT.search(line.split("//")[0])
    ]


def destructors_end(walk):
    """Whether the compiler lets no panic out of a destructor: such a body ends the program by `end_destructor`."""
    return bool(
        re.search(r"if self\.cx\.is_drop_method\(\) \{\s*Exit::Destructor\s*\}", walk)
        and re.search(r"if leaving\.way == Exit::Destructor \{\s*return self\.end_in_destructor\(", walk)
        and re.search(r"fn end_in_destructor\b.*?\"end_destructor\".*?Op::Unreachable", walk, re.DOTALL)
    )


def relies_on_it(known):
    """Whether the pass drops the test after a destructor that it doesn't know. An arm in a comment does nothing."""
    known = re.sub(r"//[^\n]*", "", known)
    return bool(re.search(r"None if \*of == self\.names\.drop => return \(Effect::Keeps, None\)", known))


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

    @unittest.skipUnless((ROOT / "rattle/compiler").is_dir(), "a copy without the compiler")
    def test_the_pass_and_the_compiler_agree_on_destructors(self):
        # With only the second, a panic that leaves a destructor would be lost and the program would go on.
        self.assertTrue(relies_on_it(PASS.read_text(encoding="utf-8")), f"{PASS.name} reads otherwise now: update this test")
        self.assertTrue(destructors_end(WALK.read_text(encoding="utf-8")), f"{PASS.name} takes it that none leaves one")

    def test_an_arm_that_is_commented_out_is_none(self):
        arm = "None if *of == self.names.drop => return (Effect::Keeps, None),"
        self.assertTrue(relies_on_it(arm))
        self.assertFalse(relies_on_it(f"// {arm}"))

    def test_a_destructor_that_returns_with_a_panic_is_seen(self):
        walk = (
            "if self.cx.is_drop_method() {\n    Exit::Destructor\n}\n"
            "if leaving.way == Exit::Destructor {\n    return self.end_in_destructor(span);\n}\n"
            'fn end_in_destructor() { self.call("end_destructor"); self.push(span, Op::Unreachable); }'
        )
        self.assertTrue(destructors_end(walk))
        self.assertFalse(destructors_end(walk.replace("Exit::Destructor", "Exit::Return")))
        self.assertFalse(destructors_end(walk.replace("return self.end_in_destructor(span);", "")))
        self.assertFalse(destructors_end(walk.replace("Op::Unreachable", "Op::Return")))


if __name__ == "__main__":
    unittest.main()
