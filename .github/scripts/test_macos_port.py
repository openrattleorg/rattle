#!/usr/bin/env python3
"""The macOS port builds only in long jobs, so these cheap tests hold what a merge has broken before."""
from pathlib import Path
import re
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "rattle/bootstrap/macos"))
import generate_sources as gs  # noqa: E402


def targets(crate):
    """What the crate's root lists, or None when a script generates the root or it lists nothing."""
    try:
        text = gs.crate_root(crate).read_text(encoding="utf-8")
    except FileNotFoundError:
        return None
    listed = re.search(r"^#!\[targets\(([^)]*)\)\]", text, re.M)
    return set(re.findall(r'"([^"]+)"', listed[1])) if listed else None


class Port(unittest.TestCase):
    def test_a_crate_lists_every_target_of_the_crates_that_use_it(self):
        lacking, seen = [], 0
        for crate in gs.all_crates("compiler/cli/rattle"):
            wanted = targets(crate)
            for dep in gs.deps_of(crate) if wanted else ():
                has = targets(dep)
                seen += has is not None
                if has is not None and not wanted <= has:
                    lacking.append(f"{dep} lacks {sorted(wanted - has)}, which {crate} lists")
        self.assertGreater(seen, 100)
        self.assertEqual(lacking, [])

    def test_every_arm64_verdict_says_that_its_code_is_not_proved(self):
        for name in ("proved.rt", "hosted.rt"):
            text = (ROOT / "rattle/compiler/cli/rattle/src" / name).read_text(encoding="utf-8")
            write = text[text.index("arguments.arm64()"):]
            write = write[:write.index("\n}\n")]
            # Two crates with the same id are refused before anything is written, as on x86-64.
            self.assertRegex(write, r"arm64_(image|executable)\([\s\S]*ids\.with_own\(\)\?;[\s\S]*"
                                    r"note_unproved_code\(\)\?;[\s\S]*disk::write_executable\(", name)

    def test_the_self_test_looks_for_that_note(self):
        note = re.search(r'fn note_unproved_code\(\)[^{]*\{\s*disk::note\("([^"]+)"\)',
                         (ROOT / "rattle/compiler/cli/rattle/src/proved.rt").read_text(encoding="utf-8"))
        script = (ROOT / "rattle/bootstrap/macos/rattle-macos").read_text(encoding="utf-8")
        self.assertIn(f'ARM64_NOTE = "{note[1]}"', script)

    def test_every_system_call_has_one_fate_on_a_mac(self):
        """`lookup_syscall` maps a call, lets it return ENOSYS, or refuses the program that reaches it."""
        read = lambda path: (ROOT / "rattle" / path).read_text(encoding="utf-8")  # noqa: E731
        calls = re.findall(r'^    \("([a-z0-9_]+)", *\d+, *\d+\),', read("compiler/backend/runtime/src/calls.rt"), re.M)
        lookup = read("compiler/backend/arm64/src/darwin.rt").split("pub fn lookup_syscall", 1)[1]
        fates = {"mapped": [], "Absent": [], "Refused": []}
        for names, kind in re.findall(r'((?:"[a-z0-9_]+"[\s|]*)+)=>[\s{]*CallKind::(\w+)', lookup):
            fates[kind if kind in fates else "mapped"] += re.findall(r"\w+", names)
        named = sum(fates.values(), [])
        # `report` is the runtime's own call.
        self.assertEqual(sorted(named), sorted([*calls, "report"]))
        mapped, absent, refused = len(fates["mapped"]) - 1, len(fates["Absent"]), len(fates["Refused"])
        self.assertGreaterEqual(mapped, 73, "a call that worked on a Mac no longer does")
        readme = read("bootstrap/macos/README.md")
        for text in (f"names {len(calls)} Linux system calls", f"**Mapped**: {mapped} of them",
                     f"**Absent**: {absent} of them", f"one of the other {refused} isn't built"):
            self.assertIn(text, readme)

    def test_the_given_compiler_is_asked_for_by_the_name_it_is_left_under(self):
        workflow = lambda name: (ROOT / ".github/workflows" / name).read_text(encoding="utf-8")  # noqa: E731
        left = re.findall(r"uses: actions/upload-artifact@.*\n +with:\n +name: (\S+)\n", workflow("last-compiler.yml"))
        asked = re.findall(r'gh run download "\$run" --name (\S+) ', workflow("macos.yml"))
        self.assertEqual(len(left), 1)
        self.assertEqual(asked, left)
        # Only a push to main builds through last-compiler.yml; a build from source leaves another name.
        self.assertIn("gh run list --workflow bootstrap.yml --branch main --event push --status success", workflow("macos.yml"))


if __name__ == "__main__":
    unittest.main()
