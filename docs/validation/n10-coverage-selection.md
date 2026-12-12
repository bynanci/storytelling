<!-- SPDX-License-Identifier: MIT -->
# N-R10 · Coverage selection cost

Baseline `e6e9181806ddc3c23acff7002756a1bfebb41242` · 2026-12-12 · [ADR 0010](../adr/0010-narrative-video-coverage-v1.md) · [CLI regression and manual benchmark](../../crates/storytelling-cli/tests/video_coverage.rs)

## Scope and decision

An author may select an ordered subset of up to 512 variant references.
The previous validator restarted a search at the first reference for each
selection. It also constructed every narrative projection, decoded the same
embedded document again and rebuilt the unit index.

Use the [same strict parser and semantic validator](../../crates/storytelling-engine/src/narrative.rs)
as narrative rendering. Check all variants before resolving the requested
one. Reuse the validator's borrowed unit index. The [coverage engine](../../crates/storytelling-engine/src/narrative_video_coverage.rs)
borrows references from the selected variant in source order. Only narrative
rendering constructs a text projection.

Validated variants reject repeated units. The next valid match must therefore
be in the suffix after the last match. Move the cursor forward on success.
On failure, inspect the consumed prefix once to distinguish a reversed
selection from a unit outside the variant. The first failure ends the scan.
Cost for this search is linear in variant length, including for sparse and
rejected selections. The complete operation still includes parsing, tree
lookups, mapping checks and result construction.

## Isolated coverage regression evidence

The first experiment used the baseline plus the coverage change and the
shared `parse_document` and `validate_document` extraction. It predates
the revision-ledger changes, the return-index optimization in reference
resolution and PR #161. Integrated results follow the original measurements.

1. Before changing behavior, the original seven CLI tests and the new
   `full_and_sparse_coverage_keep_order_and_first_error_at_the_limit` passed.
   The new test checks all 512 unresolved rows, a sparse subsequence, a late
   inversion, stale and duplicate precedence, and a nested narrative error.
2. RED. Extract the original search into `advance_selection`, keeping its
   full-slice `position` search and checking `position < *next` before
   advancing to `position + 1`. Run the comparison-count test below. It
   failed with exit 101, observed 131,328 visits against the required 512.
3. GREEN. With the forward scan the same assertion passed at 512. All eight
   CLI regressions and 14 SDK tests passed in release. The timing method is
   opt-in. CI makes no wall-clock assertion.
4. Compare the baseline and candidate release CLI through
   `render-video-coverage -`. Exit code, stdout and stderr matched for 806
   cases (30 successes, 776 rejections). Eight inputs were the existing
   valid/invalid fixtures. For each variant kind, create five units U0–U4 at
   revision 1, include U0–U3 in the variant, and enumerate every length 1–3
   selection with replacement over the five current references plus U1@2
   and unknown@1. Supply matching unresolved rows in selection order.
5. Local all-feature workspace tests passed in debug and release (371 passed,
   4 ignored in each). Formatting, all-target all-feature Clippy with warnings
   denied, rustdoc with warnings denied and the repository check also passed.

```sh
cargo test --locked -p storytelling-engine ordered_selection_visits_each_variant_reference_once
cargo test --release --locked -p storytelling-cli --test video_coverage --test consumer_sdk
cargo test --release --locked -p storytelling-cli --test video_coverage benchmark_coverage_selection -- --ignored --exact --nocapture
```

## Paired synthetic measurements

Linux x86-64, Rust 1.89.0, pinned to one logical CPU on a shared worker.
Build release test binaries for both versions using the same workload from
the candidate's CLI test file. Each process generates its documents before
timing. Each batch warms up once, then measures the public engine entry
`render_narrative_video_coverage` including result destruction. The fixtures
use 71-byte IDs with a common prefix, one spoken variant and one unresolved
row per selected unit. Report integer nanoseconds per call within each batch.
Run 12 pairs alternating baseline-first and candidate-first. The percentage is
the median of (baseline − candidate) / baseline per pair. Separate column
medians may yield a different ratio.

| Units | Input bytes | Calls per batch | Baseline median | Candidate median | Median paired reduction | Faster pairs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 1,729 | 1,000 | 34.09 µs | 31.77 µs | 7.98% | 11/12 |
| 128 | 73,821 | 25 | 1.621 ms | 1.427 ms | 11.94% | 11/12 |
| 512 | 293,853 | 8 | 6.767 ms | 5.613 ms | 17.24% | 11/12 |

Each cell below shows baseline / candidate nanoseconds per call. Retain slow
runs, including pair 5. These observations cover synthetic engine calls on
this machine. Process startup, author time, media files and Host operations
are outside the measurement.

| Pair | 2 units | 128 units | 512 units |
| ---: | ---: | ---: | ---: |
| 1 | 46721 / 30892 | 2107507 / 1488344 | 9164683 / 5642397 |
| 2 | 34705 / 31747 | 1682693 / 1440397 | 7203857 / 5906963 |
| 3 | 35166 / 32249 | 1672279 / 1447362 | 7015753 / 5759984 |
| 4 | 41373 / 31869 | 1628792 / 1467153 | 6754607 / 5799869 |
| 5 | 34247 / 31802 | 1614018 / 2690494 | 6815852 / 15139462 |
| 6 | 35423 / 35691 | 1658757 / 1444423 | 6779136 / 5505126 |
| 7 | 33758 / 31035 | 1936313 / 1403004 | 7625662 / 5718185 |
| 8 | 33722 / 31062 | 1588239 / 1407750 | 6539897 / 5471296 |
| 9 | 33686 / 31458 | 1603301 / 1413525 | 6721643 / 5583724 |
| 10 | 33942 / 30959 | 1590296 / 1412473 | 6581000 / 5465551 |
| 11 | 33860 / 32496 | 1596542 / 1412287 | 6620871 / 5495889 |
| 12 | 33828 / 32404 | 1594098 / 1402194 | 6608732 / 5453295 |

Rollback restores the earlier search and projection path. It needs no
data migration. Independent author and local-media evidence for
[#129](https://github.com/bynanci/storytelling/issues/129) remain pending.


## Integrated replay after PR #161

Repeat the same 12 alternating pairs against
`87d95a94d5bddf1a73a8fc8fb8ad4313a4bcd26c` with both release builds using
`--all-features`. Copy the candidate's `video_coverage.rs` test file into
the baseline checkout for the manual workload. Reference validation now
returns the resolved index without allocating a temporary source tag.
The paired statistic below uses the ratio within each pair.

| Units | Baseline median | Final median | Median paired reduction | Faster pairs |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 42.49 µs | 40.35 µs | 4.57% | 10/12 |
| 128 | 2.178 ms | 1.795 ms | 10.66% | 12/12 |
| 512 | 8.582 ms | 7.184 ms | 14.82% | 12/12 |

The [integrated compatibility replay](n04-revision-performance.md#reproduce-the-combined-compatibility-check)
matched all 806 coverage inputs, including both variant kinds. End-to-end
author time and Host performance remain unmeasured.
