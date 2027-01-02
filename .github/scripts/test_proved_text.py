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
    total_if { ⊤ }
    panics_only_if { 10 ≤ x }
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

/// A number and what is known of it.
#[keyed_by(Shown)]
pub struct Kept<S: Shown> {
    of: S,
    ghost small: { 0 < 1 },
}

/// What a contract sees of it.
impl<S: Shown> Model for Kept<S> {
    ghost Value = { Nat };
    ghost Kept = { λ of. 0 };
}

impl Model for u8 {
    ghost Value = { Nat };
}

pub const LAST: u32 = 1;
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

/// A number and what is known of it.
pub struct Kept<S: Shown> {
    of: S,
}

pub const LAST: u32 = 1;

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
        self.assertEqual([P.declared(line) for line in ("pub(crate) struct S {", "    pub(crate) const fn g() {", "    pub(crate) x: u8,")],
                         ["pub struct S {", "    pub const fn g() {", "    pub(crate) x: u8,"])

    def test_a_method_without_a_body_keeps_its_semicolon(self):
        proved = "pub trait T {\n    fn f(&self) -> u8\n        ensures |r| {\n            r == 1\n        };\n}\n"
        self.assertEqual(P.without_clauses(proved), ["pub trait T {", "    fn f(&self) -> u8;", "}"])

    def test_a_variable_with_the_name_of_a_clause_is_kept(self):
        for name in ("requires", "ensures", "total_if", "panics_only_if"):
            lines = ["pub fn f() -> u32 {", f"    let mut {name} = 1;", f"    {name} += 1;", "    1 +", f"        {name} * 2", "}"]
            self.assertEqual(P.without_clauses("\n".join(lines)), lines)

    def test_what_follows_an_attribute_on_its_line_is_kept(self):
        line = "#[keyed_by(Shown)] pub struct Kept { of: S }"
        self.assertEqual(P.without_clauses("#[keyed_by(Shown)]\n" + line), [line])

    def test_a_hint_on_its_line_goes_and_what_runs_beside_it_stays(self):
        kept = ["pub fn f() {", "    prove! { 0 < 1 }; g();", "    prove! { 0 < 1 }; if a { b(); };", "    improve! { 0 };",
                '    prove! { 0 < 1 {- /* outer /* inner */ "*/ -} }; g(); prove! { 0 < 1 {- /*" */ -} };', "}"]
        lines = [*kept[:1], "    prove! { ((x : _) → g { x } ≡ 1) };", *kept[1:]]
        self.assertEqual(P.without_clauses("\n".join(lines)), kept)

    def test_code_after_a_model_on_its_line_is_kept(self):
        line = "impl Model for S { ghost Value = { Nat }; } pub fn f() -> u32 { 1 }"
        self.assertEqual(P.without_clauses(line), [line])
        self.assertEqual(P.without_clauses("impl Model for S {\n    ghost Value = { Nat };\n} pub fn f() {}"), ["} pub fn f() {}"])

    def test_a_brace_in_a_comment_or_a_text_is_no_brace(self):
        for odd in ("// {", "/* { */", 'ghost a: { "{" };', "ghost a: { '{' };"):
            self.assertEqual(P.without_clauses(f"impl Model for S {{ {odd}\n}}\npub fn f() {{}}"), ["pub fn f() {}"], odd)

    def test_a_value_named_like_a_clause_is_kept(self):
        for before in ("    let y = 1;", "    if a {", "    }", "    take("):
            lines = ["pub fn f() -> u32 {", before, "    total_if { value: { x += 1; x } }", "}"]
            self.assertEqual(P.without_clauses("\n".join(lines)), lines)

    def test_a_changed_line_is_named(self):
        self.assertIn("a.rs:5: differs", str(self.wrong(SHIPPED.replace("    x + x", "    x * 2"))))

    def test_a_text_over_several_lines_is_refused_in_both_files(self):
        for text in ('"a\n{};\nb"', 'r"a\n{};\nb"', 'r#"a "\n{};\nb"#', 'r#"a "\n{};\nb" "#', 'br##"a "# "\n{};\nb" "##'):
            shipped = SHIPPED.replace("pub const LAST", f"const T: &str = {text.format('pub(crate) fn g()')}\npub const LAST")
            self.assertIn("a.rs:", self.wrong(shipped)[0], text)
            self.assertIn("a text goes on in the next line", self.wrong(shipped)[0], text)
        (self.crate / "x/src/a.rt").write_text(PROVED + 'const T: &str = "a\nrequires 1\nb";\n')
        self.assertIn("x/src/a.rt:", self.wrong(SHIPPED)[0])
        self.assertIn("a text goes on", self.wrong(SHIPPED)[0])
        # Each of these is closed on its line.
        for line in ('let a = "//\\"";', "let a = b'\"';", "let a = '\\''; // \"", "fn f<'a>(a: &'a str) { \"b\" }", 'f(); /* a " quote */', 'let a = r#"a " b"#;', 'let a = r"\\";'):
            self.assertIsNone(P.open_text([line]), line)

    def test_a_missing_line_fails(self):
        self.assertIn("14 lines between the marks", self.wrong(SHIPPED.replace("pub const LAST: u32 = 1;\n", ""))[0])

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
