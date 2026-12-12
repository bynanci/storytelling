#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Compare the opt-in draft CLI with exact Python fractions on synthetic input."""

import argparse
from collections import Counter
from copy import deepcopy
from fractions import Fraction
import json
from pathlib import Path
import random
import subprocess


LIMIT = 2**64 - 1
ROOT = Path(__file__).resolve().parents[1]


def decode_output(data):
    """Reject repeated names after JSON unescaping, independently for each object."""
    def unique_object(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError("duplicate key in CLI output")
            result[key] = value
        return result

    return json.loads(data.decode("utf-8"), object_pairs_hook=unique_object)


def cases():
    rng = random.Random(1290006)
    for _ in range(200):
        places = rng.randrange(101)
        whole = rng.randrange(10 ** rng.randrange(21))
        text = str(whole)
        if places:
            text += "." + "".join(rng.choice("0123456789") for _ in range(places))
        if Fraction(text) == 0:
            text = "0.01"
        yield {"unit": "seconds", "start": "0", "end": text}, Fraction(text)
    # Long decimal spellings of negative powers of two straddle the u64 limit.
    for places in range(1, 101):
        text = "0." + str(5**places).zfill(places)
        yield {"unit": "seconds", "start": "0", "end": text}, Fraction(1, 2**places)
    for _ in range(300):
        fps = Fraction(*(rng.randrange(1, 1 << rng.randrange(1, 65)) for _ in range(2)))
        frame = rng.randrange(1, 1 << rng.randrange(1, 65))
        yield {
            "unit": "frames",
            "timing": "constant",
            "fps": {"numerator": str(fps.numerator), "denominator": str(fps.denominator)},
            "start_frame": "0",
            "end_frame": str(frame),
        }, frame / fps


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="storytelling built with draft-video-input")
    binary = parser.parse_args().binary.resolve(strict=True)
    fixture = ROOT / "tests/fixtures/n10-06a-draft/seconds-unresolved.draft.json"
    draft = json.loads(fixture.read_bytes())
    coverage = draft["coverage"]
    coverage["asset_catalog"]["assets"][0]["duration"] = {
        "numerator": str(LIMIT), "denominator": "1",
    }
    counts = Counter()
    for index, (source, expected) in enumerate(cases(), 1):
        coverage["mappings"][0]["source_range"] = source
        result = subprocess.run(
            [binary, "draft-video-coverage-input", "-", "--emit-v1"],
            input=json.dumps(draft, separators=(",", ":")).encode(),
            capture_output=True, timeout=10,
        )
        payload = decode_output(result.stdout)
        if max(expected.numerator, expected.denominator) > LIMIT:
            expected_exit = 1
            expected_payload = {"error": {
                "stage": "helper", "code": "draft_time.overflow",
                "path": "$.coverage.mappings[0].source_range."
                        + ("end_frame" if source["unit"] == "frames" else "end"),
            }}
            outcome = "overflow"
        else:
            expected_exit = 0
            expected_payload = deepcopy(coverage)
            expected_payload["mappings"][0]["source_range"] = {
                "start": {"numerator": "0", "denominator": "1"},
                "end": {"numerator": str(expected.numerator), "denominator": str(expected.denominator)},
            }
            outcome = "exact"
        # Python equality alone equates a JSON boolean with revision 1 or 0.
        same_json = json.dumps(payload, sort_keys=True, allow_nan=False) == json.dumps(
            expected_payload, sort_keys=True, allow_nan=False
        )
        if result.stderr or result.returncode != expected_exit or not same_json:
            raise RuntimeError(f"case {index} failed for {source}, expected {expected}")
        counts[outcome] += 1
    print(f"Matched {sum(counts.values())} cases", dict(counts))


if __name__ == "__main__":
    main()
