<!-- SPDX-License-Identifier: MIT -->
# Read-only Storytelling client for Node.js

[繁體中文](README.zh-TW.md) · [Runnable example](example.mjs) · [Public types](src/views.ts) · [Test evidence](../../docs/validation/m4-02-transport.md)

Use this private example to find which edits need review, list missing shots
and check whether a saved rough cut still matches its target. The client
runs the local Rust SDK in a fresh child process for each call. It never
opens a video editor, reads media or authorizes a write.

## Try the demo

Start at the root of a clean checkout. Use Rust 1.89.0, Node.js 22.20.0
or 24.22.1 and npm. Cargo and npm need their locked dependencies. Keep the
default Cargo target directory. The extra Rust example supplies the independent
test reference and is unnecessary for an application.

```sh
cargo build --locked -p storytelling-cli --features readonly-transport --bin storytelling --example readonly_reference
npm ci --ignore-scripts --no-audit --no-fund --prefix examples/typescript-consumer-v1
npm test --prefix examples/typescript-consumer-v1
npm run example --prefix examples/typescript-consumer-v1 -- "$PWD/target/debug/storytelling"
```

On Windows run the first three commands, then use PowerShell for the last one.

```powershell
npm run example --prefix examples/typescript-consumer-v1 -- (Resolve-Path ./target/debug/storytelling.exe).Path
```

The output combines **independent synthetic cases**. No missing footage is
silently replaced and the sample does not plan from the unresolved request.

| Scene | What the operator can do |
| --- | --- |
| Newsletter | A shared observation changes three variants of `door-repair`. Revisit `illustration-close` before using the current drawing. |
| Pickup list | `S03` lacks a mapping. Request that shot or revise its selection. A separate malformed range returns `video_coverage.invalid_range` at `$.mappings[0].source_range.end`. |
| Rough-cut handoff | Retain the proposal, OTIO and bundle from one preparation. The initial check is current. Changing the target revision reports `context.target_revision`. Review the changed target again. Execute stays disabled. |

## Reopen a review in the Rust app

After building the example above, run these commands from the repository root
to check that the two consumers agree. Use the default Cargo target directories.

```sh
cargo build --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --bin storytelling-handoff
node --test examples/typescript-consumer-v1/handoff.test.mjs
```

This [separate test](handoff.test.mjs) transfers synthetic bundles to the
[Rust handoff app](../consumer-sdk-v1/HANDOFF.md). It needs the extra binary,
so it runs separately from `npm test`. Each of the six SDK jobs runs both.
The test writes private temporary copies
and removes them when it finishes. It uses the saved CLI proposal and the
fresh Node proposal in separate reviews. Preserve each proposal exactly.
A changed target makes the review stale. An extra line feed in the proposal
changes the artifact. A damaged embedded OTIO causes rejection without a
freshness result. [What to check at handoff](../../docs/validation/m4-client-handoff.md)
also covers the workshop pickup list and the unrelated market recap.

## Call the local package

The example uses its own ESM package and declarations. Run the build first
(`npm test` includes it). Inside this package, use the package name as a
self-reference. Outside it, point your local project at this directory.
There is no published npm package.

```ts
import { createReadonlyClientV1 } from 'storytelling-readonly-example';

export async function inspect(executable: string, bytes: Uint8Array, signal: AbortSignal) {
  const made = createReadonlyClientV1({ executable, timeoutMs: 30_000 });
  if (!made.ok) return made.error.code;
  const result = await made.client.videoCoverage(bytes, { signal });
  if (!result.ok) return result.error.code;
  return result.value.mappings.filter((m) => m.status === 'unresolved');
}
```

Choose a **trusted absolute local executable** in application configuration.
On Windows use a drive-qualified path. Never take the executable from story
data. The application chooses and reads bounded source bytes. The client
snapshots each ordinary `Uint8Array` before starting a child. It rejects
shared or detached arrays. Calls are serial per client, with no implicit queue.
A busy instance returns `client.busy`. The default deadline is 30 s, configurable
from 1 to 120,000 ms. An unconfirmed termination locks the instance until exit.

| Compatibility axis | Accepted by this client |
| --- | --- |
| Process | `storytelling sdk-readonly-v1` with opt-in `readonly-transport`, fixed arguments, no shell |
| Envelope | `storytelling.readonly`, STRO wire 1, Rust `consumer_v1` facade 1, named V1 views checked on each response |
| Documents | Existing version 1 inputs. The SDK owns validation and first-error order. |
| Profiles | `storytelling.narrative-video-coverage.v1`, `storytelling.fixed-window-planner.v1`, `storytelling.planner-otio-visual-ticks.v1` |
| Metadata | Package and compiler strings stay opaque. A changed compiler can make a review stale. Unknown wire, facade, view or output profile fails closed. |
| Limits | 16 KiB header, 16 MiB request and 64 MiB response including framing. These are wire budgets. Process memory may be higher. |

Use `describe` for metadata, `validatePlan` for plan inputs, `renderNarrative`
for variants, `trackRevisions` and `queryImpact` for change history and
`videoCoverage` to inspect mappings. Save `planStory().value.proposalResponse`
from a successful result once. Pass those exact bytes to `prepareStoryReview`
and `checkStoryReview`. For a separately supplied proposal, retain its original
bytes including any trailing newline. Rebuilding JSON can change identity.
Byte accessors return copies. The prepared view is untrusted data.
Only the backend can check a bundle against the current inputs.

Branch on `ok`, then the error layer. A `domain` error preserves the original
code, nullable path and source detail bytes when available. A `transport`
error describes a framed rejection. A `client` failure includes cleanup state.
A successful result can still be stale or lack footage. No call grants approval,
retries a failed process, edits a project or recovers a host operation.

See the [adopted protocol](../../docs/proposals/m4-02-readonly-transport/protocol.md)
and [decision history](../../docs/validation/m4-02-transport-g2.md).
