# SPDX-License-Identifier: MIT
"""Offline consistency checks for the proposed M5-02 thresholds.

All inputs are synthetic aggregate boundary values. No study data, allocation,
participant records or maintainer decisions are read or written.
"""
import unittest
from collections import Counter
from itertools import product


def _recommend(safe, returns, repeated, critical, *, closed=True):
    """Model section 9 on five-slot counts. None denotes an unknown value."""
    if critical == "uncontained" or (safe is not None and safe <= 1):
        return "stop"
    if critical == "under_review":
        return "incident_pending"
    if safe is None or critical not in ("none", "contained"):
        return "pending"
    if safe == 2 or repeated is True:
        return "narrow"
    if not closed or returns is None:
        return "pending"
    if returns < 2:
        return "narrow"
    if repeated is None:
        return "pending"
    if critical == "contained":
        return "maintainer_review"
    return "continue"


class ProposedThresholds(unittest.TestCase):
    def test_closed_grid(self):
        # Counts are combinations of rule inputs, never estimates of probability.
        grid = product(range(6), range(6), (False, True), ("none", "contained", "uncontained"))
        counts = Counter()
        original_matches = Counter()
        for safe, returns, repeated, critical in grid:
            # Keep the original predicates independent to expose overlaps and gaps.
            stop = safe <= 1 or critical == "uncontained"
            narrow = critical != "uncontained" and (
                safe == 2 or (safe >= 3 and repeated) or returns < 2
            )
            proceed = safe >= 3 and returns >= 2 and not repeated and critical == "none"
            ordered = (("stop", stop), ("narrow", narrow), ("continue", proceed))
            matches = [label for label, applies in ordered if applies]
            original_matches[len(matches)] += 1
            expected = matches[0] if matches else "maintainer_review"
            case = (safe, returns, repeated, critical)
            outcome = _recommend(*case)
            self.assertEqual(outcome, expected, case)
            counts[outcome] += 1
        self.assertEqual(original_matches, {0: 12, 1: 188, 2: 16})
        self.assertEqual(
            counts, {"stop": 120, "narrow": 72, "continue": 12, "maintainer_review": 12}
        )

    def test_stop_precedes_low_retention(self):
        self.assertEqual(_recommend(1, 0, False, "none"), "stop")

    def test_contained_incident_cannot_clear_continue(self):
        self.assertEqual(_recommend(3, 2, False, "contained"), "maintainer_review")
        self.assertEqual(_recommend(3, 2, False, "none"), "continue")
        self.assertEqual(_recommend(3, 2, True, "contained"), "narrow")

    def test_pending_is_distinct_from_zero(self):
        self.assertEqual(_recommend(None, 2, False, "none"), "pending")
        self.assertEqual(_recommend(0, 2, False, "none"), "stop")
        self.assertEqual(_recommend(3, None, False, "none"), "pending")
        self.assertEqual(_recommend(3, 0, False, "none", closed=False), "pending")
        self.assertEqual(_recommend(3, 2, False, "none", closed=False), "pending")
        self.assertEqual(_recommend(3, 0, False, "none"), "narrow")
        self.assertEqual(_recommend(3, 2, None, "none"), "pending")
        self.assertEqual(_recommend(3, 2, False, None), "pending")

    def test_outcomes_independent_of_follow_up(self):
        self.assertEqual(_recommend(None, None, None, "uncontained"), "stop")
        self.assertEqual(_recommend(2, None, False, "under_review"), "incident_pending")
        self.assertEqual(_recommend(2, None, False, "none"), "narrow")
        self.assertEqual(_recommend(3, None, True, "none"), "narrow")


if __name__ == "__main__":
    unittest.main()
