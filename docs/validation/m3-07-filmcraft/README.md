<!-- SPDX-License-Identifier: MIT -->
# FilmCraft support and the six checks still needed

English · [繁體中文](README.zh-TW.md) · [#106](https://github.com/bynanci/storytelling/issues/106) · [Recovery runbook](../m3-06-recovery/README.md)

**No FilmCraft build or operating system is qualified for production writes.** This includes Linux, macOS and Windows, even if the version string matches a test. Keep customer projects closed. For a picture-only exchange, use the [documented read-only path](../../migration/FINITE_OTIO_V1.md) and review its declared losses. Never interpret an exported file or a matching review as permission to import it.

## What can I hand over?

| Request | Evidence available | Limit |
| --- | --- | --- |
| Open a saved cut in FilmCraft | Two historical synthetic projects used the Linux x86_64 CLI 0.18.0 and the test label `filmcraft-25-picture-only-v1`. | All versions, repackaged binaries, architectures, GUI integrations and remote or shared projects are outside production support. No runtime profile is registered by this guide. |
| Keep an interview in sync | Only pictures were checked at 25/1 fps. A project sample rate or stereo setting says nothing about audible sound. | No audio track transfer, sync, sample accuracy, gain, mixing or silence guarantee. Retain the original audio and stop if the cut depends on it. |
| Send an HD master | The M1-03 sequence was 1920×1080. Its CPU H.264 preview was **192×108** at one tenth of each dimension. | No full-resolution deliverable, general render fidelity, GPU, color or playback qualification. A preview cannot establish master quality. |
| Preserve visual edits | The M1-03 record checks a single track with cuts, one still, a repeated source and neutral intrinsic effects. | Other clocks, tracks, retiming, user effects, titles and transitions are outside this test. Native IDs can change. Track occurrence mappings externally. Metadata-only locks cannot guarantee editor enforcement. |
| Retry an import after a timeout | M3-03 withheld an acknowledgement after a successful exit. The target was inspected separately. | Do not resend or Undo. A hung process, queued work, partial effect or unresolved outcome still needs independent evidence before any further action. |

## Two separate records

The common binary SHA-256 was `064a1f55cde5f6e1ac04bcd3a5b72e5d7366905f3d7333793e78dda0c109d33f`. Its [provenance](../../migration/records/M1-03.md) describes the release asset and the limits of its verification.

- **M1-03** · [Preview receipt](../../../tests/oracles/filmcraft-25-v1/evidence.json), SHA-256 `139244e982d627784c3bba80671c9adc579759067dc9828d86b42519653a70ff`. The three intervals contain 20 red, five blue and 20 green frames. The first and third clips reuse one source. This record includes save, reopen and OTIO reimport.
- **M3-03** · [Lost-reply receipt](../../../tests/oracles/m3-03-filmcraft-v1/evidence.json), SHA-256 `669202f428c3b0a3a751cd1dcc29608f974915921453bc7346368c5ba913dbee`. After a separate project creation, one import produced one 25-frame clip. Readback resolved the unknown outcome. The late reply was rejected. There were zero retries, zero Undo calls and no human grant. [Test sequence](../m3-03-filmcraft-execution.md).

The preview cannot prove that the interrupted project reopened. The interrupted import cannot establish rendering fidelity. Neither project used the pending production executor.

## Candidate checks after #104 and #105

For each row keep a private record of the exact Storytelling revision and binary, editor build and digest, OS/architecture/runtime, adapter profile and digest, isolated target and baseline, source and expected projection, approved review and artifact, operation, attempt, fences, observed calls, receipt, native observation and reviewer. Keep private paths and materials out of public reports. Link redacted evidence separately. The IDs below reference [proposed design cases](../../../tests/fixtures/execution-contract-v1/cases.json). All six real checks remain pending.

| ID | Scenario | Design cases | Required candidate evidence | State |
| --- | --- | --- | --- | --- |
| H1 | Normal import and reopen | EX02 EX18 EX19 | One authorized call. Compare every native occurrence, range, source, lock and declared loss to the reviewed projection after reopening. Preserve partial or mismatched results. | pending |
| H2 | Stale input | EX03 EX05 EX37 | Change the reviewed cut, native baseline and source bytes separately. Each must stop before mutation and preserve the target. | pending |
| H3 | Timeout or lost reply | EX15 EX16 EX17 EX20 EX28 | Count dispatches. Distinguish a stopped worker from queued or continuing work. Retain unknown without complete readback and proof that prior work has stopped. | pending |
| H4 | Repeated invocation | EX11 EX12 EX13 | An authorized exact replay returns the existing receipt. A changed intent or competing alias must never cause a second import. | pending |
| H5 | Unsupported environment | EX04 EX29 | Vary OS, host build, binary and profile independently. Reject mismatches with zero writes. A missing isolated target must never be recreated implicitly. | pending |
| H6 | Restart at a commit boundary | EX14 EX21 EX23 | Restart the client, reopen storage and the actual project, verify the attempt and late-reply handling, then compare the native observation and durable receipt without resending. | pending |

A human operator still needs to compare the timeline with the approved proposal. The maintainer must record accept, narrow or stop for M3. Only explicit activation of an accepted profile can enable production support. See the [proposed contract](../../migration/EXECUTION_CONTRACT_V1.md) and [remaining work](../m3-04-execution-contract.md).

## Offline verification

Run `python3 -B docs/validation/m3-07-filmcraft/test_limits.py` from the repository root. The [five checks](test_limits.py) read archived JSON and both guides. They compare the published UTF-8/LF receipt digests, settings, timing, frame-color summaries, event history and pending case references. No media, executable or path named inside either receipt is opened. A changed file or failed check requires investigation. Passing tests add no current host or operator observation.
