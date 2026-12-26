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
