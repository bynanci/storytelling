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

// Change one version token in a copy. Preserve every other byte, including the
// embedded OTIO and final newline. Check the intended field independently.
function futureVersion(file, parents = [], key = 'schema_version') {
  const original = readFileSync(file, 'utf8');
  const expected = JSON.parse(original);
  const parent = parents.reduce((value, name) => value[name], expected);
  const from = key === 'schemaVersion' ? '1.0.0' : 1;
  assert.equal(parent[key], from);
  parent[key] = key === 'schemaVersion' ? '2.0.0' : 2;
  const token = key === 'schemaVersion'
    ? /"schemaVersion"\s*:\s*"1\.0\.0"/g
    : /"schema_version"\s*:\s*1\b/g;
  for (const match of original.matchAll(token)) {
    const offset = match.index + match[0].lastIndexOf('1');
    const copy = original.slice(0, offset) + '2' + original.slice(offset + 1);
    const changed = JSON.parse(copy);
    if (parents.reduce((value, name) => value[name], changed)[key] === parent[key]) {
      assert.deepEqual(changed, expected);
      return Buffer.from(copy);
    }
  }
  assert.fail('version token missing from the synthetic file');
}

test('newer inputs stay intact and cannot establish review freshness', async (t) => {
  const sdk = client();
  const directory = mkdtempSync(join(tmpdir(), 'storytelling-versions-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const saved = new Map();
  function select(bytes) {
    const name = 'private 版本 ' + saved.size + '.json';
    const file = join(directory, name);
    writeFileSync(file, bytes, { flag: 'wx', mode: 0o600 });
    saved.set(name, Buffer.from(bytes));
    return file;
  }
  function domain(result, code, path) {
    assert.equal(result.ok, false);
    assert.equal(result.error.layer, 'domain');
    assert.equal(result.error.code, code);
    assert.equal(result.error.path, path);
    assert.ok(!('value' in result));
  }
  function rejected(args, code, path) {
    const text = screen(['--share', ...args], 1);
    assert.ok(text.includes(code + '  ' + path + '\n'), text);
    assert.doesNotMatch(text, /Review current|Review stale|binding_sha256|private 版本/);
    assert.ok(!text.includes(directory));
    const steps = text.match(/^Next step  .+$/gm);
    assert.equal(steps?.length, 1);
    if (code === 'story_review.invalid_proposal_claims') {
      assert.match(steps[0], /proposal version and planning claims/);
    } else {
      assert.match(steps[0], /Keep the original file\. Ask for a compatible export/);
    }
  }

  const coverage = sample('workshop.json');
  const request = sample('market-recap.json');
  const narrative = fixture('narrative-v1/n03-author-reviewed-v1.json');
  const ledger = fixture('narrative-v1/n04-revision-history-v1.json');
  const id = 'shared-observation-change';
  const rootVersion = '$.schema_version';
  const narrativeError = 'narrative.unsupported_version';
  for (const [flag, bytes, call, code, path] of [
    ['--narrative', futureVersion(narrative), sdk.renderNarrative, narrativeError, rootVersion],
    ['--impact', futureVersion(ledger), (b) => sdk.queryImpact(b, id), narrativeError, rootVersion],
    [
      '--coverage', futureVersion(coverage), sdk.videoCoverage,
      'video_coverage.unsupported_version', rootVersion,
    ],
    [
      '--coverage', futureVersion(coverage, ['narrative_document']), sdk.videoCoverage,
      narrativeError, '$.narrative_document.schema_version',
    ],
    ['--plan', futureVersion(request), sdk.planStory, 'planner.unsupported_version', rootVersion],
    [
      '--plan', futureVersion(request, ['brief']), sdk.planStory,
      'brief.unsupported_version', '$.brief.schema_version',
    ],
  ]) {
    const file = select(bytes);
    domain(await call(bytes), code, path);
    if (flag === '--impact') domain(await sdk.trackRevisions(bytes), code, path);
    rejected(flag === '--impact' ? [flag, file, id] : [flag, file], code, path);
  }

  const proposal = fixture('consumer-sdk-v1/proposal-response.json');
  const snapshot = fixture('openfilm/finite-v1/video-trim.json');
  const context = fixture('story-review-v1/context.json');
  const bundle = join(root, 'docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout');
  const originals = [bundle, proposal, snapshot, context];
  const read = (paths) => paths.map((path) => readFileSync(path));
  const before = read(originals);
  const check = async () => take(await sdk.checkStoryReview(...read(originals)));
  assert.equal((await check()).current, true);
  const claims = 'story_review.invalid_proposal_claims';
  for (const [index, bytes, code, path] of [
    [0, futureVersion(bundle, ['review']), 'review.unsupported_version', rootVersion],
    [1, futureVersion(proposal, ['planning']), claims, '$.planning'],
    [1, futureVersion(proposal, ['planning', 'brief_audit']), claims, '$.planning'],
    [1, futureVersion(proposal, ['planning', 'plan']), 'plan.unsupported_version', rootVersion],
    [
      2, futureVersion(snapshot, [], 'schemaVersion'),
      'import.unsupported_version', '$.schemaVersion',
    ],
    [3, futureVersion(context), 'review.unsupported_version', rootVersion],
  ]) {
    const paths = [...originals];
    paths[index] = select(bytes);
    domain(await sdk.checkStoryReview(...read(paths)), code, path);
    rejected(['--check', ...paths], code, path);
    if (index !== 0) {
      domain(await sdk.prepareStoryReview(...read(paths.slice(1))), code, path);
      rejected(['--review', ...paths.slice(1)], code, path);
    }
  }
  assert.equal((await check()).current, true);
  assert.match(screen(['--share', '--check', ...originals]), /Review current/);
  assert.deepEqual(read(originals), before);
  assert.deepEqual(readdirSync(directory).sort(), [...saved.keys()].sort());
  for (const [name, bytes] of saved) assert.deepEqual(readFileSync(join(directory, name)), bytes);
});
