// SPDX-License-Identifier: MIT
// Original SDK-G01..G08 inputs and independent expectations, now through Node.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createReadonlyClientV1 } from '../dist/readonly_v1.js';
import { decode } from '../dist/wire.js';
import { checks } from '../dist/schema.js';
import { parseJson } from '../dist/strict.js';

const load = (p) => readFileSync(new URL('../../../' + p, import.meta.url));
const f = (p) => load('tests/fixtures/' + p);
const expected = (p) =>
  load('docs/validation/m4-01-readonly-sdk/baseline-' + p + '.stdout').subarray(0, -1);
const cov = (p) => f('narrative-video-coverage-v1/' + p);
const encode = (v) => Buffer.from(JSON.stringify(v));
const mutate = (raw, fn) => {
  const v = JSON.parse(raw);
  fn(v);
  return encode(v);
};
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex');
const executable =
  process.env.STORYTELLING_BIN ??
  fileURLToPath(
    new URL(
      '../../../target/debug/storytelling' + (process.platform === 'win32' ? '.exe' : ''),
      import.meta.url,
    ),
  );
const create = () => createReadonlyClientV1({ executable }).client;
const unwrap = (r) => {
  assert.equal(r.ok, true, JSON.stringify(r.error));
  return r.value;
};
const plan = load('examples/minimal-plan.json');
const story = f('narrative-v1/n03-author-reviewed-v1.json');
const ledger = f('narrative-v1/n04-revision-history-v1.json');
const coverage = cov('valid-complete.json');
const planner = f('planner-v1/valid.json');
const proposal = f('consumer-sdk-v1/proposal-response.json');
const snap = f('openfilm/finite-v1/video-trim.json');
const context = f('story-review-v1/context.json');

test('eight SDK operations retain literal outcomes and exact review bytes', async () => {
  const c = create();
  const info = unwrap(await c.describe());
  assert.equal(info.operations.length, 8);
  assert.equal(info.views.length, 9);
  for (const method of ['execute', 'retry', 'approve', 'recover', 'shell', 'writeJournal'])
    assert.ok(!(method in c));
  const selected = Buffer.from(plan);
  const snapshot = c.validatePlan(selected);
  selected.fill(0);
  assert.deepEqual(unwrap(await snapshot), {
    schema_version: 1,
    plan_id: 'travel-recap',
    assets: 1,
    shots: 2,
    scope: 'declared-metadata-only',
  });
  const n = unwrap(await c.renderNarrative(story));
  assert.equal(n.document_id, 'door-repair');
  assert.equal(n.document_revision, 2);
  assert.equal(n.audience, '社區電子報讀者');
  assert.equal(n.variants[0].name, '口述大綱');
  assert.equal(n.variants[0].kind, 'spoken_outline');
  assert.ok(
    n.variants.flatMap((v) => v.sources ?? []).some((s) => s.origin === 'creative_proposal'),
  );
  const history = unwrap(await c.trackRevisions(ledger));
  assert.deepEqual(
    history.author_decisions.map((x) => x.decision),
    ['declined', 'accepted'],
  );
  assert.equal(
    history.current_variants.find((v) => v.variant_id === 'illustration-close').status,
    'needs_review',
  );
  for (const [id, expected] of [
    ['shared-observation-change', ['oral', 'illustration-wide', 'illustration-close']],
    ['b-only-detail-change', ['illustration-close']],
  ]) {
    const change = unwrap(await c.queryImpact(ledger, id));
    assert.deepEqual(change.affected_variants, expected);
    assert.deepEqual(
      change,
      history.events.find((v) => v.id === id),
    );
    assert.ok(!Object.hasOwn(change, 'variant_id'));
  }
  const complete = unwrap(await c.videoCoverage(coverage));
  assert.equal(complete.ready_for_planning, true);
  assert.deepEqual(complete.mappings[0].source_range.start, { numerator: '5', denominator: '2' });
  const pending = unwrap(await c.videoCoverage(cov('valid-unresolved.json')));
  assert.equal(pending.ready_for_planning, false);
  assert.deepEqual(pending, JSON.parse(cov('expected-valid-unresolved.stdout.json')));
  const p = unwrap(await c.planStory(planner));
  assert.equal(p.planning.content_clock_rate, '10');
  assert.deepEqual(p.planning.total_duration, { numerator: '3', denominator: '10' });
  assert.deepEqual(
    p.planning.plan.shots.map((x) => x.asset_id),
    ['detail', 'opening'],
  );
  assert.equal(p.planning.executable, false);
  assert.deepEqual(JSON.parse(Buffer.from(p.proposalResponse)), { ok: true, planning: p.planning });
  assert.equal(p.proposalResponse.at(-1), 125);
  const originalHash = sha(p.proposalResponse);
  p.proposalResponse.fill(0);
  assert.equal(sha(p.proposalResponse), originalHash);
  const prepared = unwrap(await c.prepareStoryReview(proposal, snap, context));
  for (const [bytes, golden] of [
    [prepared.compiledOtio, 'otio'],
    [prepared.bundleJson, 'bundle'],
  ]) {
    assert.deepEqual(Buffer.from(bytes), expected(golden));
  }
  assert.deepEqual(JSON.parse(Buffer.from(prepared.recordJson)), prepared.record);
  prepared.compiledOtio.fill(0);
  prepared.bundleJson.fill(0);
  prepared.recordJson.fill(0);
  assert.deepEqual(Buffer.from(prepared.bundleJson), expected('bundle'));
  assert.deepEqual(Buffer.from(prepared.compiledOtio), expected('otio'));
  assert.deepEqual(JSON.parse(Buffer.from(prepared.recordJson)), prepared.record);
  const current = unwrap(await c.checkStoryReview(prepared.bundleJson, proposal, snap, context));
  assert.equal(current.current, true);
  assert.deepEqual(current.stale_fields, []);
  for (const k of ['approval_granted', 'executable', 'source_verified', 'host_verified']) {
    assert.equal(prepared.record[k], false);
    assert.equal(current[k], false);
  }
  const fresh = unwrap(await c.planStory(f('story-review-v1/planner-request.json')));
  const retained = fresh.proposalResponse;
  const next = unwrap(await c.prepareStoryReview(retained, snap, context));
  assert.equal(
    unwrap(await c.checkStoryReview(next.bundleJson, retained, snap, context)).current,
    true,
  );
  for (const other of [
    proposal.subarray(0, -1),
    Buffer.concat([proposal, Buffer.from('\n')]),
    Buffer.from(proposal.toString().replace(/\n/g, '\r\n')),
    encode({ planning: JSON.parse(proposal).planning, ok: true }),
  ]) {
    const stale = unwrap(await c.checkStoryReview(prepared.bundleJson, other, snap, context));
    assert.equal(stale.current, false);
    assert.deepEqual(stale.stale_fields, ['artifact']);
  }
});

