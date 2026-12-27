// SPDX-License-Identifier: MIT
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  copyFileSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createReadonlyClientV1 } from '../dist/readonly_v1.js';
import { cases, direct, transport, defaultBinary, sha } from '../reference.mjs';
import { snapshot } from '../dist/wire.js';
import { spawnSync } from 'node:child_process';

test('eight complete public values equal direct SDK results without filesystem effects', async () => {
  const bridge = process.env.STORYTELLING_BIN ?? defaultBinary('storytelling');
  const reference =
    process.env.STORYTELLING_REFERENCE ?? defaultBinary('examples/readonly_reference');
  const root = mkdtempSync(join(tmpdir(), 'storytelling-synthetic-'));
  const localName = 'bridge & check (synthetic)' + (process.platform === 'win32' ? '.exe' : '');
  const local = join(root, localName);
  const sentinels = ['source.json', 'catalog.json', 'project.json', 'sibling.txt'];
  const marker = join(root, 'unchanged.txt');
  writeFileSync(marker, 'stable synthetic content');
  const old = process.cwd();
  try {
    copyFileSync(bridge, local);
    for (const file of sentinels) writeFileSync(join(root, file), 'synthetic ' + file);
    const { client } = createReadonlyClientV1({ executable: local });
    process.chdir(root);
    assert.equal(cases.length, 8);
    for (const [op, method, args] of cases) {
      const before = args.map(sha);
      const ref = direct(reference, op);
      const result = await transport(client, method, args);
      assert.deepEqual(result, ref.value, op);
      assert.deepEqual(args.map(sha), before, op);
    }
    const request = snapshot('describe', 'example-01', []);
    const bytes = (name) =>
      readFileSync(
        new URL(
          '../../../docs/proposals/m4-02-readonly-transport/examples/' + name,
          import.meta.url,
        ),
      );
    assert.deepEqual(request.bytes, bytes('valid-describe.request.bin'));
    const env = process.platform === 'win32' ? { SystemRoot: process.env.SystemRoot } : {};
    const raw = spawnSync(bridge, ['sdk-readonly-v1'], {
      input: request.bytes,
      env,
      shell: false,
      timeout: 10000,
    });
    assert.equal(raw.status, 0);
    assert.equal(raw.stderr.length, 0);
    assert.deepEqual(raw.stdout, bytes('proposed-describe.response.bin'));
    assert.deepEqual(readdirSync(root).sort(), ['unchanged.txt', localName, ...sentinels].sort());
    for (const file of sentinels)
      assert.equal(readFileSync(join(root, file), 'utf8'), 'synthetic ' + file);
    assert.equal(sha(readFileSync(local)), sha(readFileSync(bridge)));
    assert.equal(readFileSync(marker, 'utf8'), 'stable synthetic content');
  } finally {
    process.chdir(old);
    rmSync(root, { recursive: true, force: true });
  }
});

test('the eleven data sources keep their accepted Git byte identities', () => {
  const read = (p) => readFileSync(new URL('../../../' + p, import.meta.url));
  const inventory = JSON.parse(read('docs/proposals/m4-02-readonly-transport/cases.json'));
  const frozen = inventory.sources.filter((s) => !s.path.endsWith('.rs'));
  assert.equal(frozen.length, 11);
  for (const f of frozen) {
    const source = read(f.path);
    assert.equal(source.length, f.bytes, f.path);
    assert.equal(sha(source), f.sha256, f.path);
  }
});
