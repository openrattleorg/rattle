from pathlib import Path
import functools
import html
import json
import re
import tempfile
import unittest
from unittest import mock

import support_matrix as sm

LEGEND = {"yes": ["Y", "Finished"], "dev": ["D", "In development"]}


BESIDE = {"title": "Both", "columns": ["Theirs", "Ours"], "note": "Counted.", "rows": [{"name": "Tools", "area": "tooling"},
          {"name": "Web", "area": "backend"}], "facts": [["Takes work", "No", "Yes"]]}
BOTH = [{"area": "tooling", "openrattle": "Yes", "origin": "upstream"}, {"area": "tooling", "openrattle": "Yes", "origin": "fork"},
        {"area": "tooling", "openrattle": "No"}, {"area": "backend", "openrattle": "Owner don't need it"}]


def data(cells):
    return {"legend": LEGEND, "original": BESIDE, "checklist": BOTH, "grids": [{"id": "g", "title": "T", "columns": ["A", "B"],
                                         "rows": [{"capability": "Runs", "cells": cells}]}]}


def words_of(table):
    """Every word a Markdown table shows, without the spaces, the pipes and the escapes."""
    rows = [line for line in table.split("\n") if line.startswith("|") and not line.startswith("|---")]
    return re.sub(r"\s", "", html.unescape("".join(cell for row in rows for cell in re.split(r"(?<!\\)\|", row)).replace("\\", "")))


ROOT = Path(__file__).resolve().parents[2]


@functools.cache
def real():
    """The real tables: (their data, the site's block, the README's block, {name: table})."""
    if not (ROOT / sm.DATA).is_file():
        raise unittest.SkipTest("a copy of .github alone (ci_controls); the checkout's CI runs this")
    data, files = sm.build(ROOT), {}
    readme = sm.render(data, "md", files)
    return data, sm.render(data, "html"), readme, files


