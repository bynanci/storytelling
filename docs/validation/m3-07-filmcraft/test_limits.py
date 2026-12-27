# SPDX-License-Identifier: MIT
"""Check the published limits against two archived receipts. Never invoke a host."""

import hashlib
import json
import unittest
from fractions import Fraction
from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
GUIDES = ("README.md", "README.zh-TW.md")
CLI = "064a1f55cde5f6e1ac04bcd3a5b72e5d7366905f3d7333793e78dda0c109d33f"
ARCHIVES = {
    "filmcraft-25-v1": "139244e982d627784c3bba80671c9adc579759067dc9828d86b42519653a70ff",
    "m3-03-filmcraft-v1": "669202f428c3b0a3a751cd1dcc29608f974915921453bc7346368c5ba913dbee",
}
CASES = {
    "H1": ("EX02", "EX18", "EX19"),
    "H2": ("EX03", "EX05", "EX37"),
    "H3": ("EX15", "EX16", "EX17", "EX20", "EX28"),
    "H4": ("EX11", "EX12", "EX13"),
    "H5": ("EX04", "EX29"),
    "H6": ("EX14", "EX21", "EX23"),
}


def archived(directory):
    # Only the two committed evidence files. Never open paths in a receipt.
    path = ROOT / "tests" / "oracles" / directory / "evidence.json"
    return json.loads(path.read_text(encoding="utf-8"))


class PublishedLimits(unittest.TestCase):
    def test_archived_text_in_a_checkout(self):
        for directory, expected in ARCHIVES.items():
            path = ROOT / "tests" / "oracles" / directory / "evidence.json"
            # read_text normalizes checkout line endings. These are the published
            # UTF-8/LF receipts, not hashes of a binary, media or a current project.
            data = path.read_text(encoding="utf-8").encode("utf-8")
            self.assertEqual(hashlib.sha256(data).hexdigest(), expected)

    def test_binary_identity_does_not_merge_the_projects(self):
        preview = archived("filmcraft-25-v1")
        lost = archived("m3-03-filmcraft-v1")
        for evidence in (preview, lost):
            self.assertEqual(evidence["status"], "passed")
            self.assertEqual(evidence["profile"], "filmcraft-25-picture-only-v1")
            self.assertEqual(evidence["host"]["version"], "filmcraft-cli 0.18.0")
            self.assertEqual(evidence["host"]["binary_sha256"], CLI)
        self.assertNotIn("encoded", lost)
        self.assertNotIn("lost_ack_reconciliation", preview)
        self.assertNotEqual(preview["run_root"], lost["run_root"])

    def test_preview_is_scaled_and_reuses_the_original_video(self):
        proof = archived("filmcraft-25-v1")
        native = proof["native_settings"]
        self.assertEqual([native["width"], native["height"]], [1920, 1080])
        self.assertEqual(native["frame_rate"], {"num": 25, "den": 1})
        self.assertIn("native-reopen", proof["checked_stages"])
        self.assertIn("OTIO-reimport", proof["checked_stages"])
        mapping = proof["source_to_native_mapping"]
        self.assertEqual(mapping, proof["readback_to_native_mapping"])
        self.assertEqual([m["timeline_frames"] for m in mapping], [[0, 20], [20, 25], [25, 45]])
        self.assertEqual([m["source_frames"] for m in mapping], [[1, 21], [0, 5], [25, 45]])
        self.assertEqual(mapping[0]["native_media_id"], mapping[2]["native_media_id"])
        self.assertEqual(len({m["native_clip_id"] for m in mapping}), 3)
        movie = proof["encoded"]
        self.assertEqual(movie["size"], [192, 108])
        self.assertEqual(movie["frames"], 45)
        self.assertEqual(movie["fps"], "25/1")
        self.assertEqual([Fraction(t) for t in movie["presentation_timestamps"]],
                         [Fraction(i, 25) for i in range(45)])
        colors = movie["decoded_rgb_means"]
        self.assertEqual(len(colors), 45)
        for rgb, primary in zip(colors, [0] * 20 + [2] * 5 + [1] * 20):
            self.assertEqual(len(rgb), 3)
            self.assertGreater(rgb[primary], 180)
            self.assertTrue(all(c < 70 for i, c in enumerate(rgb) if i != primary))

    def test_one_import_after_a_separate_provisioning_step(self):
        proof = archived("m3-03-filmcraft-v1")
        self.assertTrue(proof["freshness_current"])
        self.assertIs(proof["freshness_approval_granted"], False)
        self.assertTrue(all(proof[k] is True for k in (
            "source_unchanged", "review_inputs_unchanged", "empty_project_unchanged")))
        op = proof["import_operation"]
        self.assertNotEqual(op["operation_id"], proof["create_operation"]["operation_id"])
        for key in ("review_binding_sha256", "artifact_sha256"):
            self.assertEqual(op[key], proof[key])
        self.assertEqual(op["attempt_count"], 1)
        self.assertEqual([proof["retry_count"], proof["undo_count"]], [0, 0])
        self.assertEqual([e["kind"] for e in op["events"]],
                         ["prepared", "attempt_started", "response_recorded", "readback_recorded"])
        self.assertEqual(op["events"][-1]["attempt_id"], 1)
        loss = proof["lost_ack_reconciliation"]
        self.assertEqual(loss["host_process_exit"], "success")
        self.assertEqual(loss["state_before_readback"], "outcome_unknown")
        self.assertEqual(op["state"], "applied_observed")
        self.assertEqual(loss["final_state"], op["state"])
        self.assertIs(loss["late_response_rejected"], True)
        actual = proof["host_readback"]
        self.assertEqual([actual["clip_count"], actual["duration_frames"]], [1, 25])
        self.assertEqual(actual["frame_rate"], {"num": 25, "den": 1})
        self.assertIs(actual["native_media_online"], True)

    def test_each_candidate_row_is_pending_in_both_guides(self):
        path = ROOT / "tests/fixtures/execution-contract-v1/cases.json"
        cases = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(cases["status"], "test-design-only")
        reference = {case["id"]: case for case in cases["cases"]}
        for name in GUIDES:
            text = (HERE / name).read_text(encoding="utf-8")
            self.assertIn(CLI, text)
            self.assertIn("filmcraft-25-picture-only-v1", text)
            self.assertIn("192×108", text)
            for digest in ARCHIVES.values():
                self.assertIn(digest, text)
            rows = [line.split("|")[1:-1] for line in text.splitlines() if line.startswith("| H") and line[3:4].isdigit()]
            self.assertEqual([r[0].strip() for r in rows], list(CASES))
            for row in rows:
                key, scenario, ids, observation, state = [value.strip() for value in row]
                with self.subTest(guide=name, case=key):
                    self.assertTrue(scenario and observation)
                    self.assertEqual(state, "pending")
                    self.assertEqual(tuple(ids.split()), CASES[key])
                    for case_id in CASES[key]:
                        expected = reference[case_id]["expected"]
                        self.assertEqual(expected["automatic_retries"], 0)
                        self.assertEqual(expected["undo_calls"], 0)


if __name__ == "__main__":
    unittest.main()
