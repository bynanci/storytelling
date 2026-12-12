#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Compare two release CLI builds against 902 synthetic N-04 and N-10 cases.

Run from the Storytelling repository root, passing the baseline executable first.
"""
import argparse
import collections
import copy
import hashlib
import itertools
import json
from pathlib import Path
import subprocess


def coverage_cases():
    root = Path("tests/fixtures/narrative-video-coverage-v1")
    for name in (
        "invalid-dangling-asset.json", "invalid-duplicate-field.raw",
        "invalid-missing-selected.json", "invalid-range.json",
        "invalid-stale-unit.json", "invalid-version.json",
        "valid-complete.json", "valid-unresolved.json",
    ):
        yield (root / name).read_bytes()

    for kind in ("spoken_outline", "single_illustration"):
        doc = json.loads((root / "valid-unresolved.json").read_bytes())
        narrative = doc["narrative_document"]
        narrative["units"] = [
            dict(id=f"U{i}", revision=1, origin="supplied_observation", text="Source", based_on=[])
            for i in range(5)
        ]
        pool = [dict(unit_id=u["id"], revision=1) for u in narrative["units"]]
        pool.extend([dict(unit_id="U1", revision=2), dict(unit_id="unknown", revision=1)])
        variant = dict(id=doc["variant_id"], name="Variant", kind=kind)
        if kind == "spoken_outline":
            variant["beats"] = [
                dict(id=f"b{i}", unit_ref=ref, text="Beat") for i, ref in enumerate(pool[:4])
            ]
        else:
            variant.update(unit_refs=pool[:4], brief="A brief.")
        narrative["variants"] = [variant]
        for count in range(1, 4):
            for selected in itertools.product(pool, repeat=count):
                doc["selected_unit_refs"] = selected
                doc["mappings"] = [
                    dict(unit_ref=ref, status="unresolved", reason="Missing take") for ref in selected
                ]
                yield compact(doc)


def ledger_cases():
    fixture = Path("tests/fixtures/narrative-v1/n04-revision-history-v1.json")
    original = json.loads(fixture.read_bytes())
    additions = (
        None,
        "decision",
        "author_decision",
        "accepted",
        "author_confirmed",
        "confirmed_by_author",
        "accepted_by_author",
        "extra",
    )
    for version, key in itertools.product((1, 1.0, "1", 2), additions):
        doc = copy.deepcopy(original)
        doc["schema_version"] = version
        if key is not None:
            doc["events"][0][key] = False
        yield compact(doc)
    for variants in itertools.permutations(original["base_document"]["variants"]):
        for reviews in itertools.permutations(original["events"][4:7]):
            doc = copy.deepcopy(original)
            doc["base_document"]["variants"] = variants
            doc["events"][4:7] = reviews
            yield compact(doc)
    ids = [unit["id"] for unit in original["base_document"]["units"]] + ["missing"]
    for unit_id, revision in itertools.product(ids, range(4)):
        doc = copy.deepcopy(original)
        doc["events"][-1].update(unit_id=unit_id, expected_revision=revision)
        yield compact(doc)


def compact(document):
    return json.dumps(document, ensure_ascii=False, separators=(",", ":")).encode()


def invoke(executable, command, payload):
    proc = subprocess.run(
        [executable, command, "-"], input=payload, capture_output=True, timeout=10
    )
    return proc.returncode, proc.stdout, proc.stderr


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline")
    parser.add_argument("candidate")
    args = parser.parse_args()
    binaries = [Path(arg).resolve(strict=True) for arg in (args.baseline, args.candidate)]
    digests = [hashlib.sha256(binary.read_bytes()).hexdigest() for binary in binaries]
    if digests[0] == digests[1]:
        raise RuntimeError("Identical baseline and candidate binaries")
    print("Baseline SHA-256", digests[0])
    print("Candidate SHA-256", digests[1])
    groups = [
        ("render-video-coverage", coverage_cases(), {0: 30, 1: 776}),
        ("track-narrative-revisions", ledger_cases(), {0: 43, 1: 53}),
    ]
    for command, cases, expected in groups:
        totals = collections.Counter()
        for index, payload in enumerate(cases, 1):
            before, after = [invoke(binary, command, payload) for binary in binaries]
            if before != after:
                raise RuntimeError(f"{command} mismatch at case {index}, input SHA-256 "
                                   f"{hashlib.sha256(payload).hexdigest()}")
            totals[before[0]] += 1
        if totals != expected:
            raise RuntimeError(f"Unexpected {command} exit counts {totals}")
        print(command, dict(totals))
    if digests != [hashlib.sha256(binary.read_bytes()).hexdigest() for binary in binaries]:
        raise RuntimeError("A binary changed during replay")
    print("All 902 inputs matched on exit, stdout and stderr.")


if __name__ == "__main__":
    main()
