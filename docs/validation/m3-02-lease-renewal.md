<!-- SPDX-License-Identifier: MIT -->
# M3-JL03 / JL06 · Prevent early takeover on lease renewal

[繁體中文](m3-02-lease-renewal.zh-TW.md) · [Journal contract](../migration/M3-02-OPERATION-JOURNAL.md) · [Regression tests](../../crates/storytelling-journal/tests/journal.rs) · [Recovery #105](m3-06-recovery/README.md)

Executor A is waiting for an import result after recording a dispatch marker.
A extends its lease, then a short or delayed renewal arrives. Replacing the
deadline unconditionally could let executor B take over early and move a
pending operation to an unknown outcome. The tests use temporary SQLite
journals and never call an editor.

## Expected behavior

| Condition in milliseconds | Observation |
| --- | --- |
| A claims at 101 for 1,000 and renews at 200 for 1,000 | The deadline moves from 1,101 to 1,200. |
| A renews at 300 for 10 and reopens the database | B still gets `AlreadyClaimed` at 1,199. The operation remains `Dispatching` with the same history. |
| Another connection delivers a renewal stamped 150 or requests the same deadline | Both preserve 1,200. A further 100 ms renewal at 1,199 extends to 1,299. |
| In the separate restart case the deadline stays at 1,200 | A expires at 1,200. B takes epoch 2 with attempt 1 in `OutcomeUnknown`. A cannot renew. B cannot dispatch again. |
| Zero duration, deadline overflow or terminal applied observation | Invalid input and terminal state errors still apply. |

Input, intent, owner, epoch, expiry and state checks precede the update.
Within the same immediate transaction only a later deadline changes the row.
An equal or earlier valid renewal succeeds without rewriting it. The V1 schema
and event format are unchanged.

## Reproduction and evidence

Run `cargo test --locked -p storytelling-journal --test journal`. Both revisions use identical tests.

- Before the fix at [`c6256bc`](https://github.com/bynanci/storytelling/commit/c6256bc96a5a7b62bb952be988333501677167fd) · [Linux](https://github.com/bynanci/storytelling/actions/runs/52096753789/job/161088079146) · [Windows](https://github.com/bynanci/storytelling/actions/runs/52096753789/job/161088079275). 30 passed and two failed. B acquired epoch 2 early. The second connection saw 1,150 instead of 1,200.
- After the fix at [`2e974c2`](https://github.com/bynanci/storytelling/commit/2e974c2a50b1c523d8883bdf780e13f00bcf39b8) · [Linux](https://github.com/bynanci/storytelling/actions/runs/52096986932/job/161088895844) · [Windows](https://github.com/bynanci/storytelling/actions/runs/52096986932/job/161088895987) · [Linux release](https://github.com/bynanci/storytelling/actions/runs/52096986932/job/161088895878). All 32 tests passed with no skips.

The caller supplies the clock. Lease expiry cannot prove a host has stopped.
Stop on unknown outcomes and preserve evidence using the recovery runbook.
Production execution and host readback remain open in #103 through #105.
