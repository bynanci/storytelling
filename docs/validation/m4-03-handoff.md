<!-- SPDX-License-Identifier: MIT -->
# M4-R03 · Read-only handoff verification

2026-12-26 · [#109](https://github.com/bynanci/storytelling/issues/109) · [Run the examples](../../examples/consumer-sdk-v1/HANDOFF.md) · [繁體中文操作指南](../../examples/consumer-sdk-v1/HANDOFF.zh-TW.md)

Baseline `cb2f4d2defb578831d26305d85e21438332ed999`. Linux x86_64, Rust 1.89.0.
This is an engineering prototype with AI-assisted implementation and self-review.
The requester delegated the [client decision](../adr/0015-read-only-handoff.md)
for this read-only prototype and waived waiting for a participant trial.
[PR #170](https://github.com/bynanci/storytelling/pull/170) merged at
`a2517d8800295803c2a1658e67e597a3b2ec76d0` after
[branch 6/6](https://github.com/bynanci/storytelling/actions/runs/51960590656),
[PR 6/6](https://github.com/bynanci/storytelling/actions/runs/51960595437) and
[packet 3/3](https://github.com/bynanci/storytelling/actions/runs/51960595480)
on `9db77cd28dacc5a3dd3eb00ffc043683b71dd019`. On the merge commit,
[CI 6/6](https://github.com/bynanci/storytelling/actions/runs/51969463115) and
[packet 3/3](https://github.com/bynanci/storytelling/actions/runs/51969463154)
passed after a rerun of macOS jobs cancelled before any steps.
Independent author observation and production execution remain open.

## Process tests

The [test suite](../../examples/consumer-sdk-v1/tests/handoff.rs) invokes the
actual executable. The [case definitions](../proposals/m4-03-readonly-reference/acceptance.md)
predate the app. The original consumers and frozen test inputs remain available.

| Requirement and case | Observed result |
| --- | --- |
| M4-R03.1 · RO-01 | `ro01_sources_and_direct_impact_keep_authorship_visible` checks provenance, three directly affected variants versus one, the stale reference and prior author decision. |
| M4-R03.1/3 · RO-02 | `ro02_valid_gap_and_complete_coverage_have_distinct_outcomes` retains selection order. The walkthrough keeps the missing unit, reason and diagnostic beside an independent plan and a stale review. |
| M4-R03.1/4 · RO-03 | `ro03_bad_replacements_do_not_inherit_previous_success` exercises duplicate, incompatible and dangling inputs. A new invocation has no previous state. |
| M4-R03.2 · RO-04 | `ro04_conflict_explains_which_selection_to_revisit_and_keeps_the_gap` checks order, rational times, conflict kind, asset and path. A 15 s market example separately shows a valid 13 s result with an omitted interview. |
| M4-R03.2/3 · RO-05 | `ro05_compare_the_original_bundle_to_each_change_in_isolation` checks three identities against the frozen SDK baseline. A target revision change stales `context.target_revision`. One extra LF alone stales `artifact`. A change to loss choices has a separate test. |
| M4-R03.2 · RO-06 | `ro06_invalid_inputs_are_rejected_without_any_freshness_marker` rejects changed OTIO and a mismatched snapshot. No earlier current or stale status survives. |
| M4-R03.3/4 · RO-07 | `ro07_no_paths_media_or_persistent_state_on_success_error_or_restart` compares file names and bytes before and after success, failed opens and restart. Other tests cover hidden notes, escaped controls, byte limits, diagnostic order and incorrect option combinations. All platforms exercise a Chinese filename with a space. Unix tests byte-preserving argument parsing and Linux also exercises a non-UTF-8 file open. |
| M4-R03.5 | Both synthetic walkthroughs and two editorial scenarios run via the same entry point as file selections. No overlapping requests exist in this one-shot process. No real participant, editor, media, signer or recovery system was involved. |

## Test-first observations

Run `cargo test --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --test handoff`
from the repository root. These observations were made locally before the
corresponding changes. They are separate from the historical M3 evidence.

1. The original coverage consumer passed its three tests. With a compiling
   usage-only handoff entry, both initial process cases failed. The walkthrough
   and valid coverage expected exit 0 but saw 2. The expanded 11 cases all
   failed before implementation, then all passed. The invalid-ID expectation
   was checked against SDK-G08 and corrected to `narrative.invalid_shape` at
   `$.change_id` before the implementation run.
2. The next 15-case run had 12 passes and three failures. The producer summary,
   workshop input and specific follow-up for a changed review were missing.
   The size/precedence regression already passed. All 15 passed after adding
   the summary, complete walkthrough and workshop example.
3. The 18-case run had 15 passes and three failures. A 13-second proposal did
   not explain why the preferred interview was missing, a comparison hid loss
   choices and an unreadable context did not identify its input set. All 18
   passed after the changes.
4. The 21-case run had 19 passes and two failures. A synthetic path in a free-text reason
   appeared in the local report and the prepared plan identity was absent.
   After correcting both, all 21 passed on Linux.
5. [First macOS run](https://github.com/bynanci/storytelling/actions/runs/51954037683/job/160632196127)
   at `2b3d576` passed 20 cases and failed while copying a synthetic file to
   a name containing `0xff`. The filesystem returned OS error 92 before the
   app ran. Preserve that file-open check on Linux, test exact argument bytes
   before file access on Unix and exercise a real Traditional Chinese filename
   with spaces on all three platforms. Application behavior did not change.

<a name="replay"></a>

## Repeated shots in the class trailer

At [`c386a35`](https://github.com/bynanci/storytelling/commit/c386a3550f4888c194fe09762b2ae5d443ed068b)
the [Ubuntu process run](https://github.com/bynanci/storytelling/actions/runs/52933920978/job/163883228087)
compiled the new cases against the original client. It passed 41 tests and
failed three. The mixed case lacked the link to `mix@2`. The three-use case
found zero hints instead of two. The exact-match control found zero instead
of one. These were assertion failures in the hosted run.

With the hint at `f4fd15a`, [all 44 process tests passed on Ubuntu](https://github.com/bynanci/storytelling/actions/runs/52934657355/job/163885887437).
The [format check](https://github.com/bynanci/storytelling/actions/runs/52934657355/job/163885887691)
requested a block around the Chinese match arm. The follow-up changes that
layout and records this run. See [PR #195](https://github.com/bynanci/storytelling/pull/195)
for checks on the resulting commit.

Run `cargo test --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --test handoff`.
Check the [class trailer](../../examples/consumer-sdk-v1/HANDOFF.md#replay)
in both languages. The first action should still name `oven@1`. A shared
report omits its note. Three mapped uses should produce two links back to
the first unit and no action. Adjacent, partially overlapping, near-equal
and other-asset ranges must stay distinct. A stale revision still fails
before a coverage report is shown. These checks use synthetic declarations.

<a name="shot-conflicts"></a>

## When the same shot is required and excluded

M4-R03.2/5 · #109 · 2026-12-31 · [English](../../examples/consumer-sdk-v1/HANDOFF.md#shot-conflicts) · [繁體中文](../../examples/consumer-sdk-v1/HANDOFF.zh-TW.md#shot-conflicts)

A producer has selected `opening` by hand, but the exclusion list also
contains it. [Before the change](https://github.com/bynanci/storytelling/actions/runs/52961954066/job/163976693127)
the Linux process test compiled and failed on the generic next step
`選鏡條件互相衝突，請先決定要保留哪一項。`. The report already showed the
correct ID and path lower down. The test expects
`請先確認 opening 要保留還是排除。`. The separate formatting check requested
line wrapping in the new test. Its expectations remain the same.

Run `cargo test --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --test handoff`.
The synthetic cases cover the overlapping lists, an unknown ID in an
exclusion alongside two other conflicts, and two- and three-shot cycles.
Check both ordinary and share output for the SDK order, IDs and paths, the
independent missing shot, exit 1 and unchanged files. Never infer that an
unknown ID means a file is missing. The resolved example expects a plan
and exit 0. No choice, score, SDK response, edit or permission changes.
See the pull request and merged revision for hosted results. No participant
trial or editor connection is involved.

## Local verification

- The standalone manifest passed `cargo fmt --check`, Clippy with all targets
  and warnings denied, and `cargo test --locked` in debug and release. Each
  test run initially had 21 handoff tests and three original coverage tests.
  With the path correction Linux runs 22 handoff process tests,
  one Unix argument test and the same three coverage tests. Both guides
  replayed 13 commands each, including the deliberate conflict with exit 1.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets
  --all-features --locked -- -D warnings` passed. Workspace tests with
  `--locked` passed in debug and release, 362 each with defaults and 385 each
  with all features. Four ignored tests per run are three manual benchmarks
  and one isolated FilmCraft host case.
- Warnings-denied workspace rustdoc with all features and no dependencies,
  `scripts/test_skill_distribution.py` and the five tests in
  `scripts/test_cli_file_input.py` with the feature-enabled CLI and original
  consumer passed. The latter checks the existing executables.
- A separate local Linux release replay used a previously empty working
  directory. Repeated English/Chinese, full/note-free and blocked/complete
  walkthroughs gave identical bytes per pair over 16 invocations. The directory
  stayed empty. All 14 file argument positions rejected both a directory and
  an idle FIFO within a five-second process timeout, 28 checks total. The CLI
  also rejected a 1 GiB sparse file as coverage and bundle, reported both
  causes in two mixed I/O and domain failures and escaped 20 control, direction
  and separator characters. These are local observations outside the suite.
- Use the submitted head's checks for hosted OS results and dependency audit.
  No hosted result is inferred from the local build.

## Boundaries and risks

- **R02.** The application, documentation and tests are first-party MIT
  integration. No upstream code, tests or media were imported. See the
  [sample origins](../../examples/consumer-sdk-v1/scenarios/README.md) and
  the retained [notices](../../LICENSES/third-party/NOTICE.txt).
- **R03, R04.** All time values come from the SDK. Only the façade computes
  freshness. The client displays the immutable compiler output's plan and
  proposal digest. For supplied bundles it reads the validated record and
  skips the OTIO body. No action, authority or storage is provided.
- **R06, R10.** A completed inspection can contain gaps, a duration mismatch
  or a stale result. The [author protocol](../proposals/m4-03-readonly-reference/acceptance.md#future-author-observation)
  still requires an independent participant, consent and a private record.
  Do not show the answer key or the walkthrough guide before that task.
- **R11 · Privacy.** The standard view quotes author reasons, conservatively omits
  notes containing slashes and can still show sensitive prose. `--share`
  suppresses all reasons. Identifiers and digests remain visible. Neither
  mode is an anonymization guarantee. The reader rejects static nonregular
  files and does not protect against path replacement or an unresponsive
  filesystem.

Keep #109 open. Neither the full execution workflow nor the independent
human or host gates of #103–#106, #111 and #112 have been fulfilled here.

## One starting point

2026-12-27 · M4-R03.5 / SK-R01 · baseline [fd770ec](https://github.com/bynanci/storytelling/commit/fd770ec26b8721e06cda18d59e23693aea3475dd).
AI-assisted engineering and self-review on Linux, Rust 1.89.0. Reuse the
[existing synthetic exercises](../../examples/consumer-sdk-v1/HANDOFF.md).
The report retains the read-only warnings, all follow-ups and each section.
The [decision](../adr/0015-read-only-handoff.md#how-to-choose-a-first-step)
controls display only.

| Reproduction | Observations |
| --- | --- |
| `cargo test --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --test handoff` | The initial 25 cases had nine failures for missing suggestions. Adding the loss-choice check made ten fail. The first implementation passed 24. A first-step mention of S03 preceded the ordered S02/S03 rows. The order assertion now checks the actual rows in the coverage section, with a separate check for the suggestion. All 25 passed. Five of the next 27 cases failed on revision, label or duration wording. All 27 passed after identifying the checked target, localizing the selection and simplifying whole seconds in the suggestion. Fractional seconds stay exact. |
| `cd examples/typescript-consumer-v1 && node --test handoff.test.mjs` | Both cases initially failed on missing suggestions. Both passed on 22.20.0 and 24.22.1, along with 24 SDK tests per runtime. They check a shared workshop list, current and stale reviews, the final newline and a damaged OTIO copy. |
| `python3 scripts/test_skill_distribution.py` | An offline pack and clean install exposed the old request for two extra illustrations. The new installed starter asks for one short spoken outline. The test passed on Node 24.22.1. This checks shipped configuration only. |

The standalone debug and release suites each passed 31 tests. Workspace
default and all-feature tests passed 368 and 400 respectively in both modes,
with four existing ignores per run. Both manifests passed formatting,
warnings-denied Clippy and rustdoc. Repository checks and all 50 SK-E06
packet, layout and F01 follow-up tests passed. Historical records stay pinned.

An additional local comparison ran both binaries on 528 combinations of
coverage, impact, independent plan and review selections, demos and usage
in two languages with sharing on and off. Of those, 500 produced exactly
one suggestion and 28 produced none. After removing only that line and its
blank separator, every original report, exit code and empty stderr matched.
This comparison was a local probe outside the checked-in suites.

The [drafting instructions](../../skills/storytelling/SKILL.md) retain
requested alternatives. An invitation gets one draft. A request for a radio
cue and two posters still gets all three. These are examples to inspect,
without a model trial, participant observation, time-saved claim or editor
access. Revert the presentation, guidance and tests together to restore the
previous defaults. No persisted data, SDK API or wire format changes.

<a name="duration-gap"></a>

## Duration of the market recap

[Before the change](https://github.com/bynanci/storytelling/actions/runs/52935646361/job/163889077188)
at `ceef58e`, 43 handoff cases passed and four failed on the old English
and Chinese comparison prompts. In particular, the client printed `17/2`
and `35/4` without giving the quarter-second shortfall. The
[format check](https://github.com/bynanci/storytelling/actions/runs/52935646361/job/163889076803)
also requested a multiline tuple for the millisecond case.

Run `cargo test --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --test handoff`.
The [market example](../../examples/consumer-sdk-v1/HANDOFF.md#duration-gap)
and its synthetic variations check both directions, a fractional cut and
target, exact decimal and non-decimal gaps, and a gap smaller than one
millisecond. The large-cut case exercises a total of `u64::MAX` ticks.
Missing footage stays first. Absent and met targets add no duration item.
None of these examples tests a player's clock, native media or a person.

<a name="source-check"></a>

## Earlier changes and pending checks

At `61d24ee`, [Linux ran 54 process tests](https://github.com/bynanci/storytelling/actions/runs/52942055597/job/163910447057).
The unused-source control and all 48 previous cases passed. Five assertions
failed on the original labels, impact count, decision history, file guidance
and help. The [format job](https://github.com/bynanci/storytelling/actions/runs/52942055597/job/163910446984)
also requested a line wrap in the synthetic revision setup.

Run `cargo test --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --test handoff`.
The [newsletter](../../examples/consumer-sdk-v1/HANDOFF.md#source-check)
tests a later correction to a different source and to the same source,
a completed review, and a change after the last reference was removed.
Compare the historical decision with the current source versions.
For the file exercise, use one nonexistent path at a time in a valid selection.
All ten positions must identify the role, omit the path and return exit 3
without a partial comparison. Check the Chinese help against the actual order.
These are synthetic process checks. No author, workstation or media was observed.

<a name="pickup-check"></a>
## Check the shot selection before a pickup

The [railway transfer](n10-openfilm-handoff.md#two-uses-of-one-cut)
keeps the same source window for two distinct beats. At [the test-only
commit](https://github.com/bynanci/storytelling/actions/runs/52948524287/job/163932062983) (`36d52f3`),
six existing Node cases passed. The seventh agreed with the SDK and
the CLI on both mappings and the unresolved third row, then failed on
the missing Traditional Chinese reminder. The test also checks English,
a complete export, hidden notes and paths, and unchanged input bytes.

Run `node --test examples/typescript-consumer-v1/handoff.test.mjs` after
[building both readers and the handoff](n10-openfilm-handoff.md#replay-on-a-storytelling-checkout).
This synthetic comparison cannot establish whether any footage is usable.

## Historical walkthroughs

Base [`b01d0aa`](https://github.com/bynanci/storytelling/commit/b01d0aa9e7cf6c2f9147733c1fe33f12ce6348be).
For M4-R03.5 / #109, run the [three views](../../examples/consumer-sdk-v1/HANDOFF.md#should-i-resend-an-import-when-the-reply-goes-missing)
and the handoff test command above. An editor deciding whether to resend
should see only the saved unknown state and one action. The next view shows
the existing observation on explicit request. It never executes recovery.

The normal project uses the [M1-03 receipt](../../tests/oracles/filmcraft-25-v1/evidence.json).
The lost-reply project uses a separate [M3-03 receipt](../../tests/oracles/m3-03-filmcraft-v1/evidence.json).
Recomputing the archived SHA-256 values with Python 3.12 matched both
published records, `139244e9…70ff` and `669202f4…dbee`. The displayed
readback hash comes from the fourth import event in M3-03. It identifies
the recorded observation. The full evidence file has its own digest.

The first test change at `31cb939` passed a PathBuf where the test expected
an OsStr. That compile error supplies no behavioral result. At [`9ba2713`](https://github.com/bynanci/storytelling/actions/runs/52086117998/job/161053942160)
the existing 27 Linux tests passed and the four new ones failed. Three
commands returned usage exit 2 instead of 0, and help lacked the new mode.
With the views implemented at [`6d42ed1`](https://github.com/bynanci/storytelling/actions/runs/52086462095/job/161055101440),
all 31 passed on Linux. [Windows](https://github.com/bynanci/storytelling/actions/runs/52086462095/job/161055101496)
and [macOS](https://github.com/bynanci/storytelling/actions/runs/52086462095/job/161055101523)
passed 30 each. The non-Unicode filename test is Linux-only.
A separate format check reported three layout
differences in the new module. The final PR includes those formatting
corrections and tracks checks on the submitted revision.

Tests read the original synthetic records and run the binary in English
and Traditional Chinese. They check the clip and frame counts, order,
operator warning, digest, repeatability after the answer is shown, rejected
mixed arguments and unchanged working directory contents. Full records and
machine paths stay out of the views. These checks supply no new operator
observation, live host call, authorization, production receipt, recovery
after an app restart or #106 qualification.

<a id="two-editors"></a>

## Two editors on one project

Run the [exercise](../../examples/consumer-sdk-v1/HANDOFF.md) with
`--demo owner-conflict`. Use `--zh-tw` before `--demo` for
[Traditional Chinese](../../examples/consumer-sdk-v1/HANDOFF.zh-TW.md).
The first row refers to a new request. The second row refers to a
previous attempt that may already have changed the project.

| Which request? | Fixture expectation | What the editor can conclude |
| --- | --- | --- |
| A second editor uses an alias for the same project | EX13 · `execution.writer_conflict` | Only the second request was rejected. |
| The earlier attempt has no reply | EX14 · `execution.unknown_outcome` | A restart or fresh approval leaves the outcome unknown. Keep the project isolated. |

The [process tests](../../examples/consumer-sdk-v1/tests/handoff.rs) compare both
[fixture expectations](../../tests/fixtures/execution-contract-v1/cases.json),
including zero calls for mutation, readback, automatic retry and undo.
They check English and Chinese output, the suggested action, refusal of
mixed file or action flags, both help views and repeatability from a new
working directory. The exercise never displays the archived readback or
uses a live project. See the [recovery runbook](m3-06-recovery/README.md)
for the evidence an operator needs to check separately.

At [`bcdccd5`](https://github.com/bynanci/storytelling/actions/runs/52101363648/job/161102808725)
the new mode returned usage exit 2 and both new cases failed. The other
31 passed on Linux. The [Windows test output](https://github.com/bynanci/storytelling/actions/runs/52101363648/job/161102808477)
reported 30 passes and the same two failures even though the later example
command succeeded. PR #181 separates those commands.
With the same tests at [`410ed6a`](https://github.com/bynanci/storytelling/actions/runs/52101829919/job/161104975755),
Windows reported all 32 passing, including both new cases.
[Linux](https://github.com/bynanci/storytelling/actions/runs/52101829919/job/161104976100)
passed all 33 including the Linux-only filename case. Both runs exercise
the binary from the independent example.

These checks do not establish a running writer, durable quarantine,
host behavior or user observation. Both rows are synthetic practice data.
