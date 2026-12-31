<!-- SPDX-License-Identifier: MIT -->
# Check a rough cut before handing it off

[繁體中文](HANDOFF.zh-TW.md) · [Design](../../docs/adr/0015-read-only-handoff.md) · [Test record](../../docs/validation/m4-03-handoff.md)

Run this from the repository root with the pinned Rust toolchain. All examples
use synthetic data. The walkthrough works without a media library or an editor.

```sh
cargo run --quiet --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --bin storytelling-handoff -- --demo
```

**Start with the suggested step.** The demo says “Check whether read-only-next
is the intended target revision.” Confirm the version before spending time
reviewing a cut that may have changed. The full list below still shows the
missing shot and the illustration that needs a source check. Each section
describes its own selection. Matching IDs never connect separate inputs.

The report points to one item in this order. Check a failed input first,
then a stale review, missing footage, a variant with an outdated source, or
a duration mismatch. Ties follow the report order. When nothing needs
attention, the suggestion and list both disappear.

For the remaining examples, use a POSIX shell in the same directory. The
first command built the executable. On Windows the filename ends in `.exe`.

```sh
tool=examples/consumer-sdk-v1/target/debug/storytelling-handoff
samples=examples/consumer-sdk-v1/scenarios
fixtures=tests/fixtures
"$tool" --demo complete
"$tool" --help
```

The second walkthrough uses a complete coverage example, omits the ledger and
checks an unchanged review. “Planning ready” describes the supplied mappings.
“Review current” describes the bundle and declarations. Execute stays
unavailable in both walkthroughs. There is no editor connection or authority.

## Should I resend an import when the reply goes missing?

Use these three views to rehearse a handoff. They show saved results from
two independent synthetic projects. No file, media, journal or editor is
opened. The warnings at the top describe the current session.

```sh
"$tool" --demo import
"$tool" --demo lost-reply
```

In [the first project](../../docs/migration/records/M1-03.md), three clips
reopened in order. Its scaled preview contained 45 frames. That result says
nothing about a different project.

Pause at `outcome_unknown` in the [second project](../../docs/validation/m3-03-filmcraft-execution.md).
The host exited successfully, but the caller did not receive the answer.
**Do not resend.** Another import could put the same shot on the timeline
twice. Ask the team which saved observation could settle that question,
then look at the next view.

```sh
"$tool" --demo readback
```

Match the operation ID. The saved readback records one online clip, 25
frames, no retry and a rejected late reply. Compare the displayed SHA-256
with the fourth event under `import_operation` in the
[archived report](../../tests/oracles/m3-03-filmcraft-v1/evidence.json).
Running `--demo lost-reply` again starts at the same decision point.

These fixed examples cannot diagnose a current project. For a real incident
use the [recovery runbook](../../docs/validation/m3-06-recovery/README.md).
An exit code of zero here means the lesson was displayed.

## What should the team do next?

### Match a pickup list to the right narration

```sh
rail="$samples/railway"
"$tool" --share --coverage "$rail/open.json" --narrative "$rail/script.json"
"$tool" --share --coverage "$rail/selected.json"
"$tool" --share --coverage "$rail/complete.json"
```

The silent opening shows a station clock. The first spoken line is about the
train door. Both lists start at `unit-1@1`. Assign the opening shot from the
coverage list, then find the line in the script from that same review. The
client compares the two document IDs and revisions after both inputs pass.
Even matching labels cannot confirm that the two files belong together.

The first export needs a choice for the clock and a shot of the street.
Choosing the detail shot leaves one gap. Its range `[6/5, 17/10) s` is in the
source, independent of the position on the timeline. The last export includes
one frame of the street. A new picture window also changes the narration
pair. Download [both files together](../../docs/validation/n10-openfilm-handoff.md)
even if the words did not change. Review the original text before sharing.

