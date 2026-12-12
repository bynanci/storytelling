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

## Inclusive byte limit

[Three additional CLI tests](../../crates/storytelling-cli/tests/draft_video_input_limit.rs)
cover direct replay, overflow and a closed output pipe. On the original
binary a 1,048,537-byte draft normalized to exactly 1,048,576 bytes.
An extra line feed made stdout 1,048,577 bytes. The receiving command
returned `input.too_large` and the replay test failed with Cargo exit 101.

The helper now omits the LF only on an exactly full successful
`--emit-v1` response. A one-byte-smaller document keeps its LF. A
one-byte-larger conversion still fails V1 validation. All three tests
passed, including exit 3 when the pipe reader is closed. JSON reports,
error ordering, the helper grammar and V1 remain unchanged. A rollback
would restore the extra byte at the boundary and needs no data migration.

```sh
cargo test --locked --release -p storytelling-cli --features draft-video-input --test draft_video_input_limit
cargo build --locked --release -p storytelling-cli --features draft-video-input
python3 scripts/check_draft_time_fractions.py target/release/storytelling
```

The [Python fraction comparison](../../scripts/check_draft_time_fractions.py)
exercises 200 decimal strings, 100 powers of two expressed as decimals and
300 constant-rate frame boundaries. On Python 3.12 with seed 1290006,
247 exact ranges and 353 overflow diagnostics matched. In a negative
control, replacing revision 1 of the first successful output's unresolved
row with JSON `true` still produced 600 matches under Python equality.
Comparing the complete expected document as sorted JSON rejects that
substitution and preserves all 600 unmodified matches. All inputs are
synthetic declarations.

## Duplicate output fields

On `3b39f78`, Python kept the last occurrence of an output key. Three
[negative controls](../../scripts/test_draft_time_fractions.py) failed to
reject duplicates in a root object, an escaped nested revision and an
error object. The comparison now checks every object's decoded names
before constructing the dictionary. All three reject, distinct objects
can reuse field names and the 600 original cases still match. The Quality
job runs both commands after building the feature-enabled release CLI.

```sh
python3 -B scripts/test_draft_time_fractions.py
python3 -B scripts/check_draft_time_fractions.py target/release/storytelling
```

## 繁體中文摘要

`--emit-v1` 輸出的 JSON 若剛好達到 1,048,576 位元組，就省略行尾換行，
讓下一個指令能直接讀取。較小的輸出仍保留換行。上方命令可重跑邊界與
有理數測試。21 個合成情境只驗證目前 A 和 V1 的結果，未驗收 B 預覽或真人操作。
比對工具逐層檢查解碼後的欄位名稱，拒絕重複鍵。CI 會重跑反例與 600 組精確時間測試。
