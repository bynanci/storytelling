#!/usr/bin/env python3
"""Tests for SK-E04 protocol and descriptive paired-order analysis."""

import copy
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from sk_e04_order_analysis import RecordError, analyze_record, validate_record
from sk_e05_pilot_inventory import compare_inventory, inspect_bytes


ROOT = Path(__file__).resolve().parents[1]
FIXTURE_V1 = ROOT / "docs/research/evaluations/sk-e04/fixtures/synthetic-order-pairs-v1.json"
FIXTURE_V2 = ROOT / "docs/research/evaluations/sk-e04/fixtures/synthetic-order-pairs-v2.json"
PROTOCOL_V1 = ROOT / "docs/research/evaluations/sk-e04/protocol-v1.json"
PROTOCOL_V2 = ROOT / "docs/research/evaluations/sk-e04/protocol-v2.json"


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


class OrderAnalysisTests(unittest.TestCase):
    def setUp(self):
        self.fixture = load_json(FIXTURE_V2)

    def test_protocol_freezes_missing_call_and_comparability_rules(self):
        protocol = load_json(PROTOCOL_V2)
        self.assertEqual(protocol["schema_version"], "skill-evaluation-order-protocol/v2")
        self.assertEqual(protocol["supersedes"], "skill-evaluation-order-protocol/v1")
        self.assertEqual(protocol["record_schema_version"], "skill-evaluation-order-record/v2")
        self.assertEqual(protocol["status"], "prepared_blocked")
        self.assertEqual(protocol["analysis_unit"], "case")
        inventory = protocol["evidence_inventory"]
        self.assertEqual(inventory["r1_case_count"], 40)
        self.assertEqual(inventory["r1_presentation_order"], "X_then_Y for all 40 cases")
        self.assertFalse(inventory["original_pair_texts_available_in_public_package"])
        self.assertFalse(inventory["exact_original_prompts_available"])
        self.assertFalse(inventory["judge_model_revision_and_settings_available"])
        self.assertEqual(protocol["order_only_run"]["status"], "not_started_blocked")
        self.assertIn("not_attempted", protocol["record_contract"]["run_slot_fields"]["call_outcome"])
        self.assertIn("comparable_pair_count", protocol["record_contract"]["required_denominators"])

    def test_v1_complete_record_remains_accepted(self):
        legacy = load_json(FIXTURE_V1)
        report = analyze_record(legacy)
        self.assertEqual(report["record_schema_version"], "skill-evaluation-order-record/v1")
        self.assertEqual(report["planned_pair_count"], 4)
        self.assertEqual(report["comparable_pair_count"], 4)
        self.assertEqual(report["incomplete_pair_count"], 0)
        self.assertEqual(report["mean_absolute_score_change_by_draft_and_dimension"]["X"]["factual_accuracy"], 0.25)
        self.assertEqual(report["mean_absolute_score_change_by_draft_and_dimension"]["Y"]["factual_accuracy"], 0.25)

    def test_v2_preserves_failed_and_unattempted_calls_in_denominators(self):
        report = analyze_record(self.fixture)
        self.assertEqual(report["record_kind"], "synthetic_fixture")
        self.assertEqual(report["case_count"], 4)
        self.assertEqual(report["case_count_with_comparable_pairs"], 3)
        self.assertEqual(report["planned_pair_count"], 5)
        self.assertEqual(report["comparable_pair_count"], 3)
        self.assertEqual(report["incomplete_pair_count"], 2)
        self.assertEqual(report["failed_pair_count"], 2)
        self.assertEqual(report["not_attempted_pair_count"], 1)
        self.assertEqual(report["matched_preference_flip_count"], 1)
        self.assertEqual(report["matched_preference_pair_count"], 3)
        self.assertEqual(report["matched_preference_flip_rate"], 0.333333)
        self.assertEqual(report["mean_x_minus_y_order_gap_shift"], 0.666667)
        self.assertEqual(report["call_outcome_counts"]["valid_annotation"], 7)
        self.assertEqual(report["call_outcome_counts"]["timeout"], 1)
        self.assertEqual(report["call_outcome_counts"]["refusal"], 1)
        self.assertEqual(report["call_outcome_counts"]["not_attempted"], 1)
        self.assertEqual(report["per_case"][1]["comparable_pair_count"], 0)
        self.assertIsNone(report["per_case"][1]["order_gap_shift"])
        self.assertIsNone(report["per_case"][1]["preference_flip_rate"])
        self.assertEqual(report["raw_adjudicated_disagreement_case_ids"], ["SYN-ORDER-02"])
        self.assertEqual(report["pending_adjudication_run_count"], 1)
        self.assertEqual(report["unresolved_source_check_counts"], {"insufficient": 2, "unavailable": 2})

    def test_draft_score_changes_are_not_averaged_together(self):
        one_sided = copy.deepcopy(self.fixture)
        case = one_sided["cases"][0]
        xy = next(run for run in case["runs"] if run["replicate_id"] == "R1" and run["order"] == "X_then_Y")
        yx = next(run for run in case["runs"] if run["replicate_id"] == "R1" and run["order"] == "Y_then_X")
        xy["raw"]["ratings"]["X"] = [1] * 7
        yx["raw"]["ratings"]["X"] = [5] * 7
        xy["raw"]["ratings"]["Y"] = [3] * 7
        yx["raw"]["ratings"]["Y"] = [3] * 7
        report = analyze_record(one_sided)
        changes = report["per_case"][0]["mean_absolute_score_change_by_draft_and_dimension"]
        self.assertEqual(changes["X"]["factual_accuracy"], 4.0)
        self.assertEqual(changes["Y"]["factual_accuracy"], 0.0)

    def test_case_without_comparable_pairs_is_kept_with_null_metrics(self):
        no_results = copy.deepcopy(self.fixture)
        case = no_results["cases"][2]
        for run in case["runs"]:
            run.update({
                "call_outcome": "not_attempted",
                "judge_context_id": None,
                "raw_output_sha256": None,
                "raw_output_ref": None,
                "raw": None,
                "adjudicated": None,
            })
        report = analyze_record(no_results)
        self.assertEqual(report["case_count"], 4)
        self.assertEqual(report["case_count_with_comparable_pairs"], 2)
        self.assertEqual(report["per_case"][2]["planned_pair_count"], 1)
        self.assertEqual(report["per_case"][2]["comparable_pair_count"], 0)
        self.assertIsNone(report["per_case"][2]["preference_profile_xy"])
        self.assertIsNone(report["per_case"][2]["mean_absolute_score_change_by_draft_and_dimension"]["X"]["clarity"])

    def test_invalid_annotation_and_request_error_are_counted_as_failures(self):
        for outcome in ("invalid_annotation", "request_error"):
            with self.subTest(outcome=outcome):
                record = copy.deepcopy(self.fixture)
                run = next(run for case in record["cases"] for run in case["runs"]
                           if run["call_outcome"] == "valid_annotation")
                run["call_outcome"] = outcome
                run["raw"] = None
                run["adjudicated"] = None
                if outcome == "request_error":
                    run["raw_output_sha256"] = None
                    run["raw_output_ref"] = None
                report = analyze_record(record)
                self.assertEqual(report["call_outcome_counts"][outcome], 1)
                self.assertEqual(report["failed_call_count"], 3)
                self.assertEqual(report["failed_pair_count"], 3)

    def test_observed_run_requires_two_replicate_pairs_per_case(self):
        observed = copy.deepcopy(self.fixture)
        observed["record_kind"] = "observed_order_rerun"
        with self.assertRaises(RecordError):
            validate_record(observed)

    def test_all_incomplete_record_has_null_aggregate_comparisons(self):
        no_results = copy.deepcopy(self.fixture)
        for case in no_results["cases"]:
            for run in case["runs"]:
                run.update({
                    "call_outcome": "not_attempted",
                    "judge_context_id": None,
                    "raw_output_sha256": None,
                    "raw_output_ref": None,
                    "raw": None,
                    "adjudicated": None,
                })
        report = analyze_record(no_results)
        self.assertEqual(report["comparable_pair_count"], 0)
        self.assertIsNone(report["matched_preference_flip_rate"])
        self.assertIsNone(report["mean_x_minus_y_order_gap_shift"])
        self.assertIsNone(report["mean_absolute_score_change_by_draft_and_dimension"]["X"]["clarity"])

    def test_missing_order_slot_cannot_be_silently_omitted(self):
        bad = copy.deepcopy(self.fixture)
        bad["cases"][0]["runs"].pop()
        with self.assertRaises(RecordError):
            validate_record(bad)

    def test_not_attempted_requires_null_context_and_evidence(self):
        bad = copy.deepcopy(self.fixture)
        not_attempted = next(run for case in bad["cases"] for run in case["runs"]
                             if run["call_outcome"] == "not_attempted")
        not_attempted["judge_context_id"] = "CTX-SHOULD-NOT-EXIST"
        with self.assertRaises(RecordError):
            validate_record(bad)

    def test_output_digest_and_opaque_reference_must_match_presence(self):
        bad = copy.deepcopy(self.fixture)
        timeout = next(run for case in bad["cases"] for run in case["runs"]
                       if run["call_outcome"] == "timeout")
        timeout["raw_output_ref"] = None
        with self.assertRaises(RecordError):
            validate_record(bad)

    def test_refusal_keeps_raw_artifact_but_no_annotation(self):
        bad = copy.deepcopy(self.fixture)
        refusal = next(run for case in bad["cases"] for run in case["runs"]
                       if run["call_outcome"] == "refusal")
        refusal["raw"] = {"unexpected": "parsed result"}
        with self.assertRaises(RecordError):
            validate_record(bad)

    def test_rejects_order_mutation_and_prompt_rubric_model_drift(self):
        bad_order = copy.deepcopy(self.fixture)
        bad_order["cases"][0]["runs"][1]["order"] = "X_then_Y"
        with self.assertRaises(RecordError):
            validate_record(bad_order)
        bad_model = copy.deepcopy(self.fixture)
        bad_model["cases"][1]["shared_inputs"]["model"]["model_revision"] = "fixture-v2"
        with self.assertRaises(RecordError):
            validate_record(bad_model)

    def test_rejects_history_score_leak_and_bad_annotation(self):
        bad_history = copy.deepcopy(self.fixture)
        bad_history["cases"][0]["r1_preference"] = "X"
        with self.assertRaises(RecordError):
            validate_record(bad_history)
        bad_score = copy.deepcopy(self.fixture)
        good_run = next(run for case in bad_score["cases"] for run in case["runs"]
                        if run["call_outcome"] == "valid_annotation")
        good_run["raw"]["ratings"]["X"][0] = True
        with self.assertRaises(RecordError):
            validate_record(bad_score)

    def run_cli_bytes(self, data, env=None):
        with tempfile.TemporaryDirectory(prefix="sk-e04-input-") as directory:
            path = Path(directory) / "record.json"
            path.write_bytes(data)
            return subprocess.run(
                [sys.executable, str(ROOT / "scripts/sk_e04_order_analysis.py"), "analyze", str(path)],
                cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env,
            )

    def assert_cli_rejects(self, data, env=None):
        result = self.run_cli_bytes(data, env=env)
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertIn("sk_e04_order_analysis:", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_cli_rejects_duplicate_members_before_outcome_accounting(self):
        encoded = json.dumps(self.fixture)
        mutations = (
            ('"record_kind": "synthetic_fixture"',
             '"record_kind": "synthetic_fixture", "record_kind": "synthetic_fixture"'),
            ('"call_outcome": "valid_annotation"',
             '"call_outcome": "timeout", "call_outcome": "valid_annotation"'),
            ('"preference": "X"', '"preference": "Y", "preference": "X"'),
        )
        for original, replacement in mutations:
            with self.subTest(member=original):
                self.assert_cli_rejects(encoded.replace(original, replacement, 1).encode("utf-8"))

    def test_cli_rejects_nonfinite_numbers_and_invalid_utf8(self):
        for constant in ("NaN", "Infinity", "-Infinity"):
            with self.subTest(constant=constant):
                encoded = json.dumps(self.fixture).replace(
                    '"schema_version": "skill-evaluation-order-record/v2"',
                    '"schema_version": ' + constant, 1,
                )
                self.assert_cli_rejects(encoded.encode("utf-8"))
        self.assert_cli_rejects(b"\xff")

    def test_duplicate_member_diagnostic_does_not_echo_control_text(self):
        payload = b'{"untrusted\\n\\u001b[31m":0,"untrusted\\n\\u001b[31m":1}'
        result = self.run_cli_bytes(payload)
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stdout, "")
        self.assertEqual(len(result.stderr.splitlines()), 1)
        self.assertNotIn("\x1b", result.stderr)

    def test_cli_bounds_existing_json_integer_conversion_failure(self):
        payload = b'{"schema_version":' + b"1" * 4301 + b"}"
        self.assert_cli_rejects(payload, env={**os.environ, "PYTHONINTMAXSTRDIGITS": "4300"})

    def test_cli_bounds_invalid_discriminant_types(self):
        for field in ("schema_version", "record_kind"):
            for value in (None, False, 1, 1.5, [], {}):
                with self.subTest(field=field, value=value):
                    record = copy.deepcopy(self.fixture)
                    record[field] = value
                    self.assert_cli_rejects(json.dumps(record).encode("utf-8"))

    def test_api_rejects_unhashable_discriminants_as_record_errors(self):
        for field in ("schema_version", "record_kind"):
            for value in ([], {}):
                with self.subTest(field=field, value=value):
                    record = copy.deepcopy(self.fixture)
                    record[field] = value
                    with self.assertRaises(RecordError):
                        validate_record(record)

    def test_rejects_one_artifact_id_bound_to_conflicting_digests(self):
        for target_case, target_run in ((0, 1), (2, 0)):
            with self.subTest(case=target_case, run=target_run):
                record = copy.deepcopy(self.fixture)
                original = record["cases"][0]["runs"][0]
                target = record["cases"][target_case]["runs"][target_run]
                target["raw_output_ref"] = original["raw_output_ref"]
                with self.assertRaises(RecordError):
                    validate_record(record)

    def test_cli_rejects_conflicting_artifact_identity(self):
        record = copy.deepcopy(self.fixture)
        first, second = record["cases"][0]["runs"][:2]
        second["raw_output_ref"] = first["raw_output_ref"]
        self.assert_cli_rejects(json.dumps(record).encode("utf-8"))

    def test_repeated_artifact_id_with_same_digest_remains_accepted(self):
        record = copy.deepcopy(self.fixture)
        original = record["cases"][0]["runs"][0]
        target = record["cases"][2]["runs"][0]
        target["raw_output_ref"] = original["raw_output_ref"]
        target["raw_output_sha256"] = original["raw_output_sha256"]
        report = analyze_record(record)
        self.assertEqual(report["planned_pair_count"], 5)
        self.assertEqual(report["comparable_pair_count"], 3)
        self.assertEqual(report["failed_call_count"], 2)

    def test_cli_emits_valid_json_for_v2_synthetic_fixture(self):
        result = subprocess.run(
            [sys.executable, str(ROOT / "scripts/sk_e04_order_analysis.py"), "analyze", str(FIXTURE_V2)],
            cwd=ROOT, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        )
        report = json.loads(result.stdout)
        self.assertEqual(report["case_count"], 4)
        self.assertEqual(report["analysis_kind"], "descriptive_only")
        self.assertEqual(report["incomplete_pair_count"], 2)
        self.assertEqual(report["call_outcome_counts"]["timeout"], 1)


