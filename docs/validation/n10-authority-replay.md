<!-- SPDX-License-Identifier: MIT -->
# N-R10-06A · CLI authority replay for #129

2026-12-12 · Linux x86-64 · Rust 1.89.0 · base `e23b1c50e24bd7099bfbddd5346e6de229cc12f9`

The [opt-in CLI test](../../crates/storytelling-cli/tests/draft_video_input.rs)
replays [B01–B11](../proposals/n10-06b/scenarios.json) and
[B12–B21](../proposals/n10-06b/g2-review-cases.json) against the existing
draft helper and final V1 validator. It checks the [authority baseline](../proposals/n10-06b/g2-review-addendum.md#baseline-authority-replay).
The proposed B preview and hints still await a G2 decision.

```sh
cargo test --locked -p storytelling-cli --features draft-video-input --test draft_video_input replay_draft_and_v1_authority_for_all_preflight_cases -- --nocapture
```

Each case starts from a fresh copy of the [seconds fixture](../../tests/fixtures/n10-06a-draft/seconds-unresolved.draft.json)
or literal `raw_input`. The test submits the same bytes to
`draft-video-coverage-input -` with and without `--emit-v1`.

| Result | Cases | Assertions |
| --- | ---: | --- |
| Rejected | 16 | Four helper and twelve V1 errors. Exit 1, identical stdout containing only the expected stage, code and path in an error object. No partial declaration. |
| Unresolved | 4 | Exit 0, planning blocked, diagnostic at `$.mappings[1]`. B11 and B16 retain the original decoded reason. |
| Complete | 1 | Exit 0, declaration ready for planning, no diagnostics. |

For the five successes, the test passes the emitted bytes directly to
`render-video-coverage -` and compares the entire JSON result to A's
`validation`. All 47 calls require empty stderr. The working directory stays empty.

**RED negative control.** Parsing and reserializing B08's raw input in the
test removed a duplicate key. The test run exited 101. The assertion
observed `video_coverage.invalid_shape` at `$.schema_version` instead of
`draft_time.duplicate_field` at `$`. The production code was unchanged.

**GREEN.** Passing the original bytes preserved the key and all 21 cases
passed. In both debug and release the two CLI suites passed 13 draft and
8 coverage tests, with one manual timing test ignored. The default-build
test confirmed the draft command remains disabled. The existing all-feature
[CI jobs](../../.github/workflows/ci.yml) include this test. This synthetic
run supplies no evidence about authors, media bytes, Host or release readiness.
