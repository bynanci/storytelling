# SPDX-License-Identifier: MIT
"""Check both language editions against existing design cases. No host or journal."""
import json
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parent
CASES = HERE.parents[2] / "tests/fixtures/execution-contract-v1/cases.json"
GUIDES = ("README.md", "README.zh-TW.md")
EXPECTED = {"EX11", *("EX" + str(i) for i in range(13, 24)), "EX28"}


def rows(name):
    table = {}
    for line in (HERE / name).read_text(encoding="utf-8").splitlines():
        if line.startswith("| EX"):
            case, situation, outcome, action = (v.strip() for v in line[1:-1].split("|"))
            if case in table or not situation or not action:
                raise ValueError("duplicate or incomplete exercise: " + case)
            table[case] = outcome
    return table


class Runbook(unittest.TestCase):
    def test_both_languages_cover_interruption_cases(self):
        for guide in GUIDES:
            with self.subTest(guide=guide):
                self.assertEqual(set(rows(guide)), EXPECTED)

    def test_outcomes_against_design_inventory(self):
        packet = json.loads(CASES.read_text(encoding="utf-8"))
        self.assertEqual(packet["status"], "test-design-only")
        cases = {case["id"]: case["expected"] for case in packet["cases"]}
        self.assertEqual(len(cases), len(packet["cases"]))
        for guide in GUIDES:
            for case, outcome in rows(guide).items():
                with self.subTest(guide=guide, case=case):
                    expected = cases[case]
                    self.assertEqual(outcome, f"`{expected['outcome']}`")
                    self.assertEqual(expected["automatic_retries"], 0)
                    self.assertEqual(expected["undo_calls"], 0)

    def test_dry_run_preserves_both_negative_and_partial_results(self):
        directory = HERE.parents[1] / "proposals/n10-06d"
        packet = json.loads((directory / "acceptance-cases.json").read_text(encoding="utf-8"))
        self.assertEqual(packet["mode"], "dry_run_only")
        cases = {item["id"]: item["expected_review_assertions"] for item in packet["cases"]}
        self.assertEqual(len(cases), len(packet["cases"]))
        self.assertEqual(cases["D07"]["prior_operation_outcome"], "unknown")
        self.assertEqual(cases["D08"]["prior_operation_outcome"], "unknown")
        self.assertEqual(cases["D09"]["prior_operation_outcome"], "retain_actual_partial_or_not_applied")
        self.assertIs(cases["D10"]["late_response_can_overwrite"], False)
        self.assertIs(cases["D10"]["original_evidence_preserved"], True)
        links = {"D07": ["EX14"], "D08": ["EX28"], "D09": ["EX19", "EX20"], "D10": ["EX21"]}
        for guide in GUIDES:
            table = rows(guide)
            lines = (directory / guide).read_text(encoding="utf-8").splitlines()
            for name, ids in links.items():
                with self.subTest(guide=guide, case=name):
                    self.assertIs(cases[name]["automatic_retry"], False)
                    self.assertEqual(cases[name]["review_outcome"], "blocked")
                    matching = [line for line in lines if line.startswith("| " + name + " ")]
                    self.assertEqual(len(matching), 1)
                    for case in ids:
                        self.assertIn(case, matching[0])
                        if name != "D10":  # A stale update leaves any current state intact.
                            self.assertIn(table[case], matching[0])

    def test_conflicting_evidence_cannot_reuse_a_negative_snapshot(self):
        # The paired Rust fixtures exercise these V1 errors and receipt counts.
        for guide in GUIDES:
            lines = (HERE / guide).read_text(encoding="utf-8").splitlines()
            for code, count in (("journal.limit_exceeded", "4/4"), ("journal.storage", "1/4")):
                with self.subTest(guide=guide, code=code):
                    matching = [line for line in lines if line.startswith("| `" + code + "` |")]
                    self.assertEqual(len(matching), 1)
                    row = [cell.strip() for cell in matching[0].split("|")[1:-1]]
                    self.assertEqual(len(row), 6)
                    self.assertEqual(row[:2], [f"`{code}`", count])
                    self.assertEqual(row[2:5], ["`not_applied_observed`", "`unknown`", "0"])
                    self.assertTrue(row[5])

    def test_bilingual_order_and_outcomes(self):
        english, chinese = map(rows, GUIDES)
        self.assertEqual(list(english.items()), list(chinese.items()))


if __name__ == "__main__":
    unittest.main()
