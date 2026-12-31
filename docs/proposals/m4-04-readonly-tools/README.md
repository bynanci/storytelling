<!-- SPDX-License-Identifier: MIT -->
# M4-04 · A read-only tool proposal for an editorial assistant

[繁體中文](README.zh-TW.md) · [#110](https://github.com/bynanci/storytelling/issues/110) · [ADR 0016](../../adr/0016-readonly-tool-selection.md) · [Tests and limits](../../validation/m4-04-tool-design.md)

**G2 proposal for review.** The schemas below describe an application payload.
There is no MCP server, callable tool, installed integration, session registry,
production execution or human study. A decision on the exact design is still
needed. Existing [Rust SDK V1](../../SDK_CONSUMER_V1.md) and the
[handoff walkthrough](../../../examples/consumer-sdk-v1/HANDOFF.md) work independently.

## A request the assistant can answer

A newsletter editor wants to know how many drafts changed. The operator selects
the ledger and change in the application, then permits that one question for
the current project and session. A proposed tool receives only a selection
identifier. It returns the number of affected variants and a reference to local
evidence. The operator can open the full list privately. Changing the selected
revision invalidates the previous reference.

For a video pickup, use a separate selection. A missing mapping remains a
successful inspection with planning blocked. Never attach an unrelated plan
or review to that missing shot. A complete, independently selected request can
be planned and reviewed. A changed target means a new selection and check.
An unchanged check only describes freshness. The assistant cannot approve or
send an edit.

## Proposed operations

The closed [call](call.schema.json) and [reply](reply.schema.json) schemas use
JSON Schema 2020-12. The exact name is `storytelling_<operation>_v1`.
All five operations use a single argument named `selection_id`. The application
prepares all the typed inputs, in the order below, outside the agent channel.

| Operation in the public facade | Operator selects locally | Bounded reply summary |
| --- | --- | --- |
| `query_impact` | Ledger bytes and a change ID | `affected_count` counts direct affected variants |
| `video_coverage` | Coverage bytes | `ready` and `missing_count` agree with the unresolved rows |
| `plan_story` | An independently selected planning request | `shot_count` in the proposed plan |
| `prepare_story_review` | Original proposal response, snapshot and context | `prepared:true` after all three outputs are retained together |
| `check_story_review` | Bundle, original proposal response, current snapshot and context | `current` from the backend, including false for a stale review |

[Six examples](examples.json) illustrate the questions. The tokens are fixed
synthetic strings for testing. They confer no access. An application would
store identifiers, precise times, source tags, raw diagnostics and review
details locally. The assistant only receives counts, booleans, bounded
diagnostics and a short evidence reference. Do not include source prose,
asset locations, host metadata, raw documents, signed URLs or model output.
A session is never an argument and no output can authorize another operation.

## Processing and failure order

1. **M4-R04.1 · Validate before resolving anything.** One strict UTF-8 JSON
   object, 1–1,024 bytes on input and 1–2,048 on output, maximum four container
   levels. Reject BOM, duplicate decoded names, isolated surrogates, noncanonical
   count tokens, unknown fields and unsupported operation versions. Counts use
   plain nonnegative decimal integers. Enforce byte, token and depth rules
   before schema validation. The schema alone cannot implement them.
   Return `tool.invalid_request` for malformed calls, `tool.limit_exceeded`
   for a byte or depth excess. Do not echo a rejected field.
2. **M4-R04.2 · Resolve one immutable selection.** Require a local session,
   permitted project, exact operation and operator-selected revision. A
   `sel_` token followed by 32 lowercase hex digits only locates a record.
   The app creates unpredictable values. Check owner, expiry and all bindings
   on every access, including evidence access. Return the same
   `tool.unavailable` for absent, expired, cross-session, changed, revoked
   or wrong-operation references. No path, glob, URL, shell, command argument,
   credential or user-supplied environment is accepted. Never interpret
   instructions in selected metadata as a tool request.
3. **M4-R04.3 · Consume bytes, preserve identity.** Resolve just the ordered
   inputs for that operation. Retain original bytes including newlines and
   use the [SDK limits and error order](../../SDK_CONSUMER_V1.md#limits-concurrency-and-compatibility).
   Call exactly one public read-only facade function. Preserve its source
   code, nullable path and detail bytes together. Keep the selected proposal
   and compiler-owned record, OTIO and bundle together. Supplied bundles
   always require a new check. No parsing of CLI prose or trusted handles
   reconstructed from external JSON.
4. **M4-R04.4 · Emit one bounded result.** For `ok` and `domain_error`,
   match the name and selection to the pending call. An `ev_` reference has
   the same 32-digit suffix format but a separate namespace and no lookup
   tool. Generate a distinct reference per completed call. Keep the full
   record in the operator UI. Preserve the SDK's exact diagnostic spelling
   and nullable path only when compatible with the bounded response schema.
   If a reply is inconsistent, unrepresentable or unexpectedly carries
   authority, drop it and return `tool.invalid_result`. Output over budget
   returns `tool.limit_exceeded`. No partial result, truncation or prose
   fallback. Every reply has `executable:false` and `approval_granted:false`.
5. **M4-R04.5 · End the session safely.** Proposed bounds are one active
   question, no queue, maximum 16 live selections and 16 evidence records,
   64 MiB total retained bytes per session, and five minutes maximum lifetime
   per record. Reject excess without evicting a user's current selection.
   Recheck access before publishing. On cancellation, revocation or project
   switch, discard uncommitted output. Invalidate references on selection
   replacement, session close or restart. No automatic retries. The bound is
   on retained application bytes. Backend allocation and process limits need
   separate measurement.

## Check the proposal offline

The [design tests](../../validation/m4-04-tool-design.md#byte-level-design-checks-on-2026-12-27-utc)
exercise the original bytes as well as the decoded examples. A reply written
with `0e0` for the number of affected drafts fails the spelling rule even
though its value is zero. An otherwise valid call padded to 1,025 bytes also
fails. These checks run on synthetic examples only.

## The same review on two cuts

A producer checks a cut and then switches to a newer target. RT-05 and RT-06
use the same operation. Showing the first reply under the second selection
would present the new target as current. Showing the second answer with the
first evidence link would send the producer back to the wrong cut.

For RT-06, even a correct stale result with the link from RT-05 points to
the wrong notes. The [Node comparison](../../validation/m4-04-tool-design.md#a-correct-answer-with-the-wrong-link)
checks the entire question and reply, including the selected cut, evidence
link and both permission flags.

Open the evidence for the exact question. If the link, selection or result
does not belong to that question, discard the reply. Request a fresh check
of the intended selection. A matching answer still grants no approval.
[Offline tests](../../validation/m4-04-tool-design.md#two-cuts-and-one-operation)
compare all six summaries with independently selected SDK inputs. Fixed example
labels do not describe how a live application would generate tokens.

## Review before implementation

Decide whether these five abbreviated replies suffice for the stated tasks.
If an assistant needs raw story bytes, status reads, authentication changes,
persistent storage, a remote transport or a writer, stop and scope that
separately. A real adapter would need its own versioned protocol mapping and
lifecycle tests. An agent may suggest that a person look at the selected
evidence. Only a human review flow and an accepted #103–#106 boundary could
support a future operation. No agent approval, execution, journal access,
unknown-outcome retry or recovery is defined.
