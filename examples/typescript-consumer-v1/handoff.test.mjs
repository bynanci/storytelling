// SPDX-License-Identifier: MIT
// Standalone interoperability test. Only this harness writes synthetic transfer files.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';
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
  assert.match(text, /還缺畫面的段落  2\/3/);
  assert.deepEqual(text.match(/^建議先做  .+$/gm), ['建議先做  請先看看 oven@1 這一段缺哪個鏡頭。']);
  assert.match(text, /還不能排鏡頭/);
  assert.match(text, /尚未核對媒體檔 · 尚未在剪輯軟體實測 · 尚未取得剪輯授權/);
  assert.match(text, /已隱藏備註。分享前請再檢查識別碼。/);
  for (const m of missing) {
    assert.ok(text.includes(m.unit_ref.unit_id + '@1  缺少素材'));
  }
  for (const m of JSON.parse(readFileSync(workshop)).mappings) {
    if (m.reason) assert.ok(!text.includes(m.reason));
  }
  assert.match(text, /1\. hands .*\n  2\. bowl /);
  assert.match(text, /總長  13\/1 s\n未達目標  15\/1 s/);
  assert.match(text, /未選用  interview  超過片長上限/);
});

test('railway coverage keeps the selected window and every unresolved unit', async () => {
  const sdk = client();
  for (const [name, missing, range] of [
    ['open', [0, 2], null],
    ['selected', [2], ['6', '5', '17', '10']],
    ['complete', [], ['6', '5', '17', '10']],
  ]) {
    const file = sample('railway/' + name + '.json');
    const bytes = readFileSync(file);
    const input = JSON.parse(bytes);
    const run = spawnSync(bridge, ['render-video-coverage', '-'], {
      shell: false, input: bytes, timeout: 15000, encoding: 'utf8',
    });
    assert.ifError(run.error);
    assert.equal(run.status, 0);
    assert.equal(run.stderr, '');
    const report = take(await sdk.videoCoverage(bytes));
    assert.deepEqual(report, JSON.parse(run.stdout));
    assert.deepEqual(report.mappings, input.mappings);
    assert.deepEqual(report.selected_unit_refs, input.selected_unit_refs);
    assert.equal(report.ready_for_planning, missing.length === 0);
    assert.deepEqual(report.diagnostics, missing.map((i) => ({
      code: 'video_coverage.unresolved_required', path: '$.mappings[' + i + ']',
    })));
    const window = (index) => {
      const { start, end } = report.mappings[index].source_range;
      return [start.numerator, start.denominator, end.numerator, end.denominator];
    };
    if (range) assert.deepEqual(window(0), range);
    assert.deepEqual(window(1), ['1', '10', '3', '10']);
    if (!missing.length) assert.deepEqual(window(2), ['0', '1', '1', '25']);
    const text = screen(['--zh-tw', '--share', '--coverage', file]);
    assert.match(text, missing.length ? /還不能排鏡頭/ : /可以開始排鏡頭/);
    assert.ok(text.includes('unit-2@1  video-1@1  [1/10, 3/10) s'));
    if (range) assert.ok(text.includes('unit-1@1  video-1@1  [6/5, 17/10) s'));
    if (!missing.length) assert.ok(text.includes('unit-3@1  video-1@1  [0/1, 1/25) s'));
    for (const i of missing) {
      assert.ok(text.includes('unit-' + (i + 1) + '@1  缺少素材'));
      assert.ok(!text.includes(input.mappings[i].reason));
    }
    assert.doesNotMatch(text, /月台|車門|雨後|local-/);
    assert.deepEqual(readFileSync(file), bytes);
  }
});

