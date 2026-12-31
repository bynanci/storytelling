<!-- SPDX-License-Identifier: MIT -->
# When a worker stops during an edit

[繁體中文](interruptions.zh-TW.md) · [Runbook](README.md) · [#105](https://github.com/bynanci/storytelling/issues/105) · [Test source](../../../crates/storytelling-journal/tests/interruptions.rs)

## What to look for

An editor asks whether to send the same cut again after a timeout. Check
the saved operation and the target independently. A target that looks
unchanged can still have work in its queue. A successful reply can arrive
before the observation was saved. In both cases, stop the resend.

These fixtures exercise the existing [V1 journal](../../migration/M3-02-OPERATION-JOURNAL.md)
with temporary SQLite files. The test starts another copy of its own test
binary. The worker commits a numbered attempt, follows the selected case
and exits with code 73 without dropping the connection. The parent checks
that exact exit and opens the same database. A separate file records each
fake effect by appending bytes. Two applications would leave `cutcut`
instead of `cut`. A partial effect leaves `cu`.

| Interruption | What survives the worker | What the parent verifies |
| --- | --- | --- |
| Timeout before the call | Unknown response, empty target | No second attempt on an ambiguous read. |
| Exit just after dispatch marker | Dispatching, empty target | Reclaim appends a recovery event and makes the outcome unknown. |
| Work still queued | Unknown response, empty target | Two requests to resend fail across a restart and ownership change. The first edit then appears once. |
| Timeout after the call | Unknown response, one cut | A visible edit while work could continue stays unresolved. |
| Successful edit, lost reply | Dispatching, one cut | A new owner observes the edit without resending it. |
| Exit after reading, before committing | Success report, no readback event | The parent needs a fresh observation. |
| Exit after committing readback | Applied observation and its digest | Reopening and preparing the same intent preserve the event history. |
| Partial edit | Partial report, incomplete target | A confirmed partial observation stays terminal. No resend or Undo. |

The test supplies the stopped-work flag explicitly. It never derives it
from an expired lease or the child's exit. Only the two empty, stopped
cases exercise a deliberately requested second V1 attempt after a negative
readback. A stale first-attempt response cannot change the new attempt.
A former owner's late report cannot overwrite the replacement's record.
Final checks compare the observation digest, attempt events, saved state
and target contents after reopening. Duplicate and unexpected bytes remain
ambiguous.

A separate storage test aborts SQLite's event insert after earlier row
updates within each transaction. Failure at the attempt marker leaves the
original ready operation and no effect. Failure saving the final readback
leaves the unknown operation and one effect. After reopening, the parent
must reconcile that effect without another call. These injected errors
apply only to throwaway test databases.

## When a saved negative no longer suffices

Five additional cases reuse the queued worker. A reader reports a negative
result, then a different owner opens the same journal. The fixture deliberately
allows that earlier declaration to be wrong. An observer may have since seen
the original cut arrive. Compare the operation, history and independent bytes
after reopening. The replacement must leave attempt 1 as the only attempt.

| What the replacement inherits | Reason to stop |
| --- | --- |
| Four distinct observations ending in a negative | No remaining capacity, even before conflicting evidence arrives. |
| A fifth observation of the cut | V1 returns `journal.limit_exceeded`. |
| One negative followed by a failed readback transaction | SQLite aborts the event insert and V1 returns `journal.storage`. |
| A disputed cut followed by an empty view | The independent dispute remains open even when the latest bytes match. |
| A changed target before a new receipt | The empty baseline no longer matches. |

The two failed writes leave the saved negative intact. The tests retain the
disputed digest in a separate file and check it after changing owner. In the
fourth exercise the earlier effect log is retained separately from the new
empty view. The positive control still allows a deliberate second attempt
with stopped work, a matching empty target, room for observations and no
dispute. It rejects the same request without the stopped-work declaration.

`reviewed_cut` is a test helper for one synthetic operation. Raw V1
`begin_attempt` can still accept the saved negative. These tests provide
no durable incident store, atomic admission check, cross-process exclusion
or production recovery. The external evidence must survive independently
of a failed write in any future design.

On 2026-12-28 the first Linux run at [dbc3249](https://github.com/bynanci/storytelling/actions/runs/52220220688/job/161484149988) reproduced three
unwanted attempts. Two other cases replayed a digest because the counter
and the stopped empty target both used the single byte 1. With distinct
evidence, [15d2ac9](https://github.com/bynanci/storytelling/actions/runs/52220394784/job/161484780128) returned `Ok(2)` in all five cases. After adding
the separate review and exercising the later empty view, [b2db424](https://github.com/bynanci/storytelling/actions/runs/52220602170/job/161485525961)
passed ten parent tests in both Linux debug configurations. The child entry
remains ignored except when invoked explicitly. Separate formatting checks
required wrapping assertions and sorting the imported limit. See the PR for
the submitted revision.

## Two tests start at the same time

Several parents use the same `queued` worker. Their process ID, case and clock
reading can all match. A [macOS branch run](https://github.com/bynanci/storytelling/actions/runs/52949010236/job/163933973286)
reported `AlreadyExists` during directory creation. The [same revision](https://github.com/bynanci/storytelling/actions/runs/52949070289/job/163933866145)
passed that test on the pull request. The failure occurred before the disputed
result could be checked. The log does not identify the other directory owner.

The [fixed-tick test](https://github.com/bynanci/storytelling/actions/runs/52951561056/job/163942221325) holds two sandboxes open at tick 42 with the
same case name. The second creation failed with `AlreadyExists` before the
fix. A process-local counter now distinguishes the directories. Both stay
private to the test that created them. The test writes two different effect
logs, removes one directory and reads the first log again. Directory creation
is still exclusive. The production journal and the helper's stop rules did
not change.

## Reproduce and interpret

From the repository root with Rust 1.89, run

```sh
cargo test --locked -p storytelling-journal --test interruptions
cargo test --locked -p storytelling-journal --test interruptions --release
```

The harness lists the child helper as ignored. The parent invokes that
helper explicitly for each of the eight cases. A missing child, panic or
normal harness exit fails the parent test.

Base [`b01d0aa`](https://github.com/bynanci/storytelling/commit/b01d0aa9e7cf6c2f9147733c1fe33f12ce6348be).
The [first fixture](https://github.com/bynanci/storytelling/commit/b3fdbe6c97d25499c2f886799cf91d440763d396)
classified every observation as ambiguous. On [Linux](https://github.com/bynanci/storytelling/actions/runs/52084488001/job/161048817112)
and [Windows](https://github.com/bynanci/storytelling/actions/runs/52084488001/job/161048816889)
one test passed and three failed. The stopped empty target returned
ambiguous instead of negative. The queued case and committed observation
both stayed unknown. A separate formatting check failed on array layout.
After distinguishing the stopped byte patterns and formatting that array,
[Linux debug](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049438112),
[Windows debug](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049437876),
[macOS debug](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049437964)
and [Linux release](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049437705)
each passed all four initial tests in default and all-feature
runs on `4a91fb1`. The storage test was added separately. See the PR for
the final revision's checks. These failures measured the test fixture.
No change to journal behavior was needed.

This covers M3-JL02–05 and exercises parts of M3-EX04–06. Timeouts and
queued work are scripted. An abrupt worker exit exercises database reopen,
without testing loss of power, host process control, a production executor,
project-wide isolation, current approval, verified media or native readback.
#103–#106 retain those gates. No new runtime, database migration or editor
access. Revert the fixture and its documentation together.