test('original domain error bytes, null path, priority and private process failures', async () => {
  const c = create();
  const audio = mutate(snap, (v) => {
    v.composition.tracks[0].type = 'audio';
  });
  for (const [run, literal] of [
    [
      () => c.renderNarrative(f('narrative-v1/invalid-multiple-order-cycles.json')),
      '{"code":"narrative.order_conflict","path":"$.relations[2]","relation_ids":["R03","R04","R05"]}',
    ],
    [
      () => c.planStory(f('planner-v1/conflicting.json')),
      '{"code":"planner.brief_conflict","path":"$.brief","conflicts":[{"kind":"required-excluded","path":"$.brief.manual_selected_asset_ids[1]","asset_ids":["opening"]}]}',
    ],
    [
      () => c.prepareStoryReview(proposal, audio, context),
      '{"code":"import.unsupported_feature","path":"$.composition.tracks[0].type","losses":[{"feature":"import.unsupported_feature","path":"$.composition.tracks[0].type","disposition":"unsupported","accepted":false}]}',
    ],
  ]) {
    const e = (await run()).error;
    assert.equal(e.layer, 'domain');
    assert.equal(e.code, JSON.parse(literal).code);
    assert.equal(e.path, JSON.parse(literal).path);
    assert.equal(Buffer.from(e.sourceDetailsJson).toString(), literal);
    e.sourceDetailsJson.fill(0);
    assert.equal(Buffer.from(e.sourceDetailsJson).toString(), literal);
  }
  for (const id of ['bad/id', 'x'.repeat(129)]) {
    const err = (await c.queryImpact(Buffer.alloc(1048577), id)).error;
    assert.equal(err.path, '$.change_id');
    assert.equal(
      err.code,
      id.length > 128 ? 'narrative.too_many_items' : 'narrative.invalid_shape',
    );
  }
  const e = (await c.videoCoverage(Buffer.from([0xff]))).error;
  assert.equal(e.layer, 'domain');
  assert.equal(e.path, null);
  for (const bytes of [Buffer.alloc(0), Buffer.from('{"schema_version":2}'), Buffer.from([0xff])]) {
    for (const fn of [
      () => c.validatePlan(bytes),
      () => c.renderNarrative(bytes),
      () => c.trackRevisions(bytes),
      () => c.queryImpact(bytes, 'change'),
      () => c.videoCoverage(bytes),
      () => c.planStory(bytes),
      () => c.prepareStoryReview(bytes, snap, context),
      () => c.checkStoryReview(bytes, proposal, snap, context),
    ]) {
      const err = (await fn()).error;
      assert.equal(err.layer, 'domain');
      assert.equal(JSON.parse(Buffer.from(err.sourceDetailsJson)).code, err.code);
    }
  }
  const bad = createReadonlyClientV1({ executable: executable + '.missing-private-path' }).client;
  const failure = await bad.describe();
  assert.deepEqual(failure, {
    ok: false,
    error: {
      operation: 'describe',
      layer: 'client',
      code: 'client.spawn_failed',
      cleanup: 'not_started',
    },
  });
});

