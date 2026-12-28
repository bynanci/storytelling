<!-- SPDX-License-Identifier: MIT -->
# Blank facilitator forms

These files contain headers/templates only. Copy them to access-controlled private storage before collecting anything. Do not fill them in this repository.

- `participants.csv`: one row per assigned slot; never add name or contact.
- `allocation.csv`: planned and actual condition/pack order. Keep the random seed private until the round is finished.
- `sessions.csv`: one row per participant-condition; timeout is 2,700 seconds and incomplete.
- `scorecard.csv` has one row per participant, condition, pack, requirement **and scorer**. Record missed, wrong, extra/collateral edits and rework separately. Use `pass`, `fail` or `not_observed`. For blind scoring, the facilitator links the condition only after saving each independent assessment.
  - Preserve each original row under its own `scorer_code`. When scores differ, link both through `adjudication_private_ref` to a private ruling with the requirement, both assessments, final ruling, rationale and reviewer code. Leave unresolved results unknown.
  - In a planned two-scorer assessment, count each agreed or adjudicated `pass` or `fail` once. A missing second score cannot establish agreement or turn the assessment into a single-scorer one. Leave disputed results unknown until adjudication.
  - In a documented single-scorer assessment, count an observed `pass` or `fail` once and report the limitation. Missing or `not_observed` results remain unknown. Two scorers reporting the same failure count as one affected participant.
  - Use separate private copies for primary and follow-up assessments. Apply the same pack-specific key in both. Keep follow-up results out of the S and D primary totals.
- `process-events.csv`: per-call tool/host timing, separate from author time.
- `ratings.csv`: one row per question and arm. Do not quote without consent.
- `follow-up.csv`: one row per enrolled participant; separately track follow-up invitation/response and actual safe completion of a second project in S during days 14–28. Intent is not actual return.
- `failures.csv`: index to the detailed private `failure-record.md`.
- `deviations.csv`: preserve planned versus actual procedure.
- `pack-freeze.csv`: one row per asset and source card. Use exact rational ranges; use neutral IDs and SHA-256, never local paths.
- `freeze-receipts.csv`: one row per pack with manifest, starter-project, source-card, answer-key and build hashes.
- `summary.csv`: report counts with denominators; unknowns are not zero.

The protocol defines the definitions and decision rules. A CSV value does not establish source truth, participant identity or human approval by itself.

## Checking a second project in S

Use a private copy of `follow-up.csv`. Retain the original 25 columns and leave unobserved fields blank. Keep declines, no response, withdrawal and missing evidence distinct. An invitation or a planned assignment cannot supply the actual session details.

1. Before recruitment, document the study clock, time zone and window endpoints relative to the second arm. Record both `session_start_private` and `session_end_private` against the frozen days 14–28 window. Starting on day 28 and submitting on day 29 misses the window, even within 45 minutes. A missing end leaves completion unverified. Retain author seconds and the timeout flag separately.
2. Check `actual_pack` against `assigned_other_pack` and the primary allocation. A primary A needs B at return and a primary B needs A. Use a fresh isolated copy. Keep the original plan even if a different pack was opened.
3. Compare the observed `storytelling_build_sha256`, `host_profile_id` and `direct_host_build_sha256` with the private freeze receipts. Record `recovery_fixture_unchanged` and a `recovery_evidence_private_ref` to the recovery observation. Preserve any mismatch or changed recovery behavior under `deviation_id` in `deviations.csv`. Such a session cannot establish a comparable return.
4. Check the actual Storytelling action, artifact receipt and separate follow-up scorecard before crediting safe completion. Only use private reference codes in these fields. Keep original scores and the five-slot primary totals unchanged.
