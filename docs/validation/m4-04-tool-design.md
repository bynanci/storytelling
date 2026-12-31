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
[offline suite](../proposals/m4-04-readonly-tools/test_design.py) then had six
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

## Byte-level design checks on 2026-12-27 UTC

A shape check loses the spelling of a number and the original byte length.
For example, decoding `-0`, `0.0` and `0e0` yields values that satisfy the
integer schema for `affected_count`. A valid call padded to 1,025 bytes with
spaces also passes that schema after ordinary decoding.

Four additional tests ran first against a comparison helper using only
`json.loads(raw.decode("utf-8"), object_pairs_hook=unique)`. The original
six passed. The four new methods reported 17 failing subtests and two errors
across the ten methods. For example, the decoder read invalid UTF-8 before
rejecting excess length. This comparison used a test helper, never a tool.

All ten passed after adding byte and depth checks, object and Unicode checks,
and original numeric token checks to the offline suite. The tests cover
1,024/1,025 input bytes, 2,048/2,049 output bytes, four and five containers,
escaped duplicate names, surrogate pairs and isolated surrogates, a BOM,
noncanonical numbers and the 512-row coverage limit. The six pairs go
through a compact JSON encoding and the same checks. The run used Python
3.12.16 with jsonschema 4.26.0 and in-memory copies of the repository files
on `dc10c84` with this proposal. Use the same test command above on a checkout.
The proposed schemas are unchanged. A future adapter still needs independent
tests against its own parser, error mapping, access checks and lifecycle.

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

## Two cuts and one operation

The producer asks about two targets for the same review. The schema accepts
either boolean for either target. The application would have to correlate
the pending selection, its private evidence and the SDK's reply before
publishing an answer. A late reply must never be relabelled for a new cut.

The [Python checks](../proposals/m4-04-readonly-tools/test_design.py) pin
each example's two synthetic labels to its case. All 30 ordered substitutions
of the evidence reference and all 30 substitutions of the reply selection
are valid in isolation. The fixed comparison rejects them, including a
selection copied into both the question and answer. Only RT-05 and RT-06
remain interchangeable when swapping just the result under schema validation.
The earlier fixed list of expected results already distinguished those two.

The [Node transfer test](../../examples/typescript-consumer-v1/handoff.test.mjs)
uses the public read-only SDK to derive each summary from the inputs listed
above. The separate plan does not supply the missing S03 shot. Preparation
uses the original CLI proposal including its newline. It requires nonempty
record, OTIO and bundle bytes. Both target checks use that same bundle.
The stale fields must change from an empty list to `context.target_revision`
and both checks keep execution and approval false. The test compares all
six answers with the observations and rejects 30 crossed results.

On 2026-12-28 the original ten Python methods still passed after exchanging
the RT-05 and RT-06 evidence references. Sharing one selection between RT-03
and RT-04 also passed. In memory on Python 3.12.16 and jsonschema 4.26.0
the new test initially failed all 30 evidence substitutions with only a
name and selection check. All eleven methods passed with the fixed example
comparison. On Node 24.24.0 a name and selection check alone accepted RT-02's
result under RT-01. The comparison with six fixed expected summaries rejected
all 30 substitutions. See the PR for the separate hosted SDK runs.

To repeat, run the Python command above. With the read-only SDK example and
handoff prerequisites from [CI](../../.github/workflows/ci.yml) built, run
`node --test examples/typescript-consumer-v1/handoff.test.mjs` at the root.
No identifier from an example selects an input path or operation. The fixed
labels do not establish live evidence ownership, identity or access control.
This exercise adds no callable tool, selection store or session.

## A correct answer with the wrong link

An editor switches cuts. An answer can correctly say that the review is
stale and still link to the notes for the previous cut. Test the whole
fixed question and reply in the [Node exercise](../../examples/typescript-consumer-v1/handoff.test.mjs).

In the isolated Node 24.24.0 comparison on the six saved examples, the
earlier `sameAnswer` helper rejected all 30 crossed results. It accepted
all 30 swapped evidence references and all 30 selections changed in both
the question and answer. The surrounding test separately checked both
permission flags on the original replies. The Python exercise already
rejected swapped references.

The added assertions first failed on a flipped `executable` flag with
the old helper. With the complete comparison, the six original pairs
passed and all 90 substitutions above failed the comparison. The test
also rejects a changed operation on both sides, an unknown case, either
permission enabled, a different status or version and extra fields.
The isolated comparison used stored summaries. In the full transfer test,
the SDK supplies the six expected results independently. Run it with the
prerequisites and command in the preceding section.

These labels identify fixed examples only. No session, selection registry
or callable tool is under test. A live record would require independent
binding, expiry, cancellation and authorization checks.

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
