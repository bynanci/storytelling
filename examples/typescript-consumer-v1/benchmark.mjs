// SPDX-License-Identifier: MIT
// Run after a release build. Commands, CPU and input identities accompany the sample.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import os from 'node:os';
import { createReadonlyClientV1 } from './dist/readonly_v1.js';
import { snapshot } from './dist/wire.js';
import { cases, sha, direct, transport, defaultBinary } from './reference.mjs';

const executable = defaultBinary('storytelling', 'release');
const reference = defaultBinary('examples/readonly_reference', 'release');
const build = {
  rustc: '1.89.0',
  bridge: sha(readFileSync(executable)),
  reference: sha(readFileSync(reference)),
};
const machine = {
  os: os.platform(),
  release: os.release(),
  arch: os.arch(),
  cpu: os.cpus()[0]?.model,
  node: process.version,
};
const seed = 108,
  warmups = 5,
  pairs = 30;
const settings = {
  seed,
  warmups,
  pairs,
  timeoutMs: 30000,
  order: 'alternate first path each pair using (seed + inputIndex + iteration) mod 2',
};
const chosen = cases.filter(([op]) =>
  [
    'render_narrative',
    'track_revisions',
    'video_coverage',
    'plan_story',
    'prepare_story_review',
  ].includes(op),
);
const inputs = chosen.map(([op, , args]) => ({
  op,
  buffers: args.map((b) => ({ sha256: sha(b), bytes: b.length })),
}));
const { client } = createReadonlyClientV1({ executable, timeoutMs: settings.timeoutMs });
const measurements = [];
const hashValue = (v) => sha(JSON.stringify(v));
function summary(values) {
  const a = [...values].sort((x, y) => x - y);
  const n = a.length;
  if (!n) return { n };
  const mid = Math.floor(n / 2);
  return {
    n,
    min: a[0],
    median: n % 2 ? a[mid] : (a[mid - 1] + a[mid]) / 2,
    p95: a[Math.ceil(0.95 * n) - 1],
    max: a[n - 1],
  };
}
for (const [index, [op, method, args]] of chosen.entries()) {
  const expected = direct(reference, op).value;
  assert.deepEqual(await transport(client, method, args), expected);
  const hash = hashValue(expected);
  const raw = [];
  for (let iteration = 0; iteration < warmups + pairs; iteration++) {
    const first = (seed + index + iteration) % 2 === 0;
    const row = { iteration, warmup: iteration < warmups, first: first ? 'rust' : 'node' };
    try {
      const start = performance.now();
      const framed = snapshot(op, 'bench', args);
      row.copyMs = performance.now() - start;
      assert.ok(framed.bytes.length > 0);
      for (const path of first ? ['rust', 'node'] : ['node', 'rust']) {
        const at = performance.now();
        if (path === 'rust') {
          const r = direct(reference, op);
          row.rustProcessMs = performance.now() - at;
          row.backendMs = r.elapsed_ns / 1e6;
          assert.equal(hashValue(r.value), hash);
        } else {
          const value = await transport(client, method, args);
          row.endToEndMs = performance.now() - at;
          assert.equal(hashValue(value), hash);
        }
      }
      row.success = true;
    } catch (e) {
      row.success = false;
      row.failure = e.message === 'client.timeout' ? 'timeout' : 'error or result mismatch';
      process.exitCode = 1;
    }
    raw.push(row);
  }
  const ok = raw.filter((r) => r.success && !r.warmup);
  const stats = Object.fromEntries(
    ['backendMs', 'copyMs', 'rustProcessMs', 'endToEndMs'].map((key) => [
      key,
      summary(ok.map((r) => r[key])),
    ]),
  );
  measurements.push({
    op,
    resultSha256: hash,
    failures: raw.filter((r) => !r.success).length,
    timeouts: raw.filter((r) => r.failure === 'timeout').length,
    stats,
    raw,
  });
}
console.log(
  JSON.stringify(
    {
      machine,
      build,
      settings,
      inputs,
      measurements,
      memory: {
        method: 'process.resourceUsage().maxRSS in KiB, entire Node measurement process',
        nodeKiB: process.resourceUsage().maxRSS,
        childKiB: null,
      },
    },
    null,
    2,
  ),
);
