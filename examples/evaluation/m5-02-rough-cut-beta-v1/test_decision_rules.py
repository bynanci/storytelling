# SPDX-License-Identifier: MIT
"""Offline consistency checks for the proposed M5-02 thresholds.

Only synthetic boundaries and the blank public form. No study data, allocation,
participant records or maintainer decisions are read or written.
"""
import csv
import unittest
from collections import Counter
from itertools import product
from pathlib import Path


def _slot_count(value):
    # A five-person count can be unknown. Booleans are integers in Python.
    return value if type(value) is int and 0 <= value <= 5 else None


def _recommend(safe, returns, repeated, critical, *, closed=True):
    """Model section 9 on five-slot counts. None denotes an unknown value."""
    safe = _slot_count(safe)
    returns = _slot_count(returns)
    if critical == "uncontained" or (safe is not None and safe <= 1):
        return "stop"
    if critical == "under_review":
        return "incident_pending"
    if safe is None or critical not in ("none", "contained"):
        return "pending"
    if safe == 2 or repeated is True:
        return "narrow"
    if closed is not True or returns is None:
        return "pending"
    if returns < 2:
        return "narrow"
    if type(repeated) is not bool:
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

    def test_invalid_counts_are_unknown_even_when_they_compare_as_numbers(self):
        for value in (-1, 6, True, False, 3.0, float("nan"), float("inf"), "3", [], {}):
            with self.subTest(field="safe", value=value):
                self.assertEqual(_recommend(value, 2, False, "none"), "pending")
            with self.subTest(field="returns", value=value):
                self.assertEqual(_recommend(3, value, False, "none"), "pending")

    def test_only_confirmed_boolean_flags_can_clear_the_last_two_checks(self):
        for value in ("false", "yes", 0, 1, [], {}, None):
            with self.subTest(field="repeated", value=value):
                self.assertEqual(_recommend(3, 2, value, "none"), "pending")
            with self.subTest(field="closed", value=value):
                self.assertEqual(_recommend(3, 2, False, "none", closed=value), "pending")

    def test_bad_later_inputs_cannot_hide_a_confirmed_earlier_decision(self):
        for bad in ("unknown", -2, False, 6):
            with self.subTest(bad=bad):
                self.assertEqual(_recommend(bad, bad, bad, "uncontained"), "stop")
                self.assertEqual(_recommend(1, bad, bad, "under_review"), "stop")
                self.assertEqual(_recommend(bad, bad, bad, "under_review"), "incident_pending")
                self.assertEqual(_recommend(2, bad, bad, "none"), "narrow")
                self.assertEqual(_recommend(3, bad, True, "none"), "narrow")
                self.assertEqual(_recommend(3, 1, bad, "none"), "narrow")
                self.assertEqual(_recommend(bad, 0, True, "none"), "pending")
                self.assertEqual(_recommend(3, bad, False, "contained"), "pending")



def _return_observed(**facts):
    """Model a complete synthetic observation, never score a participant record."""
    yes = (
        "opted_in", "started", "storytelling_used", "build_matches", "profile_matches",
        "host_matches", "same_recovery", "safe_complete", "artifact_observed",
        "recovery_observed",
    )
    no = ("timed_out", "withdrawn")
    times = ("window_start", "start", "end", "window_end")
    packs = ("primary_pack", "assigned", "actual")
    # Booleans and relative integer instants here represent facts already checked
    # by a reviewer. A missing comparison is unknown, never inferred from intent.
    if any(type(facts.get(k)) is not bool for k in yes + no):
        return None
    if any(type(facts.get(k)) is not int for k in times):
        return None
    if any(not isinstance(facts.get(k), str) or not facts[k].strip() for k in packs):
        return None
    seconds = facts.get("author_seconds")
    if type(seconds) not in (int, float) or not 0 <= seconds < float("inf"):
        return None
    first, start, end, last = (facts[k] for k in times)
    primary, assigned, actual = (facts[k] for k in packs)
    return (
        all(facts[k] for k in yes) and not any(facts[k] for k in no)
        and first <= start <= end <= last and seconds <= 2700
        and (primary, assigned) in (("A", "B"), ("B", "A")) and actual == assigned
    )


