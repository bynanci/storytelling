<!-- SPDX-License-Identifier: MIT -->
# N10-06A · Exact video-range input proposal

English · [繁體中文](README.zh-TW.md) · [Issue #129](https://github.com/bynanci/storytelling/issues/129) · [ADR 0012 candidate](../../adr/0012-draft-exact-video-range-input.md)

**State: draft-only G2 accepted; G3 implementation and local regression checks complete; automated G4 passed at implementation head 59516f2; current-head review/CI required for engineering merge.** The requester accepted candidate `f148b6d1ad0883725c0dbe5fec601f6178f5dfdf` on 2026-11-14. [The decision record](../../validation/n10-06a-g2-decision.md) preserves the exact response and limits. Base main is `52dc6c315f7b3d20693f3c51e052509997ab791b`. The command/API remains an opt-in draft interface; #107 owns any stable SDK facade. [Observed RED/GREEN, exact outputs and workspace checks](../../validation/n10-06a-exact-input.md) are retained; all six hosted jobs passed at implementation head 59516f2 in [run #483](https://github.com/bynanci/storytelling/actions/runs/43538270184); later heads need fresh checks on PR #130. [The gate inventory](../../validation/n10-06a-gates.md) records existing capability and dependencies.

## Author task and proposed input

Choose two current story units, map one to a declared asset using seconds or frame boundaries, and leave the other unresolved. The helper must preserve selection order, exact `unit_id@revision`, the unresolved reason and the original time input. The accepted V1 validator decides whether the generated declaration is valid.

The candidate wrapper has `draft_version: "n10-06a.1-draft"` and `coverage`, which holds the existing V1 fields. A mapped row's `source_range` uses one closed helper form:

```json
{"unit":"seconds","start":"2.5","end":"4.5"}
```

```json
{"unit":"frames","start_frame":"75","end_frame":"135","fps":{"numerator":"30","denominator":"1"},"timing":"constant"}
```

Both examples must become `[5/2,9/2)` seconds, serialized as canonical `numerator`/`denominator` strings. Frame IN is zero based; frame OUT is exclusive. Explicit constant timing is a declaration, not an observation of a file. VFR, unknown timing and timecode/drop-frame labels reject frame mode. Seconds use exact ASCII decimal strings and no float conversion.

The proposed default response retains each original time object and its input/output JSONPaths alongside the exact conversion, valid V1 input and unchanged V1 result. `--emit-v1` would print only the valid V1 input. Failure must emit no coverage document. A valid unresolved mapping remains visible and keeps `ready_for_planning=false`. A true value may be labeled only **“declarations can enter planning”**, never verified footage or export readiness.

## Available baseline commands

These commands exist today and read only their explicit JSON input:

```sh
cargo run --quiet --locked -p storytelling-cli -- render-video-coverage \
  tests/fixtures/narrative-video-coverage-v1/valid-unresolved.json
cargo test --locked -p storytelling-cli --test video_coverage
```

Their expected baseline behavior is documented in [the accepted N-10 record](../../validation/n10-video-coverage-cli.md). Run results for this PR must be recorded separately; an example command is not an execution receipt.

## Implementation commands and planned checks

G2 authorizes `draft-video-coverage-input <FILE|-> [--emit-v1]` behind the disabled-by-default `draft-video-input` feature. The implementation is available on this branch. Copy these commands to preview the supplied seconds example and run its focused regressions:

```sh
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/seconds-unresolved.draft.json
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/frames-30-unresolved.draft.json
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/frames-ntsc-unresolved.draft.json --emit-v1
cargo test --locked -p storytelling-engine --features draft-video-input
cargo test --locked -p storytelling-cli --features draft-video-input
```

Pass successful `--emit-v1` output unchanged to `render-video-coverage <FILE|->`, the final validator. Its 1,048,576-byte input limit includes whitespace. The helper appends a newline when it fits and omits it when the JSON alone fills the limit. Read to EOF and avoid adding a newline. A larger document returns the V1 error `input.too_large` with no coverage document. See the [CLI boundary tests](../../../crates/storytelling-cli/tests/draft_video_input_limit.rs).

| Planned check | Frozen acceptance / failure evidence |
| --- | --- |
| Exact seconds | `2.5 → 5/2`, `0.1 → 1/10`, `0 → 0/1`; trailing zeros reduce; no rounding. |
| Exact frames | `[75,135)` at `30/1 → [5/2,9/2)`; boundary `150` at `30000/1001 → 1001/200`. |
| Wide intermediates | Reduce before final u64 checks; cover representable results whose unreduced numerator/denominator exceeds u64, the 63-place decimal of `1/2^63`, and genuine overflow. |
| Helper rejection | Negative/exponent/NaN/localized/invalid decimal or frame syntax, invalid/zero fps, VFR/unknown/missing timing, duplicate keys, unknown draft fields and byte/depth limits reject with the proposed helper code and safe path. |
| Final V1 authority | Empty/reversed/out-of-duration ranges, stale references, selection order and missing mappings retain existing V1 errors and first-error order. No clamp or dropped row. |
| Read-only replay | File/stdin repetitions produce identical bytes; original inputs and directory sentinels stay unchanged; no media, network, catalog or project access. |
| Compatibility | Existing seven `video_coverage` CLI cases, Planner, Narrative, N-11, OTIO, M3/core and workspace regressions remain green. |

[Acceptance vectors](../../../tests/fixtures/n10-06a-draft/cases.json) are specifications, not observed results. The implementer must first add normal-entry tests, save their actual failing output and tested commit as RED, then implement and retain the actual passing output as GREEN. Do not invent a historical failure or mark a planned test passed.

After behavior is implemented, run workspace debug/release tests, `cargo fmt --all -- --check`, Clippy with `-D warnings`, rustdoc with warnings denied, and `python3 scripts/check_repo.py`. Final PR-head Windows, Linux, macOS and remaining required CI gates must pass. Changes to the head require fresh relevant results.

To emit validated V1 input and replay the final authority without writing a file:

```sh
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/frames-30-unresolved.draft.json --emit-v1 | \
  cargo run --quiet --locked -p storytelling-cli -- render-video-coverage -
```

The [actual seconds/30fps/NTSC preview receipts](../../validation/n10-06a/fixture-replay.json) match the expected V1 files. All three examples retain one unresolved unit. Review `conversions[].original`, exact `source_range`, input/output JSONPaths and `validation.diagnostics`; declaration readiness supplies no file or host evidence.

## Evidence ledger

| Evidence | Current state | Receipt / decision |
| --- | --- | --- |
| Draft-only G2 acceptance | `accepted_for_A_G3` | [Exact response](../../validation/n10-06a-g2-decision.md), candidate `f148b6d1ad0883725c0dbe5fec601f6178f5dfdf` |
| New helper CLI/engine RED | `observed` | [CLI RED commit and excerpts](../../validation/n10-06a/red-green-receipts.json) |
| New helper CLI/engine GREEN | `passed` | CLI 12/12; math 8/8; [receipts](../../validation/n10-06a-exact-input.md) |
| Implementation regression / final-head CI | Local checks passed; hosted results tracked separately | [Workspace checks](../../validation/n10-06a/workspace-checks.json) / [PR #130](https://github.com/bynanci/storytelling/pull/130) |
| Independent author entering seconds/frames | `not_observed` | null |
| Trusted local media binding/probe | `not_verified` | null |
| Host readback / execution authority | `blocked` | null |
| G5 release decision | `not_requested` | null |

Machine checks, media observations, author operation, host readback, maintainer acceptance and release each need their own dated source/receipt. No synthetic fixture supplies a human result. Keep private paths, media and sensitive evidence outside the public repository.

## Decision and follow-up

The requester accepted the exact candidate `f148b6d1ad0883725c0dbe5fec601f6178f5dfdf` in the active conversation:

> 接受此 G2 候選，授權 A 的 RED／GREEN 實作，保留 Draft（建議）

The [decision record](../../validation/n10-06a-g2-decision.md) authorizes the focused A implementation under ADR 0012's reviewed grammar/API/output/diagnostics. It records no signer identity or independent review. Material changes to the accepted candidate need a revised G2 decision. The [later continuation](../../validation/n10-06a-g2-decision.md#later-continuation-verified-engineering-merge-authorization) permits merging completed, verified engineering work after current-head CI and review; it supplies no independent author, media, host or G5 result.

B's richer row/advisory UX follows accepted and verified A; future SDK/UI adoption follows #107–#109. C needs its own local-file contract, threat model and privacy G2. D remains a dry-run checklist while #103/PR #117 and #104–#106 remain pending. Stop or narrow any design that hides V1's first error, silently clamps ranges, invents missing coverage, treats metadata as content proof, enables self-approval or retries an unknown host outcome. Remove the helper/feature to roll back; the accepted V1 workflow remains available.
