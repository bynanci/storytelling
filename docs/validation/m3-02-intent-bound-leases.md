<!-- SPDX-License-Identifier: MIT -->
# M3-02 · Bind journal leases to the prepared intent

2026-12-12 · M3-JL01, M3-JL02, M3-JL03, M3-JL04 · Base `e23b1c50e24bd7099bfbddd5346e6de229cc12f9`

## Reproduction

Run the [synthetic journal tests](../../crates/storytelling-journal/tests/journal.rs)
with `cargo test --locked -p storytelling-journal --test journal`.
On Linux with Rust 1.89.0, the first run against the unchanged library exited
101 with 17 passing and three failing tests.

| Regression | Observed before the repair | Required after the repair |
| --- | --- | --- |
| `foreign_intent_lease_cannot_clear_unknown_after_reopen` | Two local journals shared an operation ID, executor, epoch and attempt. Only the artifact differed. After reopening B, A's lease recorded `NotApplied` on B and B started attempt 2. | Reject the receipt with `StaleFence`, leave history unchanged and keep retry blocked with `OutcomeRequiresReadback`. |
| `lease_binds_every_intent_field_before_renew_dispatch_and_response` | A lease renewed another operation with a different request key. | Changing the request key, project, review or artifact rejects renewal, dispatch, responses and duplicate responses. |
| `inconsistent_stored_identity_blocks_claim_recovery_and_existing_lease` | A synthetic artifact change without updating the fingerprint caused `get` to fail, yet a claim recovered an expired dispatch at epoch 2. | Both lookup keys return `Storage` for inconsistent identity before reads or mutations. Restoring the fixture field reveals unchanged state and history. |

The corrected tests passed locally, 20 of 20. The journal checks the stored
fields and recomputes the V1 fingerprint on load. A lease privately retains
that fingerprint and must match before any receipt shortcut. A matching lease
remains usable after reopen within its existing expiry and fencing rules.

## Limits

The SQLite schema, public constructors and receipt format are unchanged.
This check cannot distinguish copies of an identical intent with matching
executor and epoch, or authenticate a database writer able to replace both
the fields and digest. It cannot repair previous incorrect transitions.
Review suspect histories before resuming any external work. These tests
use temporary SQLite files only. They grant no execution authority and
provide no host, human acceptance or release evidence.
