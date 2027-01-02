# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
import datetime as dt
import subprocess
import time
import unittest
from unittest import mock

import automerge_bot as B
import holds

NOW = holds.when("2026-12-28T12:00:00Z")


def at(hours):
    """The moment so many hours before NOW, as GitHub writes it."""
    return (NOW - dt.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ")


def comment(hours, body, who="ann", role="MEMBER"):
    return {"createdAt": at(hours), "body": body, "authorAssociation": role, "author": {"login": who}}


def noted(held):
    """What the bot says, empty when it says nothing."""
    return holds.note(held, NOW) or ""


def pr(labelled=1, comments=(), body="", label="hold", by="bob", longer=False):
    return {"number": 7, "body": body, "author": {"login": by},
            "timelineItems": {"pageInfo": {"hasPreviousPage": longer}, "nodes": [
                {"createdAt": at(labelled), "label": {"name": label}, "actor": {"login": "Ann"}}]},
            "comments": {"pageInfo": {"hasPreviousPage": longer}, "nodes": list(comments)}}


def mine(text):
    return comment(0.2, f"{holds.MARK}\n{text}", "github-actions", "NONE")


class Note(unittest.TestCase):
    def test_a_label_without_a_reason_is_asked_about(self):
        said = holds.note(pr(), NOW)
        self.assertIn("@ann", said)
        self.assertIn("Hold: the reason", said)
        self.assertNotIn(holds.review_hold.OWNER, said)

    def test_a_reason_in_a_comment_or_in_the_description_is_enough(self):
        for held in (pr(comments=[comment(0.5, "Hold: waits for #1234")]),
                     pr(comments=[comment(1.5, "**Hold:** waits for #1234")]),
                     pr(comments=[comment(0.5, "Hold: waits for #1234", "bob", "NONE")]),
                     pr(body="Text.\n\nHold: waits for #1234\n")):
            with self.subTest(held=held):
                self.assertIsNone(holds.note(held, NOW))

    def test_what_is_no_reason(self):
        for held in (pr(comments=[comment(0.5, "Please hold: I am reading this")]),
                     pr(comments=[comment(0.5, "Hold: yes")]),
                     pr(comments=[comment(0.5, "Hold: waits for #1234", "eve", "NONE")]),
                     pr(comments=[comment(9, "Hold: waits for #1234")]),
                     pr(body="<!--\nHold: say here why it waits\n-->")):
            with self.subTest(held=held):
                self.assertIn("Please say why", noted(held))

    def test_the_owner_is_told_after_two_days_without_news(self):
        owner = "@" + holds.review_hold.OWNER
        self.assertIsNone(holds.note(pr(47, [comment(47, "Hold: waits for #1234")]), NOW))
        self.assertIn(owner, noted(pr(48, [comment(48, "Hold: waits for #1234")])))
        self.assertIn(owner, noted(pr(48)))
        self.assertIn(owner, noted(pr(48, body="Hold: waits for #1234")))

    def test_news_starts_the_two_days_again(self):
        self.assertIsNone(holds.note(pr(200, [comment(199, "Hold: waits for #1"),
                                              comment(3, "Hold: #1 is in, waits for #2")]), NOW))

    def test_the_bots_own_note_is_no_reason(self):
        held = pr(by="github-actions")
        held["comments"]["nodes"] = [mine(noted(held))]
        self.assertIn("Please say why", noted(held))

    def test_a_long_comment_takes_no_long_reading(self):
        for text in ("\n" * 60000, "<!--" * 15000):
            with self.subTest(text=text[:4]):
                start = time.process_time()
                self.assertIsNone(holds.reason(text))
                self.assertLess(time.process_time() - start, 0.5)

    def test_the_label_is_told_from_others(self):
        self.assertIsNone(holds.note(pr(200, label="bug"), NOW))


class Told(unittest.TestCase):
    def told(self, held, fresh=(), older=()):
        """What tell_holds() did: the notes it wrote and those it took back."""
        did = []

        def gh(*args, data=None):
            did.append("read")
            return {"data": {"repository": {"fresh": {"nodes": list(fresh)}, "held": {
                "nodes": [held] if held else [], "pageInfo": {"hasNextPage": False, "endCursor": None}}}}}

        def pages(path):
            return [x for x in older if path.startswith("repos/o/r/issues/7/" + ("events" if "event" in x else "comments"))]
        with mock.patch.object(B, "gh", gh), mock.patch.object(B, "REPO", "o/r"), \
                mock.patch.object(B, "gh_pages", pages), \
                mock.patch.object(B, "now", lambda: NOW), \
                mock.patch.object(B, "say", lambda number, text, mark: did.append(("say", number, text))), \
                mock.patch.object(B, "clear", lambda number, mark, text: did.append(("clear", number))):
            B.tell_holds()
        return did

    def test_a_note_is_written_once_and_taken_back(self):
        text = holds.note(pr(), NOW)
        self.assertEqual(self.told(pr()), ["read", ("say", 7, text)])
        self.assertEqual(self.told(pr(comments=[mine(text)])), ["read"])
        self.assertEqual(self.told(pr(comments=[mine(text), comment(0.1, "Hold: waits for #1234")])),
                         ["read", ("clear", 7)])
        self.assertEqual(self.told(pr(comments=[mine(holds.GONE), comment(0.1, "Hold: waits for #1234")])), ["read"])

    def test_the_note_goes_when_the_label_goes(self):
        def seen(label, text):
            return {"number": 8, "labels": {"nodes": [{"name": label}]}, "comments": {"nodes": [mine(text)]}}
        self.assertEqual(self.told(None, [seen("bug", "Please say why")]), ["read", ("clear", 8)])
        self.assertEqual(self.told(None, [seen("Hold", "Please say why"), seen("bug", holds.GONE)]), ["read"])

    def test_a_long_history_is_read_in_full(self):
        older = [{"event": "labeled", "created_at": at(60), "label": {"name": "hold"}, "actor": {"login": "ann"}},
                 {"event": "closed", "created_at": at(50)},
                 {"created_at": at(3), "body": "Hold: waits for #1234", "author_association": "MEMBER",
                  "user": {"login": "ann"}},
                 {"created_at": at(2), "body": mine("Please say why")["body"], "author_association": "NONE",
                  "user": {"login": "github-actions[bot]"}}]
        self.assertEqual(self.told(pr(label="bug", longer=True), older=older), ["read", ("clear", 7)])


if __name__ == "__main__":
    unittest.main()
