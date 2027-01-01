"""proved_text.py: the shipped text of a proved file is the proved one without its contracts."""

import contextlib
import io
import tempfile
import unittest
from pathlib import Path

import proved_text as P

PROVED = """// header
#![dialect(rust)]

ghost { from std.List use [] };

/// Doubles.
#[total]
pub fn double(x: u32) -> u32
    requires { x < 10 }
    ensures {
        result = x + x
    }
{
    'outer: for _ in 0..1 {}
    x + x
}

pub trait Shown {
    ghost shown: { Self → Nat };
    ghost fits: {
        (x : Self) → shown x ≡ shown x
    };

    fn show(&self) -> u32
        ensures { result ≡ shown self.now };
}
"""
SHIPPED = """// BEGIN x/src/a.rt, without its clauses.
/// Doubles.
pub fn double(x: u32) -> u32 {
    for _ in 0..1 {}
    x + x
}

pub trait Shown {
    fn show(&self) -> u32;
}

// END x/src/a.rt
"""


class ProvedTextTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.crate = Path(folder.name) / "stack" / "c"
        (self.crate / "src").mkdir(parents=True)
        (self.crate / "x/src").mkdir(parents=True)
        (self.crate / "x/src/a.rt").write_text(PROVED)

    def wrong(self, shipped):
        path = self.crate / "src/a.rs"
        path.write_text(shipped)
        return [P.compare(path, *it) for it in P.marks(shipped)]

    def test_the_same_text_passes(self):
        self.assertEqual(self.wrong(SHIPPED), [None])

    def test_the_shipped_function_may_be_private_to_its_crate(self):
        self.assertEqual(self.wrong(SHIPPED.replace("pub fn", "pub(crate) fn")), [None])
        self.assertIn("a.rs:3: differs", str(self.wrong(SHIPPED.replace("pub fn", "fn"))))
        # (only where the line begins with it, not in a text that the program holds)
        self.assertEqual([P.declared(line) for line in ("pub(crate) fn f() {", '    "pub(crate) fn f"')],
                         ["pub fn f() {", '    "pub(crate) fn f"'])

    def test_a_changed_line_is_named(self):
        self.assertIn("a.rs:5: differs", str(self.wrong(SHIPPED.replace("    x + x", "    x * 2"))))

    def test_a_missing_line_fails(self):
        self.assertIn("8 lines between the marks", self.wrong(SHIPPED.replace("u32;\n}\n", "u32;\n"))[0])

    def test_a_missing_end_or_file_fails(self):
        self.assertIn("no line '// END", self.wrong(SHIPPED.replace("// END", "// end"))[0])
        self.assertIn("there is no", self.wrong(SHIPPED.replace("a.rt", "b.rt"))[0])

    def test_too_few_marks_fail(self):
        self.wrong(SHIPPED)
        self.assertEqual(P.main([str(self.crate.parent.parent)]), 1)

    def test_a_shipped_file_of_rattle_is_read_too(self):
        (self.crate / "src/a.rt").write_text(SHIPPED.replace("    x + x", "    x * 2"))
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(P.main([str(self.crate.parent.parent)]), 1)
        self.assertIn("a.rt:5: differs", out.getvalue())

    @unittest.skipUnless((P.ROOT / "stack/crypto/src").is_dir(), "a copy without the sources (ci_controls.py)")
    def test_this_tree_passes(self):
        self.assertEqual(P.main([]), 0)


if __name__ == "__main__":
    unittest.main()
