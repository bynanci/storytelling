<!-- SPDX-License-Identifier: MIT -->
# The station clock and the train door

[繁體中文](n10-openfilm-handoff.zh-TW.md) · [Walkthrough](../../examples/consumer-sdk-v1/HANDOFF.md) · [#129](https://github.com/bynanci/storytelling/issues/129) · [#109](https://github.com/bynanci/storytelling/issues/109)

In a three-beat film the clock has no narration. Coverage calls it `unit-1@1`.
The narration export omits silent beats and gives that same label to the train
door. A producer assigning pickups by number alone would ask for the wrong shot.
Keep the coverage, script and cue sheet from each review together. The handoff
app now calls out differing document IDs or revisions. Matching labels still
require a check against the original exports.

## What changes when a shot is selected?

| Export | Expected inspection |
| --- | --- |
| open | Both opening shots are eligible. The producer has not chosen one. The street is missing. The valid report lists rows 0 and 2 and blocks planning. |
| selected | The opening detail uses [6/5, 17/10) seconds of the source. Only row 2 remains open. |
| complete | A 1/25 second street shot completes declared coverage. The door still uses [1/10, 3/10) seconds. |
| script + cues | The train door appears at an estimated [1600, 1800) ms on the timeline. The street interval is unknown. |
| pickup-script + pickup-cues | The words are unchanged. The street now has an estimated [2000, 2040) ms interval. The export pair has a new document ID. |

The [transfer tests](../../examples/typescript-consumer-v1/handoff.test.mjs)
compare the CLI, Node client and Rust display. Both crossed script and cue pairs
must exit 1 with `narrative.cue.document_mismatch` at `$.document_id`.
The reader compares the declared IDs. It does not recompute OpenFilm's snapshot
hash or authenticate a file. Hand-edited copies can reuse a label.

## Two uses of one cut

A producer wants to keep the same shot in two places, then check
what is missing from a third beat. Use a temporary copy of `railway/selected.json`.
Give the first mapping the second mapping's exact source range. Keep the
two unit references, the video alias and the third unresolved row. The
copy is for this transfer test only. Its script is synthetic. Matching
source ranges cannot establish that the picture fits either beat.

The separate OpenFilm comparison used [the exporter](https://github.com/bynanci/open-film/blob/63d6a900e8058012559a47834c2479e22746a94a/packages/exporters/src/storytelling.ts)
and [its test setup](https://github.com/bynanci/open-film/blob/63d6a900e8058012559a47834c2479e22746a94a/packages/exporters/tests/storytelling.test.ts)
at `63d6a900e8058012559a47834c2479e22746a94a`
([license](https://github.com/bynanci/open-film/blob/63d6a900e8058012559a47834c2479e22746a94a/LICENSE) · [notice](https://github.com/bynanci/open-film/blob/63d6a900e8058012559a47834c2479e22746a94a/NOTICE)).
Use the railway titles and intent, an eight-second asset, two normal-speed
clips starting at timeline seconds 1 and 2 and a third beat without a clip.
Both clips start at source second 0.1 and last 0.2 s. The compact object
matched the temporary input byte for byte. No OpenFilm code was copied
into this repository.

In a Node 24.24.0 in-memory exercise, the [frame handoff](https://github.com/bynanci/open-film/blob/63d6a900e8058012559a47834c2479e22746a94a/apps/desktop/src/components/StorytellingCoverage.vue#L96-L144)
and [standard editor navigation](https://github.com/bynanci/open-film/blob/63d6a900e8058012559a47834c2479e22746a94a/apps/desktop/src/components/TimelineEditor.vue#L3217)
selected the intended clip on six checks at 10%, 50% and 90%. Thirty
stale-revision, inactive, pending, saving or absent-clip checks and twelve
out-of-range, nonfinite or busy checks did not request a seek. The exercise
used stand-ins for the UI state and media calls. It did not run Vue, play a
video, observe a displayed frame or check a native host.

Use the existing transfer test command below to compare the SDK, CLI and
handoff report. Both units must keep `video-1@1` and `[1/10, 3/10) s`. Only
the second row may point back to the first. The third remains the only
unresolved row. The app cannot decide to schedule a pickup or remove a shot.

## Replay on a Storytelling checkout

Use the pinned Rust toolchain and [Node setup](../../examples/typescript-consumer-v1/README.md).
The last three commands below use a POSIX shell.

```sh
cargo test --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --test handoff
cargo build --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --bin storytelling-handoff
cargo build --locked -p storytelling-cli --features readonly-transport --bin storytelling --example readonly_reference
npm ci --ignore-scripts --no-audit --no-fund --prefix examples/typescript-consumer-v1
npm run build --prefix examples/typescript-consumer-v1
node --test examples/typescript-consumer-v1/handoff.test.mjs
rail=examples/consumer-sdk-v1/scenarios/railway
target/debug/storytelling render-video-coverage - < "$rail/open.json"
target/debug/storytelling render-cue-sheet "$rail/script.json" "$rail/cues.json"
target/debug/storytelling render-cue-sheet "$rail/pickup-script.json" "$rail/pickup-cues.json"
```

The [initial test](https://github.com/bynanci/storytelling/actions/runs/52093942543/job/161079010388)
at `60a99bd` passed 27 cases and failed the new warning assertion after showing
both `unit-1@1` rows. At `cdffc98`, [Linux Rust](https://github.com/bynanci/storytelling/actions/runs/52094280021/job/161080267675)
passed 28 cases. [Node 22](https://github.com/bynanci/storytelling/actions/runs/52094280021/job/161080267664)
and [Node 24](https://github.com/bynanci/storytelling/actions/runs/52094280021/job/161080267721)
each passed four transfer tests on Linux. The Rust tests also exercise a revised
document, equal labels and either invalid selection. An absent or rejected
input contributes no comparison. The note cannot change exit status, missing
rows or the first suggested task.

## Recreate the declared inputs

OpenFilm [`a0488c3`](https://github.com/bynanci/open-film/commit/a0488c39a463189c9dd2f41799fc4b344cefd938)
provided the exporter under [Apache-2.0](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/LICENSE) with its [notice](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/NOTICE).
The scenario, tests and instructions here are original. Only synthetic JSON
outputs are included. No upstream implementation, test file, project, media,
dependency or executable is copied into this repository.

| Exporter source | Git blob |
| --- | --- |
| [storytelling.ts](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/packages/exporters/src/storytelling.ts) | `ee7bf4458decf0de17bc6b29e7af887c3ee644e5` |
| [storytelling-text.ts](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/packages/exporters/src/storytelling-text.ts) | `1c422a923d3d006e43eb2aa74938a22827ee14d4` |
| [storytelling-narration.ts](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/packages/exporters/src/storytelling-narration.ts) | `bbaaf5fe35d08bb48d7e4be437f27e6b0145a625` |

The generation check ran the three modules in memory on Node 24.24.0 with
type stripping and the local text helper resolved as a module. It left the
synthetic story and composition unchanged. A choice for a nonexistent shot was
rejected. To reproduce in a separate checkout of that OpenFilm revision with
its locked dependencies, save this recipe as `railway.mjs` at its root and run
`node --import tsx railway.mjs`. It prints the lengths and digests only.

```js
import { reviewStorytellingCoverage as coverage } from './packages/exporters/src/storytelling.ts';
import { buildStorytellingNarration as narration } from './packages/exporters/src/storytelling-narration.ts';
import { createHash } from 'node:crypto';

const story = {
  id: 'local-rail',
  beats: [
    { id: 'local-opening', title: '月台的鐘', intent: '挑一個開場鏡頭' },
    { id: 'local-door', title: '車門打開', script: { narration: '車門打開時，雨停了。' } },
    { id: 'local-exit', title: '雨後的街口', script: { narration: '地上還留著倒影。' } },
  ],
};
const asset = { id: 'local-camera', mediaType: 'video', duration: 8 };
const clip = (id, beat, timelineStart, timelineDuration, sourceIn) => ({
  id, beatId: story.beats[beat].id, assetId: asset.id, timelineStart, timelineDuration, sourceIn,
});
const composition = {
  id: 'local-cut', storyId: story.id, duration: 4,
  tracks: [{ id: 'local-track', type: 'video', clips: [
    clip('wide', 0, 0, 0.5, 2),
    clip('detail', 0, 0.5, 0.5, 1.2),
    clip('door', 1, 1.6, 0.2, 0.1),
  ] }],
};
const pickup = structuredClone(composition);
pickup.tracks[0].clips.push(clip('exit', 2, 2, 0.04, 0));
const choice = new Map([['local-opening','detail']]);

const original = await narration(story, composition);
const revised = await narration(story, pickup);
const exports = {
  open: coverage(story, composition, [asset]).document,
  selected: coverage(story, composition, [asset], choice).document,
  complete: coverage(story, pickup, [asset], choice).document,
  script: original.document,
  cues: original.sheet,
  'pickup-script': revised.document,
  'pickup-cues': revised.sheet,
};
for (const [label, value] of Object.entries(exports)) {
  const bytes = Buffer.from(JSON.stringify(value));
  console.log(label, bytes.length, createHash('sha256').update(bytes).digest('hex'));
}
```

Compare compact UTF-8 `JSON.stringify` bytes before any file terminator.
The checked-in examples add a final line ending. Re-serialize the parsed
example with the same key order for this comparison.

| Input | Bytes | SHA-256 |
| --- | ---: | --- |
| [open.json](../../examples/consumer-sdk-v1/scenarios/railway/open.json) | 1780 | `a0d995bd2a6802a583d6b0535fec7318e32aa0972be8ed9ed28e67786e25a1b9` |
| [selected.json](../../examples/consumer-sdk-v1/scenarios/railway/selected.json) | 1855 | `65d3cdfca5b0373b511b0c9d900d4843813bd1d1d55515f1fd94dfe3f9967581` |
| [complete.json](../../examples/consumer-sdk-v1/scenarios/railway/complete.json) | 1929 | `92139511cb85d1bb9a8f1a6ad6467603cba6f6e6a8cd27901a56018c5557bee0` |
| [script.json](../../examples/consumer-sdk-v1/scenarios/railway/script.json) | 721 | `68a075971c710d65812edf2baa51f615fde6ee38b4f71cd57d451a4e3b3136fc` |
| [cues.json](../../examples/consumer-sdk-v1/scenarios/railway/cues.json) | 1002 | `c78ea7ebd1527dd60df5c29551a4fe771f8906096360370e02a3f1bc3448b9e7` |
| [pickup-script.json](../../examples/consumer-sdk-v1/scenarios/railway/pickup-script.json) | 721 | `b813330edb8676aba861042a011b998230bfd0ae2843952274dc0e91a4035af8` |
| [pickup-cues.json](../../examples/consumer-sdk-v1/scenarios/railway/pickup-cues.json) | 1010 | `9eccb77cb73e6ddc241e019ec2efd8fc5e2ef3c08395d464a2bf8bb9afd39527` |

All checks use supplied declarations. They do not inspect the footage,
measure narration, establish usability, accept B/C/D, contact an editor,
or authorize a write.
