<!-- SPDX-License-Identifier: MIT -->
# ADR 0015 · Read-only handoff inspection

Engineering design for the [#109](https://github.com/bynanci/storytelling/issues/109)
prototype, M4-R03.1–5. Reviewed against [the seven author cases](../proposals/m4-03-readonly-reference/acceptance.md)
and the [accepted Rust SDK](../SDK_CONSUMER_V1.md) at
`cb2f4d2defb578831d26305d85e21438332ed999`. The app-specific review here is
engineering self-review. On 2026-12-26 the requester delegated the prototype
decision and asked to proceed without waiting for a trial. The selected scope
is explicit local input in a read-only Rust client. [PR #170](https://github.com/bynanci/storytelling/pull/170)
merged at `a2517d8`. Author observation and production qualification remain separate.
The [optional tool proposal](0016-readonly-tool-selection.md) does not widen this scope.

## Decision

Use a second binary, `storytelling-handoff`, in the standalone Rust example.
Keep the original coverage binary as the default. This keeps the SDK public
surface, all wire formats, lockfiles and project data unchanged. A plain UTF-8
report supports keyboard and screen-reader navigation without a terminal UI,
server or dependency on #108. Keep execution unavailable in every result.

One invocation reads one selection, computes synchronously and exits. Replacing
an input requires another invocation. There is no previous status to reuse or
late response to race. Each section is independent. Never infer a relationship
from matching IDs across sections. A separate plan cannot fill a missing shot.
Show scope, authority, media, host, receipt and recovery limits even on failure.

- RO-01 · `--narrative FILE` and `--impact LEDGER CHANGE_ID` show origins,
  affected variants, stale references and declared decisions. Run again to
  inspect another change.
- RO-02/03 · `--coverage FILE` distinguishes a valid gap from rejection. Treat
  reasons as quoted plain text. Escape terminal and direction controls.
  Omit reasons containing path separators. With `--share`, hide all reasons.
  Neither option anonymizes IDs. Review the output before sharing it.
  When both narrative and coverage pass, compare the document ID and revision
  from each SDK result for a display hint. [A silent opening](../validation/n10-openfilm-handoff.md)
  can give two different beats the same unit number. Never infer a join, even
  with matching labels. Rejected or missing sections supply no comparison.
  The hint leaves priorities, exit codes and every SDK result unchanged.
- RO-04 · `--plan REQUEST` displays the SDK's ordered windows or its conflict.

  For Traditional Chinese, explain the first conflicting choice and each row
  using the SDK's conflict kinds and asset IDs. Keep the original order, IDs,
  field paths, exit code and independent coverage result. Do not infer which
  shot is correct, which file is missing or whether the editor should reshoot.
  Retain the target result and reasons for skipped candidates. A valid
  duration shortfall can still require editorial attention.
- RO-05/06 · `--review PROPOSAL SNAPSHOT CONTEXT` prepares and checks a retained
  bundle. Optional `--against PROPOSAL SNAPSHOT CONTEXT` checks that same bundle
  against the second set. `--check BUNDLE PROPOSAL SNAPSHOT CONTEXT` checks an
  existing bundle directly. Never reserialize a selected proposal. Display
  identifiers only after SDK success. A rejected comparison has no freshness
  marker. No UI digest calculation, persistent history or inferred approval.
  For a [workstation change](../validation/m4-client-handoff.md#workstation-check),
  prefer project, target and loss checks before the build and other host
  fields. Use the SDK diagnostic for missing capabilities. Keep the supplied
  binary digest private. Do not look up the installed editor.
- RO-07 · Pass explicit regular files only. Check type before and after open.
  Use the SDK byte limits plus one overflow byte. Pass original buffers to
  the SDK before presentation parsing. Return stable diagnostics without local
  file names, raw JSON, asset URIs or free-form system errors. Symlinks can
  resolve to regular files. Path replacement and waiting on a filesystem
  are outside this local prototype's guarantees.

Run the [synthetic walkthroughs](../../examples/consumer-sdk-v1/HANDOFF.md)
with `--demo` or `--demo complete`. No local media or editor
is accessed. The integration entry is `cargo test --manifest-path
examples/consumer-sdk-v1/Cargo.toml --locked --test handoff`. Exercise RO-01–07
through the binary, including synthetic failure paths and input preservation.
Users can opt into Traditional Chinese with `--zh-tw`. Exit 0 reports completed
inspection, including valid gaps or stale results. Rejection exits 1, usage 2,
and local I/O failure 3. Show every independently selected section. The
follow-up list summarizes completed results and names failed sections.
See the [test record and remaining gates](../validation/m4-03-handoff.md).

## How to choose a first step

Put a single suggestion after the scope and authority warnings and before
the full follow-up list. A failed selection comes first because its section
has no reliable result. Next, check stale review inputs before spending time
on a superseded version. Then show a missing shot, a stale variant source or
a duration difference, in that order. A gap blocks planning while a duration
difference can be valid. Keep the first item in report order for ties.

Use only SDK-checked identifiers, times, fixed roles and diagnostics. Keep
each suggestion with its summary so a failed comparison discards both.
A recommendation never links independent inputs, changes the selected cut,
grants authority or resolves any item. Omit it on an empty list.

Rollback removes the new entry and tests and restores the example manifest
and reader. No migration is needed. Keep #109 open for the full workflow and
the separate #103–106 production authority, host and recovery gates.

## Identical source ranges

Use one lookup table per successful coverage result. Key it by the asset ID,
revision and both reduced rational endpoints. Retain the first selected unit
for each key. A later match adds one line beside that row, even if several
other units also match. This bounds output to one hint per later use and
avoids comparing rounded times or formatted strings.

A repeated range can be a deliberate replay. Keep it out of the action list
and planning decision. A shared hint uses the same visible unit IDs. It
never quotes notes or compares inputs across reports. The client cannot
judge frame identity, partial overlaps or editorial intent.

## Duration differences

Use the common clock already reported by the planner. Scale only validated
times with denominators that divide its rate. Subtract in unsigned ticks,
reduce the result and show a decimal only when the fraction is exact within
three places. Scale only the fractional remainder to avoid overflow. Retain
the original fractions below the prompt. A future unsupported clock falls
back to the two exact times without claiming a difference.

A target is a preference. Its difference belongs in the duration item,
even when another suggestion takes priority. The report never prescribes
filler, dropping a shot or exceeding a hard limit.

## What the editor needs to check

Use the SDK impact query for the original set of directly affected variants.
Look up their current references in the same validated history. The last
record for a unit in its append-only history gives its latest revision.
Compare both the unit and the revision with the original change. A pending
check may concern another source, or another change to the same source.
Keep the original decision attached to its own version. Never quote the
script or turn a source label into a claim about facts or approval.

For a failed file read, translate only the fixed review roles. Count positions
after the named option. A saved bundle shifts the other three positions by
one. Keep the original diagnostic and clear any partial comparison.

## Check the shot selection before a pickup

A producer may be holding a list of gaps while the editor already has
usable footage. An unresolved row says the export has no selected range for that beat.
It cannot say whether the team needs to shoot again. Ask the editor to
check the selected shot. Keep the first unresolved unit at the top of the
follow-up list even when two earlier rows reuse the same source window.
The [transfer test](../validation/n10-openfilm-handoff.md#two-uses-of-one-cut)
keeps both uses and checks a complete export as a control.

## Rehearsing a missing reply

A team handing off a rough cut needs to see why it should pause even when
the editor process exited successfully. Add three fixed, standalone views
to the existing `--demo` mode. Show the successful three-clip import from
[M1-03](../migration/records/M1-03.md) separately from the lost reply and
later observation in [M3-03](../validation/m3-03-filmcraft-execution.md).
Stop at the unknown state until a user explicitly selects the readback view.

Each view accepts only a lesson name after `--demo`. Language and sharing
flags retain their usual positions. Keep the current session's read-only
warnings above the historical facts. The examples use a fixed subset of
public facts, with the full saved reports available only to the tests.
The binary has no replay file loader, recovery action, command dispatch,
project scan, stored session or permission to issue an edit. It never treats
an old observation as evidence about the user's current selection.

Remove the three views, their dispatch and tests to roll back. Preserve
the existing synthetic walkthroughs and archived evidence.

## Two requests on one project

A refusal can describe a second request while the outcome of an earlier
attempt is still unknown. Use `--demo owner-conflict` to show the two
answers in separate sections. Label the example as practice and ask the
operator to contact the current owner before doing anything with the cut.

Use [EX13 and EX14](../../tests/fixtures/execution-contract-v1/cases.json)
as examples of the two decisions. They are independent fixture expectations.
The exercise does not identify a live owner, grant access, release a lock,
validate the proposed executor or resolve an operation. Keep historic
host observations out of it. Remove this case, its help and process tests
together to roll back.
