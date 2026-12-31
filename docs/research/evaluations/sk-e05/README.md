# SK-E05 · Check the R1 rerun inventory before using its results

English · [繁體中文](README.zh-TW.md) · [#122](https://github.com/bynanci/storytelling/issues/122) · [#115](https://github.com/bynanci/storytelling/issues/115)

**Study on hold.** [#121](https://github.com/bynanci/storytelling/issues/121) closed on 2026-11-19. The original-text order rerun and the per-case report are still missing. The [public R1 tables](../2026-11-13-gemini-r1/README.md) cannot supply the exact original drafts, packets, prompts, rubric or judge settings. Keep these inputs private and require authorization before any rerun. No holdout has been selected or inspected here.

## Why compare a second file?

An analyst receives four cases and five planned pairs. The [SK-E04 analyzer](../sk-e04/README.md) counts three comparable and two incomplete pairs. If someone drops an entire failed pair, the remaining table can still be internally valid. The counts become three comparable pairs out of four. Even an unchanged total can hide a substituted source packet or two exchanged run IDs.

An independent schedule makes these differences visible. A schedule derived from the returned rows defeats this check.

## Prepare the private inputs

1. Before judging, freeze the assignment and [v2 protocol](../sk-e04/protocol-v2.json). Have the allocation owner export an inventory containing only the fields below. Retain the exact UTF-8 bytes and a lowercase hexadecimal SHA-256 digest in separately controlled records. Keep the private randomization seed, assignment key, draft bytes, prompts and evidence store outside the inventory.
2. After the run, retain a separate `skill-evaluation-order-record/v2` file with all planned slots, including refusals, errors and `not_attempted`. Store raw evidence in the authorized location. Do not throw away a failure when scheduling a retry. If a retry is authorized, preserve the original schedule and digest, then freeze a new version with an additional pair and fresh contexts before the retry.
3. On a trusted machine use explicit paths to the two private regular files and the digest from the independent record. Keep command history, local paths and reports private. The command reads both files into memory. It never fetches evidence or calls a model.

| Object | Exact fields |
| --- | --- |
| Inventory | `schema_version` = `sk-e05-pilot-inventory/v1`, `record_kind`, nonempty `cases` array |
| Each case | `case_id`, `shared_inputs` with the complete v2 draft, packet, prompt, rubric and model declarations, nonempty `slots` array |
| Each slot | `run_id` unique within this case, `replicate_id`, `order` (`X_then_Y` or `Y_then_X`) |

Both documents must have the same kind. For `observed_order_rerun`, this particular R1 check expects [C01 through C40](../2026-11-13-gemini-r1/case_pairs_R1.csv) and at least two pairs per case. Each pair has one slot in each order. The existing `synthetic_fixture` has smaller counts. Object fields are closed. Physical row order does not determine presentation order.

```sh
python3 -B scripts/sk_e05_pilot_inventory.py INVENTORY SHA256 RECORD
```

**Exit 2** means stop. A missing file, wrong digest, malformed document or mismatch produces a short error and no JSON. Inspect the originals privately. Never repair the schedule to fit the result.

**Exit 0** prints aggregate counts and `can_start_holdout: false`. Failed and not-attempted pair counts can overlap. Inspect every repeated context label across cases, including any duplicate caused by case-local naming. Distinct labels cannot prove clean contexts. Check evidence bytes, actual allocation, chronology, missing outcomes and outstanding adjudication separately. The digest pins bytes. It does not prove who created them or when.

## What if a judge timed out?

A timeout still means someone attempted the call. A blank context label
cannot identify that attempt. Keep the failed row and check the private log.
Only `not_attempted` has a null context. Never invent a label to pass the check.

A pair ID or any of the model provider, identifier and revision can consist entirely
of spaces in both files. Those values also stop the inventory check. Compare
the original nonblank strings exactly. For example, `R1` and ` R1 ` stay
distinct. Distinct labels cannot prove isolation.

Using only the public synthetic fixture, the previous check accepted all 15
blank substitutions across those five fields. It already rejected blank case
and run IDs. The regression tests include a space, a tab with a newline and
an ideographic space. The valid fixture keeps five planned pairs and three
comparable pairs. This does not change the underlying order analyzer.

## Reproduce the accounting check

```sh
python3 -B scripts/test_sk_e04_order_analysis.py
```

The tests build a schedule from a copy of the public synthetic fixture **only for testing**. Before comparison, dropping an entire case or pair left an analyzable table with four planned pairs. Tests now require rejection of both edits against the five-pair schedule. They also check row reordering, changed identities, duplicate keys, invalid text and private diagnostics. The original analyzer and its v1/v2 reports are unchanged.

## What the study owner still needs to decide

An order rerun measures sensitivity to presentation with texts held fixed. It cannot estimate the effect of revising instructions. Before collecting unseen events, resolve the original evidence gaps, justify a particular revision against a named baseline and obtain appropriate paired pilot variation. Then freeze the audience, task, event-level outcome, practical minimum effect, serious-error rule, sample-size rationale, missing-data handling, stopping rule and interval method. Plan independent generation contexts, repeated judgments and counterbalanced presentation. Preserve lawful source versions and failed outputs.

Count each event once. Neither the historic roster of 40 nor repeated judge calls determine the holdout size. Keep the model-only comparison separate from [independent users in #112](https://github.com/bynanci/storytelling/issues/112). This checklist makes no design decision or effectiveness claim.