test('all 21 original coverage identifiers and first-error path', async () => {
  const c = create();
  const cases = [
    [cov('invalid-version.json'), 'unsupported_version', '$.schema_version'],
    [cov('invalid-duplicate-field.raw'), 'duplicate_field', '$'],
    [cov('invalid-missing-selected.json'), 'missing_selected_unit', '$.selected_unit_refs[1]'],
    [cov('invalid-stale-unit.json'), 'stale_unit_revision', '$.selected_unit_refs[0].revision'],
    [cov('invalid-dangling-asset.json'), 'dangling_asset', '$.mappings[1].asset_ref.asset_id'],
    [cov('invalid-range.json'), 'invalid_range', '$.mappings[0].source_range.end'],
  ];
  for (const [fn, code, path] of [
    [(v) => (v.unexpected = true), 'unknown_field', '$'],
    [(v) => (v.coverage_id = 7), 'invalid_shape', '$'],
    [(v) => (v.variant_id = 'absent-variant'), 'dangling_variant', '$.variant_id'],
    [
      (v) => (v.selected_unit_refs[0].unit_id = 'NO-SUCH-UNIT'),
      'dangling_unit',
      '$.selected_unit_refs[0].unit_id',
    ],
    [
      (v) => (v.selected_unit_refs[1] = v.selected_unit_refs[0]),
      'duplicate_selection',
      '$.selected_unit_refs[1].unit_id',
    ],
    [
      (v) => v.selected_unit_refs.reverse(),
      'selection_order_mismatch',
      '$.selected_unit_refs[1].unit_id',
    ],
    [(v) => (v.mappings[1] = v.mappings[0]), 'duplicate_mapping', '$.mappings[1].unit_ref.unit_id'],
    [(v) => v.mappings.reverse(), 'mapping_order_mismatch', '$.mappings[1].unit_ref'],
    [
      (v) => v.asset_catalog.assets.push(v.asset_catalog.assets[0]),
      'duplicate_asset',
      '$.asset_catalog.assets[1].asset_id',
    ],
    [
      (v) => (v.mappings[0].asset_ref.revision = 2),
      'stale_asset_revision',
      '$.mappings[0].asset_ref.revision',
    ],
    [
      (v) => (v.selected_unit_refs = Array(513).fill({ unit_id: 'S02', revision: 1 })),
      'too_many_items',
      '$.selected_unit_refs',
    ],
  ])
    cases.push([mutate(coverage, fn), code, path]);
  for (const select of [true, false]) {
    const input = mutate(coverage, (v) => {
      v.narrative_document.units.push({
        id: 'S04',
        revision: 1,
        origin: 'supplied_observation',
        text: 'Synthetic',
        based_on: [],
      });
      v.mappings[1].unit_ref = { unit_id: 'S04', revision: 1 };
      if (select) v.selected_unit_refs[1] = v.mappings[1].unit_ref;
    });
    cases.push([
      input,
      select ? 'unit_outside_variant' : 'mapping_outside_selection',
      select ? '$.selected_unit_refs[1].unit_id' : '$.mappings[1].unit_ref.unit_id',
    ]);
  }
  cases.push([
    Buffer.from('{"schema_version":1,"extra":' + '['.repeat(33) + '0' + ']'.repeat(33) + '}'),
    'depth_exceeded',
    '$',
  ]);
  const identifiers = new Set();
  for (const [input, suffix, path] of cases) {
    const before = sha(input);
    const e = (await c.videoCoverage(input)).error;
    assert.equal(e.code, 'video_coverage.' + suffix);
    assert.equal(e.path, path);
    assert.equal(before, sha(input));
    identifiers.add(e.code);
  }
  const report = unwrap(await c.videoCoverage(cov('valid-unresolved.json')));
  identifiers.add(report.diagnostics[0].code);
  assert.equal(identifiers.size, 21);
  const conflict = mutate(coverage, (v) => {
    v.selected_unit_refs[0].revision = 2;
    v.mappings[0].unit_ref.revision = 2;
    v.mappings[0].source_range.end.numerator = '99';
  });
  assert.equal((await c.videoCoverage(conflict)).error.code, 'video_coverage.stale_unit_revision');
});