What if two beats use the same detail shot?
[Keep both uses](../../docs/validation/n10-openfilm-handoff.md#two-uses-of-one-cut)
if the repetition is intentional. For a missing street shot, first check
whether the editor has selected it. If a usable shot is already in the bin,
select it and export again before putting the street on the pickup list.

<a name="draft-handoff"></a>

### A draft and a missing shot need different fixes

Run the commands separately. The first one should exit with code 1. Read the [Traditional Chinese walkthrough](HANDOFF.zh-TW.md#draft-handoff) or omit `--zh-tw` for English.

```sh
draft="$fixtures/n10-06a-draft/frames-ntsc-unresolved"
"$tool" --zh-tw --share --coverage "$draft.draft.json"
"$tool" --zh-tw --share --coverage "$draft.expected-v1.json"
"$tool" --zh-tw --share --coverage "$fixtures/n10-06a-draft/frames-30-unresolved.expected-v1.json"
```

- The first input is a draft, so it has no top-level V1 version field. The SDK reports `video_coverage.invalid_shape` at `$.schema_version`. That diagnostic alone cannot identify a draft. Request a V1 export. If the sender has an N10-06A draft, the existing [opt-in conversion](../../docs/proposals/n10-06a/README.md) uses `draft-video-coverage-input <FILE> --emit-v1` with `draft-video-input` enabled. Keep the original. This client never runs the converter.
- The other inputs are checked-in examples of valid V1 exports. They show source windows `[0/1, 1001/200) s` and `[5/2, 9/2) s` for `S02@1`. Both still lack a selection for `S03@1`. Ask the editor which shot belongs there before commissioning a pickup. The source interval does not tell you where the clip starts in the cut.
- The app verifies the supplied mappings, without opening footage or granting editing authority. Sharing hides free-text reasons. Review identifiers and version labels before forwarding a report.

### Assign pickup shots for a baking workshop

```sh
"$tool" --coverage "$samples/workshop.json"
"$tool" --share --coverage "$samples/workshop.json"
```

The first step names `oven@1`, the first gap in the selected order.
The hands shot covers `mix@2` from 2.5 up to 4.5 seconds. Both remaining
units need attention. The crew needs a clear view of the bread going onto
the rack (`oven@1`). For `serve@1` the producer needs to confirm permission
or select a shot of the food alone. Those instructions are the author's
Chinese notes. The program does not infer consent or examine the footage.
The second command omits notes and retains both unit IDs and diagnostic paths.

<a name="replay"></a>

### Was the closing shot meant to repeat?

```sh
"$tool" --coverage "$samples/replay.json"
"$tool" --share --coverage "$samples/replay.json"
```

The bread class trailer opens and closes with the same fold. Under
`ending@1`, the report points back to `mix@2`. Both use `hands-camera@1`
from 2.5 up to 4.5 seconds. Keep the replay if it helps the class follow
the gesture. If you pasted it by mistake, choose a different closing shot
in the source table. The first task is still to find a clear angle on the
bread coming out of the oven (`oven@1`). The shared report keeps the replay
hint and hides the crew note.

Only an exact match in this table gets a hint. The tool reads the declared
ranges and never opens a video or chooses a take.

<a name="duration-gap"></a>

### Fit a market recap into 15 seconds

```sh
"$tool" --plan "$samples/market-recap.json"
"$tool" --plan "$fixtures/planner-v1/conflicting.json"
```

Eight seconds of the potter's hands plus five of the finished bowl fit.
The preferred nine-second interview would exceed the cap. `duration-limit`
explains its omission. The report says the 13-second cut is 2 seconds short
of the 15-second target. A shorter cut is valid. If the interview is
essential, choose different source windows and run the planner again.
Source windows include the start and exclude the end.

For a target of 14.5 seconds the same cut is 1.5 seconds short. The
detail still shows `29/2 s`. The prompt uses a decimal only when it fits
exactly in three places, so a third of a second stays `1/3`. If another
item comes first, look for the difference under **Check duration**.

<a name="shot-conflicts"></a>

### Which shot choice needs attention?

The second command exits 1. The editor chose `opening` by hand, but
the brief also excludes it. The path `$.brief.manual_selected_asset_ids[1]`
points to the second manual choice. Check both lists with the editor before
changing either one. No plan is produced.

With `--zh-tw`, the first suggestion names the decision to revisit.
An unknown ID means the label is absent from the declared list. It says
nothing about a missing file. If the editor asked for detail before opening
and then specified the reverse order, agree on which shot comes first.
A longer cycle needs a check of the whole sequence. All original conflict
rows stay visible, even with `--share`. A separate coverage gap remains open.
Check the asset IDs before passing the report on.

<a name="source-check"></a>

### Review a shared correction and an illustration change

```sh
"$tool" --narrative "$fixtures/narrative-v1/n03-author-reviewed-v1.json"
ledger="$fixtures/narrative-v1/n04-revision-history-v1.json"
"$tool" --impact "$ledger" shared-observation-change
"$tool" --impact "$ledger" b-only-detail-change
```

A correction to who tightened a hinge directly affected the spoken outline
and two illustrations. Moving an imagined umbrella affects only the close-up.
All three variants already cite `S02@2`. The close-up still cites `C01@1`.
Compare it with `C01@2` before changing the illustration. The author
accepted the earlier idea for the close-up and declined it for the wide shot.
Neither decision covers the new placement.

A source tag distinguishes a supplied observation, an author's interpretation
and a creative proposal. Check facts separately.

### Find out why an exported review went stale

```sh
p="$fixtures/consumer-sdk-v1/proposal-response.json"
s="$fixtures/openfilm/finite-v1/video-trim.json"
c="$fixtures/story-review-v1/context.json"
"$tool" --review "$p" "$s" "$c"
"$tool" --review "$p" "$s" "$c" --against "$p" "$s" "$samples/next-target.json"
"$tool" --check docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout "$p" "$s" "$c"
```

`--review` prepares a bundle in memory from the original response, snapshot
and context. `--against` checks that bundle against the second set. The
target changes from `read-only` to `read-only-next`. The original bundle's
identities stay labeled as such. `--check` opens an existing bundle. Only
the checked target is available in plain text for that operation.

If the snapshot is unreadable, check file 2 after `--review` or `--against`.
With `--check`, the saved bundle comes first, so the snapshot is file 3.
The Chinese prompt counts from the named option. Check the files locally
before sharing a report.

Use the exact saved `plan-story` response, including its final newline.
An editor that reformats the JSON can change `artifact`. A request passed to
`--plan` is a separate preview. It never replaces a reviewed response.

If a teammate uses the [Node example](../typescript-consumer-v1/README.md#reopen-a-review-in-the-rust-app), run the [two-client check](../../docs/validation/m4-client-handoff.md). Keep the selected response byte for byte, whether or not it has a final newline. A rejected bundle cannot establish freshness.

### Same version, different workstation

Reuse the proposal, snapshot and context above. Compare a second editor build.

```sh
"$tool" --share --review "$p" "$s" "$c" --against "$p" "$s" "$samples/other-build.json"
```

Both contexts say FilmCraft 0.18.0. Only `context.host.binary_sha256`
changed. The review is stale. Ask the operator to compare build identifiers
privately before reviewing the intended build. If a required capability is
missing, the check fails. Confirm support before preparing another review.
Never add a capability just to pass the check. The app reads declarations
only. It cannot inspect the installed editor.

## Two editors received different answers

A producer waits for an import to finish. A colleague opens the same
project under a different name and receives a refusal. What does that
say about the first import?

```sh
"$tool" --demo owner-conflict
```

Read the two rows separately. **EX13** rejects the second request.
**EX14** keeps the earlier attempt unknown even after a restart or new
approval. Do not resend, rename the project to try again, or use another
project’s recorded readback. Ask the current owner to check the original
attempt and keep the project isolated until the outcome is reconciled.

This is a [paper exercise](../../docs/validation/m3-06-recovery/README.md).
It cannot inspect a project, determine its current owner or release a lock.
For a real incident, keep the operation identity and evidence private.

## Handling files and results

- Put `--zh-tw` first for Traditional Chinese. Add `--share` before the input
  options to hide all free-text reasons. The normal view quotes reasons and
  hides ones containing either slash to reduce accidental path disclosure.
  This can hide benign text such as fractions. Other sensitive prose can
  still appear locally. Check IDs, versions and digests before sharing.
- Select regular files by path. For a name starting with a dash, prefix
  `./`. The tool follows symlinks to regular files. Use trusted local
  directories without concurrent path changes. The tool does not scan,
  upload, save, reopen media or read stdin. Shell history and redirected
  output remain under your control.
- Use each section once. Choose one of `--review` and `--check`. Each run
  starts from scratch. A rejected comparison cannot reuse an earlier result.
- Exit 0 means inspection completed, including valid gaps, shortfalls and
  stale reviews. Exit 1 signals rejection or a display error, 2 a usage
  mistake and 3 a local I/O error. A local error takes precedence when
  another section also fails. Read the report on stdout. Never use exit 0
  as approval or as a signal to execute.