test('railway voice cues stay with the script from the same export', async () => {
  const sdk = client();
  const path = (name) => sample('railway/' + name + '.json');
  const cues = (script, sheet, status) => {
    const run = spawnSync(bridge, ['render-cue-sheet', path(script), path(sheet)], {
      shell: false, timeout: 15000, encoding: 'utf8',
    });
    assert.ifError(run.error);
    assert.equal(run.status, status);
    assert.equal(run.stderr, '');
    return run.stdout;
  };
  for (const [script, sheet, other] of [
    ['script', 'cues', 'pickup-cues'],
    ['pickup-script', 'pickup-cues', 'cues'],
  ]) {
    const original = readFileSync(path(script));
    const voice = take(await sdk.renderNarrative(original));
    assert.equal(voice.document_id, JSON.parse(readFileSync(path(sheet))).document_id);
    const rendered = cues(script, sheet, 0);
    assert.match(rendered, /ESTIMATED \[1600, 1800\) ms/);
    assert.match(rendered, sheet === 'cues' ? /UNKNOWN/ : /ESTIMATED \[2000, 2040\) ms/);
    const error = JSON.parse(cues(script, other, 1)).error;
    assert.equal(error.code, 'narrative.cue.document_mismatch');
    assert.equal(error.path, '$.document_id');
    assert.deepEqual(readFileSync(path(script)), original);
  }
  const text = screen(['--zh-tw', '--share', '--coverage', path('open'), '--narrative', path('script')]);
  assert.match(text, /unit-1@1  缺少素材/);
  assert.match(text, /unit-1@1 \(supplied_observation\)/);
  assert.match(text, /文件或版本不同/);
  assert.doesNotMatch(text, /月台|車門|雨後|倒影/);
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
  const other = sample('other-build.json');
  const editor = JSON.parse(readFileSync(context));
  const second = JSON.parse(readFileSync(other));
  const build = second.host.binary_sha256;
  assert.notEqual(build, editor.host.binary_sha256);
  assert.deepEqual(second, { ...editor, host: { ...editor.host, binary_sha256: build } });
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
      [source, other, ['context.host.binary_sha256']],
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
      if (stale[0] === 'context.host.binary_sha256') {
        assert.match(steps[0], /editor build identifiers/);
        assert.ok(!text.includes(build));
      }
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

// Fixed examples only. The JSON supplies no paths, commands or operation dispatch.
// Only the published synthetic packet has these labels. Never derive live handles.
const exercise = new Map([
  ['RT-01', ['query_impact', '1']],
  ['RT-02', ['video_coverage', '2']],
  ['RT-03', ['plan_story', '3']],
  ['RT-04', ['prepare_story_review', '4']],
  ['RT-05', ['check_story_review', '5']],
  ['RT-06', ['check_story_review', '6']],
]);

function sameAnswer(item, reply, expected) {
  const entry = exercise.get(item.case);
  if (!entry) return false;
  const [operation, number] = entry;
  const name = 'storytelling_' + operation + '_v1';
  const label = number.padStart(32, '0');
  const selection_id = 'sel_' + label;
  return isDeepStrictEqual(item.call, { name, arguments: { selection_id } }) &&
    isDeepStrictEqual(reply, {
      version: '1',
      status: 'ok',
      name,
      selection_id,
      evidence_ref: 'ev_' + label,
      approval_granted: false,
      executable: false,
      result: expected,
    });
}

test('each proposed summary agrees with its own read-only SDK observation', async () => {
  const packet = JSON.parse(readFileSync(
    join(root, 'docs', 'proposals', 'm4-04-readonly-tools', 'examples.json'),
  ));
  const sdk = client();
  const input = (path) => readFileSync(fixture(path));
  const impact = take(await sdk.queryImpact(
    input('narrative-v1/n04-revision-history-v1.json'),
    'shared-observation-change',
  ));
  const coverage = take(await sdk.videoCoverage(
    input('narrative-video-coverage-v1/valid-unresolved.json'),
  ));
  const gaps = coverage.mappings.filter((row) => row.status === 'unresolved');
  assert.deepEqual(gaps.map((row) => row.unit_ref.unit_id), ['S03']);
  assert.equal(coverage.ready_for_planning, false);

  // An independent plan. A prepared review must keep its three outputs together.
  const plan = take(await sdk.planStory(input('story-review-v1/planner-request.json')));
  const proposal = input('consumer-sdk-v1/proposal-response.json');
  const snapshot = input('openfilm/finite-v1/video-trim.json');
  const original = input('story-review-v1/context.json');
  const next = readFileSync(sample('next-target.json'));
  const review = take(await sdk.prepareStoryReview(proposal, snapshot, original));
  const outputs = [review.recordJson, review.compiledOtio, review.bundleJson];
  assert.deepEqual(JSON.parse(Buffer.from(review.recordJson)), review.record);
  const check = async (context) => take(
    await sdk.checkStoryReview(review.bundleJson, proposal, snapshot, context),
  );
  const fresh = await check(original);
  const stale = await check(next);
  assert.deepEqual(fresh.stale_fields, []);
  assert.deepEqual(stale.stale_fields, ['context.target_revision']);
  for (const report of [fresh, stale]) {
    assert.equal(report.executable, false);
    assert.equal(report.approval_granted, false);
  }

  const observed = new Map([
    ['RT-01', { affected_count: impact.affected_variants.length }],
    ['RT-02', { ready: coverage.ready_for_planning, missing_count: gaps.length }],
    ['RT-03', { shot_count: plan.planning.plan.shots.length }],
    ['RT-04', { prepared: outputs.every((bytes) => bytes.length > 0) }],
    ['RT-05', { current: fresh.current }],
    ['RT-06', { current: stale.current }],
  ]);
  const examples = packet.examples;
  assert.equal(packet.stage, 'proposed');
  assert.equal(packet.dispatchable, false);
  assert.equal(examples.length, observed.size);
  assert.deepEqual(examples.map((item) => item.case), [...observed.keys()]);
  for (const item of examples) {
    const expected = observed.get(item.case);
    const reply = item.reply;
    assert.equal(reply.approval_granted, false);
    assert.equal(reply.executable, false);
    assert.equal(sameAnswer(item, reply, expected), true, item.case);
    for (const field of ['executable', 'approval_granted']) {
      assert.equal(sameAnswer(item, { ...reply, [field]: true }, expected), false, field);
    }
    for (const change of [{ status: 'domain_error' }, { version: '2' }, { extra: true }]) {
      assert.equal(sameAnswer(item, { ...reply, ...change }, expected), false, item.case);
    }
    assert.equal(sameAnswer({ ...item, case: 'RT-07' }, reply, expected), false);
    const wrongOp = structuredClone(item);
    const otherName = examples.find((e) => e.call.name !== item.call.name).call.name;
    wrongOp.call.name = otherName;
    wrongOp.reply.name = otherName;
    assert.equal(sameAnswer(wrongOp, wrongOp.reply, expected), false);
    const altered = structuredClone(item);
    altered.call.arguments.extra = true;
    assert.equal(sameAnswer(altered, reply, expected), false, item.case);
    for (const other of examples) {
      if (item === other) continue;
      const copied = { ...reply, evidence_ref: other.reply.evidence_ref };
      assert.equal(sameAnswer(item, copied, expected), false, item.case + ' evidence');
      const renamed = structuredClone(item);
      const selection = other.call.arguments.selection_id;
      renamed.call.arguments.selection_id = selection;
      renamed.reply.selection_id = selection;
      assert.equal(sameAnswer(renamed, renamed.reply, expected), false, item.case + ' selection');
      const label = item.case + ' with the result from ' + other.case;
      const changed = { ...reply, result: other.reply.result };
      assert.equal(sameAnswer(item, changed, expected), false, label);
    }
  }
});

test('a replay keeps both occurrences and leaves the third shot undecided', async (t) => {
  const directory = mkdtempSync(join(tmpdir(), 'storytelling-replay-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const source = sample('railway/selected.json');
  const original = readFileSync(source);
  const input = JSON.parse(original);
  // Reuse the exact source window. The two unit references must remain distinct.
  input.mappings[0].source_range = structuredClone(input.mappings[1].source_range);
  const bytes = Buffer.from(JSON.stringify(input));
  const file = join(directory, 'reused.json');
  writeFileSync(file, bytes, { flag: 'wx', mode: 0o600 });
  const sdk = client();
  const report = take(await sdk.videoCoverage(bytes));
  const native = spawnSync(bridge, ['render-video-coverage', '-'], {
    shell: false, input: bytes, timeout: 15000, encoding: 'utf8',
  });
  assert.ifError(native.error);
  assert.equal(native.status, 0);
  assert.equal(native.stderr, '');
  assert.deepEqual(report, JSON.parse(native.stdout));
  assert.deepEqual(report.mappings, input.mappings);
  assert.deepEqual(report.selected_unit_refs, input.selected_unit_refs);
  assert.equal(report.ready_for_planning, false);
  assert.deepEqual(report.diagnostics, [
    { code: 'video_coverage.unresolved_required', path: '$.mappings[2]' },
  ]);
  const tw = screen(['--zh-tw', '--share', '--coverage', file]);
  for (const id of ['unit-1', 'unit-2']) {
    assert.ok(tw.includes(id + '@1  video-1@1  [1/10, 3/10) s'));
  }
  assert.equal(tw.match(/選到同一段素材/g)?.length, 1);
  assert.ok(tw.includes('unit-2@1 和 unit-1@1 選到同一段素材。'));
  assert.match(tw, /還缺畫面的段落  1\/3/);
  assert.match(tw, /建議先做  請先看看 unit-3@1 這一段缺哪個鏡頭。/);
  assert.doesNotMatch(tw, /月台|車門|雨後|reused\.json|no single verifiable/);
  const en = screen(['--share', '--coverage', file]);
  assert.match(en, /unit-2@1 uses the same source range as unit-1@1/);
  assert.ok(tw.includes('先確認有沒有選好代表鏡頭，再決定要不要補拍。'));
  assert.ok(en.includes('Check the shot selection before scheduling a pickup.'));
  const done = screen(['--zh-tw', '--share', '--coverage', sample('railway/complete.json')]);
  assert.doesNotMatch(done, /再決定要不要補拍|選到同一段素材/);
  const ready = screen(['--share', '--coverage', sample('railway/complete.json')]);
  assert.doesNotMatch(ready, /scheduling a pickup|uses the same source range/);
  assert.deepEqual(readFileSync(file), bytes);
  assert.deepEqual(readFileSync(source), original);
});
