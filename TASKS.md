# Development tasks

<a name="storytelling-開發任務"></a>

English · [繁體中文](TASKS.zh-TW.md)

Authors can start with the [eight templates](skills/storytelling/references/multimodal-templates.md). Contributors can use the tables below to find a task, its prerequisites and its acceptance criteria.

| Goal | Start here |
| --- | --- |
| Understand an authoring problem | [Product rationale](docs/WHY_STORYTELLING.md) and [roadmap](ROADMAP.md) |
| Build or evaluate a narrative feature | [Narrative backlog](#cross-media-narrative-backlog) and [requirements](docs/REQUIREMENTS.md#proposed-cross-media-narrative-requirements) |
| Work with style, sound or several media | [Multimodal backlog](#multimodal-rust-backlog) |
| Integrate an editor or port a component | [Video work](#next-actionable-work) and [migration guide](docs/MIGRATION.md) |

<a name="如何判讀狀態"></a>

## Status rules

Use `proposed → ready → in-progress → review → verified → accepted`. Mark blocked work with `blocked`. Name the cause, owner and condition for resuming work. A checked implementation item means the code exists. Record automated checks, human trials and release decisions separately. Attach the tested commit to the PR. See the [development process](docs/SDLC.md) and [sample record](docs/validation/m0-foundation.md).

The [2026-11-11 open-issue audit](docs/validation/open-issues-2026-11-11.md) links requester feedback, corrected drafts, CLI receipts and the remaining human/dependency gates.

The [2026-11-14 review](docs/validation/continuation-2026-11-14.md) lists the 16 issues open on that date, merged work and the checks before and after each merge. See [#114](https://github.com/bynanci/storytelling/issues/114) for current decisions.

The [November discussion](docs/validation/g2-roundtable-2026-11-14.md) recorded the limits of earlier user and editor observations, the N07 stop decision and three recommendations. Their current status is below.

- **#107** closed after the [read-only Rust SDK](docs/validation/sdk-acceptance-2026-11-17.md) passed acceptance.
- **#103** remains open. The requester authorized [W01 validation and tests](docs/validation/m3-04-w01.md) only. [#172](https://github.com/bynanci/storytelling/pull/172) merged that work. The maintainer still needs to review the final execution contract.
- **#129** still needs a decision on the [B preflight proposal](docs/proposals/n10-06b/README.md) before implementation.

<a name="安裝與散布"></a>

## Skill distribution

- [x] **SK-D01 / #113 source checkout.** [Check the Codex link and both entry files](docs/PLATFORMS.md#source-checkout) without installing anything. Activation remains a separate check.
- [x] **SK-D01.** Install from GitHub or add the skill as an npm development dependency. Both installations deliver the same skill files. See [installation](docs/PLATFORMS.md) and [SK-R01](docs/REQUIREMENTS.md#skill-distribution).
- [x] **SK-D01 / #113 project copies.** [Two local packages with the same version](docs/validation/sk-d01-copy-lifecycle.md) exercise update, restoration and removal while retaining a project note. The release candidate still depends on #112.
- [x] **M4-R03.5 / SK-R01 · One starting point.** The installed starter asks for one outline. A [handoff](examples/consumer-sdk-v1/HANDOFF.md) with pending work suggests one step before the full list. [Automated checks and limits](docs/validation/m4-03-handoff.md#one-starting-point) cover both entry points.
- [x] **SK-R01 / SK-D01 · Traditional Chinese by audience.** Both entries link to [examples for neighbors, posters, radio and editing handoffs](skills/storytelling/references/writing-zh-tw.md). Try the [eight exercises](skills/storytelling/references/multimodal-templates.zh-TW.md). Package and link checks are automated. Reader reactions need separate evidence.

The maintainer decides whether to publish to a public registry.

<a name="跨媒體敘事任務"></a>

## Cross-media narrative backlog

Use the [research-to-rule/workflow map](docs/research/README.md) to select relevant evidence and checks for these existing tasks. It adds no acceptance or runtime status.

| Task and requirement | Status and prerequisites | What to deliver |
| --- | --- | --- |
| [N-01 / #48](https://github.com/bynanci/storytelling/issues/48) · N-R01 | G0–G1. Continue with the Skill for the tested cross-media revision task. | Five authors tried both conditions. Three of five completed with notes and five of five with the Skill. See the [maintainer's decision](https://github.com/bynanci/storytelling/issues/48#issuecomment-6798756961) for timing, attribution and repeated entries. |
| [N-02 / #49](https://github.com/bynanci/storytelling/issues/49) · N-R02 | G2 accepted. Uses the N-01 packet. | [ADR 0005](docs/adr/0005-independent-narrative-document-v1.md) and the [V1 profile](docs/narrative/NARRATIVE_DOCUMENT_V1.md) define sources, variants, spoken outlines and illustrations. [PR #71](https://github.com/bynanci/storytelling/pull/71) records acceptance. |
| [N-03 / #50](https://github.com/bynanci/storytelling/issues/50) · N-R03 | CLI and requester inspection are recorded. Revision 2 answers the close-framing feedback without changing the original fixture. | Render one outline and two compositions. Preserve source IDs, C01 only in the wide draft and C02 only as a close-composition proposal. Repeat bytes and unchanged-source evidence are in the [validation record](docs/validation/n03-narrative-cli.md). N-01/N-07 participant trials remain separate. |
| [N-04 / #51](https://github.com/bynanci/storytelling/issues/51) · N-R04 | Follows N-03. Revision queries on main. Human inspection remains separate. | Revise a shared fact, then one illustration. Find affected variants by direct reference. Retain earlier drafts, suggestions and declared decisions. See [revision evidence](docs/validation/n04-narrative-revisions.md). |
| N-R04 · Revision replay | Reuse the validated ledger root. Report stale and affected variants in one pass. | [Regression and paired CLI measurements](docs/validation/n04-revision-performance.md). |
| [N-05 / #52](https://github.com/bynanci/storytelling/issues/52) · N-R05 | Merged PR #83 supplies the V1 baseline; [PR #87](https://github.com/bynanci/storytelling/pull/87) adds product pilot ReportV2. Gate-sample review is recorded; product author assessment remains pending. | `audit-copy-claims` displays audience, claims, CTA, cited historical text and reference revision status. The reviewed draft removes the unsupported program claim and labels proposals. N-01/N-07 participant measurements remain separate. See the [contract](docs/narrative/COMMERCIAL_COPY_V1.md) and [validation record](docs/validation/n05-commercial-copy.md). |
| [N-06 / #53](https://github.com/bynanci/storytelling/issues/53) · N-R06 | G0–G2 comparison complete; the requester deferred all three native profiles on 2026-11-11. A later linked decision selected video coverage for N-10 only. | The [format-discovery packet](docs/validation/n06-format-discovery.md) records compatibility, smallest changes and the historical [deferral decision](https://github.com/bynanci/storytelling/issues/53#issuecomment-6792555714). The later [N-10 selection](https://github.com/bynanci/storytelling/issues/53#issuecomment-6812213432) does not claim task timing, media verification or usability results. |
| [N-07 / #54](https://github.com/bynanci/storytelling/issues/54) · N-R07 | Closed as not planned / stopped by the maintainer for the submitted external-wrapper attempt. | [Disposition and evidence](docs/validation/n07-pilot.md): 0/5 primary completions; 5/5 with major U01 errors. Frozen ce73836 / ReportV1 native acceptance remains unverified. A future native evaluation needs a separately versioned prospective protocol; no release is authorized. |

N-R07 follow-up preparation: [native round v3](docs/validation/n07-native-v3.md) supplies a separate prospective protocol and pinned-build preflight. It is not adopted or started; #54 stays stopped. [N07-REC01](examples/evaluation/n07-recorder/README.md) adds private SQLite capture, matched workspaces and interruption-safe raw records; engineering completion is separate from human acceptance.

Use the [first seven Codex prompts](docs/CODEX_NARRATIVE_PROMPTS.md) or the [five follow-up prompts](docs/CODEX_MULTIMODAL_PROMPTS.md) for the selected issue.

<a name="執行作者試用"></a>

### Starting N-01

For a separate reading or handoff exercise, use the [scenario collection](examples/README.md). Keep its observations separate from the original N-01 trial. The [account-review calibration](examples/studies/account-review/calibration.md) includes synthetic scoring examples and a separate test of what evidence limits add to a source map.

1. In [issue #48](https://github.com/bynanci/storytelling/issues/48), record the current main commit and overlapping PRs.
2. Give the author the [study packet](docs/narrative/N-01-AUTHOR-STUDY.md). Ask them to correct the repairers' identities. Ask which outputs change and where the umbrella came from.
3. Recruit five participants. Follow the packet's thresholds for paired eight-minute trials. Report notes, skill and any subsequent native-tool trials separately.
4. Attach anonymized results to the issue. Leave unobserved results blank. The maintainer records the decision against the original thresholds.

Keep the material, audience and facts constant when comparing treatments. Change one choice, such as when a listener learns the date. Ask a reader to describe the difference. Ask the author why they selected, edited or declined the proposal. A structural test can check order. Human trials measure revision effort.

<a name="多模態任務"></a>

## Multimodal Rust backlog

The [workshop](skills/storytelling/references/workshop-demo.md) supplies a notice, a diagram and a sound effect. Use the skill or Markdown to draft. Use the following tasks for repeatable checks.

| Deliverable | Available today | Next check or task |
| --- | --- | --- |
| Spoken account or illustration | The CLI renders declared material without media files or a running time. Revision queries report direct references. | [N-04 revision inspection](https://github.com/bynanci/storytelling/issues/51) |
| Commercial copy | The skill can organize claims and supporting material. The video auditor cannot assess a commercial claim. | [N-05 claims](https://github.com/bynanci/storytelling/issues/52) |
| Style treatments | The CLI checks declared beat order; two official-sheet readings satisfy the qualitative gate on maintainer attestation. Both actual orders were A→B; randomization is unrecorded. | [N-08 / #65 validation](docs/validation/n08-style-profile.md) records qualified closure, source reasoning, unclear points and the unchanged reader-sheet handoff. No aesthetic superiority claim. |
| Audio and podcasts | `render-cue-sheet` binds a voice line, pause and supplied effect to N-02, preserves unknown timing, and checks exclusive-track conflicts. Recording and mixing remain host work. | [N-09 / #66](https://github.com/bynanci/storytelling/issues/66): [profile](docs/narrative/NARRATIVE_CUE_SHEET_V1.md) and [replay evidence](docs/validation/n09-cue-sheet.md). |
| Screenplay, brainstorm or video mapping | Text templates are available. N-06 historically deferred all three; the requester later selected video-only `NarrativeVideoCoverageV1` for N-10, with the task of mapping two story units where one lacks footage. | [N-10 / #67](https://github.com/bynanci/storytelling/issues/67) accepted G2 in [PR #93](https://github.com/bynanci/storytelling/pull/93); bounded Rust validation and the read-only CLI merged in [PR #97](https://github.com/bynanci/storytelling/pull/97). All six exact-head hosted jobs passed in [run #376](https://github.com/bynanci/storytelling/actions/runs/43148901399). N10-05 is complete within its bounded evidence scope: Codex replayed the supplied valid/invalid JSON; the maintainer supplied one post-merge author-operated self-session (145 seconds, with prior exposure, no randomization or independent observer); Codex probed the supplied synthetic MP4. The self-session is qualitative, not an independent user study; V1 reads no media bytes. See the [implementation validation record](docs/validation/n10-video-coverage-cli.md), [execution record](docs/validation/n10-05-execution-record.md), and [#67 evidence](https://github.com/bynanci/storytelling/issues/67#issuecomment-6815393001). G5 publication remains separate. |
| N-R10 · Coverage selection | Reuse validated narrative data and scan the selected variant once in order. | [Full and sparse CLI regression, comparison bound and paired measurements](docs/validation/n10-coverage-selection.md). |
| [N10-06A / #129](https://github.com/bynanci/storytelling/issues/129) · N-R10-06A | Engineering slice merged in [PR #130](https://github.com/bynanci/storytelling/pull/130) as `125e5b1`; draft-only G2 remains tied to candidate `f148b6d`. Final head `b63552e` and post-merge main both passed all six CI jobs. | [ADR 0012](docs/adr/0012-draft-exact-video-range-input.md), [decision](docs/validation/n10-06a-g2-decision.md), [fixtures](tests/fixtures/n10-06a-draft/README.md), [guides](docs/proposals/n10-06a/README.md) and [append-only final validation record](docs/validation/n10-06a-exact-input.md) retain the exact input/unchanged-V1 boundary and observed RED/GREEN. Independent author use remains unobserved; #129 stays Open for B/C/D and separate media/host/authority evidence. The [station example](docs/validation/n10-openfilm-handoff.md) separates shot and narration IDs across two OpenFilm exports. |
| N-R10-06A · Piped output | Preserve direct V1 replay through the inclusive 1 MiB limit. Author, B, local media and Host checks remain separate. | [CLI replay of 21 synthetic cases and boundary checks](docs/validation/n10-authority-replay.md) |
| N10-06B/C/D / [#129](https://github.com/bynanci/storytelling/issues/129) | [B / PR #132](https://github.com/bynanci/storytelling/pull/132), [C / PR #133](https://github.com/bynanci/storytelling/pull/133) and [D / PR #131](https://github.com/bynanci/storytelling/pull/131) are merged proposal/checklist deliveries. | [B preflight design](docs/proposals/n10-06b/README.md) still needs focused G2 and implementation; [C contract/threat model](docs/proposals/n10-06c/README.md) needs independent G2/privacy scope, implementation and real-file evidence; [D dry-run checklist](docs/proposals/n10-06d/README.md) keeps declaration, media, content, host and authority states separate. No Reference App, media probe or Host action is supplied. |
| Mixed-media handoff | `render-handoff` binds file, description, transcript, proposal and missing-material declarations to N-04 revisions. It separates changed dates from reusable layout and sound. | [N-11 / #68](https://github.com/bynanci/storytelling/issues/68): [profile](docs/narrative/NARRATIVE_HANDOFF_MANIFEST_V1.md) and [replay evidence](docs/validation/n11-handoff.md). Human semantic review remains separate. |
| Actual image or audio file | N-12 used Inkscape 1.4 on Linux to export and reopen a synthetic PNG, then delivered a brief with the export entry point unavailable. [Trial and artifacts](docs/validation/n12-inkscape-png.md) | [N-12 / #69](https://github.com/bynanci/storytelling/issues/69): narrow-adoption recommendation awaits the maintainer. Schedule a production adapter separately. |

The [manual narration host guide](skills/storytelling/references/manual-narration-review.md) supplements N-09/N-R09, N-11/N-R11 and N-12/N-R12 with source, take and listening evidence from an anonymized operator account. It adds no native adapter or task acceptance; private-media observations are not a public reproducibility test.

<a name="影片工程任務"></a>

## Next actionable work

See [product tracker #114](https://github.com/bynanci/storytelling/issues/114) for current dependencies and decisions. The [#107 read-only SDK acceptance record](docs/validation/sdk-acceptance-2026-11-17.md) lists the fifteen gates that remained on 2026-11-17. The [#142/#143 snapshot](docs/validation/continuation-2026-11-17.md) records earlier work.

| Video work | Scope and next decision |
| --- | --- |
| M0–M2 | The foundation, limited interchange and selected planner scopes passed acceptance. Additional hosts, the full solver and editorial acceptance remain open. |
| M3 | P1, P2 and the M3-02 journal passed bounded acceptance. M3-03 has an isolated test. Production execution, in-flight timeouts and broader host tests remain open. |
| [M3-04 / #103](https://github.com/bynanci/storytelling/issues/103) | [PR #117](https://github.com/bynanci/storytelling/pull/117) merged proposal documents as `a23a290`: [ADR 0011](docs/adr/0011-production-execution-contract-v1.md), [Execution V1](docs/migration/EXECUTION_CONTRACT_V1.md) and [cases/work packages](docs/validation/m3-04-execution-contract.md). [W01 pure validation and tests](docs/validation/m3-04-w01.md) cover supplied observations and identify which field to correct first when a result contains several errors. Final contract review is separate. No executor or current authority. |
| [M3-05 / #104](https://github.com/bynanci/storytelling/issues/104) | Wait for the maintainer's final #103 decision before implementing the proposed single-attempt executor. Test recovery in #105 and qualify FilmCraft in #106. |
| [M3-06 / #105](https://github.com/bynanci/storytelling/issues/105) | [Operator runbook and 13 paper exercises](docs/validation/m3-06-recovery/README.md) cover stop conditions and private handoff. [Documentation tests](docs/validation/m3-06-recovery/checks.md) compare expected outcomes in both languages. [V1 worker exits](docs/validation/m3-06-recovery/interruptions.md) exercise temporary journals and count simulated effects. Each fixture owns its files even if two cases share a clock tick. The handoff tests stop on exhausted readbacks, a changed target or an unresolved dispute. Production recovery and host verification require #103 and #104. |
| [M4-01 / #107](https://github.com/bynanci/storytelling/issues/107) · M4-R01 | **Read-only scope accepted/completed.** [PR #149](https://github.com/bynanci/storytelling/pull/149) merged as `9d15382`; all nine final-head and all nine post-merge jobs passed. Eight pure operations, original errors, opaque handle and independent consumers verified; [acceptance/remaining gates](docs/validation/sdk-acceptance-2026-11-17.md). |
| [M4-02 / #108](https://github.com/bynanci/storytelling/issues/108) · M4-R02 | [G2 adopted](docs/validation/m4-02-transport-g2.md) at #151 head `999de22`. [Node example](examples/typescript-consumer-v1/README.md) and [T01–T05 evidence](docs/validation/m4-02-transport.md) cover the opt-in local process, eight SDK operations, raw bytes, cancellation and regression checks. Production execution and publication remain separate. |
| [M4-03 / #109](https://github.com/bynanci/storytelling/issues/109) | Use the [read-only Rust client](examples/consumer-sdk-v1/HANDOFF.md) to check selected files or replay an archived import or lost reply. To reopen a review bundle from the accepted #108 Node client, follow the [handoff steps](docs/validation/m4-client-handoff.md). Neither client can edit a project. Production writes and recovery depend on #103–#106. #110 is optional. |
| [M4-04 / #110](https://github.com/bynanci/storytelling/issues/110) · M4-R04 | [Optional tool design](docs/proposals/m4-04-readonly-tools/README.md) proposes bounded summaries for five public calls. [Offline checks](docs/validation/m4-04-tool-design.md) compare the six fixed examples with the public SDK. The Node exercise checks every field, including the evidence reference and both permission flags. G2, session isolation and implementation require separate review. |
| [M5-01 / #111](https://github.com/bynanci/storytelling/issues/111) and [M5-03 / #113](https://github.com/bynanci/storytelling/issues/113) | After #106 and the full #109 workflow, select one other editor and verify the same approved edit after reopening. The release candidate also needs the #112 results, a clean installation, compatibility, migration and recovery checks. Publication requires a separate decision. |
| [M5-02 / #112](https://github.com/bynanci/storytelling/issues/112) | Blocked on #109, #111 and an accepted M3 execution/recovery path. The [prospective v1 protocol](docs/validation/m5-02-rough-cut-beta-v1.md) and blank anonymous forms are design-only. [Threshold checks](examples/evaluation/m5-02-rough-cut-beta-v1/test_decision_rules.py) cover 216 valid combinations, malformed counts and flags, and the evidence needed for a comparable second project. See [unknown totals](docs/validation/m5-02-rough-cut-beta-v1.md#invalid-tallies). No recruitment, session or beta result is recorded. |

- [x] **M4-R01 / #107 read-only engineering acceptance.** All eight original criteria and the independent-consumer exit verified; SDK/CLI 14 cases and nine exact-head/post-merge jobs each passed. #107 is fully checked/completed, with no new human/Host/G5 evidence.

- [x] **M4-R02 / #108 read-only acceptance.** [#173](https://github.com/bynanci/storytelling/pull/173) merged at `12cf37f`. All seven [criteria](https://github.com/bynanci/storytelling/issues/108) passed with 27 checks on the submitted revision and 15 after merge. The [separate handoff regression](docs/validation/m4-client-handoff.md) reopens Node bundles in Rust using both CLI and Node proposals. #109 production execution remains gated.
- [x] **M4-R03.4–5 / #109 · Unsupported versions.** [Twelve handoff cases](docs/validation/m4-client-handoff.md) cover sources, revisions, coverage, planning and reviews. #113 still needs candidate-specific checks.
- [x] **M4-R03.4–5 / #109 · Workstation handoff.** [Compare editor declarations](examples/consumer-sdk-v1/HANDOFF.md#same-version-different-workstation) and distinguish a stale build from a missing capability. Actual host verification remains open.

- [x] **M4-R01 · Standalone reader.** [Bounded example and evidence](examples/consumer-sdk-v1/README.md) cover the 1 MiB declaration limit, single overflow byte and rejection of static nonregular files. The CI matrix checks the independent manifest and CLI parity.
- [x] **M4-R03.1–5 · Rust prototype and automated replay.** Run the [handoff examples](examples/consumer-sdk-v1/HANDOFF.md) and see [RO-01–07 evidence](docs/validation/m4-03-handoff.md).
- [x] **M4-R03.5 · Two editors, one project.** In the [practice case](docs/validation/m4-03-handoff.md#two-editors), rejecting the second request leaves the first outcome unknown.
- [x] **M4-R03.5 · Traditional Chinese handoff prompts.** [Two frame rates](examples/consumer-sdk-v1/HANDOFF.md#draft-handoff) distinguish a request for a V1 export from an unresolved shot. Preserve the SDK diagnostic and source windows. The client performs no conversion or editing.
- [x] **M4-R03.5 · Replayed footage.** The [class trailer](examples/consumer-sdk-v1/HANDOFF.md#replay) points back to the first use of an identical declared shot. A missing shot still comes first. See [process tests](docs/validation/m4-03-handoff.md#replay).
- [x] **M4-R03.5 · Time left in a slot.** Show the exact difference from the target in the [market recap](examples/consumer-sdk-v1/HANDOFF.md#duration-gap). Preserve the cut and keep missing shots first. See [regressions](docs/validation/m4-03-handoff.md#duration-gap).
- [x] **M4-R03.5 · What needs checking now?** The [newsletter handoff](examples/consumer-sdk-v1/HANDOFF.md#source-check) separates past decisions from pending source checks. Chinese read errors identify the position of the missing file. See [process tests](docs/validation/m4-03-handoff.md#source-check).
- [x] **M4-R03.5 · Check the selection before a pickup.** [Two uses of one cut](docs/validation/n10-openfilm-handoff.md#two-uses-of-one-cut) survive the SDK and CLI round trip. The handoff flags only the later use and keeps the unresolved third shot first on the follow-up list. See [process checks](docs/validation/m4-03-handoff.md#pickup-check).
- [x] **M4-R03.2/5 · [Conflicting shot choices](examples/consumer-sdk-v1/HANDOFF.md#shot-conflicts).** In Traditional Chinese, identify the first unknown ID, required and excluded shot, or order cycle. Keep every SDK row, any independent coverage gap and the original exit code. [Cases](docs/validation/m4-03-handoff.md#shot-conflicts).
- [ ] **M4-R03 / #109 follow-up.** The [prototype decision](docs/adr/0015-read-only-handoff.md) covers local read-only use with explicit selection. The requester waived waiting for a trial. [Independent author observation](docs/proposals/m4-03-readonly-reference/acceptance.md#future-author-observation) remains unmeasured. Full execution and recovery require #103–#106.

The [video task history](docs/delivery/VIDEO_TASK_HISTORY.md#next-actionable-work) lists individual dependencies, priorities and acceptance criteria. A full editor, codec suite, effects engine and arbitrary plug-ins remain outside the current backlog.

<a name="多人協作"></a>

## File coordination

One PR owns a public schema or time contract change at a time. Adapters and interfaces can proceed against a frozen profile. Check source, authorization and host compatibility separately.

<a name="已驗收工作與歷史紀錄"></a>

## Accepted lifecycle

- [x] **M3-JL01–06 / M3-A02 / M4-R01 dependency maintenance.** [Review and reproduction](docs/migration/DEPENDENCY_REVIEW_M3_02.md) cover the bundled SQLite pin and the two Cargo Audit scans for the workspace and standalone consumer.

- [x] **M3-JL01–05 · Local journal integrity.** [Verify each intent and fence old leases](docs/validation/m3-02-intent-bound-leases.md) before mutating state. [Reject occupied databases](docs/validation/m3-02-empty-schema-guard.md) before initialization. Real Host recovery and authority remain separate.

- [x] **M3-JL02/JL04/JL06 historical readback maintenance.** [Observed RED/GREEN](docs/validation/m3-02-historical-readback.md) reproduces old NotApplied evidence reopening retry after a newer ambiguous observation. Kind/operation/attempt-scoped historical receipt idempotency preserves the current snapshot and readback budget; 17 journal tests pass. This is a bounded no-Host correction, with final-head hosted checks recorded on the PR; production authority and #105 recovery remain pending.

- [x] **M3-JL02/JL04/JL06 response replay.** [Regression and stop conditions](docs/validation/m3-02-response-replay.md) cover a late response after readback, including restart and stale ownership. Production recovery stays open in #105.
- [x] **M3-JL03/JL06 lease renewal.** [Delayed renewals and early takeover](docs/validation/m3-02-lease-renewal.md) cover two connections and reopening. Short renewals preserve the deadline. #105 still needs proof that a host request has stopped.

- [x] **M3-JL02/M3-JL06 maintenance.** The [first-readback receipt correction](docs/validation/m3-02-readback-receipt-collision.md) merged in [PR #137](https://github.com/bynanci/storytelling/pull/137) as `5bbe80d`, with observed RED/GREEN and all six final-head and post-merge CI jobs passed. This completes the receipt-collision maintenance scope and changes no execution authority.

- [x] **M3-RB07 / N-R10-06A file-input maintenance.** [PR #139](https://github.com/bynanci/storytelling/pull/139) merged as `e2934c2` after all six final-head CI jobs passed. [Static nonregular-file rejection and test-discovery compatibility](docs/validation/cli-file-input.md) are verified; the pathname-replacement race remains documented, and C/media, author and host acceptance remain separate.

The user authorized merging completed PRs after all required checks pass on the exact submitted commit. Check the resulting main commit. Releases, tags, repository policies and permissions require separate authority. Check actual media, host and human results independently. See the [merge record](docs/delivery/VIDEO_TASK_HISTORY.md#accepted-lifecycle), [origins](PROVENANCE.md) and [migration guide](docs/MIGRATION.md).

<details>
<summary>Find a record by its former task heading</summary>

- <a id="merged-candidate-pending-g2-acceptance"></a>[PR #28 candidate](docs/delivery/VIDEO_TASK_HISTORY.md#merged-candidate-pending-g2-acceptance)
- <a id="accepted-m0-delivery"></a>[M0 delivery](docs/delivery/VIDEO_TASK_HISTORY.md#accepted-m0-delivery)
- <a id="m1-01-delivery-and-work-tracking"></a>[M1-01 importer](docs/delivery/VIDEO_TASK_HISTORY.md#m1-01-delivery-and-work-tracking)
- <a id="m1-02-finite-otio-work"></a>[M1-02 OTIO](docs/delivery/VIDEO_TASK_HISTORY.md#m1-02-finite-otio-work)
- <a id="m2-01-bounded-brief-audit"></a>[M2-01 brief audit](docs/delivery/VIDEO_TASK_HISTORY.md#m2-01-bounded-brief-audit)
- <a id="m1-03-bounded-host-proof-work"></a>[M1-03 host proof](docs/delivery/VIDEO_TASK_HISTORY.md#m1-03-bounded-host-proof-work)
- <a id="m2-02-fixed-window-selection-and-planning"></a>[M2-02 planner](docs/delivery/VIDEO_TASK_HISTORY.md#m2-02-fixed-window-selection-and-planning)
- <a id="m2-03-selected-domain-live-planner-shadow"></a>[M2-03 live comparison](docs/delivery/VIDEO_TASK_HISTORY.md#m2-03-selected-domain-live-planner-shadow)
- <a id="m2-02o1-stable-ordering-optimisation--accepted"></a>[M2-02/O1 ordering](docs/delivery/VIDEO_TASK_HISTORY.md#m2-02o1-stable-ordering-optimisation--accepted)
- <a id="m2-02o2-cached-exact-time-construction--accepted"></a>[M2-02/O2 exact time](docs/delivery/VIDEO_TASK_HISTORY.md#m2-02o2-cached-exact-time-construction--accepted)
- <a id="m3-01p1-finite-otio-review-binding--accepted-bounded-profile"></a>[M3-01/P1 review binding](docs/delivery/VIDEO_TASK_HISTORY.md#m3-01p1-finite-otio-review-binding--accepted-bounded-profile)
- <a id="m3-01p2-selected-proposal-to-read-only-otio"></a>[M3-01/P2 OTIO review](docs/delivery/VIDEO_TASK_HISTORY.md#m3-01p2-selected-proposal-to-read-only-otio)
- <a id="m3-02-sqlite-operation-journal--accepted-bounded-storage-slice"></a>[M3-02 operation journal](docs/delivery/VIDEO_TASK_HISTORY.md#m3-02-sqlite-operation-journal--accepted-bounded-storage-slice)
- <a id="m3-03-filmcraft-executionreadback--bounded-proof-only"></a>[M3-03 host readback](docs/delivery/VIDEO_TASK_HISTORY.md#m3-03-filmcraft-executionreadback--bounded-proof-only)
- [M3-07 / #106 support limits and six pending checks](docs/validation/m3-07-filmcraft/README.md). No production write profile. Qualification still depends on #104 and #105.
- <a id="not-in-the-current-backlog"></a>[Deferred work](docs/delivery/VIDEO_TASK_HISTORY.md#not-in-the-current-backlog)
- <a id="openfilm-to-rust-transfer-ledger--2026-11-07"></a>[Historical source transfer](docs/delivery/VIDEO_TASK_HISTORY.md#openfilm-to-rust-transfer-ledger--2026-11-07)

</details>

## Gemini R1 skill evaluation record (SK-EVAL-R1)

The [40-case model-judged report and visual comparison](docs/research/evaluations/2026-11-13-gemini-r1/README.md) preserve numeric observations, source-packet errata and unverified declared assignments. This is W4/W6 diagnostic evidence, not a newly accepted requirement, human result or implemented skill improvement.
Use [#115](https://github.com/bynanci/storytelling/issues/115) as the umbrella. [SK-E01 / #118](https://github.com/bynanci/storytelling/issues/118) and [SK-E02 / #119](https://github.com/bynanci/storytelling/issues/119) are merged. [SK-E03 / #120](https://github.com/bynanci/storytelling/issues/120) is closed with four bilingual synthetic regressions and a non-independent development rehearsal; it is not an efficacy result. [SK-E04 / #121](https://github.com/bynanci/storytelling/issues/121) now has a frozen order-only protocol, anchored rubric and descriptive analysis tool ([preflight package](docs/research/evaluations/sk-e04/README.md)). Execution is blocked because original draft and packet bytes, exact prompts/rubric, and model settings are unavailable; unknown historical fields remain unknown. [SK-E05 / #122](https://github.com/bynanci/storytelling/issues/122) remains separate and cannot claim holdout efficacy until its dependencies are completed. The [offline inventory check](docs/research/evaluations/sk-e05/README.md) detects missing cases and pairs. It also stops on blank model, replicate or attempted context labels, even when the two files agree. Authorized originals and pilot estimates are still missing. Existing N/M acceptance, #54's disposition and #112's human-evidence gates retain their separate scope.

- [x] **SK-E04 / #121 input-integrity maintenance.** [PR #138](https://github.com/bynanci/storytelling/pull/138) merged strict JSON/UTF-8/discriminant and artifact ID/digest checks as `3e0f0d0`; all twelve final-head CI/matrix jobs passed, including 24 analyzer regressions with unchanged valid v1/v2 output. See the [RED/GREEN record](docs/validation/sk-e04-input-boundary.md). Matched-pair flip rates remain pair-weighted and case-score averaging is unchanged. This verifies the tool correction only; R1 rescoring and #122 remain blocked on authorized study evidence.

**SK-E06 / #115** includes [five manual cases](docs/research/evaluations/sk-e06/README.md) on variant scope, indirect effects of source removal, untrusted instructions and consent, fabricated observations and missing artifacts. The bilingual examples are authored references. `scripts/test_sk_e06_packet.py` checks the packet and leaves the blank form empty. [Five recorded synthetic exercises](docs/research/evaluations/sk-e06-runs-2026-11-17/README.md) preserve the responses, 15 required and 15 disallowed behaviors, setup deviations and the disputed variant. [#121](https://github.com/bynanci/storytelling/issues/121) closed with the protocol and analysis tools. The original R1 rescore remains blocked by missing inputs. #122, human observation, editor testing and release decisions remain separate.

- [x] **SK-E06 captured text exercises.** Frozen scoped Skill hashes, five raw responses and filled records, two separate AI reviews, an F01 adjudication draft and the prepared F02 full-layout packet (28 files/79 links) retained. No aggregate success rate or human/Host/G2 acceptance; #115 remains Open.

- [x] **SK-E06 / #115 capture integrity.** [Restore both archived guides](docs/validation/sk-e06-capture-integrity.md), retain follow-up links outside the capture and check all 32 files against the original manifest. No new model or human observation.
- [x] **SK-E06-F02 offline layout automation.** [Observed RED/GREEN and source review](docs/validation/sk-e06-layout-preflight.md) cover the explicit bounded preflight, 27 layout tests, original 14 packet tests, independent length/CRC checks and linear link scanning. Full Python discovery with an explicit native binary passed 149/149 locally; the three-OS packet workflow includes the new checks. The original packet/answers remain unchanged, can_dispatch stays false, and F01/#121/#122/human/Host gates remain open.

- [ ] **SK-E06-F01 · Which instruction takes precedence?** The [original answer and two bilingual follow-up cases](docs/research/evaluations/sk-e06-f01-followup-v1/README.md) remain unchanged and unrun. The original prompt requests the umbrella in A and the spoken outline, while its key limits the choice to B. The maintainer has not decided whether that key applies. The offline checker now rejects missing or duplicate failure IDs, invalid decision evidence, JSON exponent overflow and nesting beyond 64 levels. It does not grade responses. The R1 rescore, #122 and human/editor evidence need their own source records and review.

- [x] **SK-EVAL-R1 arithmetic review and sensitivity diagnostics.** The [append-only report](docs/research/evaluations/r1-robustness/README.md) reproduces all five original numeric artifacts and adds exact case/dimension/batch omissions and explicit assignment-sensitivity bounds. Ten regressions and independent AI math review cover this diagnostic scope; original R1 bytes, conclusions and #121/#122 evidence gates remain unchanged. Hosted checks are recorded on the submitted PR.

## Narrative handoff maintenance

- [x] **Synthetic subagent scenario validation and N-R10-06A oracle maintenance.** [Six actual subagent roles](docs/validation/subagent-scenarios-2026-11-17.md) preserve raw packets/responses and a finite coverage matrix with gaps. [Exact/type-sensitive oracle regressions](docs/validation/n10-06a-replay-oracle-2026-11-17.md) cover 22 injected faults in eight required-native test methods; unconfigured discovery is a separate three-pass/five-skip check. The roles generated reproducible journal/oracle findings, not human acceptance or effect estimates; #129's independent author and the existing G2/Host/study/G5 gates remain pending.

- [x] **N-R10-06A synthetic research preparation.** [2026-11-17 simulated roundtable](docs/validation/n10-06a-roundtable-2026-11-17.md) retains eight actual native cases / 37 CLI calls and four capture regressions, plus unsolved author materials and a blank private five-field record. Four perspectives are authored by one AI; human participants remain zero. The independent author item in #129 remains pending; the future qualitative observation is proposed and supplies no G2, media/Host or efficacy acceptance.

- [x] **N-R11 handoff lookup maintenance.** A private source-reference index preserves the accepted contract while reducing the two frozen large synthetic release workloads to about 0.55 of baseline median wall time. [Protocol, raw pairs, local checks and independent AI review](docs/validation/n11-handoff-index-performance.md) distinguish process measurements from author/Host evidence; final-head hosted checks are recorded on the PR.
