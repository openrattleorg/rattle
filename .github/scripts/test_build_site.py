"""build_site.sh runs with the owner's logins, so what it reads from site/ stays data."""
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


class BuildSite(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name).resolve()
        self.repo = self.top / "repo"
        (self.repo / "site").mkdir(parents=True)
        self.run_dir = self.top / "run"
        self.run_dir.mkdir()
        (self.run_dir / "build_site.sh").write_text((HERE / "build_site.sh").read_text())
        for name in ("fork_table.py", "support_matrix.py"):
            (self.run_dir / name).write_text("import json\n")
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.git("init", "-q", "-b", "main", ".")

    def git(self, *args):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.org", *args], cwd=self.repo,
                       env=self.env, check=True, capture_output=True)

    def build(self, dated="site/index.html"):
        (self.repo / "site/index.html").write_text("page\n")
        (self.repo / "site/support.json").write_text("{}\n")
        (self.repo / "FUNCTIONALITY-CHECKLIST.yaml").write_text("items: []\n")
        (self.repo / "site/sitemap.xml").write_text(f"<lastmod>git:{dated}</lastmod>\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "x")
        return subprocess.run(["bash", str(self.run_dir / "build_site.sh"), str(self.top / "out")], cwd=self.repo,
                              env=self.env, capture_output=True, text=True)

    def test_a_plain_site_is_built_and_dated(self):
        out = self.build()
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertRegex((self.top / "out/sitemap.xml").read_text(), r"<lastmod>\d{4}-\d\d-\d\d</lastmod>")

    def test_the_home_page_of_every_language_gets_the_tables(self):
        for name, text in (("es", "<!-- support:start -->\n<!-- support:end -->\n"), ("learn", "no table\n")):
            (self.repo / "site" / name).mkdir()
            (self.repo / "site" / name / "index.html").write_text(text)
        (self.run_dir / "support_matrix.py").write_text("import sys\nprint(*sys.argv[1:])\n")
        said = self.build().stdout.split(" --source")[0].split()
        out = self.top / "out"
        self.assertEqual([Path(p).resolve() for p in said[1:]], [out / "index.html", out / "es/index.html"])

    def test_a_link_in_the_site_is_refused(self):
        (self.repo / "site/notes.txt").symlink_to("/etc/hosts")
        out = self.build()
        self.assertEqual(out.returncode, 1)
        self.assertIn("something other than plain files", out.stdout)
        self.assertFalse((self.top / "out").exists())

    def test_a_sitemap_path_cannot_become_sed_commands(self):
        out = self.build("site/index.html|x|;w pwned")
        self.assertEqual(out.returncode, 1)
        self.assertIn("not a plain path", out.stdout)
        self.assertFalse((self.repo / "pwned").exists())

    def test_the_copy_that_deploy_site_makes_finds_its_own_modules(self):
        """The pages job and deploy-site.sh run these with python3 -I, which leaves their folder off the path."""
        text = (HERE.parent.parent / "tools/maintainer/deploy-site.sh").read_text()
        listed = re.search(r"\.github/scripts/\{([^}]*)\}", text).group(1).split(",")
        for name in listed:
            (self.run_dir / name).write_text((HERE / name).read_text())
        for name in ("support_matrix.py", "functionality_checklist.py"):
            out = subprocess.run([sys.executable, "-I", "-B", str(self.run_dir / name), "--help"], cwd=self.repo,
                                 env=self.env, capture_output=True, text=True)
            self.assertEqual(out.returncode, 0, name + ": " + out.stderr)

    def test_a_file_beside_fork_table_cannot_replace_a_module(self):
        (self.run_dir / ("json" + ".py")).write_text("raise SystemExit('the planted module ran')\n")
        out = self.build()
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)


if __name__ == "__main__":
    unittest.main()
