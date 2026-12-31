<!-- SPDX-License-Identifier: MIT -->
# ADR 0016 · Proposed use of operator-selected inputs for read-only tools

**Proposed for [#110](https://github.com/bynanci/storytelling/issues/110).**
M4-R04.1–5, based on `a2517d8800295803c2a1658e67e597a3b2ec76d0`.
[Design](../proposals/m4-04-readonly-tools/README.md) ·
[Offline checks](../validation/m4-04-tool-design.md)

A producer may want an assistant to count affected drafts or missing shots
without copying the underlying story, local file locations and review materials
into a chat. The accepted [SDK](../SDK_CONSUMER_V1.md) already has pure calls
for these questions. The operator can use the existing
[read-only application](../../examples/consumer-sdk-v1/HANDOFF.md) directly
when the assistant adds no value.

| Choice | Consequence |
| --- | --- |
| Keep the current application only | Lowest integration cost. It remains the fallback when a tool adds friction. |
| Put raw bytes or local paths in the agent request | Gives the assistant unnecessary access and makes argument handling responsible for local file selection. Reject this design. |
| Resolve short references against an operator's immutable local selection | Limits the public payload. Requires reliable ownership, expiry, invalidation and memory management before a runtime can ship. |

Recommend the last option for **design review only**. Five literal V1 operations
map to the public Rust facade. The application owns local resolution. A
reference has no independent authority. The reply contains a bounded summary,
an optional SDK diagnostic and a separate reference for local inspection.
A stale review and unresolved coverage are successful observations. The
assistant cannot edit its own selection, inspect arbitrary files, create grants
or dispatch a plan. Operation and recovery status have no accepted public
read-only SDK method and are excluded.

In the six offline examples, the Node test checks each complete question and
reply against the published operation and synthetic labels for its case. The
SDK supplies the observed result separately. The labels only identify these
examples. No application should derive a live identifier from a case number.

A future adapter must prove raw admission, role and session isolation,
bounded retention and cancellation, exact input preservation, SDK parity,
revocation while a result is pending and refusal of unknown operations.
Separate the proposed payload version from any eventual transport version.
Never silently widen V1. Withdraw this proposal by removing its design packet
and references. It adds no runtime, storage, dependency, CLI, service, schema
under `contracts/` or migration.

No G2 acceptance, tool deployment, operator session, production authority or
release is recorded. Any writing tool requires the human workflow of #109
and accepted M3 gates through #106.
