"""site/live-tables.js puts newer support tables on the page, and nothing else.

The script is run in node against a page made of plain objects and a
made-up tables.json. It takes a file only when it is whole, newer than the
page's own tables and made of table tags alone; everything it writes is text
or a listed attribute, never HTML.
"""
import copy
import json
import os
import shutil
import subprocess
import unittest
from pathlib import Path

import support_matrix as sm

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "site/live-tables.js"
OLD, NEW = "2026-12-22T01:00:00Z", "2026-12-22T02:00:00Z"

HARNESS = r"""
const live = require(process.argv.at(-1));
const job = JSON.parse(require("fs").readFileSync(0, "utf8"));
let height = 0;
const el = (tag) => {
  const n = {
    tagName: tag.toUpperCase(), attrs: {}, children: [], nextElementSibling: null, y: 0,
    getAttribute: (k) => (k in n.attrs ? n.attrs[k] : null),
    setAttribute: (k, v) => { n.attrs[k] = String(v); },
    append: (...c) => { n.children.push(...c); },
    replaceChildren: (...c) => { n.children = c; },
    getBoundingClientRect: () => ({ top: n.y }),
    querySelectorAll: () => n.children.flatMap(function walk(c) { return c.children ? [...(/^H[34]$/.test(c.tagName) ? [c] : []), ...c.children.flatMap(walk)] : []; }),
  };
  Object.defineProperty(n, "textContent", { get: () => n.children.map((c) => (c.children ? c.textContent : c.text)).join("") });
  for (const k of ["innerHTML", "outerHTML"]) Object.defineProperty(n, k, { set() { throw new Error("HTML written"); } });
  return n;
};
const at = job.box ?? "#tables";
const box = el("div");
box.attrs = { id: at.slice(1), "data-tables": job.has, "data-as-of": job.at };
const head = el("h3"); head.append({ text: "Runs" }); head.y = -40; box.append(head);
const doc = {
  querySelector: (q) => (q === at && !job.no_box ? box : null),
  createElement: (tag) => { const n = el(tag); if (/^h[34]$/.test(tag)) n.y = 25; return n; },
  createTextNode: (text) => ({ text }),
};
const events = [], scrolls = [], asked = [];
const win = { Event: function (type) { this.type = type; }, dispatchEvent: (e) => events.push(e.type), scrollBy: (o) => scrolls.push(o.top) };
const get = async (url, init) => {
  asked.push({ url, init });
  if (job.throws) throw new Error("no network");
  return { ok: (job.status ?? 200) === 200, json: async () => (typeof job.file === "string" ? JSON.parse(job.file) : job.file) };
};
const out = (n) => (n.children ? [n.tagName.toLowerCase(), n.attrs, n.children.map(out)] : n.text);
live.load(doc, get, win, at).then((done) => console.log(JSON.stringify({ done, events, scrolls, asked, attrs: box.attrs, nodes: box.children.map(out) })));
"""


TABLES = "https://raw.githubusercontent.com/openrattleorg/stats/main/tables"  # where the stats job puts them


def tables(as_of=NEW, note="native"):
    d = {"legend": {"yes": ["Y", "Works"]}, "grids": [{"id": "g", "title": "Runs", "columns": ["A"], "rows": [
        {"capability": "x <b>", "cells": [["yes", note, 15, "4 of 8 features"]]}]}]}
    block = sm.render(d, "html")
    return {"version": 1, "as_of": as_of, "tables": sm.digest(block), "nodes": sm.Tree(block).nodes}


