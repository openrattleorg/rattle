"""Tests for site_faq.py."""
import unittest

import site_faq as S

PAGE = """<script type="application/ld+json">{"@graph": [{"@type": "FAQPage", "mainEntity": [
 {"@type": "Question", "name": "Q1?", "acceptedAnswer": {"@type": "Answer", "text": "It's A1."}}]}]}</script>
<table><tr><td><strong>Q1?</strong></td><td>It&#39;s <a href="x">A1</a>.</td></tr></table>"""


class Faq(unittest.TestCase):
    def test_matching_page_passes(self):
        self.assertEqual(S.problems(PAGE), [])

    def test_question_only_in_markup(self):
        page = PAGE.replace("<tr><td><strong>Q1?</strong></td><td>It&#39;s <a href=\"x\">A1</a>.</td></tr>", "")
        self.assertEqual(S.problems(page), ["in the markup but not on the page: Q1?"])

    def test_question_only_on_page(self):
        page = PAGE.replace("</table>", "<tr><td><strong>Q2?</strong></td><td>A2</td></tr></table>")
        self.assertEqual(S.problems(page), ["on the page but not in the markup: Q2?"])

    def test_different_answer(self):
        self.assertEqual(S.problems(PAGE.replace("A1</a>", "B1</a>")), ["answers differ: Q1?"])

    def test_the_page_of_questions_is_checked_with_the_home_page(self):
        self.assertEqual(S.PAGES, ("site/index.html", "site/faq/index.html"))

    def test_the_real_page_matches(self):
        self.assertEqual(S.main([]), 0)


if __name__ == "__main__":
    unittest.main()
