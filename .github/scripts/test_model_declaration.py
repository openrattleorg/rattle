"""Tests for model_declaration.py: an AI disclosure names the harness and the exact model."""
import subprocess
import tempfile
import unittest
from pathlib import Path

import model_declaration as M

TICKED = "## LLM use\n\n- [ ] No LLM was used.\n- [x] An LLM helped. Model(s): {} and what it did: code\n"
UNTICKED = "## LLM use\n\n- [x] No LLM was used.\n- [ ] An LLM helped. Model(s): <!-- e.g. x --> and what it did:\n"
DAY = "2026-12-23"


class Declarations(unittest.TestCase):
    def test_a_harness_and_a_versioned_model_pass(self):
        for good in ("Claude Code (claude-opus-5-5)", "Antigravity (gemini-4-neon)", "Codex CLI (gpt-5.2-codex)",
                     "Cursor (claude-sonnet-5-5)", "GitHub Copilot (gpt-5)"):
            self.assertIsNone(M.declaration_problem(good), good)

    def test_a_versionless_model_id_passes(self):
        for good in ("OpenCode Go (opencode-go/beam-contributor)",
                     "Beam Contributor (opencode-go/beam-contributor)",
                     "OpenCode (beam-contributor)", "OpenCode Go (beam contributor)"):
            self.assertIsNone(M.declaration_problem(good), good)

    def test_a_clause_after_the_declaration_is_not_read_as_a_model(self):
        ticked = "- [x] An LLM helped. Model(s): {}\n"
        for good in ("DeepSeekRuntime (deepseek-v4.1-flash), which wrote the code, tests and the draft description.",
                     "Claude Code (claude-opus-5-5), that wrote the tests and ran them",
                     "Codex (gpt-5.2), which wrote tests and the draft (see below), and Cursor (gpt-5.2)",
                     "Codex (gpt-5.2) wrote tests and Cursor settings (optional)",
                     "Codex (gpt-5.2) compared Claude and Cursor.",
                     "Codex (gpt-5.2), which compared Claude Code and Cursor",
                     "Codex (gpt-5.2), which wrote tests; Cursor (gpt-5.2)",
                     "Codex (gpt-5.2), which wrote tests, and GitHub Copilot CLI (claude-opus-5-5)"):
            self.assertEqual(M.body_problems(ticked.format(good)), [], good)
        for bad in ("Codex (gpt-5.2), auto", "Cursor (auto), which wrote the code", "Codex (gpt-5.2), whichever was free",
                    "Codex (gpt-5.2), which wrote tests, and Cursor (auto)",
                    "Codex (gpt-5.2), which wrote tests, and GitHub Copilot (auto)",
                    "Codex (gpt-5.2), which wrote tests, and OpenCode (auto)",
                    "Codex (gpt-5.2), which wrote tests; Cursor (auto)", "Codex (gpt-5.2), which wrote tests, Cursor (auto)",
                    "Codex (gpt-5.2), which wrote tests + Cursor (auto)", "Codex (gpt-5.2), which wrote tests plus Cursor (auto)",
                    "Codex (gpt-5.2), which wrote tests and also Cursor (auto)", "Codex (gpt-5.2), which wrote tests. Cursor (auto)",
                    "Codex (gpt-5.2), which wrote tests, and Cursor", "Codex (gpt-5.2), which wrote tests, and Claude Code."):
            self.assertTrue(M.body_problems(ticked.format(bad)), bad)

    def test_the_same_tool_written_twice_is_one_declaration(self):
        for good in ("OpenCode (OpenCode (DeepSeek V4.1 Flash 1214))", "Claude Code (claude code (claude-opus-5-5))"):
            self.assertIsNone(M.declaration_problem(good), good)
        for bad in ("OpenCode (Cursor (gpt-5.2))", "OpenCode (OpenCode (deepseek))", "OpenCode (OpenCode)",
                    "OpenCode (OpenCode (OpenCode (gpt-5.2)))"):
            self.assertIsNotNone(M.declaration_problem(bad), bad)

    def test_a_bare_tool_or_a_bare_model_fails(self):
        for bad in ("Antigravity", "anti gravity", "Claude", "Claude Opus 5.5", "ChatGPT", "an LLM",
                    "Antigravity (gemini)", "Cursor (auto)", "Claude Code (opus)", "Antigravity (4.0)",
                    "Cursor (latest)", "gemini-4-neon (gemini-4-neon)",
                    "Claude Code (claude-sonnet)", "Claude Code (claude-code)", "Cursor (claude-code)",
                    "Claude Code (model)", "Claude Code (some-model)", "Beam Contributor (beam-contributor)",
                    "opencode-go/beam-contributor"):
            self.assertIsNotNone(M.declaration_problem(bad), bad)


class Body(unittest.TestCase):
    def test_unticked_is_not_judged(self):
        self.assertIsNone(M.body_problems(UNTICKED))

    def test_ticked_needs_every_declaration_exact(self):
        self.assertEqual(M.body_problems(TICKED.format("Claude Code (claude-opus-5-5)")), [])
        self.assertEqual(M.body_problems(TICKED.format("Claude Code (claude-opus-5-5), Antigravity (gemini-4-neon)")), [])
        self.assertTrue(M.body_problems(TICKED.format("Antigravity")))
        self.assertTrue(M.body_problems(TICKED.format("Claude Code (claude-opus-5-5) with Antigravity")))
        self.assertTrue(M.body_problems(TICKED.format("Claude Code (claude-opus-5-5) and Antigravity")))
        self.assertTrue(M.body_problems(TICKED.format("<!-- e.g. Claude Opus 5.5 -->")))


    def test_what_it_did_may_follow_without_the_words_between(self):
        line = "- [x] An LLM helped. Model(s): {} wrote the text, read the code and ran the checks. Each commit says so.\n"
        self.assertEqual(M.body_problems(line.format("ChatGPT Dot (gpt-6.2-sol)")), [])
        self.assertTrue(M.body_problems(line.format("ChatGPT Dot (gpt)")))
        self.assertTrue(M.body_problems(line.format("ChatGPT")))