class PilotInventoryTests(unittest.TestCase):
    """Only synthetic SK-E04 metadata. No unseen material or model calls."""

    def setUp(self):
        self.record = load_json(FIXTURE_V2)
        # Test convenience only. Real schedules must come from the frozen allocation.
        self.inventory = {
            "schema_version": "sk-e05-pilot-inventory/v1",
            "record_kind": "synthetic_fixture",
            "cases": [
                {
                    "case_id": case["case_id"],
                    "shared_inputs": copy.deepcopy(case["shared_inputs"]),
                    "slots": [
                        {key: run[key] for key in ("run_id", "replicate_id", "order")}
                        for run in case["runs"]
                    ],
                }
                for case in self.record["cases"]
            ],
        }

    def test_missing_case_or_whole_pair_changes_the_denominator(self):
        for change in ("case", "pair"):
            with self.subTest(change=change):
                record = copy.deepcopy(self.record)
                if change == "case":
                    record["cases"].pop()
                else:
                    del record["cases"][0]["runs"][2:]
                # An internally valid table cannot reveal what was left out.
                self.assertEqual(analyze_record(record)["planned_pair_count"], 4)
                with self.assertRaises(RecordError):
                    compare_inventory(self.inventory, record)

    def test_same_total_can_hide_swapped_run_ids_or_changed_inputs(self):
        for change in ("run", "packet", "replicate", "extra"):
            with self.subTest(change=change):
                record = copy.deepcopy(self.record)
                case = record["cases"][0]
                first, second = case["runs"][:2]
                if change == "run":
                    first["run_id"], second["run_id"] = second["run_id"], first["run_id"]
                elif change == "packet":
                    case["shared_inputs"]["packet_sha256"] = "4" * 64
                elif change == "replicate":
                    first["replicate_id"] = second["replicate_id"] = "later"
                else:
                    self.assertEqual(len(case["runs"]), 4)
                    self.inventory["cases"][0]["slots"] = self.inventory["cases"][0]["slots"][:2]
                self.assertEqual(analyze_record(record)["planned_pair_count"], 5)
                with self.assertRaises(RecordError):
                    compare_inventory(self.inventory, record)

    def test_duplicate_cases_and_slots_are_not_collapsed(self):
        for entry in ("case", "slot", "field"):
            with self.subTest(entry=entry):
                plan = copy.deepcopy(self.inventory)
                first = plan["cases"][0]
                if entry == "case":
                    plan["cases"].append(first)
                elif entry == "slot":
                    first["slots"].append(first["slots"][0])
                else:
                    first["slots"][0]["call_outcome"] = "valid_annotation"
                with self.assertRaises(RecordError):
                    compare_inventory(plan, self.record)

    def test_reordered_rows_keep_failures_without_echoing_private_fields(self):
        self.record["cases"].reverse()
        for case in self.record["cases"]:
            case["runs"].reverse()
        before = copy.deepcopy(self.record)
        report = compare_inventory(self.inventory, self.record)
        self.assertEqual(before, self.record)
        self.assertEqual(report["case_count"], 4)
        self.assertEqual(report["planned_pair_count"], 5)
        self.assertEqual(report["comparable_pair_count"], 3)
        self.assertEqual(report["incomplete_pair_count"], 2)
        self.assertEqual(report["failed_pair_count"], 2)
        self.assertEqual(report["not_attempted_pair_count"], 1)
        self.assertEqual(report["record_kind"], "synthetic_fixture")
        self.assertIs(report["can_start_holdout"], False)
        self.assertNotIn("SYN-ORDER", json.dumps(report))
        self.assertNotIn("rationale", json.dumps(report))

    def test_shared_context_label_is_reported_separately(self):
        a, b = self.record["cases"][:2]
        b["runs"][0]["judge_context_id"] = a["runs"][0]["judge_context_id"]
        report = compare_inventory(self.inventory, self.record)
        self.assertEqual(report["repeated_context_labels"], 1)
        self.assertIs(report["can_start_holdout"], False)

    def test_labels_and_protocol_versions_do_not_promote_examples(self):
        with self.assertRaises(RecordError):
            compare_inventory(self.inventory, load_json(FIXTURE_V1))
        self.inventory["record_kind"] = "observed_order_rerun"
        with self.assertRaises(RecordError):
            compare_inventory(self.inventory, self.record)
        self.record["record_kind"] = "observed_order_rerun"
        self.record["cases"] = self.record["cases"][:1]
        self.inventory["cases"] = self.inventory["cases"][:1]
        validate_record(self.record)
        with self.assertRaises(RecordError):
            compare_inventory(self.inventory, self.record)

    def test_matching_original_roster_still_cannot_start_a_holdout(self):
        # Exercise only the label rules. All rows are copies of a public synthetic case.
        self.record["record_kind"] = self.inventory["record_kind"] = "observed_order_rerun"
        for obj in [self.inventory, self.record]:
            template = obj["cases"][0]
            obj["cases"] = [dict(copy.deepcopy(template), case_id=f"C{i:02d}")
                            for i in range(1, 41)]
        report = compare_inventory(self.inventory, self.record)
        self.assertEqual(report["planned_pair_count"], 80)
        self.assertGreater(report["repeated_context_labels"], 0)
        self.assertIs(report["can_start_holdout"], False)
        for obj in [self.inventory, self.record]:
            obj["cases"][-1]["case_id"] = "C41"
        with self.assertRaises(RecordError):
            compare_inventory(self.inventory, self.record)

    def test_compare_rejects_extra_plan_fields_and_invalid_slots(self):
        for change in ("extra", "version", "case_id", "slots", "unhashable", "pair"):
            with self.subTest(change=change):
                plan = copy.deepcopy(self.inventory)
                case = plan["cases"][0]
                if change == "extra":
                    plan["score"] = 5
                elif change == "version":
                    plan["schema_version"] = "sk-e05-pilot-inventory/v2"
                elif change == "case_id":
                    case["case_id"] = []
                elif change == "slots":
                    case["slots"] = None
                elif change == "unhashable":
                    case["slots"][0]["replicate_id"] = {}
                else:
                    case["slots"].pop()
                with self.assertRaises(RecordError):
                    compare_inventory(plan, self.record)

    def test_byte_pin_precedes_decoding_and_output_is_aggregate_only(self):
        plan = json.dumps(self.inventory).encode()
        submitted = json.dumps(self.record).encode()
        pin = hashlib.sha256(plan).hexdigest()
        report = inspect_bytes(plan, pin, submitted)
        self.assertEqual(report, compare_inventory(self.inventory, self.record))
        with self.assertRaises(RecordError):
            inspect_bytes(plan + b" ", pin, submitted)
        for raw in [b'{"a":true,"a":false}', b"\xff", b"NaN", b"[" * 2000 + b"]" * 2000]:
            with self.subTest(payload_length=len(raw)):
                with self.assertRaises(RecordError):
                    inspect_bytes(raw, hashlib.sha256(raw).hexdigest(), submitted)
                with self.assertRaises(RecordError):
                    inspect_bytes(plan, pin, raw)

    def test_rejects_unpaired_surrogates_before_comparing_identifiers(self):
        plan = self.inventory["cases"][0]
        case = self.record["cases"][0]
        plan["case_id"] = case["case_id"] = "bad-" + chr(0xD800)

        data = json.dumps(self.inventory).encode()
        with self.assertRaises(RecordError):
            inspect_bytes(data, hashlib.sha256(data).hexdigest(), json.dumps(self.record).encode())

    def test_blank_labels_cannot_count_as_complete_metadata(self):
        for blank in (" ", "\t\n", "\u3000"):
            for field in ("provider", "model_id", "model_revision", "replicate_id",
                          "judge_context_id", "run_id", "case_id"):
                with self.subTest(blank=repr(blank), field=field):
                    record = copy.deepcopy(self.record)
                    plan = copy.deepcopy(self.inventory)
                    here = record["cases"][0]
                    frozen = plan["cases"][0]
                    if field == "judge_context_id":
                        # Even a timeout has an attempted call and needs a context.
                        here["runs"][2][field] = blank
                    elif field == "replicate_id":
                        for row in here["runs"][:2] + frozen["slots"][:2]:
                            row[field] = blank
                    elif field == "run_id":
                        here["runs"][0][field] = frozen["slots"][0][field] = blank
                    elif field == "case_id":
                        here[field] = frozen[field] = blank
                    else:
                        for case in record["cases"] + plan["cases"]:
                            case["shared_inputs"]["model"][field] = blank
                    data = json.dumps(plan).encode()
                    with self.assertRaises(RecordError):
                        inspect_bytes(data, hashlib.sha256(data).hexdigest(),
                                      json.dumps(record).encode())

    def test_compare_labels_exactly_without_trimming_or_reassigning_contexts(self):
        plan = copy.deepcopy(self.inventory)
        record = copy.deepcopy(self.record)
        rows = record["cases"][0]["runs"]
        for run in rows[:2]:
            run["replicate_id"] = " R1 "
        with self.assertRaises(RecordError):
            compare_inventory(plan, record)
        for slot in plan["cases"][0]["slots"][:2]:
            slot["replicate_id"] = " R1 "
        # Distinct labels are not evidence of isolation. Do not normalize them.
        rows[0]["judge_context_id"] = "session"
        rows[1]["judge_context_id"] = " session "
        saved = copy.deepcopy((plan, record))
        report = compare_inventory(plan, record)
        self.assertEqual(report["repeated_context_labels"], 0)
        self.assertEqual(report["planned_pair_count"], 5)
        self.assertEqual(report["comparable_pair_count"], 3)
        self.assertIs(report["can_start_holdout"], False)
        self.assertEqual((plan, record), saved)

    def test_cli_keeps_metadata_and_paths_out_of_diagnostics(self):
        with tempfile.TemporaryDirectory(prefix="PRIVATE-inventory-") as directory:
            plan = Path(directory) / "PRIVATE-plan.json"
            submitted = Path(directory) / "PRIVATE-record.json"
            data = json.dumps(self.inventory).encode()
            plan.write_bytes(data)
            pin = hashlib.sha256(data).hexdigest()
            command = [sys.executable, str(ROOT / "scripts/sk_e05_pilot_inventory.py"),
                       str(plan), pin, str(submitted)]
            submitted.write_bytes(json.dumps(self.record).encode())
            ok = subprocess.run(command, capture_output=True, text=True, check=True)
            self.assertEqual(ok.stderr, "")
            self.assertIs(json.loads(ok.stdout)["can_start_holdout"], False)
            blank = copy.deepcopy(self.record)
            blank["cases"][0]["runs"][2]["judge_context_id"] = "\u3000"
            submitted.write_bytes(json.dumps(blank).encode())
            missing = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(missing.returncode, 2)
            self.assertEqual(missing.stdout, "")
            self.assertNotIn("PRIVATE", missing.stderr)
            self.assertEqual(len(missing.stderr.splitlines()), 1)
            submitted.write_bytes(json.dumps(self.record).encode())
            # Reject a mismatched inventory pin even with an otherwise valid record.
            bad_pin = command.copy()
            bad_pin[3] = "0" * 64
            mismatch = subprocess.run(bad_pin, capture_output=True, text=True)
            self.assertEqual(mismatch.returncode, 2)
            self.assertEqual(mismatch.stdout, "")
            self.assertNotIn("PRIVATE", mismatch.stderr)
            for bad in [b'{"PRIVATE":null}', b'{"PRIVATE":1,"PRIVATE":2}', b"\xff", None]:
                if bad is None:
                    submitted.unlink()
                else:
                    submitted.write_bytes(bad)
                result = subprocess.run(command, capture_output=True, text=True)
                self.assertEqual(result.returncode, 2)
                self.assertEqual(result.stdout, "")
                self.assertNotIn("PRIVATE", result.stderr)
                self.assertEqual(len(result.stderr.splitlines()), 1)
            self.assertEqual(plan.read_bytes(), data)


if __name__ == "__main__":
    unittest.main()
