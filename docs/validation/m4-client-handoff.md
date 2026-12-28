<!-- SPDX-License-Identifier: MIT -->
# Reopen a review without changing the proposal

[繁體中文](m4-client-handoff.zh-TW.md) · [Run the check](../../examples/typescript-consumer-v1/README.md#reopen-a-review-in-the-rust-app) · [Test](../../examples/typescript-consumer-v1/handoff.test.mjs) · [Rust app](../../examples/consumer-sdk-v1/HANDOFF.md)

M4-R02.2, M4-R02.6, M4-R03.2–4 · [#108](https://github.com/bynanci/storytelling/issues/108) · [#109](https://github.com/bynanci/storytelling/issues/109)

A producer hands a rough cut to an editor. Both need to know whether the
saved review still describes the same proposal and target. Start by keeping
the original proposal response, snapshot, context and prepared bundle
together. Check the saved bundle before preparing anything new.

| What changes | What both consumers should show | Operator decision |
| --- | --- | --- |
| Nothing | Current. The Rust report identifies the same binding, plan and artifact as the Node record. | Review the proposal. A match grants no approval. |
| The target revision | Stale with only `context.target_revision` | Check which project revision the editor selected and review the new target. |
| Same version, different build digest | Stale with only `context.host.binary_sha256` | Compare the two build identifiers privately. |
| One LF added to the proposal | Stale with only `artifact` | Retrieve the exact saved proposal before deciding whether a new review is needed. |
| One letter changed in the embedded OTIO | `story_review.artifact_digest_mismatch` at `$.otio`. No current or stale result. | Reject this copy. Obtain the original bundle. |

The [transfer test](../../examples/typescript-consumer-v1/handoff.test.mjs)
checks this table twice. One review uses a saved 1,573-byte CLI response,
which includes a final LF. The other uses a newly planned Node response,
which ends in `}`. The harness saves each bundle and proposal without
reformatting, opens it with `storytelling-handoff --share --check`, and
compares the output to the public SDK results. The harness checks display
text as a UI test. Application code uses typed results. Temporary files
include a space and Chinese characters. The test checks the directory entries
and saved bytes after the calls, then removes its own temporary directory.

A separate pair of cases keeps missing footage visible next to a usable
plan. The workshop still needs `oven` and `serve`. The shared Chinese
display omits the author's reasons. The independent market recap fits
`hands` and `bowl` into 13 seconds of a 15-second slot, skipping the
interview. Its selected shots cannot fill a workshop gap.

## Workstation check

A different build on a second workstation can keep the same name, version
and profile. [The synthetic comparison](../../examples/consumer-sdk-v1/scenarios/other-build.json)
changes only the declared binary digest. The Node test reopens both proposals
with this context. The [Rust tests](../../examples/consumer-sdk-v1/tests/handoff.rs)
cover preparation and a saved bundle, both languages, changed host ID, version,
profile, capabilities and priority when the target also changes. If a required
capability is missing, keep `review.context_missing_capability` and its path.
Reject the selection without a freshness label or a retained binding.

Base [`2d7a925`](https://github.com/bynanci/storytelling/commit/2d7a925b19f7ad09f73d360b746db3e5d6d64d31).
Run `cargo test --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --test handoff`
and the Node check linked above. At [`dc2638a`](https://github.com/bynanci/storytelling/actions/runs/52218061316/job/161477234970)
34 Linux cases passed and both new tests failed on generic prompts. With the
same Rust tests at `9e89a14`, [Linux](https://github.com/bynanci/storytelling/actions/runs/52218291251/job/161478111222)
passed 36 and [Windows](https://github.com/bynanci/storytelling/actions/runs/52218291251/job/161478110818)
passed 35. The PR records the subsequent cross-client run.

The app uses only the SDK's stale fields and error codes. It never prints
the supplied editor digest, verifies an installed program or enables execution.
Keep [host qualification](m3-07-filmcraft/README.md) separate. To roll back,
revert the prompt changes, fixture, tests and guide entries together.

## When a sender uses a different version

A producer sends a valid V1 review and a newer snapshot. Keep both originals and ask for a compatible export. Changing a version number cannot convert a document. If the proposal or the audit has inconsistent claims, compare the original export and its versions before preparing a new review. An invalid review has no freshness result. A changed target with supported inputs can still produce an ordinary stale result.

The [cross-client test](../../examples/typescript-consumer-v1/handoff.test.mjs) changes one byte in each of twelve synthetic copies. Node must return a domain error without a value. The shared Rust report must keep Execute unavailable, exit 1, suggest one next step and preserve the same code and field path without printing local filenames. The field paths below use the original SDK's diagnostic roots.

| Changed version field | Diagnostic | Path |
| --- | --- | --- |
| Narrative, revision ledger | `narrative.unsupported_version` | `$.schema_version` |
| Coverage | `video_coverage.unsupported_version` | `$.schema_version` |
| Narrative within coverage | `narrative.unsupported_version` | `$.narrative_document.schema_version` |
| Planner request | `planner.unsupported_version` | `$.schema_version` |
| Brief within request | `brief.unsupported_version` | `$.brief.schema_version` |
| Supplied review record, context | `review.unsupported_version` | `$.schema_version` |
| Proposal planning result, brief audit | `story_review.invalid_proposal_claims` | `$.planning` |
| Plan inside proposal | `plan.unsupported_version` | `$.schema_version` |
| OpenFilm snapshot | `import.unsupported_version` | `$.schemaVersion` |

The test checks both preparation and reopening for the five changed review inputs. Only reopening takes a previously supplied review record. It verifies that the original bundle is current again on unchanged inputs, and compares all saved bytes. A separate Rust test changes an execution claim in a V1 proposal. The same claims diagnostic can indicate several problems, so the app asks the operator to check both version and claims. No schema or SDK error changes.

### Test evidence and Windows exit status

On the [test-first revision](https://github.com/bynanci/storytelling/commit/7f7f5f40edb456cd63f6e9b019c653ba432efd65), the app suggested a generic input check. [Linux](https://github.com/bynanci/storytelling/actions/runs/52089706466/job/161065497023) had 27 passing tests and one failure. [Windows](https://github.com/bynanci/storytelling/actions/runs/52089706466/job/161065496726) had 26 passing and the same failure, but the following example succeeded in that PowerShell step. The job reported success. Splitting those unchanged commands into [two steps](../../.github/workflows/ci.yml) [allowed the failed test to stop the job](https://github.com/bynanci/storytelling/actions/runs/52090175560/job/161066926944) before the example. The PR records the corrected runs.

This tests development builds for [#109](https://github.com/bynanci/storytelling/issues/109). [#113](https://github.com/bynanci/storytelling/issues/113) still needs a candidate-specific rerun after beta, installation, migration and rollback evidence, and an explicit release decision.

## Scope and evidence

Runtime baseline [PR #173](https://github.com/bynanci/storytelling/pull/173) · [`12cf37f`](https://github.com/bynanci/storytelling/commit/12cf37fe9dd12e9d78499f9555b8e6821212273e). [T01–T05](m4-02-transport.md)
covers the already merged package and bridge. Its original 27 checks and
[post-merge checks](https://github.com/bynanci/storytelling/issues/108) passed ([CI 12/12](https://github.com/bynanci/storytelling/actions/runs/51977305632) · [SK-E06 3/3](https://github.com/bynanci/storytelling/actions/runs/51977305739)).
Those checks predate this transfer test. The [Rust handoff checks](m4-03-handoff.md)
cover the separate app. The [existing six SDK jobs](../../.github/workflows/ci.yml)
each build the handoff binary and run this comparison after the original
TypeScript tests. A local workflow assertion initially failed because the
binary build was missing. It now verifies the two new steps and checks that
removing them leaves the previous workflow unchanged. No runtime or API change.

An initial exploratory comparison of raw SDK bundle bytes against the old
[CLI capture](m4-01-readonly-sdk/baseline-bundle.stdout) failed at the last byte.
The capture contains all 6,838 bundle bytes and a single additional LF on
stdout. The test asserts that precise capture boundary and transfers the SDK
output untouched. It does not trim a selected proposal. The two new regression
tests passed on their first run. No implementation failure is claimed.

On Linux with Rust 1.89.0 both tests passed with Node 22.20.0 and 24.22.1.
This check uses the two debug binaries built with the documented
commands. No real media, participant trial, host invocation or grant was
involved. A successful report does not authorize execution. #109 still needs
the separately gated production workflow. Remove the two CI steps, test and links
to revert the follow-up. There is no persistent format change.