class Commits(unittest.TestCase):
    def test_a_vague_assisted_by_fails(self):
        log = [("a" * 40, DAY, "x: y\n\nAssisted-by: Antigravity\n")]
        self.assertTrue(M.problems(TICKED.format("Antigravity (gemini-4-neon)"), log))

    def test_an_ai_co_author_needs_an_assisted_by(self):
        msg = "x: y\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n"
        body = TICKED.format("Claude Code (claude-opus-5-5)")
        self.assertTrue(M.problems(body, [("a" * 40, DAY, msg)]))
        ok = msg + "Assisted-by: Claude Code (claude-opus-5-5)\n"
        self.assertEqual(M.problems(body, [("a" * 40, DAY, ok)]), [])

    def test_the_description_can_name_a_commits_tool(self):
        body = TICKED.format("Claude Code (claude-opus-5-5)")
        for msg in ("x: y\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n",
                    "x: y\n\nAssisted-by: Antigravity\n"):
            log = [("a" * 40, DAY, msg)]
            self.assertEqual(M.problems(body + "\nCommit " + "a" * 10 + ": Claude Code (claude-opus-5-5)\n", log), [])
            for bad in ("Commit " + "b" * 10 + ": Claude Code (claude-opus-5-5)",  # another commit
                        "Commit " + "a" * 9 + ": Claude Code (claude-opus-5-5)",  # too short to be sure
                        "Commit " + "a" * 10 + ": Claude Code",
                        "<!-- Commit " + "a" * 10 + ": Claude Code (claude-opus-5-5) -->"):
                self.assertTrue(M.problems(body + "\n" + bad + "\n", log), bad)

    def test_an_ai_trailer_needs_the_box_ticked(self):
        log = [("a" * 40, DAY, "x: y\n\nAssisted-by: Claude Code (claude-opus-5-5)\n")]
        self.assertTrue(M.problems(UNTICKED, log))

    def test_a_human_co_author_needs_nothing(self):
        log = [("a" * 40, DAY, "x: y\n\nCo-authored-by: Bo <bo@example.org>\n")]
        self.assertEqual(M.problems(UNTICKED, log), [])

    def test_commits_before_the_rule_are_left_alone(self):
        log = [("a" * 40, "2026-12-01", "x: y\n\nAssisted-by: Antigravity\n")]
        self.assertEqual(M.problems(UNTICKED, log), [])


class MergeCommits(unittest.TestCase):
    """A trailer written only while merging is still read from the log."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "t@example.invalid")
        self.git("config", "user.name", "t")
        (self.dir / "a.txt").write_text("base\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "base")
        self.base = self.git("rev-parse", "HEAD").strip()

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.dir, check=True,
                              capture_output=True, text=True).stdout

    def test_a_trailer_only_in_a_merge_commit_is_seen(self):
        self.git("checkout", "-qb", "side")
        (self.dir / "a.txt").write_text("side\n")
        self.git("commit", "-qam", "side")
        self.git("checkout", "-q", "main")
        (self.dir / "a.txt").write_text("main\n")
        self.git("commit", "-qam", "main")
        merge = subprocess.run(["git", "merge", "--no-ff", "side"], cwd=self.dir,
                               capture_output=True, text=True)
        self.assertEqual(merge.returncode, 1, merge.stderr)
        (self.dir / "a.txt").write_text("resolved\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "merge side\n\nAssisted-by: Antigravity\n")
        self.assertEqual(len(self.git("rev-list", "--parents", "-n", "1", "HEAD").split()), 3)
        log = list(M.commits(self.base, "HEAD", cwd=self.dir))
        self.assertTrue(any("Antigravity" in message for _, _, message in log), log)
        self.assertTrue(M.problems(UNTICKED, log))


class Verdict(unittest.TestCase):
    """main() itself: what problems() finds is what the check ends with."""
    def ended(self, argv, found=()):
        from unittest import mock
        import contextlib
        import io
        said = io.StringIO()
        with mock.patch.object(M, "commits", lambda *args: []), mock.patch.object(M, "problems", lambda *args: list(found)), \
                contextlib.redirect_stdout(said), contextlib.redirect_stderr(io.StringIO()):
            return M.main(argv), said.getvalue()

    def test_a_problem_fails_the_check_and_is_said_as_an_error(self):
        self.assertEqual(self.ended(["a", "b"], ["no model"]), (1, "::error::no model\n"))

    def test_no_problem_passes_and_says_so(self):
        ended, said = self.ended(["a", "b"])
        self.assertEqual(ended, 0)
        self.assertIn("every AI disclosure names", said)

    def test_a_call_without_both_commits_is_not_a_pass(self):
        self.assertEqual(self.ended(["a"])[0], 2)


if __name__ == "__main__":
    unittest.main()
