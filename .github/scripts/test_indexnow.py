"""Tests for indexnow.py: each request names one host, its key file and every sitemap URL."""
import tempfile
import unittest
from pathlib import Path

import indexnow as I

ROOT = Path(__file__).resolve().parents[2]


class Body(unittest.TestCase):
    def test_the_real_site_has_a_key_and_urls(self):
        b = next(b for b in I.bodies(ROOT / "site") if b["host"] == "en.openrattle.org")
        self.assertEqual(b["keyLocation"], f"https://en.openrattle.org/{b['key']}.txt")
        self.assertIn("https://en.openrattle.org/", b["urlList"])

    def test_a_txt_that_is_not_a_key_is_skipped(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "robots.txt").write_text("robots")
            (Path(d) / ("a" * 32 + ".txt")).write_text("not the name")
            (Path(d) / ("b" * 32 + ".txt")).write_text("b" * 32 + "\n")
            (Path(d) / "sitemap.xml").write_text("<loc>https://openrattle.org/</loc><loc> https://openrattle.org/x </loc>")
            (b,) = I.bodies(d)
            self.assertEqual(b["key"], "b" * 32)
            self.assertEqual(b["urlList"], ["https://openrattle.org/", "https://openrattle.org/x"])

    def test_each_host_gets_its_own_request(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / ("b" * 32 + ".txt")).write_text("b" * 32)
            (Path(d) / "sitemap.xml").write_text("<loc>https://openrattle.org/</loc><loc>https://de.openrattle.org/</loc>")
            got = [(b["host"], b["keyLocation"], b["urlList"]) for b in I.bodies(d)]
            self.assertEqual(got, [(h, f"https://{h}/{'b' * 32}.txt", [f"https://{h}/"])
                                   for h in ("de.openrattle.org", "openrattle.org")])

    def test_no_key_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit):
                I.key(d)


if __name__ == "__main__":
    unittest.main()
