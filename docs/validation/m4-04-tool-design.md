<!-- SPDX-License-Identifier: MIT -->
# M4-R04 · Offline checks of the read-only tool proposal

[Issue #110](https://github.com/bynanci/storytelling/issues/110) · [Design](../proposals/m4-04-readonly-tools/README.md) · [繁體中文](../proposals/m4-04-readonly-tools/README.zh-TW.md) · [ADR 0016](../adr/0016-readonly-tool-selection.md)

## Observations on 2026-12-26 UTC

Reviewed the eight read-only operations at `a2517d8800295803c2a1658e67e597a3b2ec76d0`
and the #109 walkthrough from PR #170. The first design sketch allowed
additional fields and did not tie the reply to a specific operation. The
[first run](../proposals/m4-04-readonly-tools/initial-check.json) had one pass
and three failing tests against deliberately permissive schemas. A top-level
path, wrong result kind and private diagnostic path should have been rejected.
This is a design comparison. There has never been a #110 runtime test here.

After the schemas were closed, four tests passed. The
[offline suite](../proposals/m4-04-readonly-tools/test_design.py) now has six
passing tests, including comparison with the original sketch and checking
six fixed examples. It checks schema validity, the exact operation list,
shape, bounds, literal false authority flags, a retained missing shot and
plan count, and crossed request/reply examples. It does not call a tool or a
language model. A shape-valid token in these files has no backing record.

Use Python 3.12 with `jsonschema` 4.26.0 already available in an isolated
test environment. This optional offline check is separate from repository CI.
No dependency was added to the application or the workspace.

```sh
python3 -B docs/proposals/m4-04-readonly-tools/test_design.py -v
python3 -B scripts/check_repo.py
git diff --check
```

## Cross-check the examples with the current Rust UI

The two existing Rust UI runs below used the same implementation, core and
engine files as the stated base. They ran locally on Linux with synthetic
inputs and both exited 0. The UI is a separate SDK consumer. These observations
verify the chosen examples' meaning only.

```sh
cargo run --quiet --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --bin storytelling-handoff -- \
  --share --impact tests/fixtures/narrative-v1/n04-revision-history-v1.json shared-observation-change \
  --coverage tests/fixtures/narrative-video-coverage-v1/valid-unresolved.json \
  --plan tests/fixtures/story-review-v1/planner-request.json \
  --review tests/fixtures/consumer-sdk-v1/proposal-response.json tests/fixtures/openfilm/finite-v1/video-trim.json tests/fixtures/story-review-v1/context.json
cargo run --quiet --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --bin storytelling-handoff -- \
  --share --check docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout \
  tests/fixtures/consumer-sdk-v1/proposal-response.json tests/fixtures/openfilm/finite-v1/video-trim.json examples/consumer-sdk-v1/scenarios/next-target.json
```

| Case | Observed in the existing handoff UI |
| --- | --- |
| RT-01 | Three direct impacts. Only `illustration-close` currently needs review. |
| RT-02 | One of two selected units lacks footage, `S03@1`. Planning remains blocked. |
| RT-03 | The separate request proposes one shot using `synthetic-video` from 1/3 to 4/3 seconds. |
| RT-04 | The selected original proposal yielded a 5,338-byte OTIO. No write or approval. |
| RT-05 | The original declarations matched on the initial check. |
| RT-06 | The saved bundle was stale for `read-only-next`. Only `context.target_revision` was listed. |

## Still required before a callable tool

| Requirement | Future negative controls | Expected behavior |
| --- | --- | --- |
| M4-R04.1 | Duplicate or escaped duplicate key, invalid UTF-8, 1,025-byte call, excessive depth, exponent count, unknown version | Reject before resolving inputs. The JSON Schema checks decoded structure only. |
| M4-R04.2 | Reuse a token under another project, user, operation, revision or expired session. Insert a command into a story note. | Uniform unavailability for unauthorized access. No tool invocation from content. Compare local directory and invocation logs. |
| M4-R04.3 | Replay the original bytes, then add one LF to a copy. Replace the snapshot, review or selected proposal. | Keep the original bytes. Consult the existing SDK on every new selection. No links inferred across independent sections. |
| M4-R04.4 | Submit an approval or a retry after unknown, inject an authority field, return a mismatched handle, expose a private diagnostic or overflow 2,048 bytes. | Reject the call or discard the reply. No partial output, retry or grant. A tool error carries no identifier. |
| M4-R04.5 | Race cancellation with completion. Replace the selection before publication. Reach the entry and memory limits, then restart. | No result after revocation, no reuse of old references, no implicit eviction. |

A future runtime needs test-first execution of these cases, correlation against
the pending call rather than just the schema, and evidence that no input can
select a file, executable or network destination. Decide payload and lifetime
limits at G2. A separate review must cover adapter transport, identity and
authorization. Production and agent-session scenarios depend on #109 and
#103–#106. Recorded operator sessions, human observations, media probes and host
observations in this design packet are all zero.
