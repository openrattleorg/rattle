"""Tests for indexnow.py: the request names our host, the key file and every sitemap URL."""
import tempfile
import unittest
from pathlib import Path

import indexnow as I

ROOT = Path(__file__).resolve().parents[2]


class Body(unittest.TestCase):
    def test_the_real_site_has_a_key_and_urls(self):
        b = I.body(ROOT / "site")
        self.assertEqual(b["host"], "openrattle.org")
        self.assertEqual(b["keyLocation"], f"https://openrattle.org/{b['key']}.txt")
        self.assertIn("https://openrattle.org/", b["urlList"])

    def test_a_txt_that_is_not_a_key_is_skipped(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "robots.txt").write_text("robots")
            (Path(d) / ("a" * 32 + ".txt")).write_text("not the name")
            (Path(d) / ("b" * 32 + ".txt")).write_text("b" * 32 + "\n")
            (Path(d) / "sitemap.xml").write_text("<loc>https://openrattle.org/</loc><loc> https://openrattle.org/x </loc>")
            b = I.body(d)
            self.assertEqual(b["key"], "b" * 32)
            self.assertEqual(b["urlList"], ["https://openrattle.org/", "https://openrattle.org/x"])

    def test_no_key_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit):
                I.key(d)


if __name__ == "__main__":
    unittest.main()
