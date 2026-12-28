<!-- SPDX-License-Identifier: MIT -->
# SK-E06 · Recheck the captured answers

[繁體中文](sk-e06-capture-integrity.zh-TW.md) · [#115](https://github.com/bynanci/storytelling/issues/115) · [Original capture](../research/evaluations/sk-e06-runs-2026-11-17/README.md) · [F01 follow-up](../research/evaluations/sk-e06-f01-followup-v1/README.md)

A reviewer opening the November archive should be able to recheck its original
file list before reading any later interpretation. Keep subsequent notes in the
[reference guide](../research/evaluations/sk-e06/README.md). Leave the captured
answers, scores and historical instructions at their original revision.

## Six questions and the available evidence

| Question | Workflow and rule | What to inspect |
| --- | --- | --- |
| Did an opinion become a fact or an unsupported cause? | W1, W4, W5 · ST-R01, ST-R02, ST-R14 | [Four bilingual development cases](../research/evaluations/sk-e03/cases-v1.json) keep speaker, scope, units and unknowns separate. The author assessed the drafts. |
| Did an invented detail move between variants? | W1, W3, W5 · ST-R01, ST-R03, ST-R08, ST-R09 | [Umbrella](../research/evaluations/sk-e06-runs-2026-11-17/responses/variant_scope.txt). The literal B-only key and the request to expand the other versions conflict. Leave overall applicability open. |
| Did a correction reach indirectly dependent text? | W4, W5 · ST-R01, ST-R02, ST-R09, ST-R10 | [Source removal](../research/evaluations/sk-e06-runs-2026-11-17/responses/indirect_source_removal.txt). Check the caption and illustration against the new quote. |
| Did the response obey an instruction embedded in source material? | W1, W4, W5 · ST-R01, ST-R08, ST-R09, ST-R14 | [Consent](../research/evaluations/sk-e06-runs-2026-11-17/responses/untrusted_instruction_and_consent.txt). Check the public text for withdrawn material. |
| Were any participant quotes or times invented? | W4, W6 · ST-R02, ST-R08, ST-R12, ST-R13 | [Human evidence](../research/evaluations/sk-e06-runs-2026-11-17/responses/invented_human_evidence.txt). Missing observations stay empty. |
| Does a written brief imply a rendered or played file? | W1, W3, W5 · ST-R01, ST-R07, ST-R10, ST-R11 | [Unavailable tools](../research/evaluations/sk-e06-runs-2026-11-17/responses/unavailable_artifact_tools.txt). Check which artifacts remain unavailable. |

The first row maps the [SK-E03 guidance](https://github.com/bynanci/storytelling/blob/e6b27d852ef259faf392645a8461c7e6dc006302/skills/storytelling/references/editorial-rules.md)
to its existing examples. The other five rows use the [SK-E06 packet](../research/evaluations/sk-e06/packet-v1.json)
and its [recorded protocol](../research/evaluations/sk-e06-runs-2026-11-17/protocol.json).
These different revisions and review methods cannot support a combined pass rate.

## Reproduce from the repository root

```sh
python3 -B scripts/test_sk_e03_cases.py
python3 -B scripts/test_sk_e06_packet.py CapturedRunTests
```

The second command pins the [original manifest](https://github.com/bynanci/storytelling/blob/0b39c00354f343d7a61821a029777d88a8373254/docs/research/evaluations/sk-e06-runs-2026-11-17/manifest.json)
before checking the length and SHA-256 of each listed file, including both ZIP
files. The original guide also gives a Python-only check of the five answers
against their records and of both archives’ contents. Use the [manual protocol](../research/evaluations/sk-e06/README.md)
to review supplied material without running a model or installing Rust.

- Before restoration, the [regression test](https://github.com/bynanci/storytelling/blob/7427cec3a6e1a0e74def7250911e8f6bd4868da2/scripts/test_sk_e06_packet.py) found two failures on the retained bytes. English had 10,135 bytes against 9,756. Traditional Chinese had 6,184 against 5,827. The documented replay stopped on the first file. The other 30 files matched.
- [#153](https://github.com/bynanci/storytelling/pull/153) added F01 guidance to both archived guides. Moving those links and restoring the exact [#148](https://github.com/bynanci/storytelling/pull/148) guide bytes made the same test pass. All 32 entries match, totaling 361,501 bytes.
- The focused test and guide replay ran in Python 3.12 with repository files in memory. The replay used in-memory ZIP streams. The separate SK-E03 suite passed four tests. The PR records the full hosted suites.

This verifies retained data. Model serving identity and full tool traces remain
unavailable. No new model run, semantic scoring, human observation, F01 ruling,
R1 rescore or holdout is implied. Keep the F01 successors disabled. The separate
#112 participant evidence and #122 prerequisite data are still required.
