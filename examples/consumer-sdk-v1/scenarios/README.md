<!-- SPDX-License-Identifier: MIT -->
# Synthetic handoff inputs

[Walkthrough](../HANDOFF.md) · [繁體中文](../HANDOFF.zh-TW.md)

The original MIT examples [workshop.json](workshop.json) and
[market-recap.json](market-recap.json) demonstrate editorial decisions.
[replay.json](replay.json) adapts this directory's MIT workshop example at
`c51a64d5b6c439d601798dd4eae9d28e0d6d12d4` for a class trailer that
uses the same shot twice. See the [replay walkthrough](../HANDOFF.md#replay).
The projects, hashes, constraints, consent question and subjects are fictional.
No video, participant data or real approval is present.

[next-target.json](next-target.json) is an Apache-2.0 derivative of the
[existing context](../../../tests/fixtures/story-review-v1/context.json) at
`cb2f4d2defb578831d26305d85e21438332ed999`. The only change is
`target_revision` from `read-only` to `read-only-next`. See the
[original provenance](../../../docs/migration/provenance-m3-planner-review.json).
The standalone demo embeds the existing
[narrative](../../../tests/fixtures/narrative-v1/README.md),
[coverage](../../../tests/fixtures/narrative-video-coverage-v1/README.md),
[proposal](../../../tests/fixtures/consumer-sdk-v1/README.md),
[planner](../../../tests/fixtures/planner-v1/README.md),
[review](../../../tests/fixtures/story-review-v1/README.md) and
[snapshot](../../../tests/fixtures/openfilm/finite-v1/README.md) fixtures.
Keep the [MIT license](../../../LICENSE), [Apache-2.0 license](../../../LICENSES/Apache-2.0.txt)
and [notices](../../../LICENSES/third-party/NOTICE.txt) with the applicable components.
