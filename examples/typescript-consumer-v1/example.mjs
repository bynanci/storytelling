// SPDX-License-Identifier: MIT
// An explicit local example. The SDK itself never looks up a fixture or path.
import { readFileSync } from 'node:fs';
import { createReadonlyClientV1 } from './dist/readonly_v1.js';

const load = (name) => readFileSync(new URL('../../' + name, import.meta.url));
const fixture = (name) => load('tests/fixtures/' + name);
const created = createReadonlyClientV1({ executable: process.argv[2] });
if (!created.ok) {
  console.error(
    'Provide the absolute path to a local storytelling binary built with readonly-transport.',
  );
  process.exit(2);
}
const sdk = created.client;
function take(result) {
  if (result.ok) return result.value;
  const { layer, code, path } = result.error;
  console.error(JSON.stringify({ layer, code, path }));
  process.exit(1);
}
const capabilities = take(await sdk.describe());
const validation = take(await sdk.validatePlan(load('examples/minimal-plan.json')));
const narrative = take(
  await sdk.renderNarrative(fixture('narrative-v1/n03-author-reviewed-v1.json')),
);
const ledger = fixture('narrative-v1/n04-revision-history-v1.json');
const history = take(await sdk.trackRevisions(ledger));
const change = take(await sdk.queryImpact(ledger, 'shared-observation-change'));
const unresolved = take(
  await sdk.videoCoverage(fixture('narrative-video-coverage-v1/valid-unresolved.json')),
);
const problem = await sdk.videoCoverage(fixture('narrative-video-coverage-v1/invalid-range.json'));
if (problem.ok || problem.error.layer !== 'domain')
  throw new Error('Expected an invalid-range diagnostic');

// These are separate synthetic projects. Never plan from unresolved footage.
const planned = take(await sdk.planStory(fixture('story-review-v1/planner-request.json')));
const proposal = planned.proposalResponse;
const snapshot = fixture('openfilm/finite-v1/video-trim.json');
const context = fixture('story-review-v1/context.json');
const review = take(await sdk.prepareStoryReview(proposal, snapshot, context));
const bundle = review.bundleJson;
const otio = review.compiledOtio;
const fresh = take(await sdk.checkStoryReview(bundle, proposal, snapshot, context));
const changed = JSON.parse(context);
changed.target_revision = 'new-copy';
const stale = take(
  await sdk.checkStoryReview(bundle, proposal, snapshot, Buffer.from(JSON.stringify(changed))),
);
if (!fresh.current || stale.current || unresolved.ready_for_planning)
  throw new Error('Unexpected fixture state');
console.log(
  JSON.stringify(
    {
      operations: capabilities.operations.length,
      plan: validation.plan_id,
      newsletter: {
        story: narrative.document_id,
        affected: change.affected_variants,
        revisit: history.current_variants
          .filter((v) => v.status === 'needs_review')
          .map((v) => v.variant_id),
      },
      pickup: {
        ready: unresolved.ready_for_planning,
        missing: unresolved.mappings
          .filter((m) => m.status === 'unresolved')
          .map((m) => m.unit_ref.unit_id),
        diagnostic: { code: problem.error.code, path: problem.error.path },
      },
      review: {
        duration: planned.planning.total_duration,
        artifactBytes: otio.length,
        current: fresh.current,
        afterTargetChange: stale.current,
        revisit: stale.stale_fields,
        executable: stale.executable,
      },
    },
    null,
    2,
  ),
);
