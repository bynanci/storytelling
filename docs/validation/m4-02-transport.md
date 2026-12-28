<!-- SPDX-License-Identifier: MIT -->
# M4-R02 · Read-only TypeScript transport verification

[繁體中文](m4-02-transport.zh-TW.md) · [Issue #108](https://github.com/bynanci/storytelling/issues/108) · [Decision](m4-02-transport-g2.md) · [Reproduction](../../examples/typescript-consumer-v1/README.md)

## Boundary and test order

The requester adopted the complete read-only design at [#151 head `999de22`](https://github.com/bynanci/storytelling/commit/999de2230d18fff1bf05383d7fe7be014a913934).
T01–T05 build on the merged `33a362c` tree. The protocol, types, examples and
[64 case descriptions](../proposals/m4-02-readonly-transport/cases.json)
are frozen G2 inputs. Several cases share a test and some require external CI
evidence. Test counts below describe actual runner output.

- **T01** · Two valid frames produced [usage and exit 2](m4-02-transport/cli-red.json)
  before the bridge. [The initial test](https://github.com/bynanci/storytelling/commit/d976a64af102970acd90bb953e08ff18ae4d715f)
  checks exact output. A follow-up test caught sequence-shaped headers accepted by
  derived struct decoding. The Rust parser now checks object shape separately.
- **T02** · Each domain operation delegates once to the existing facade. The
  [bridge](../../crates/storytelling-cli/src/readonly_transport/mod.rs) never
  opens a path. Record, OTIO and bundle come from one prepared value. The
  planner uses its original serialized result once in the response wrapper.
- **T03** · The [pre-fix Node observations](m4-02-transport/node-red.json) include two
  failing assertions for nonzero exit and bad replies. The later held-open
  prefix and close-without-exit probes failed in a 20-test run. The client
  now rejects a bad prefix on receipt and requires exit before accepting close.
- **T04** · The Linux run on Rust 1.89.0 passed 363 default and 395 all-feature
  tests in each of debug and release, with four pre-existing ignores per run.
  Formatter, all-target all-feature Clippy and rustdoc passed with warnings
  denied for lint and documentation. The unchanged consumer SDK suite passed
  14 tests and video coverage passed 8 with one existing ignore. Node 22.20.0
  and 24.22.1 each passed 24 tests and the complete demo. These are results
  for the implementation tree based on #151. Later merged work changes totals.
- **T05** · Check both Node versions on Linux, macOS and Windows as well as
  existing quality, Rust, audit and packet jobs. Check all results on the
  final PR revision, then independently on the merge commit. Hosted status
  belongs to the PR and issue. The timing experiment below is local.

## Traceability

| Requirement | Cases | Runnable checks and limitations |
| --- | --- | --- |
| M4-R02.1 | TS-G04, G10 | [Public types](../../examples/typescript-consumer-v1/src/views.ts), strict build and [closed views](../../examples/typescript-consumer-v1/src/schema.ts). Reject unknown versions and profiles. A previous compiler string in a consistent synthetic binding produces a stale review. |
| M4-R02.2 | TS-G01, G02 | [Parity](../../examples/typescript-consumer-v1/test/parity.test.mjs) checks the eight complete public values against [direct SDK calls](../../crates/storytelling-cli/examples/readonly_reference.rs). Both paths share the narrative projection mapper. [Literal checks](../../examples/typescript-consumer-v1/test/integration.test.mjs) also pin source tags, selection order, rational strings, review bytes, LF variations and ownership. |
| M4-R02.3 | TS-G03 | Process and Node tests retain the original code, nullable path and raw diagnostic bytes. Includes 21 coverage identifiers, conflicting inputs, oversized inputs in source order, and a private detail-encoding failure seam. |
| M4-R02.4 | TS-G05, G09 | Reject forbidden operations, path fields and claimed authority. Isolate fake secret variables and use synthetic sentinel files plus an executable path with spaces and shell characters. Inspect fixed invocation and compare 11 data sources to frozen hashes. Directory checks measure changed entries and bytes. They cannot prove the absence of reads or network access by arbitrary executables. |
| M4-R02.5 | TS-G06–G08 | [CLI process cases](../../crates/storytelling-cli/tests/readonly_transport.rs), [writer limits](../../crates/storytelling-cli/src/readonly_transport/output.rs) and [lifecycle probes](../../examples/typescript-consumer-v1/test/lifecycle.test.mjs) exercise byte and depth bounds, duplicate names, lossless numbers, EPIPE, output association, abort, deadline, busy state, cleanup and failure. Signal races use a fake child. |
| M4-R02.6 | TS-G10 | Follow the [clean-checkout steps](../../examples/typescript-consumer-v1/README.md). The [example](../../examples/typescript-consumer-v1/example.mjs) keeps unresolved pickup and complete rough-cut inputs separate. |
| M4-R02.7 | TS-G11 | [Feature gate](../../crates/storytelling-cli/tests/readonly_gate.rs), SDK and coverage regression tests, four workspace modes, dependency guard and hosted jobs. Existing source and oracle vectors are unchanged. |
| M4-R02.8 | TS-G12 | [Benchmark](../../examples/typescript-consumer-v1/benchmark.mjs) and [raw observations](m4-02-transport/measurements.json) with per-input hashes, per-run order, failures, timeouts, range and percentiles. |

## Reproduce Rust checks and measurements

Use the example's locked npm installation and build first. Run at repository root.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked
cargo test --workspace --locked
cargo test --workspace --locked --all-features
cargo test --workspace --locked --release
cargo test --workspace --locked --release --all-features
cargo test --locked -p storytelling-cli --test consumer_sdk --test video_coverage --test readonly_gate
cargo test --locked -p storytelling-cli --features readonly-transport --test readonly_transport --test readonly_gate --bin storytelling
python3 -B scripts/check_repo.py
git diff --check
cargo build --release --locked -p storytelling-cli --features readonly-transport --bin storytelling --example readonly_reference
node examples/typescript-consumer-v1/benchmark.mjs
```

## Local sample · 2026-12-26 UTC

Linux x64, AMD EPYC 9V74, Node 24.22.1, Rust 1.89.0 release. Each input has
five warmup pairs and 30 measured pairs. Seed 108 alternates the initial path.
Each pair checks the typed value's hash. The backend timer covers the direct SDK
call. Copy is a separate request snapshot measurement. The reference process
also includes launching the Rust example and decoding its result. Node includes
snapshot, spawn, I/O, validation, decoding and exit. These timings overlap.
The two process measurements need no subtraction. All figures are milliseconds.

| Operation | Backend median | Copy median | Reference process median | Node median | Node p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `render_narrative` | 0.220 | 0.029 | 3.487 | 3.274 | 6.301 |
| `track_revisions` | 0.348 | 0.041 | 3.647 | 4.163 | 8.195 |
| `video_coverage` | 0.196 | 0.031 | 2.936 | 3.288 | 13.387 |
| `plan_story` | 0.135 | 0.024 | 2.592 | 2.774 | 6.582 |
| `prepare_story_review` | 0.398 | 0.030 | 3.035 | 3.298 | 8.992 |

All 150 measured and 25 warmup pairs completed with matching values and zero
timeouts. Node's peak process RSS was 78,736 KiB from `process.resourceUsage()`.
Child RSS was unavailable. No release budget or speedup follows from this
machine-specific sample.

## Review, dependencies and rollback

Technical self-review. The CLI inherits the locked workspace serde version.
The isolated private package uses no runtime dependency beyond Node built-ins.
Development tools are TypeScript 5.9.3 (Apache-2.0), @types/node 22.18.6 (MIT)
and transitive undici-types 6.21.0 (MIT). The lockfile fixes tarball integrity.
Install with scripts disabled. The local npm audit reported zero known issues.

Trust the configured binary independently. Wire bounds do not cap process
memory. A caller must bound local input reads and concurrent instances. Disable
the opt-in feature and remove the local package to roll back. There is no
document or database migration. No participant observation, media probe,
approval, host operation, executor, recovery or package release is claimed.
