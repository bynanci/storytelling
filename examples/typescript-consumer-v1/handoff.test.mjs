// SPDX-License-Identifier: MIT
// Standalone interoperability test. Only this harness writes synthetic transfer files.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createReadonlyClientV1 } from './dist/readonly_v1.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const sample = (name) => join(root, 'examples', 'consumer-sdk-v1', 'scenarios', name);
const fixture = (name) => join(root, 'tests', 'fixtures', name);
const exe = (name) => name + (process.platform === 'win32' ? '.exe' : '');
const rust = join(
  root,
  'examples',
  'consumer-sdk-v1',
  'target',
  'debug',
  exe('storytelling-handoff'),
);
const bridge = join(root, 'target', 'debug', exe('storytelling'));
const client = () => {
  const built = createReadonlyClientV1({ executable: bridge });
  assert.equal(built.ok, true);
  return built.client;
};
function take(r) {
  assert.equal(r.ok, true, JSON.stringify(r.error));
  return r.value;
}

// Assert the user's visible results separately. Only the SDK judges freshness.
function screen(args, status = 0) {
  const run = spawnSync(rust, args, { shell: false, timeout: 15000, encoding: 'utf8' });
  assert.ifError(run.error);
  assert.equal(run.status, status);
  assert.equal(run.stderr, '');
  assert.match(run.stdout, /Execute unavailable|無法執行/);
  return run.stdout;
}

test('a separate market plan cannot fill workshop pickups in either consumer', async () => {
  const sdk = client();
  const workshop = sample('workshop.json');
  const market = sample('market-recap.json');
  const coverage = take(await sdk.videoCoverage(readFileSync(workshop)));
  const missing = coverage.mappings.filter((m) => m.status === 'unresolved');
  assert.equal(coverage.ready_for_planning, false);
  assert.deepEqual(
    missing.map((m) => m.unit_ref.unit_id),
    ['oven', 'serve'],
  );
  const { planning } = take(await sdk.planStory(readFileSync(market)));
  assert.deepEqual(
    planning.plan.shots.map((s) => s.asset_id),
    ['hands', 'bowl'],
  );
  assert.deepEqual(planning.total_duration, { numerator: '13', denominator: '1' });
  assert.equal(planning.target_status, 'below');
  assert.equal(planning.executable, false);
  const text = screen(['--zh-tw', '--share', '--coverage', workshop, '--plan', market]);
  assert.match(text, /缺素材段落  2\/3/);
  assert.deepEqual(text.match(/^建議先做  .+$/gm), ['建議先做  確認 oven@1 缺少的鏡頭。']);
  assert.match(text, /暫停規劃/);
  for (const m of missing) {
    assert.ok(text.includes(m.unit_ref.unit_id + '@1  缺少素材'));
  }
  for (const m of JSON.parse(readFileSync(workshop)).mappings) {
    if (m.reason) assert.ok(!text.includes(m.reason));
  }
  assert.match(text, /1\. hands .*\n  2\. bowl /);
  assert.match(text, /總長  13\/1 s\n未達目標  15\/1 s/);
  assert.match(text, /未選用  interview  超過時長上限/);
});

test('Rust reopens Node bundles and separates stale inputs from invalid evidence', async (t) => {
  const sdk = client();
  const dir = mkdtempSync(join(tmpdir(), 'storytelling-transfer-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const saved = new Map();
  function save(name, bytes) {
    const file = join(dir, name);
    writeFileSync(file, bytes, { flag: 'wx', mode: 0o600 });
    saved.set(name, Buffer.from(bytes));
    return file;
  }
  const snapshot = fixture('openfilm/finite-v1/video-trim.json');
  const context = fixture('story-review-v1/context.json');
  const next = sample('next-target.json');
  const original = readFileSync(fixture('consumer-sdk-v1/proposal-response.json'));
  const planned = take(
    await sdk.planStory(readFileSync(fixture('story-review-v1/planner-request.json'))),
  );
  assert.equal(original.at(-1), 10);
  assert.equal(original.length, 1573);
  assert.equal(planned.proposalResponse.at(-1), 125);
  for (const [name, proposal] of [
    ['cli', original],
    ['node', planned.proposalResponse],
  ]) {
    const prepared = take(
      await sdk.prepareStoryReview(proposal, readFileSync(snapshot), readFileSync(context)),
    );
    const bundle = save(name + ' 審查.json', prepared.bundleJson);
    assert.ok(prepared.compiledOtio.length > 0);
    const record = prepared.record;
    assert.deepEqual(JSON.parse(Buffer.from(prepared.recordJson)), record);
    const source = save(name + ' proposal.json', proposal);
    const changed = save(name + ' changed.json', Buffer.concat([proposal, Buffer.of(10)]));
    if (name === 'cli') {
      const capture = readFileSync(
        join(root, 'docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout'),
      );
      assert.deepEqual(Buffer.concat([prepared.bundleJson, Buffer.of(10)]), capture);
    }
    for (const [selected, target, stale] of [
      [source, context, []],
      [source, next, ['context.target_revision']],
      [changed, context, ['artifact']],
    ]) {
      const report = take(
        await sdk.checkStoryReview(
          readFileSync(bundle),
          readFileSync(selected),
          readFileSync(snapshot),
          readFileSync(target),
        ),
      );
      assert.equal(report.current, stale.length === 0);
      assert.deepEqual(report.stale_fields, stale);
      for (const key of ['executable', 'approval_granted', 'host_verified', 'source_verified']) {
        assert.equal(report[key], false);
      }
      const text = screen(['--share', '--check', bundle, selected, snapshot, target]);
      assert.equal(text.includes('Review current'), stale.length === 0);
      const steps = text.match(/^Next step  .+$/gm) ?? [];
      assert.equal(steps.length, stale.length);
      if (stale[0] === 'artifact') assert.match(steps[0], /original proposal bytes/);
      if (stale[0] === 'context.target_revision') assert.match(steps[0], /target revision/);
      assert.equal(text.includes('Review stale'), stale.length !== 0);
      if (stale.length) assert.ok(text.includes('Stale fields  ' + stale[0] + '\n'));
      for (const id of [
        record.binding_sha256,
        record.identity.plan_sha256,
        record.identity.artifact_sha256,
      ]) {
        assert.ok(text.includes(id));
      }
      assert.ok(!text.includes(dir));
    }
    const damaged = Buffer.from(prepared.bundleJson);
    const offset = damaged.lastIndexOf('proposal-A');
    assert.ok(offset >= 0, 'expected an embedded plan name in the fixture');
    damaged[offset] = 'P'.charCodeAt(0); // Change one letter in embedded OTIO, leaving the record intact.
    const invalid = save(name + ' broken.json', damaged);
    const rejected = await sdk.checkStoryReview(
      damaged,
      proposal,
      readFileSync(snapshot),
      readFileSync(context),
    );
    assert.equal(rejected.ok, false);
    assert.equal(rejected.error.layer, 'domain');
    assert.equal(rejected.error.code, 'story_review.artifact_digest_mismatch');
    assert.equal(rejected.error.path, '$.otio');
    const failed = screen(['--share', '--check', invalid, source, snapshot, context], 1);
    assert.ok(failed.includes('story_review.artifact_digest_mismatch  $.otio'));
    assert.doesNotMatch(failed, /Review current|Review stale/);
    assert.match(failed, /^Next step  Check the original review bundle\.$/m);
  }
  assert.deepEqual(readdirSync(dir).sort(), [...saved.keys()].sort());
  for (const [name, bytes] of saved) assert.deepEqual(readFileSync(join(dir, name)), bytes);
});
