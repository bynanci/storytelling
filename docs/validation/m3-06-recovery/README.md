<!-- SPDX-License-Identifier: MIT -->
# An edit timed out. What should I do?

[繁體中文](README.zh-TW.md) · [Recovery #105](https://github.com/bynanci/storytelling/issues/105) · [Journal V1](../../migration/M3-02-OPERATION-JOURNAL.md) · [Proposed execution boundary](../../migration/EXECUTION_CONTRACT_V1.md#5-outcomes-readback-and-recovery)

**Stop sending edits to this project, including through another name.**
Keep the original project, request and evidence intact. Do not click Apply
again, undo, reset the journal or invent a new operation ID. If you have
only a timeout or a success message, report the result as `unknown`.

This is the operator runbook for a **paper exercise** under M3-EX04–06.
There is no production recovery command or qualified host reader. Today,
record the incident privately and hand it to the project owner. The following
checks describe what an authorized recovery reviewer would need. If evidence
is missing, stop at that step. These steps grant no write or retry authority.

## Work in order

1. **Identify the exact attempt.** Record the original operation and intent,
   project resource and baseline, target revision, reviewed artifact and source
   identities, host profile and build, attempt number and both fence epochs.
   An alias or a new request for the same resource stays blocked. If a late
   message belongs to another owner, attempt or intent, set it aside. Leave the
   current record untouched and consult the current owner.
2. **Recover the last durable record.** After a restart, inspect the protected
   snapshot and ordered events through an authorized read-only view. Compare
   the dispatch marker, response, readback and committed receipt separately.
   A proven failed transaction before dispatch with no earlier uncertainty can
   reject the new request. A missing row alone proves nothing. A committed
   marker means `unknown` even if the crash was just before the host call.
   If readback occurred but its result was never committed, keep the marker
   and escalate as `unknown`. An exact already-completed replay returns the
   original receipt after access checks. Never recreate it from memory.
3. **Check what could still write.** Obtain positive evidence that the old
   request, its descendants and queued work cannot modify the target. Lease
   expiry, cancellation, a dead parent process, one unchanged frame or an
   acknowledgement cannot establish this. Keep the project isolated while
   any work might remain. A confirmed partial edit always requires manual
   review, even after the old work stops.
4. **Match the observation.** An authorized reader must bind the actual saved
   project and host inspection to the same attempt, identities, fences and
   capture order. Compare every expected occurrence, order, online source,
   exact range and clock, placement, track, effect, lock, approved loss and
   unexpected change across the declared footprint. Include reopen evidence
   where required. A summary, a digest alone or a stale screenshot cannot
   substitute for this comparison. Preserve the private evidence and verify
   the durable receipt before using a final result.
5. **Choose the first applicable stop below.** A new approval cannot resolve
   an old unknown. If investigation cannot proceed within the remaining
   observation budget, keep the project blocked and escalate. Never reset
   counters or change the operation to work around a limit.

| Evidence for the interrupted attempt | What to do |
| --- | --- |
| Verified, durable, nonzero but incomplete effect | Record `partial`. Keep the project isolated for manual reconciliation. Never retry or undo automatically. |
| Missing, conflicting, stale or uncommitted evidence, or old work might still run | Keep `unknown`. Ask the current owner for the missing evidence. |
| Verified complete matching effect, prior work stopped, durable receipt | Record `applied`. Keep the original receipt. No second dispatch. |
| Verified complete baseline equality, prior work stopped, explicit durable negative readback | Record `not_applied`. End this attempt. No resend. |
| Anything else | Keep `unknown` and escalate. |

**A negative observation starts a review, never a retry.** #104 permits only
one attempt. A future #105 operator decision would also require the latest
observation to remain uncontradicted, the identical execution identity and
unchanged target, current sources and review, a new valid approval, both
current ownership fences, available budgets and a newly committed attempt.
Any change in artifact, target or profile needs a new review and operation
after the previous uncertainty is resolved. Never substitute V1 lease
ownership for exclusive control of the project.

## A late edit contradicts an empty timeline

The operator saw an empty timeline and recorded a negative result. On reopening
the project, the next operator sees the cut. Recording that observation fails.
Keep the project isolated. Preserve the original attempt, both observations,
the failure and the evidence digests in the protected incident record. Check
for pending work and disputes with the previous owner before any further
decision. If that record cannot be checked or saved, stop and escalate.

| Failure recording the new view | Committed observations | Stored V1 snapshot | Operator result | New dispatches | Handoff |
| --- | --- | --- | --- | --- | --- |
| `journal.limit_exceeded` | 4/4 | `not_applied_observed` | `unknown` | 0 | Retain the fifth observation separately. Keep the stop even when the fourth view still looks correct. |
| `journal.storage` | 1/4 | `not_applied_observed` | `unknown` | 0 | Keep the dispute open across restart, even if the timeline later looks empty again. |

The counts describe these two exercises. Other failures and counts can also
require a stop. Never create a fresh operation to regain capacity. A new
owner or lease cannot resolve the contradiction. The V1 snapshot contains
the last committed result and can still admit another attempt. The separate
review in the [synthetic exercise](interruptions.md) is a test only.
Production enforcement remains open in #105.

## Private handoff

Give the project owner this note through the approved local process. Keep
paths, private media, credentials, approval data and raw host output out of
public issues. Use a private reference for each record. Mark missing fields
`unknown` and state who will look for them.

```text
Project resource / baseline / current target
Operation / intent / reviewed artifact / sources
Attempt / current owner / operation fence / project fence
Host profile / build / observed time and order
Last durable event / receipt / remaining observation budget
Response reference / readback reference / proof old work stopped
Observed differences / outcome / why the project is still blocked
Project owner / missing evidence / next permitted observation
```

**Example.** A rough cut initially shows the expected scene after a timeout.
A queued host request may still write. Record EX28 as `unknown`. If the
operator restarts and a late success arrives for a previous attempt, follow
EX21. Retain the newer state. Only a matched, durable observation with proof
the old work stopped can support EX16. None of those steps sends a new edit.

## Thirteen paper exercises

Use the [existing synthetic cases](../../../tests/fixtures/execution-contract-v1/cases.json).
Cover the last two columns, pick an outcome, then compare. The outcome for
EX13 or EX22 describes the new request only. An older unresolved operation
keeps its own state. All rows describe expected results from the design inventory.

| Case | Situation | Expected | Stop or handoff |
| --- | --- | --- | --- |
| EX22 | Storage fails before dispatch, proven no call or older uncertainty | `rejected` | Preserve the failure and verify the original record. |
| EX13 | A second writer targets an alias of the project | `rejected` | Preserve the first owner's guard. |
| EX14 | Restart with unresolved dispatch, even with fresh approval | `unknown` | Inspect the stored marker. No resend. |
| EX17 | A success arrived with no native observation | `unknown` | Preserve the response if present. Ask for readback. |
| EX23 | Result persistence fails after the effect | `unknown` | Reopen the protected record. Retain quarantine. |
| EX21 | A former owner sends a late receipt for an uncertain operation | `unknown` | Disregard the stale update. Preserve current history. |
| EX18 | Wrong target or incomplete observation | `unknown` | Reconcile the identities and missing evidence. |
| EX15 | Baseline looks unchanged while the old process runs | `unknown` | Require evidence that all old work stopped. |
| EX28 | The expected edit is visible while old work remains active | `unknown` | Keep the project isolated. |
| EX19 | Confirmed partial effect | `partial` | Manual reconciliation only. |
| EX16 | Lost successful reply, complete verified effect and stopped work | `applied` | Keep the durable receipt. Do not repeat the edit. |
| EX11 | Restart after a committed complete result, identical authorized read | `applied` | Return the original receipt without a new attempt. |
| EX20 | Explicit verified baseline, stopped work and durable negative readback | `not_applied` | Stop the attempt. Refer any new request for separate review. |

[Response replay](../m3-02-response-replay.md) distinguishes a response C
from a later ambiguous readback D. Replaying C returns the current snapshot.
D alone cannot count as a response. Neither authorizes another edit.

Run `python3 -B docs/validation/m3-06-recovery/test_runbook.py -v` to compare
the two tables with the design inventory. See [test scope](checks.md).
Production interruption tests, actual host observations and independent
operator evidence remain open under #103–#106.

The [worker exit tests](interruptions.md) exercise temporary SQLite records and a simulated edit. They do not contact a host.