@unittest.skipUnless(SCRIPT.is_file(), "a copy of .github alone (ci_controls); the checkout's CI runs this")
@unittest.skipUnless(shutil.which("node") or os.environ.get("CI"), "node is not installed")
class LiveTables(unittest.TestCase):
    def load(self, file, **job):
        out = subprocess.run(["node", "-e", HARNESS, str(SCRIPT)], capture_output=True, text=True, timeout=60,
                             input=json.dumps({"file": file, "has": "0" * 16, "at": OLD, **job}))
        self.assertEqual(out.returncode, 0, out.stderr)
        return json.loads(out.stdout)

    def test_newer_tables_replace_the_pages_as_text_and_the_reader_stays_put(self):
        file = tables()
        got = self.load(file)
        self.assertTrue(got["done"])
        self.assertEqual(got["nodes"], file["nodes"])  # x <b> is still the words, no tag
        self.assertEqual((got["attrs"]["data-tables"], got["attrs"]["data-as-of"]), (file["tables"], NEW))
        self.assertEqual(got["events"], ["resize"])  # fit.js fits them to the window: nothing scrolls sideways
        self.assertEqual(got["scrolls"], [65])  # the heading above the window's top stays where it was
        self.assertEqual(got["asked"], [{"url": f"{TABLES}/tables.json",
                                         "init": {"credentials": "omit", "referrerPolicy": "no-referrer"}}])

    def test_the_table_beside_the_original_rattle_has_its_own_file_and_box(self):
        block = sm.original(sm.build(ROOT), "html")
        got = self.load({"version": 1, "as_of": NEW, "tables": sm.digest(block), "nodes": sm.Tree(block).nodes}, box="#original-table")
        self.assertTrue(got["done"])
        self.assertEqual(got["nodes"], sm.Tree(block).nodes)
        self.assertEqual(got["asked"][0]["url"], f"{TABLES}/original.json")

    def test_the_page_keeps_its_tables_when_the_file_is_not_newer_or_fails(self):
        for job in ({"file": tables(OLD)}, {"file": tables("2026-12-21T01:00:00Z")}, {"file": tables(), "has": tables()["tables"]},
                    {"file": tables(), "status": 404}, {"file": tables(), "throws": True}, {"file": "not json"}, {"file": None},
                    {"file": tables(), "no_box": True}):
            got = self.load(**job)
            self.assertFalse(got["done"], job)
            self.assertEqual((got["nodes"], got["events"]), ([["h3", {}, ["Runs"]]], []))

    def test_one_thing_that_is_no_part_of_a_table_and_none_of_it_is_shown(self):
        good = tables()
        deep = "x"
        for _ in range(12):
            deep = ["div", {}, [deep]]
        for bad in (["script", {}, ["alert(1)"]], ["img", {"src": "x"}, []], ["p", {"onclick": "x"}, []], ["p", {"style": "x"}, []],
                    ["a", {"href": "javascript:alert(1)"}, []], ["a", {"href": "http://example.org/"}, []], ["p", {"href": "#x"}, []],
                    ["a", {"href": 'https://example.org/"x'}, []], ["p", {}], ["p", [], []], ["p", {"id": 1}, []], 7, None, {"a": 1}, deep):
            file = copy.deepcopy(good)
            file["nodes"].append(bad)
            self.assertFalse(self.load(file)["done"], bad)
        for change in ({"version": 2}, {"tables": "zz"}, {"as_of": "tomorrow"}, {"nodes": []}, {"nodes": {}}):
            self.assertFalse(self.load({**good, **change})["done"], change)

    def test_the_real_tables_pass_the_scripts_own_check(self):
        got = self.load({"version": 1, "as_of": NEW, "tables": "1" * 16, "nodes": sm.Tree(sm.render(sm.build(ROOT), "html")).nodes})
        self.assertTrue(got["done"])

    def test_the_page_loads_the_script_and_the_built_page_says_which_tables_it_has(self):
        page = (ROOT / "site/index.html").read_text(encoding="utf-8")
        self.assertRegex(page, r'<script src="/live-tables\.js\?v=[0-9a-f]{10}" defer></script>')
        self.assertNotIn("<table class=\"support", page)  # the build writes them, so nobody commits an old copy
        build = (ROOT / ".github/scripts/build_site.sh").read_text(encoding="utf-8")
        self.assertIn('support_matrix.py" --page "$out/index.html" $translated --source "$data" --as-of "$as_of"', build)


if __name__ == "__main__":
    unittest.main()
