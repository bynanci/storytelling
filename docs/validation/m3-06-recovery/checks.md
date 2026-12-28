<!-- SPDX-License-Identifier: MIT -->
# What the recovery exercise checks

[Operator runbook](README.md) · [操作手冊](README.zh-TW.md) · [#105](https://github.com/bynanci/storytelling/issues/105)

This is a documentation check for M3-EX04, M3-EX05 and M3-EX06. The
[design inventory](../../../tests/fixtures/execution-contract-v1/cases.json)
is the comparison source. Its entries specify future expectations.
The [V1 journal tests](../../../crates/storytelling-journal/tests/journal.rs)
exercise storage in a separate scope.

## Reproduce

From the repository root, use Python 3.12 with the standard library.

```sh
python3 -B docs/validation/m3-06-recovery/test_runbook.py -v
```

The test requires both tables to have exactly the same ordered 13 case IDs
and outcomes, with a situation and a handoff for each. It compares outcomes
to the existing inventory and checks that the corresponding automatic retry
and Undo counts are zero. It cannot verify translation quality, the reader's
choice or any real edit.

## A stale negative after handoff · 2026-12-28 UTC

The fifth method checks each guide for exactly one limit row at 4/4 and one
storage failure at 1/4. Both require a saved `not_applied_observed` snapshot,
an operator decision of `unknown`, zero new dispatches and a handoff note.
The two older guides failed all four subcases with missing rows. All five
methods passed in Python 3.12 with the new guides in memory. Changing either
decision or allowing one dispatch also fails the check. The
[SQLite exercises](interruptions.md) test the two failures separately.

## Observations on 2026-12-27 UTC

On the `dc10c84` baseline, an in-memory comparison used the original
[English](../m3-02-response-replay.md) and [Chinese](../m3-02-response-replay.zh-TW.md)
response replay notes as inputs. The coverage test failed for
both because they contain no exercise rows keyed by the 13 case IDs. The
other two methods passed on empty tables. This measures a documentation
gap only. All three methods passed with the new tables and the same inventory.

Five temporary negative controls each produced a nonzero exit. Substituting
`applied` for EX28 in English contradicted the inventory. Replacing EX15
with a duplicate EX28 in Chinese, omitting EX20 in English, and clearing the
Chinese EX16 handoff each failed. Substituting `applied` for EX20 in **both**
languages also failed even though the two tables still agreed.

A fourth test compares D07–D10 in both [handoff checklists](../../proposals/n10-06d/README.md)
with their [existing cases](../../proposals/n10-06d/acceptance-cases.json).
The previous combined row summarized unknown and partial states but omitted
the explicit negative observation in D09. The surrounding prose already
described the retry boundary. Eight subtests failed on the combined rows.
All four methods passed after splitting the rows and linking the matching
exercises. Only the wording changed. The original checklist cases, blank
observations and execution design remain intact.

The following work stays with the production recovery and host owners.
See [EX-W04 and EX-W05](../m3-04-execution-contract.md#implementation-packages-after-g2).

| Interrupt at this point | Evidence required before accepting production recovery |
| --- | --- |
| Timeout before a call | Distinguish a proven failed transaction from a committed marker followed by a crash. Count actual calls and inspect the reopened attempt. |
| Timeout after dispatch or loss of the success reply | Keep the target blocked through restart. Show one actual dispatch, the old work stopped, and an authoritative full readback before classifying the effect. |
| Crash after readback | Inject a simulated interruption immediately before and after receipt commit. Verify unknown before commit and exact receipt replay after a committed complete effect. |
| Late or stale response | Change owner or attempt. Confirm only the current owner can record fresh observations and the stale update changes no history. |
| Unchanged, partial or conflicting view | Verify attempt and project isolation across aliases, outstanding work and restarts. A verified partial result stays quarantined. A newer conflict invalidates an earlier negative observation before a new attempt. |

No execution entry point, host, new schema, migration, retry action or
approval is supplied. Reverting the guides, test and links changes no data.
