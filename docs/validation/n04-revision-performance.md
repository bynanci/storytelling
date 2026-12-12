<!-- SPDX-License-Identifier: MIT -->
# N-R04 · Revision replay costs

2026-12-12 · Baseline `e6e9181806ddc3c23acff7002756a1bfebb41242` · [ADR 0006](../adr/0006-append-only-narrative-revisions.md) · [Original behavior](n04-narrative-revisions.md)

## Scope and safeguards

Reuse the JSON tree from version validation for the suggestion check, then
drop it before deserializing the original bytes into the ledger. Preserve the
raw duplicate-key and depth checks and the caller's field order for typed
errors. When revising a source, update its active entry and append a separate
snapshot. Collect affected IDs and stale references together in variant order.

Before editing the engine, a static check for one outer JSON tree and one
direct-reference scan per source change found two of each. The revised code
has one of each. These counts exclude preflight, typed decoding and validation
of the embedded document. The initial [characterization tests](../../crates/storytelling-engine/tests/narrative.rs)
passed on the baseline. There was no functional failure.

The release CLI matched exit status, stdout and stderr on all 96 cases
(43 successes and 53 rejections) using `track-narrative-revisions -`. Starting
from the [N-04 fixture](../../tests/fixtures/narrative-v1/n04-revision-history-v1.json)
each time, compare these groups independently.

- Combine versions `1`, `1.0`, `"1"` and `2` with one addition to the first
  suggestion. Try no addition, each of the six forbidden fields, and `extra`.
  Set added fields to `false`.
- Cross all permutations of the three variants with all permutations of the
  three review events.
- Set the last event's unit ID to each base unit or `missing`, paired with
  expected revisions 0 through 3.

```sh
cargo test --release --locked -p storytelling-engine --test narrative
cargo test --release --locked -p storytelling-cli --test narrative --test commercial_copy --test commercial_copy_pilot --test handoff
```

All 10 engine and 32 CLI tests above passed. Rollback restores the original
private parser and replay loop. Existing ledger files work unchanged.

## Paired synthetic measurements

Build both release CLI binaries in separate clean target directories with
`cargo build --release --locked -p storytelling-cli`. The candidate modifies
only the engine's `narrative.rs` and `narrative_revision.rs` in the binary
(Git blobs `1d81579819d06d923034cdfa63cb4a5adad7897c` and
`8e56a276e7afe2cec95205812fb00a5aeefae869`). Linux x86-64, Rust 1.89.0,
one pinned logical CPU on a shared worker. The target set before editing was
identical output and a candidate/base median ratio at most 0.95 on the largest
input. Timings include process launch, stdin, validation, replay and output
collection. Author time, host and media behavior remain unmeasured.

Use `query-narrative-impact - b-only-detail-change` for the fixture and
`query-narrative-impact - edit-64` for the two generated ledgers below.
Warm up each binary once per workload. Also compare full history stdout
before timing. Use Python 3.12 `random.Random(41212)` to shuffle
`[0, 1, 2] * 21` in table order, then shuffle `[base, candidate]` for each
pair. Time each process with `perf_counter_ns()`. All runs exited zero,
with empty stderr and matching stdout. Retain slow runs. The small fixture's
median was 4.3% slower. This measurement supports the larger workloads only.

| Input | Bytes | Base median ms | Candidate median ms | Ratio | Faster pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fixture | 8,575 | 2.796 | 2.916 | 1.043 | 14/21 |
| 32 units | 81,096 | 7.990 | 6.737 | 0.843 | 18/21 |
| 400 units | 890,620 | 83.557 | 67.984 | 0.814 | 19/21 |

Each generated ledger alternates 64 edits to its final source with explicit
reviews of all source references. Call `generate(32)` or `generate(400)` for
the exact stdin bytes.

```python
import json

def generate(n):
    ids = [f"u{i}" for i in range(n)]
    units = [dict(id=x, revision=1, origin="supplied_observation",
                  text="Observed.", based_on=[]) for x in ids]
    refs = [dict(unit_id=x, revision=1) for x in ids]
    beats = [dict(id=x, unit_ref=ref, text="Beat.") for x, ref in zip(ids, refs)]
    variant = dict(id="oral", name="Oral", kind="spoken_outline", beats=beats)
    base = dict(schema_version=1, document_id="large", document_revision=1,
                purpose="Review", audience="Author", units=units,
                variants=[variant], relations=[])
    events = []
    for i in range(1, 65):
        events.append(dict(id=f"edit-{i}", kind="source_revision", unit_id=ids[-1],
                           expected_revision=i, text=f"Change {i}"))
        latest = [*refs[:-1], dict(unit_id=ids[-1], revision=i + 1)]
        events.append(dict(id=f"review-{i}", kind="variant_review", variant_id="oral",
                           source_refs=latest, content=f"Review {i}"))
    ledger = dict(schema_version=1, base_document=base, events=events)
    return json.dumps(ledger, separators=(",", ":")).encode()
```

<details>
<summary>All observations in nanoseconds, base / candidate in each cell</summary>

| Pair within input | Fixture | 32 units | 400 units |
| ---: | ---: | ---: | ---: |
| 1 | 1674146 / 2600494 | 6555471 / 6325584 | 61892724 / 49826447 |
| 2 | 2795878 / 1451140 | 6075958 / 5415771 | 63529123 / 46189781 |
| 3 | 2721987 / 2563497 | 6603022 / 5948245 | 80244673 / 50505573 |
| 4 | 2628085 / 1595728 | 6672968 / 6425725 | 88453168 / 105110671 |
| 5 | 2437438 / 2395394 | 13238625 / 9457729 | 108666525 / 69330846 |
| 6 | 4280067 / 3684589 | 28299928 / 11591209 | 78502480 / 64201958 |
| 7 | 3329383 / 3855677 | 8821319 / 9548868 | 125071227 / 56861672 |
| 8 | 3580743 / 3320911 | 7202607 / 6052122 | 114831908 / 96088808 |
| 9 | 3434252 / 2069963 | 9660726 / 9210036 | 79019854 / 72927913 |
| 10 | 2623098 / 2476005 | 9308845 / 8457310 | 86501072 / 82254405 |
| 11 | 4322922 / 3448793 | 7990286 / 5995676 | 103115419 / 84965084 |
| 12 | 3453601 / 3986916 | 21776807 / 5834443 | 89529812 / 67984344 |
| 13 | 2756840 / 4188039 | 7145091 / 7118180 | 83556750 / 48468569 |
| 14 | 2729128 / 2676859 | 7348898 / 6170460 | 80898378 / 74110197 |
| 15 | 3886784 / 5233766 | 6833200 / 6736764 | 69014319 / 79564747 |
| 16 | 4506048 / 3381642 | 8387626 / 6243300 | 86729918 / 82809523 |
| 17 | 4577336 / 2916280 | 7038810 / 20647593 | 92568237 / 84241342 |
| 18 | 1707756 / 2489406 | 11462675 / 14081737 | 84298840 / 65587819 |
| 19 | 2646062 / 3767945 | 14488119 / 10832514 | 74534888 / 64732248 |
| 20 | 6804336 / 3460010 | 14857967 / 10355845 | 67633525 / 53985182 |
| 21 | 2775588 / 2600414 | 6754701 / 6053694 | 76512792 / 66888310 |

</details>
