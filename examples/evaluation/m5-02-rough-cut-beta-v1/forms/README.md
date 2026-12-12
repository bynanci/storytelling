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