test('closed views preserve strings and reject forged authority or incompatible profiles', async () => {
  const c = create();
  const p = unwrap(await c.planStory(planner)).planning;
  p.total_duration.numerator = '9007199254740993';
  assert.ok(checks.plan_story(p));
  assert.equal(parseJson(encode(p), 64).total_duration.numerator, '9007199254740993');
  for (const k of ['executable', 'host_verified', 'source_verified'])
    assert.ok(!checks.plan_story({ ...p, [k]: true }));
  assert.ok(!checks.plan_story({ ...p, profile: 'unsupported' }));
  const prepared = unwrap(await c.prepareStoryReview(proposal, snap, context));
  const rec = prepared.record;
  rec.identity.compiler_version = 'other-build';
  assert.ok(checks.prepare_story_review(rec));
  assert.ok(
    !checks.prepare_story_review({ ...rec, identity: { ...rec.identity, profile_id: 'x' } }),
  );
  assert.ok(!checks.prepare_story_review({ ...rec, approval_granted: true }));
  const data = load('docs/proposals/m4-02-readonly-transport/examples/proposed-stale.response.bin');
  const h = JSON.parse(data.subarray(8, 8 + data.readUInt32BE(4)));
  const parsed = decode(data, { id: h.request_id, op: 'check_story_review' });
  assert.equal(unwrap(parsed).current, false);
  const raw = load(
    'docs/proposals/m4-02-readonly-transport/examples/proposed-domain-error.response.bin',
  );
  const head = JSON.parse(raw.subarray(8, 8 + raw.readUInt32BE(4)));
  assert.equal(decode(raw, { id: head.request_id, op: head.operation }).error.layer, 'domain');
  const bad = Buffer.from(raw);
  bad[bad.length - 2] = 33;
  assert.throws(() => decode(bad, { id: head.request_id, op: head.operation }));
  for (const input of [
    '-0',
    '9007199254740992',
    '1.0',
    '1e0',
    '{"x":1,"\\u0078":2}',
    '"\\ud800"',
    '\ufeff{}',
    '['.repeat(65) + '0' + ']'.repeat(65),
  ])
    assert.throws(() => parseJson(Buffer.from(input), 64));
});

test('previous compiler metadata is stale; untrusted record changes cannot grant approval', async () => {
  const client = create();
  const prepared = unwrap(await client.prepareStoryReview(proposal, snap, context));
  const raw = Buffer.from(prepared.bundleJson).toString();
  // Only vary the version on a synthetic, untrusted review. Keep OTIO bytes intact.
  const previous = JSON.parse(raw).review;
  function declaredBinding(identity) {
    const bytes = encode({ schema_version: 1, identity });
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(bytes.length));
    return sha(
      Buffer.concat([Buffer.from('storytelling.finite-otio-review-binding.v1'), length, bytes]),
    );
  }
  assert.equal(declaredBinding(previous.identity), previous.binding_sha256);
  const testChange = async (fn) => {
    const changed = structuredClone(previous);
    fn(changed);
    const data = Buffer.from(raw.replace(JSON.stringify(previous), JSON.stringify(changed)));
    assert.notEqual(sha(data), sha(prepared.bundleJson));
    return client.checkStoryReview(data, proposal, snap, context);
  };
  const stale = unwrap(
    await testChange((r) => {
      r.identity.compiler_version = 'previous-test-build';
      r.binding_sha256 = declaredBinding(r.identity);
    }),
  );
  assert.equal(stale.current, false);
  assert.deepEqual(stale.stale_fields, ['compiler_version']);
  assert.equal(stale.approval_granted, false);
  assert.equal(
    (
      await testChange((r) => {
        r.approval_granted = true;
      })
    ).error.code,
    'review.invalid_claims',
  );
  assert.equal(
    (
      await testChange((r) => {
        r.identity.compiler_version = 'previous-test-build';
      })
    ).error.code,
    'review.record_digest_mismatch',
  );
  const unknown = await testChange((r) => {
    r.identity.profile_id = 'unsupported-v2';
    r.binding_sha256 = declaredBinding(r.identity);
  });
  assert.equal(unknown.error.code, 'story_review.wrong_profile');
  const oversized = Buffer.alloc(1_048_577);
  const p = Buffer.alloc(4_194_337);
  assert.equal(
    (await client.checkStoryReview(Buffer.alloc(4_292_673), p, oversized, oversized)).error.code,
    'story_review.bundle_too_large',
  );
  const prepFailure = await client.prepareStoryReview(p, oversized, oversized);
  assert.equal(prepFailure.error.layer, 'domain');
  assert.equal(prepFailure.error.code, 'story_review.proposal_too_large');
});
