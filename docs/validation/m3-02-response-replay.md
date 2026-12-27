<!-- SPDX-License-Identifier: MIT -->
# M3-JL02 / JL04 / JL06 · Response replay after readback

[繁體中文](m3-02-response-replay.zh-TW.md) · [Contract](../migration/M3-02-OPERATION-JOURNAL.md) · [Tests](../../crates/storytelling-journal/tests/journal.rs) · [Recovery #105](https://github.com/bynanci/storytelling/issues/105)

For a timeout or a lost reply, use the [operator runbook](m3-06-recovery/README.md) to stop dispatch, identify the unresolved attempt and prepare a private handoff.

An editor reply may be delivered twice. For the current operation and attempt,
record an unknown response C, then an ambiguous readback D. Reopen the journal.
Previously the attempt row remembered D. Replaying C failed with `StaleAttempt`
and offering D as an unknown response appeared to succeed. Neither replay
changed retry eligibility. A recovered dispatch with no response could also
mistake its first ambiguous readback for a response.

## Receipt identity

Validate the intent-bound lease, fence, expiry and current attempt first.
Look up the operation, attempt, **event kind** and digest in the append-only
history. Before readback, require the stored response subtype and digest too.
A readback can legitimately use the same digest as the response. Each kind
must have its own event. A recovered dispatch without a response cannot gain
one through replay.

After readback, V1 no longer stores the old response subtype. Replaying C
returns the latest snapshot without accepting a caller's new label, appending
an event, consuming a readback or authorizing a retry. D alone cannot stand
in for a response. The journal does not verify the bytes behind a supplied
digest or prove what happened in an editor.

## Interruption and operator stop conditions

| Observation | Safe action and retained evidence |
| --- | --- |
| Timeout before a dispatch marker | Inspect the exact intent and attempt history. Missing evidence of a marker alone cannot authorize a host call. |
| Marker committed, crash before or after the call, timeout or lost success | Treat the effect as unknown. Reclaim only under the current fence. Preserve the marker, quarantine the target and seek authoritative readback. Do not resend. |
| A response reports success or partial work | Keep the response digest. A report alone cannot classify a final result. |
| Crash after readback or duplicate delivery | Reopen and inspect the latest snapshot and ordered events. Replay C as a response or D as a readback only. Never replace newer evidence. |
| Expired lease, different intent, older owner or attempt | Stop and reload current ownership. Do not rewrite history with a late reply. |
| Ambiguous, inconsistent, missing or exhausted evidence | Keep the target blocked. Escalate for manual reconciliation. Do not infer absence from an unchanged view or reset counters. |
| Applied or partial observation | No second dispatch. Inspect any partial work manually. No automatic rollback. |
| Explicit not-applied observation | The V1 journal can allow the next attempt. Production still needs proof of quiescence, current authority, source and target checks, and the approved recovery path. |

These are storage-level regressions and a recovery specification. They do not
implement an operator command, prove quiescence or test a real host. Production
execution and recovery remain gated by #103–#106.

## Reproduction · 2026-12-26

On Linux, apply only the test changes (Git blob
`0ea54f44a72dbcfaa5f05b754ccca2527d44b359`) to
`fc59eade98b3d21a59c0009c4da6faa2c9f655b0` and run
`cargo test --locked --offline -p storytelling-journal --test journal`
after fetching the locked dependencies. The first run passed 25 tests and failed 4.

- `historical_response_replay_returns_the_latest_snapshot_after_reopen`
- `a_reused_response_digest_cannot_reclassify_an_ambiguous_readback`
- `ambiguous_readback_digest_cannot_impersonate_a_response`
- `response_replay_preserves_every_later_outcome_and_the_readback_budget`

With the implementation and identical tests, 29 passed. The matrix covers
three reports × four later observations. The fifth new test verifies operation,
attempt, intent lease, fence, expiry and immediate subtype boundaries. Existing
foreign-intent tests remain in force. No schema, dependency, public type or host
change. Reverting the code needs no data migration and restores the replay
ambiguity described above.
