#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Compare a private SK-E04 v2 record with a separately frozen pilot inventory.

Only checks supplied metadata. Never starts a model, opens holdout material,
authenticates an allocation, selects a sample size or authorizes a study.
"""

import hashlib
import json
import sys
from collections import Counter
from pathlib import Path

from sk_e04_order_analysis import RecordError, _parse_record_json, analyze_record


def _index(rows, fields, key):
    if not isinstance(rows, list) or not rows:
        raise RecordError("expected a nonempty inventory")
    result = {}
    for row in rows:
        if not isinstance(row, dict) or row.keys() != fields:
            raise RecordError("unexpected inventory fields")
        label = row[key]
        if not isinstance(label, str) or not label.strip() or label in result:
            raise RecordError("missing or repeated label")
        result[label] = row
    return result


def compare_inventory(inventory, record):
    """Compare all planned cases and slots. Keep failures in the denominators."""
    # The standard decoder accepts isolated escaped UTF-16 surrogates.
    # Require both decoded documents to be representable as UTF-8 JSON.
    try:
        for document in (inventory, record):
            json.dumps(document, ensure_ascii=False, allow_nan=False).encode("utf-8")
    except (TypeError, ValueError, RecursionError) as exc:
        raise RecordError("expected UTF-8 JSON data") from exc
    if (not isinstance(inventory, dict)
            or inventory.keys() != {"schema_version", "record_kind", "cases"}
            or inventory["schema_version"] != "sk-e05-pilot-inventory/v1"):
        raise RecordError("expected a v1 pilot inventory")
    if (not isinstance(record, dict)
            or record.get("schema_version") != "skill-evaluation-order-record/v2"
            or record.get("record_kind") != inventory["record_kind"]):
        raise RecordError("record version or kind mismatch")

    # Reuse the existing validator and accounting, including explicit missing
    # calls, outcome types and both order arms for each replicate pair.
    report = analyze_record(record)
    expected = _index(inventory["cases"], {"case_id", "shared_inputs", "slots"}, "case_id")
    if report["case_count"] != len(expected):
        raise RecordError("case count differs from the frozen inventory")
    if record["record_kind"] == "observed_order_rerun":
        # This specific prerequisite concerns the original 40 R1 case labels.
        # It says nothing about the required size of a later independent study.
        if set(expected) != {f"C{i:02d}" for i in range(1, 41)}:
            raise RecordError("original R1 case roster missing or changed")

    contexts = Counter()
    for case in record["cases"]:
        plan = expected.get(case["case_id"])
        if plan is None or plan["shared_inputs"] != case["shared_inputs"]:
            raise RecordError("case or shared inputs differ from the frozen inventory")
        # Blank labels can agree across both copies without identifying anything.
        # Preserve every nonblank value exactly, including surrounding whitespace.
        model = case["shared_inputs"]["model"]
        if any(not model[field].strip() for field in ("provider", "model_id", "model_revision")):
            raise RecordError("missing model identity")
        slots = _index(plan["slots"], {"run_id", "replicate_id", "order"}, "run_id")
        if len(slots) != len(case["runs"]):
            raise RecordError("unexpected or missing scheduled slot")
        for run in case["runs"]:
            slot = slots.get(run["run_id"])
            if (slot is None or slot["replicate_id"] != run["replicate_id"]
                    or slot["order"] != run["order"]):
                raise RecordError("run, replicate or presentation order changed")
            if not run["replicate_id"].strip():
                raise RecordError("missing replicate label")
            context = run["judge_context_id"]
            if context is not None:
                if not context.strip():
                    raise RecordError("missing judge context label")
                contexts[context] += 1

    # A repeated label across cases needs inspection. The metadata cannot
    # establish whether contexts were fresh, even if all labels were distinct.
    return {
        "check": "pilot_inventory_matches",
        "can_start_holdout": False,
        "repeated_context_labels": sum(count > 1 for count in contexts.values()),
        **{field: report[field] for field in (
            "record_kind", "case_count", "case_count_with_comparable_pairs",
            "planned_pair_count", "comparable_pair_count", "incomplete_pair_count",
            "failed_pair_count", "not_attempted_pair_count", "call_outcome_counts",
            "pending_adjudication_run_count",
        )},
    }


def _read_inventory(inventory_bytes, sha256):
    if hashlib.sha256(inventory_bytes).hexdigest() != sha256:
        raise RecordError("inventory digest mismatch")
    try:
        return _parse_record_json(inventory_bytes.decode("utf-8"))
    except (ValueError, RecursionError) as exc:
        raise RecordError("invalid inventory") from exc


def _check_record(plan, record_bytes):
    try:
        return compare_inventory(plan, _parse_record_json(record_bytes.decode("utf-8")))
    except (ValueError, RecursionError) as exc:
        raise RecordError("invalid or inconsistent pilot metadata") from exc


def inspect_bytes(inventory_bytes, sha256, record_bytes):
    return _check_record(_read_inventory(inventory_bytes, sha256), record_bytes)


def main(args):
    if len(args) != 3:
        print("Usage: sk_e05_pilot_inventory.py INVENTORY SHA256 RECORD", file=sys.stderr)
        return 2
    inventory, sha256, record = args
    try:
        plan = _read_inventory(Path(inventory).read_bytes(), sha256)
        report = _check_record(plan, Path(record).read_bytes())
    except (OSError, RecordError):
        print("Pilot inventory check failed. Inspect the private inputs and pinned digest.",
              file=sys.stderr)
        return 2
    print(json.dumps(report, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