class FollowUpEvidence(unittest.TestCase):
    """Synthetic checks for the proposed form. No invitation or participant input."""

    def test_blank_return_form_preserves_existing_columns(self):
        # Read only the tracked empty template, never a facilitator's private copy.
        path = Path(__file__).with_name("forms") / "follow-up.csv"
        rows = list(csv.reader(path.read_text(encoding="utf-8").splitlines(), strict=True))
        self.assertEqual(len(rows), 1)
        old = (
            "anonymous_code,consent_to_followup,invited_on_private,invitation_status,"
            "contact_attempts,followup_window_start_private,followup_window_end_private,"
            "assigned_other_pack,planned_order,actual_order,session_started,session_start_private,"
            "storytelling_action_verified,author_seconds,timeout_2700,withdrawal,project_saved,"
            "project_reopened,final_duration_seconds,safe_complete,return_outcome,"
            "artifact_id_private_ref,artifact_sha256,evidence_private_ref,notes_code"
        ).split(",")
        self.assertEqual(rows[0][:len(old)], old)
        self.assertEqual(rows[0][len(old):], [
            "session_end_private", "actual_pack", "storytelling_build_sha256",
            "host_profile_id", "direct_host_build_sha256", "recovery_fixture_unchanged",
            "recovery_evidence_private_ref", "deviation_id",
        ])
        self.assertEqual(len(rows[0]), len(set(rows[0])))

    def setUp(self):
        # Relative instants inside a synthetic window with pre-agreed boundaries.
        # The real study owner must specify the clock and endpoints before use.
        self.valid = {
            "opted_in": True, "started": True, "storytelling_used": True,
            "window_start": 10, "window_end": 20, "start": 11, "end": 19,
            "author_seconds": 2620, "primary_pack": "A", "assigned": "B", "actual": "B",
            "build_matches": True, "profile_matches": True, "host_matches": True,
            "same_recovery": True, "safe_complete": True, "timed_out": False,
            "withdrawn": False, "artifact_observed": True, "recovery_observed": True,
        }

    def test_start_alone_cannot_qualify_a_return(self):
        self.assertIs(_return_observed(**self.valid), True)
        for change in ({"start": 9}, {"end": 21}, {"start": 18, "end": 17}):
            with self.subTest(change=change):
                self.assertIs(_return_observed(**(self.valid | change)), False)

    def test_unset_timeout_flag_cannot_override_the_cap(self):
        for seconds in (2701, 2700.1):
            self.assertIs(_return_observed(**(self.valid | {"author_seconds": seconds})), False)
        for seconds in (-1, False, "5", float("nan"), float("inf")):
            self.assertIsNone(_return_observed(**(self.valid | {"author_seconds": seconds})))

    def test_assignment_and_actual_pack_are_separate(self):
        for change in ({"assigned": "A"}, {"actual": "A"}, {"actual": "C"},
                       {"primary_pack": "B"}, {"assigned": "A", "actual": "A"}):
            with self.subTest(change=change):
                self.assertIs(_return_observed(**(self.valid | change)), False)
        other = self.valid | {"primary_pack": "B", "assigned": "A", "actual": "A"}
        self.assertIs(_return_observed(**other), True)

    def test_missing_evidence_and_failed_conditions_are_distinct(self):
        for field, expected in self.valid.items():
            with self.subTest(field=field):
                self.assertIsNone(_return_observed(**(self.valid | {field: None})))
                if type(expected) is bool:
                    self.assertIs(_return_observed(**(self.valid | {field: not expected})), False)

    def test_synthetic_checks_do_not_accept_truthy_strings_or_missing_fields(self):
        for field, value in (("started", "no"), ("timed_out", "0"), ("end", "19"),
                             ("start", True), ("actual", ""), ("assigned", 1)):
            with self.subTest(field=field):
                self.assertIsNone(_return_observed(**(self.valid | {field: value})))
        self.assertIsNone(_return_observed(started=True, safe_complete=True))

    def test_partial_return_tally_does_not_change_primary_counts(self):
        for remaining in (None, False, True):
            slots = [True, True, False, False, remaining]
            total = None if None in slots else sum(slots)
            self.assertEqual(_recommend(3, total, False, "none", closed=False), "pending")
            expected = "pending" if remaining is None else "continue"
            self.assertEqual(_recommend(3, total, False, "none"), expected)
            self.assertEqual(_recommend(1, total, False, "none"), "stop")


if __name__ == "__main__":
    unittest.main()