class SupportMatrix(unittest.TestCase):
    def test_the_page_and_the_readme_get_text_of_the_same_table(self):
        d = data([["yes", "native", 15, "4/8 features"], ["dev", "", 0, "0/8 features"]])
        files = {}
        md, page = sm.render(d, "md", files), sm.render(d, "html")
        self.assertEqual(list(files), ["g"])
        self.assertIn("\n<!-- table:g -->\n\n|   | A | B |\n|---|---|---|\n| Runs | Y&nbsp;4/8&nbsp;features&nbsp;·&nbsp;native | D&nbsp;0/8&nbsp;features |\n\n<!-- /table -->", md)
        wide = ('<td class="s-yes" data-label="A"><a href="https://github.com/openrattleorg/rattle/issues/15">'
                'Y 4/8 features, native</a></td><td class="s-dev" data-label="B">D 0/8 features</td>')
        self.assertIn(wide, page)

    def test_a_readme_cell_has_one_coloured_square(self):
        # The owner, 31 Dec 2026: "i want my color back, green, yellow, etc", and 2 Jan 2027, when a count had a
        # row of five squares: "each status should only have 1 green or 1 yellow or 1 red".
        icons = {"yes": "Y", "dev": "D", "no": "N", "na": "-"}
        for state, text, want in (("yes", "3/3 checkpoints", "Y 3/3 checkpoints"), ("dev", "1/3 checkpoints", "D 1/3 checkpoints"),
                                  ("dev", "0/146 features", "D 0/146 features"), ("no", "Not planned", "N Not planned"),
                                  ("na", "n/a", "- n/a"), ("", "Rattle", "Rattle")):
            shown = sm.markdown({}, "t", ["A"], [[(state, text, "")]], icons)
            self.assertIn("\n| " + want.replace(" ", "&nbsp;") + " |\n", shown)
        data, _, _, tables = real()
        files = dict(tables)
        sm.original(data, "md", files)
        for name, table in files.items():
            for line in table.splitlines()[4:-2]:
                self.assertRegex(line, "[🟩🟨🟥⬜]|" + sm.EMPTY.replace(" ", "&nbsp;"), name)
                for cell in line.split(" | "):
                    self.assertLessEqual(len(re.findall("[🟩🟨🟥⬜]", cell)), 1, f"{name}: {cell}")

    def test_each_page_named_gets_both_tables(self):
        with tempfile.TemporaryDirectory() as folder:
            pages = [Path(folder) / name for name in ("en.html", "es.html")]
            for page in pages:
                page.write_text("\n".join((page.stem, sm.START, sm.END, *sm.ORIGINAL)), encoding="utf-8")
            with mock.patch.object(sm, "build", lambda source: data([["yes", "", 0, "8/8 features"], ["dev", "", 0, "0/8 features"]])), \
                    mock.patch.object(sm, "original", lambda made, fmt: "\n".join((sm.ORIGINAL[0], "both", sm.ORIGINAL[1]))):
                self.assertEqual(sm.main(["--page", *map(str, pages), "--as-of", "2027-01-02T09:00:00Z"]), 0)
            for page in pages:
                text = page.read_text(encoding="utf-8")
                self.assertTrue(text.startswith(page.stem))
                self.assertIn('<div id="tables"', text)
                self.assertIn('<div id="original-table"', text)

    def test_a_wide_readme_table_scrolls_and_its_cells_stay_on_their_lines(self):
        # The owner, 31 Dec 2026: "i allow left right scrolling, put the proper table in?" GitHub scrolls a table only
        # when its cells refuse to be squeezed, so a cell breaks after about sm.LINE characters and never at each word.
        self.assertEqual(sm.one_line("154/178 features"), "154/178\N{NO-BREAK SPACE}features")
        long = sm.one_line("word " * 40).split(" ")
        self.assertTrue(all(sm.LINE - 5 < len(line) <= sm.LINE for line in long[:-1]), long)
        for name, table in real()[3].items():
            self.assertNotRegex(table, r"\d+/\d+ (features|checkpoints|checks)|\| \d{4}-\d\d", name)

    def test_the_site_and_the_readme_hold_text_and_no_drawing(self):
        # The owner, 22 Dec 2026, of the site: "why are you using screenshot
        # [...] instead of text, for the table?"; and 31 Dec 2026, of GitHub:
        # "we need github readme to be text, so it can be translated and
        # indexed properly".
        _, page, readme, files = real()
        self.assertNotRegex(page, r"<img|<svg|\.svg|<picture|<canvas")
        translated = Path(sm.TRANSLATED)
        for path in [ROOT / "README.md", *(ROOT / translated.parent).glob(translated.name)]:
            whole = path.read_text(encoding="utf-8")
            self.assertNotRegex(whole, r"/(tables/[a-z0-9-]+|forks(-dark)?)\.svg", path.name)
            names = sm.TABLE.findall(whole)
            self.assertEqual(sorted(names), sorted([*files, "original", "forks"]), path.name)

    def test_the_readme_and_the_site_show_the_same_tables(self):
        # The owner, 22 Dec 2026: "make sure tables on github and website is
        # same! how can they be different arrangement and sorting etc". Every
        # README table has the site table's title, columns, rows, order and words.
        data, page, readme, files = real()
        icons = "|".join(re.escape(icon) for icon, _ in data["legend"].values())

        def plain(text):  # icons and the comma or dot between a count and its note aside
            return re.sub(rf"[\s,·{sm.JOINER}]|{icons}", "", html.unescape(re.sub(r"<[^>]+>", "", text)))

        tables = re.findall(r"<table[^>]*>(.*?)</table>", page, re.S)
        self.assertEqual(len(tables), len(files))
        for table, (name, text) in zip(tables, files.items()):
            cells = re.findall(r"<t[hd][^>]*>(.*?)</t[hd]>", table, re.S)
            self.assertEqual(plain(words_of(text)), plain("".join(cells)), name)
        titles = [plain(x) for x in re.findall(r"<h[34][^>]*>(.*?)</h[34]>", page)]
        self.assertEqual([plain(x.replace("\\", "")) for x in re.findall(r"(?m)^\*\*(.*)\*\*$", readme)], titles)

    def test_a_translated_page_takes_new_tables_and_keeps_its_words(self):
        old = "Vorwort\n" + sm.marked("g", "| alt |") + "\nWort\n" + sm.marked("other", "| x |")
        self.assertEqual(sm.refill(old, {"g": sm.marked("g", "| neu |")}),
                         "Vorwort\n" + sm.marked("g", "| neu |") + "\nWort\n" + sm.marked("other", "| x |"))

    def test_the_fork_table_is_taken_from_the_stats_readme(self):
        stats = "# N\n\n| Open | Count |\n|---|--:|\n| a | 1 |\n\n| # | Fork | Stars |\n|--:|---|--:|\n| 1 | x | 2 |\n\nCommits: y\n"
        self.assertEqual(sm.fork_rows(stats), sm.marked("forks", "| # | Fork | Stars |\n|--:|---|--:|\n| 1 | x | 2 |"))
        with self.assertRaises(ValueError):
            sm.fork_rows("# nothing")

    def test_sign_in_is_its_own_table_with_a_row_for_each_provider(self):
        # The owner, 22 Dec 2026: "sign in should be on it's own table, github,
        # google, apple, microsoft, etc (providers is row) column is sign in,
        # auth, cloud save, etc". It had stood as "only GitHub has it".
        grids = {g["id"]: g for g in real()[0]["grids"]}
        grid = grids["sign-in"]
        names = [r["capability"] for r in grid["rows"]]
        self.assertLessEqual({"Google", "Apple", "Microsoft", "GitHub", "Email and password"}, set(names))
        self.assertGreaterEqual(len(names), 12)
        self.assertGreaterEqual(len(grid["columns"]), 7)
        for one in grids["infra-own"]["rows"]:  # only what a single provider has
            self.assertNotRegex(one["capability"].lower(), r"sign|log ?in|auth")
            self.assertEqual(sum(c[0] != "na" for c in one["cells"]), 1, one["capability"])

    def test_no_table_is_hidden_behind_a_click(self):
        # The owner, 22 Dec 2026: "stop hiding table in click to open menu! ban it!"
        rows = [{"id": "a", "area": "cloud", "feature": "Logs", "openrattle": "Yes"}]
        d = {**data([["yes", "", 0, "1/1 features"]] * 2), "checklist": rows}
        d["grids"].append({"id": "l", "kind": "list", "area": "cloud", "title": "Cloud", "columns": ["S", "W", "D", "I"]})
        texts = [sm.render(d, "md"), sm.render(d, "html")]
        if (ROOT / sm.DATA).is_file():
            texts += [real()[1], *((ROOT / rel).read_text(encoding="utf-8") for rel in ("README.md", "site/index.html"))]
        for text in texts:
            self.assertNotRegex(text, r"<details|<summary|\bhidden\b[^<]*><table")

    def test_each_grid_is_one_table_like_a_spreadsheet(self):
        # The owner, 22 Dec 2026: "why our website the table become bullet
        # point again, i want the excel like table". A grid had been split
        # into two-column tables for phones, which read as lists.
        d = data([["yes", "", 0, "1/2 features"], ["dev", "", 0, "0/2 checks"]])
        grid = d["grids"][0]
        grid["rows"] += [{"capability": f"Cap {n}", "cells": grid["rows"][0]["cells"]} for n in "234"]
        page = sm.render(d, "html")
        self.assertEqual(page.count("<table"), 1)
        self.assertEqual(page.count("<td"), 8)
        self.assertNotIn("narrow", page)
        files = {}
        self.assertEqual(sm.render(d, "md", files).count("<!-- table:"), 1)
        self.assertIn(f"ABRunsY1/2", words_of(files["g"]))
        # many columns: still upright, as on the site, never turned on its side
        grid["columns"] = [f"P{n}" for n in range(9)]
        for row in grid["rows"]:
            row["cells"] = [["yes", "", 0, "1/2 features"]] * 9
        files = {}
        self.assertEqual(sm.render(d, "md", files).count("<!-- table:"), 1)
        self.assertTrue(words_of(files["g"]).startswith(f"P0P1P2P3P4P5P6P7P8RunsY1/2features"))

    def test_the_infra_grid_names_every_provider(self):
        root = Path(__file__).resolve().parents[2]
        if not (root / "site" / "support.json").is_file():
            self.skipTest("a copy of .github alone (ci_controls); the checkout's CI runs this")
        grids = {g["id"]: g for g in json.loads((root / "site" / "support.json").read_text(encoding="utf-8"))["grids"]}
        self.assertEqual(grids["infra"]["columns"],
                         ["Google Cloud", "AWS", "Azure", "Oracle Cloud", "Cloudflare", "Backblaze", "GitHub"])

    def test_a_full_count_is_green_and_part_of_one_is_not(self):
        # The owner, 22 Dec 2026: "why are issue with 5/5 still yellow, not
        # green?, if something not done, should be 4/5 yellow?"
        row = {"capability": "CI", "checks": ["a", "b"], "cells": [["dev", "", 3, {"checks": ["a", "b"]}], ["yes", "", 4, {"checks": ["a"]}]]}
        d = data([["yes", "", 0, {"areas": ["proofs"]}], ["dev", "", 0, {"areas": ["proofs"]}]])
        d["grids"][0]["rows"].append(row)
        rows = [{"id": "a", "area": "proofs", "openrattle": "Yes"}, {"id": "b", "area": "proofs", "openrattle": "No"}]
        got = [r["cells"] for r in sm.from_checklist(d, rows)["grids"][0]["rows"]]
        self.assertEqual([(c[0], c[3]) for c in got[1]], [("yes", "2/2 checks"), ("dev", "1/2 checks")])
        self.assertEqual([c[0] for c in got[0]], ["dev", "dev"])
        self.assertEqual([sm.colour(c) for c in ("0/5 checks", "4/5 checks", "5/5 checks", "Not planned")], ["dev", "dev", "yes", "no"])
        page = real()[1]
        counted = re.findall(r'<td class="s-([a-z]+)"[^>]*>(?:<a [^>]*>)?\S+ (\d+)/(\d+) ', page)
        self.assertGreater(len(counted), 20)
        for state, done, total in counted:
            self.assertEqual(state == "yes", done == total, (state, done, total))

    def test_the_chip_tables_compare_the_same_columns_row_by_row(self):
        # The owner, 22 Dec 2026: "cant just be 1 row, we want multiple row for
        # the google tpu, and column is competitor chips, like risc v, python,
        # pytorch etc".
        root = Path(__file__).resolve().parents[2]
        if not (root / "site" / "support.json").is_file():
            self.skipTest("a copy of .github alone (ci_controls); the checkout's CI runs this")
        chips = [g for g in json.loads((root / "site" / "support.json").read_text(encoding="utf-8"))["grids"] if g["id"].startswith("chips-")]
        columns = ["NVIDIA", "AMD", "Intel", "Apple", "Google TPU", "AWS Trainium / Inferentia", "RISC-V", "Python", "PyTorch"]
        self.assertEqual([g["columns"] for g in chips], [columns] * 3)
        for place, name in enumerate(columns):  # every column says something, not one word all the way down
            cells = [row["cells"][place] for g in chips for row in g["rows"]]
            self.assertGreaterEqual(sum(c[0] != "na" for c in cells), 10, name)
            self.assertGreaterEqual(len({c[1] for c in cells if c[1]}), 8, name)
        for grid in chips:  # the README keeps the chips in the columns too
            shown = words_of(real()[3][grid["id"]])
            self.assertTrue(shown.startswith(re.sub(r"\s", "", "".join(columns))), shown[:120])

    def test_every_feature_has_its_own_row_and_no_grid_is_one_line(self):
        # The owner, 22 Dec 2026: "why only column, where row", "why ui table
        # 86 of 120? why dont we go into more detailed, to know what in
        # development and what is done". A count is never the only answer.
        root = Path(__file__).resolve().parents[2]
        if not (root / "site" / "support.json").is_file():
            self.skipTest("a copy of .github alone (ci_controls); the checkout's CI runs this")
        data = json.loads((root / "site" / "support.json").read_text(encoding="utf-8"))
        grids = {g["id"]: g for g in data["grids"]}
        for grid in grids.values():
            if "rows" in grid:
                self.assertGreaterEqual(len(grid["rows"]), 5, grid["id"])
        self.assertEqual(grids["ui"]["columns"], ["Shared code", "Web", "macOS", "Windows", "Linux", "iOS", "Android"])
        text = (root / sm.functionality_checklist.NAME).read_text(encoding="utf-8")
        rows = sm.functionality_checklist.parse(text)[1]
        _, page, _, files = real()
        readme = (root / "README.md").read_text(encoding="utf-8")
        shown = {g["area"] for g in grids.values() if g.get("kind") in ("platforms", "list")}
        self.assertEqual({r["area"] for r in rows} - shown, {"platform"})  # that one is the first grid
        for row in rows:
            if row["area"] in shown:
                self.assertTrue(f'<th scope="row">{html.escape(row["feature"])}</th>' in page, row["id"])
        shown_in = {name: words_of(text) for name, text in files.items()}
        for grid in grids.values():  # and the README's tables show the same rows
            mine = "".join(w for n, w in shown_in.items() if re.fullmatch(re.escape(grid["id"]) + (r"-[a-z0-9]+" if "kind" in grid and grid["kind"] != "areas" else "(-1)?"), n))
            for name in [r["capability"] for r in grid.get("rows", [])] + [r["feature"] for r in rows if r["area"] == grid.get("area")]:
                self.assertIn(re.sub(r"\s", "", name), mine, grid["id"])
        for text in (page, readme):
            self.assertIn("while another app is in front", text)
            self.assertIn("https://developer.apple.com/documentation/uikit/uikeycommand", text)

    def test_the_ui_table_says_where_each_feature_works(self):
        rows = [{"id": "a", "area": "frontend", "feature": "Left click", "openrattle": "Yes"},
                {"id": "b", "area": "frontend", "feature": "Right click", "openrattle": "Yes"},
                {"id": "c", "area": "frontend", "feature": "Scroll bar", "openrattle": "No", "issue": 5},
                {"id": "d", "area": "frontend", "feature": "New here", "openrattle": "No", "issue": 6}]
        grid = {"id": "ui", "area": "frontend", "sections": [
            {"title": "Mouse", "everywhere": ["a"], "events": ["b"]}, {"title": "Layout", "missing": ["c"]}]}
        rows[2].update(done_steps=["the bar", "macOS - in the window"], open_steps=["the page", "Web - in the page"])
        lines = dict(sm.platform_rows(grid, rows))
        self.assertEqual([c[0] for c in lines["Left click"]], ["yes", "yes", "dev", "dev", "dev", "dev", "dev"])
        self.assertEqual([c[2] for c in lines["Left click"]][:4], ["2/2 checkpoints", "3/3 checkpoints", "2/3 checkpoints", "1/3 checkpoints"])
        self.assertEqual([c[2] for c in lines["Right click"]][:2], ["2/2 checkpoints", "2/3 checkpoints"])
        self.assertEqual([c[2] for c in lines["Scroll bar"]][:4], ["1/2 checkpoints", "1/3 checkpoints", "2/3 checkpoints", "0/3 checkpoints"])
        # the first table counts the others: "23 of 150", for all and for each topic
        self.assertEqual(list(lines)[:3], [sm.TOTALS, "Everything", "Mouse"])
        self.assertEqual([c[2] for c in lines["Everything"]][:4], ["2/4 features", "1/4 features", "0/4 features", "0/4 features"])
        # a test that drives a finished feature on a platform turns that cell green
        rows[1].update(web_test="a.js::b", macos_test="a.py::b")
        self.assertEqual([c[2] for c in dict(sm.platform_rows(grid, rows))["Right click"]][:4], ["2/2 checkpoints", "3/3 checkpoints", "3/3 checkpoints", "1/3 checkpoints"])
        # Phones and tablets have mice and keyboards, and Macs have touch
        # displays; only a system with no such thing at all says n/a.
        apps = {**grid, "sections": [{"title": "Apps", "desktop": ["a"], "menu-bar": ["b"], "note": "No phone has it.",
                                      "sources": [["Docs", "https://example.org/a"]]}]}
        lines2 = dict(sm.platform_rows(apps, rows))
        self.assertEqual([c[0] for c in lines2["Left click"]][5:], ["na", "na"])
        self.assertEqual([c[0] for c in lines2["Right click"]][5:], ["yes", "na"])
        with self.assertRaises(ValueError):
            sm.platform_rows({**grid, "sections": [{"title": "X", "mouze": ["a"]}]}, rows)
        self.assertNotIn("More", lines)  # a row no section names is still shown, in the last one
        self.assertEqual(list(lines)[-1], "New here")
        self.assertEqual(lines["New here"][0], ("dev", 6, "0/2 checkpoints"))
        with self.assertRaises(ValueError):
            sm.platform_rows({**grid, "sections": [{"title": "X", "web": ["gone"]}]}, rows)

    def test_a_cell_follows_its_checklist_row_by_itself(self):
        # The owner, 22 Dec 2026: "isit auto reconile? so when something done,
        # it get updated?" The row decides, not the state typed in the data,
        # so no pull request that finishes a feature has to touch the site.
        rows = [{"id": "a", "area": "cloud", "openrattle": "Yes"}, {"id": "b", "area": "cloud", "openrattle": "No"}]

        def shown(status, *ids):
            d = data([[status, "", 0, {"rows": list(ids)}], ["na", "", 0]])
            cell = sm.from_checklist(d, rows)["grids"][0]["rows"][0]["cells"][0]
            return cell[0], cell[3]

        for typed in ("yes", "dev"):
            self.assertEqual(shown(typed, "a"), ("yes", "2/2 checkpoints"))
            self.assertEqual(shown(typed, "b"), ("dev", "0/2 checkpoints"))  # never green with an open row
        self.assertEqual(shown("dev", "a", "b"), ("dev", "1/2 features"))
        rows[1].update(done_steps=["made", "A - run"], open_steps=["proved", "B - run"])
        self.assertEqual(shown("dev", "b"), ("dev", "2/3 checkpoints"))  # the column is A: B's step is not its own
        rows[1].update(done_steps=["B - made"], open_steps=["B - run"])
        self.assertEqual(shown("dev", "b"), ("dev", "0/2 checkpoints"))  # begun for B only
        with self.assertRaises(ValueError):
            shown("dev", "gone")

    def test_a_finished_row_reaches_both_without_a_change_to_the_readme(self):
        real()  # skips in a copy of .github alone
        d = json.loads((ROOT / sm.DATA).read_text(encoding="utf-8"))
        rows = sm.functionality_checklist.parse((ROOT / sm.functionality_checklist.NAME).read_text(encoding="utf-8"))[1]
        done = [{**r, "openrattle": "Yes", "test_name": "t"} if r["id"] == "signin-google" else r for r in rows]
        got = []
        for these in (rows, done):
            files = {}
            made = sm.from_checklist(d, these)
            got.append((sm.render(made, "md", files), sm.render(made, "html"), files))
        self.assertNotEqual(got[0][0], got[1][0])  # the next refresh of the README takes it
        self.assertNotEqual(got[0][1], got[1][1])
        self.assertEqual({n for n in got[0][2] if got[0][2][n] != got[1][2][n]},
                         {"sign-in", "list-cloud-yes", "list-cloud-dev", "stack-1"} & set(got[0][2]))

    def test_the_published_files_are_the_pages_tables_and_keep_their_date(self):
        d = data([["yes", "a <b> & c", 15, "4/8 features"], ["dev", "", 0, "0/8 features"]])
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "tables"
            sm.publish(d, folder, "2026-12-22T02:00:00Z")
            (folder / "g.svg").write_text("x", encoding="utf-8")
            first = json.loads((folder / "tables.json").read_text(encoding="utf-8"))
            sm.publish(d, folder, "2026-12-22T03:00:00Z")
            self.assertEqual(sorted(p.name for p in folder.iterdir()), ["original.json", "tables.json"])
            self.assertEqual(json.loads((folder / "tables.json").read_text(encoding="utf-8")), first)  # nothing new: nothing to commit
            d["grids"][0]["rows"][0]["cells"][0][0] = "dev"
            sm.publish(d, folder, "2026-12-22T04:00:00Z")
            self.assertEqual(json.loads((folder / "tables.json").read_text(encoding="utf-8"))["as_of"], "2026-12-22T04:00:00Z")
        self.assertIn(f'data-tables="{first["tables"]}"', sm.page_block({**d, "grids": data([["yes", "a <b> & c", 15, "4/8 features"], ["dev", "", 0, "0/8 features"]])["grids"]}, "2026-12-22T02:00:00Z"))
        words = lambda nodes: "".join(n if isinstance(n, str) else words(n[2]) for n in nodes)
        self.assertIn("4/8 features, a <b> & c", words(first["nodes"]))  # text, with no HTML left in it
        for bad in ("<p>", "<p></b></p>", "</p>"):
            with self.assertRaises(ValueError):
                sm.Tree(bad)

    def test_the_original_rattle_is_counted_by_origin_in_a_table_of_its_own(self):
        # The owner, 23 Dec 2026: "a seperate table, dont merge into existing one and cause confusion".
        self.assertEqual(sm.original_rows(BESIDE, BOTH), [
            ("Tools", "1/3 features", "2/3 features"), ("Web", "0/1 features", "0/1 features"), ("Everything", "1/4 features", "2/4 features")])
        for rows in (BOTH[:3], [*BOTH, {"area": "new", "openrattle": "No"}]):  # an area left out would make the sum wrong
            with self.assertRaises(ValueError):
                sm.original_rows(BESIDE, rows)
        d, page, _, files = real()
        self.assertNotIn("original", files)
        self.assertNotIn(d["original"]["title"], page)
        drawn = {}
        md, text = sm.original(d, "md", drawn), sm.original(d, "html")
        cells = re.findall(r"<t[hd](?: [^>]*)?>(.*?)</t[hd]>", text)
        self.assertEqual(re.sub(f"[🟩🟨🟥{sm.JOINER}]", "", words_of(drawn["original"])), re.sub(r"\s", "", html.unescape("".join(cells))))
        self.assertIn(drawn["original"], md)
        for name in ("README.md", "site/index.html"):
            whole = (ROOT / name).read_text(encoding="utf-8")
            self.assertLess(whole.index(sm.ORIGINAL[1]), whole.index(sm.START), name)
            self.assertEqual(whole.count(d["original"]["title"]), 1, name)

    def test_a_row_with_the_wrong_width_or_an_unknown_status_is_refused(self):
        with self.assertRaises(ValueError):
            sm.render(data([["yes", "", 0, "1/1 features"]]), "md")
        with self.assertRaises(ValueError):
            sm.render(data([["yes", "", 0, "1/1 features"], ["maybe", "", 0, "0/1 features"]]), "html")

    def test_a_checklist_cell_counts_its_areas_open_rows(self):
        d = data([["checklist", "backend", 69], ["checklist", "cloud", 70]])
        rows = [{"area": "backend", "openrattle": "Yes"}, {"area": "backend", "openrattle": "No"},
                {"area": "backend", "openrattle": "Owner don't need it"}, {"area": "cloud", "openrattle": "No"}]
        cells = sm.from_checklist(d, rows)["grids"][0]["rows"][0]["cells"]
        self.assertEqual(cells, [["dev", "", 69, "2/3 features"], ["dev", "", 70, "0/1 features"]])
        rows[1]["openrattle"] = "Yes"
        cells = sm.from_checklist(d, rows)["grids"][0]["rows"][0]["cells"]
        self.assertEqual(cells[0], ["yes", "", 69, "3/3 features"])
        with self.assertRaises(ValueError):
            sm.from_checklist(data([["checklist", "nowhere", 1], ["yes", "", 0, {"areas": ["backend"]}]]), rows)

    def test_every_cell_shows_n_of_m_and_m_grows_with_the_checklist(self):
        # The owner: every cell shows its progress as "182 of 520", and the
        # 520 grows when rows are added. A platform cell counts its areas'
        # rows done only where Rattle runs there (status yes).
        rows = [{"id": "a", "area": "proofs", "openrattle": "Yes"},
                {"id": "b", "area": "proofs", "openrattle": "No"}]
        d = data([["yes", "native", 1, {"areas": ["proofs"]}], ["dev", "", 2, {"areas": ["proofs"]}]])
        d["grids"][0]["rows"].append({"capability": "CI", "checks": ["build", "test", "lint"],
                                       "cells": [["yes", "", 3, {"checks": ["build", "test"]}],
                                                 ["dev", "", 4, {"rows": ["a", "b"]}]]})
        grid = sm.from_checklist(d, rows)["grids"][0]["rows"]
        self.assertEqual([c[3] for c in grid[0]["cells"]], ["1/2 features", "0/2 features"])
        self.assertEqual([c[3] for c in grid[1]["cells"]], ["2/3 checks", "1/2 features"])
        rows.append({"id": "c", "area": "proofs", "openrattle": "No"})
        grid = sm.from_checklist(d, rows)["grids"][0]["rows"]
        self.assertEqual(grid[0]["cells"][0][3], "1/3 features")
        for bad in ([["yes", "", 0]], [["yes", "", 0, {"rows": ["zz"]}]],
                    [["yes", "", 0, {"areas": ["nowhere"]}]]):
            with self.assertRaises(ValueError):
                sm.from_checklist(data(bad), rows)

    def test_the_published_grid_has_a_count_in_every_cell_and_no_proof_level_codes(self):
        # "dont just write a2 etc in the cell": the A1-A3 codes stay in the
        # roadmap, never as a cell's words.
        block = real()[1]
        cells = re.findall(r'<td class="s-[a-z]+"[^>]*>(.*?)</td>', block)
        self.assertGreater(len(cells), 1000)
        states = "|".join(sm.WORDS.values())
        for cell in cells:
            words = re.sub(r"<[^>]+>", "", cell)
            self.assertRegex(words, rf"^\S+ (\d+/\d+ (features|checks|checkpoints)|{states})")
            self.assertNotRegex(words, r"\bA[1-3]\b")

    def test_nothing_is_only_in_development_without_a_count(self):
        # The owner, 22 Dec 2026: "why is so many things written in dev, on
        # readme and website, it should say 23/150 etc, an actual checkpoint",
        # "i dont like roadmap, let's put all in development and write 25/150
        # checkpoint etc" and "i dont like works today as well, i prefer
        # 152/152 etc". So yellow and green are both a count and nothing else.
        _, page, readme, files = real()
        for text in (page, readme, *files.values()):
            self.assertNotRegex(html.unescape(re.sub(r"<[^>]+>", " ", text)), r"(?i)\broad ?map\b|\b(works|runs) today\b|\bpart done\b|\bin dev\b")
        self.assertEqual(set(re.findall(r'class="s-([a-z]+)"', page)), {"yes", "dev", "no", "na"})
        for state, least in (("yes", 100), ("dev", 1000)):
            cells = [re.sub(r"<[^>]+>", "", c) for c in re.findall(rf'<td class="s-{state}"[^>]*>(.*?)</td>', page)]
            self.assertGreater(len(cells), least)
            for cell in cells:
                done, total = map(int, re.match(r"\S+ (\d+)/(\d+) (?:features|checks|checkpoints)", cell).groups())
                self.assertEqual(state == "yes", done == total, cell)

    def test_a_not_planned_cell_says_so_and_counts_nothing(self):
        d = data([["no", "compile on a computer", 0], ["yes", "", 0, {"areas": ["backend"]}]])
        d["legend"] = {**LEGEND, "no": ["🔴", "Not planned"]}
        cells = sm.from_checklist(d, [{"area": "backend", "openrattle": "Yes"}])["grids"][0]["rows"][0]["cells"]
        self.assertEqual(cells[0], ["no", "compile on a computer", 0, "Not planned"])
        self.assertIn("🔴 Not planned, compile on a computer", sm.render(sm.from_checklist(d, [{"area": "backend", "openrattle": "Yes"}]), "html"))

    def test_splice_keeps_text_outside_the_markers(self):
        out = sm.splice(f"a {sm.START}old{sm.END} b", f"{sm.START}new{sm.END}")
        self.assertEqual(out, f"a {sm.START}new{sm.END} b")

    def test_the_site_table_stays_a_grid_on_a_phone(self):
        if not (Path(__file__).resolve().parents[2] / "site" / "index.html").is_file():
            self.skipTest("a copy of .github alone (ci_controls); the checkout's CI runs this")
        # The owner wants the support tables as one row-and-column grid at
        # every width, like a spreadsheet: never stacked cards, never split
        # into short lists, never words split letter by letter. Small text on
        # a phone is fine.
        root = Path(__file__).resolve().parents[2]
        css = (root / "site" / "style.css").read_text(encoding="utf-8")
        support = "\n".join(line for line in css.splitlines() if "table.support" in line)
        self.assertNotIn("display:", support)  # a table stays a table
        self.assertNotIn("attr(data-label)", css)
        # Only the reason column, which holds long file paths, may break a word.
        self.assertNotIn("anywhere", support.replace("table.support .why { overflow-wrap: anywhere; }", ""))
        # A long grid is several tables, never one in a box that scrolls (the
        # owner, 22 Dec 2026: "breakup into many table, dont squeeze into 1").
        self.assertNotRegex(css, r"max-height: *\d+vh|overflow-y: *(auto|scroll)")
        self.assertNotIn("break-all", css)
        self.assertNotRegex(css, r"\.scroll[^{]*\{[^}]*display:")  # no copy hidden at some width
        block = real()[1]
        grids = json.loads((root / "site" / "support.json").read_text(encoding="utf-8"))["grids"]
        tables = block.count("<table")
        self.assertGreaterEqual(tables, len(grids) - 1 + len(next(g for g in grids if g["id"] == "ui")["sections"]))
        for table in block.split("<table")[1:]:
            rows = table[:table.index("</table>")].count("<tr>") - 1
            if "by-platforms" in table[:60]:
                self.assertLessEqual(rows, 20, table[:200])
        readme = (root / "README.md").read_text(encoding="utf-8")
        block = readme[readme.index(sm.START):readme.index(sm.END)]
        self.assertEqual(block.count("<!-- table:"), tables)
        # On a phone the whole grid is the desktop one zoomed out, headers
        # included (the generic 14px spaced-out th rule split "COMPILER").
        phone = css[css.index("@media (max-width: 960px)"):]
        phone = phone[:phone.index("\n}\n")]
        self.assertRegex(phone, r"table\.support \{ font-size: [\d.]+vw; \}")
        self.assertIn("font-size: 1em; letter-spacing: 0", phone)


if __name__ == "__main__":
    unittest.main()
