// SPDX-License-Identifier: MIT
// Direct public Rust SDK calls use only embedded fixtures. No CLI prose parser.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';

const fixture = (p) => readFileSync(new URL('../../tests/fixtures/' + p, import.meta.url));
const proposal = fixture('consumer-sdk-v1/proposal-response.json');
const snap = fixture('openfilm/finite-v1/video-trim.json');
const context = fixture('story-review-v1/context.json');
const bundle = readFileSync(
  new URL('../../docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout', import.meta.url),
).subarray(0, -1);
const ledger = fixture('narrative-v1/n04-revision-history-v1.json');
export const cases = [
  [
    'validate_plan',
    'validatePlan',
    [readFileSync(new URL('../../examples/minimal-plan.json', import.meta.url))],
  ],
  ['render_narrative', 'renderNarrative', [fixture('narrative-v1/n03-author-reviewed-v1.json')]],
  ['track_revisions', 'trackRevisions', [ledger]],
  ['query_impact', 'queryImpact', [ledger, 'shared-observation-change']],
  [
    'video_coverage',
    'videoCoverage',
    [fixture('narrative-video-coverage-v1/valid-unresolved.json')],
  ],
  ['plan_story', 'planStory', [fixture('planner-v1/valid.json')]],
  ['prepare_story_review', 'prepareStoryReview', [proposal, snap, context]],
  ['check_story_review', 'checkStoryReview', [bundle, proposal, snap, context]],
];
export const sha = (raw) => createHash('sha256').update(raw).digest('hex');
export const defaultBinary = (name, mode = 'debug') =>
  fileURLToPath(
    new URL(
      '../../target/' + mode + '/' + name + (process.platform === 'win32' ? '.exe' : ''),
      import.meta.url,
    ),
  );
export function direct(reference, op) {
  const result = spawnSync(reference, [op], {
    shell: false,
    timeout: 30000,
    encoding: 'utf8',
    maxBuffer: 2 ** 20,
  });
  assert.equal(result.status, 0, 'reference must exit successfully');
  assert.equal(result.stderr, '');
  return JSON.parse(result.stdout);
}
export async function transport(client, method, args) {
  const result = await client[method](...args);
  if (!result.ok) throw new Error(result.error.code);
  return result.value.planning ?? result.value.record ?? result.value;
}
