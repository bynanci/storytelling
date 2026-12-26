// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict';
import test from 'node:test';
import { EventEmitter, getEventListeners } from 'node:events';
import { PassThrough, Writable } from 'node:stream';
import cp from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createReadonlyClientV1 } from '../dist/readonly_v1.js';

const fixture = (name) =>
  readFileSync(
    new URL('../../../docs/proposals/m4-02-readonly-transport/examples/' + name, import.meta.url),
  );
const describe = fixture('proposed-describe.response.bin');
export function frame(h, ...buffers) {
  const header = Buffer.isBuffer(h) ? h : Buffer.from(JSON.stringify(h));
  const prefix = Buffer.alloc(8);
  prefix.write('STRO');
  prefix.writeUInt32BE(header.length, 4);
  return Buffer.concat([prefix, header, ...buffers]);
}
function unpack(raw) {
  const count = raw.readUInt32BE(4);
  return [JSON.parse(raw.subarray(8, 8 + count)), raw.subarray(8 + count)];
}
function response(id, edit = () => {}) {
  const [h, data] = unpack(describe);
  h.request_id = id;
  const v = JSON.parse(data);
  edit(h, v);
  const b = Buffer.from(JSON.stringify(v));
  h.buffers[0].byte_length = b.length;
  return frame(h, b);
}
const tick = () => new Promise((r) => setImmediate(r));
function harness(t, options = {}) {
  let spawnCount = 0,
    child,
    invocation;
  const signals = [];
  t.mock.method(cp, 'spawn', (...args) => {
    spawnCount++;
    invocation = args;
    const p = (child = new EventEmitter());
    p.stdout = new PassThrough();
    p.stderr = new PassThrough();
    p.pid = 42;
    p.input = [];
    p.stdin = new Writable({
      write(bytes, _, cb) {
        p.input.push(Buffer.from(bytes));
        if (options.epipe) cb(Object.assign(new Error('private'), { code: 'EPIPE' }));
        else if (!options.hold) cb();
      },
    });
    p.kill = (sig) => {
      signals.push(sig);
      if (!options.stuck) queueMicrotask(() => p.finish(null, sig));
      return true;
    };
    p.finish = (code = 0, signal = null) => {
      if (p.done) return;
      p.done = true;
      p.stdout.end();
      p.stderr.end();
      p.emit('exit', code, signal);
      setImmediate(() => p.emit('close', code, signal));
    };
    return p;
  });
  const made = createReadonlyClientV1({
    executable: process.execPath,
    timeoutMs: options.timeoutMs ?? 5000,
  });
  assert.equal(made.ok, true);
  return {
    client: made.client,
    spawned: () => spawnCount,
    child: () => child,
    args: () => invocation,
    signals,
    header: () => unpack(Buffer.concat(child.input))[0],
    respond(bytes, exit = 0) {
      child.stdout.write(bytes);
      child.finish(exit);
    },
  };
}
function clientError(r, code, cleanup) {
  assert.equal(r.ok, false);
  assert.equal(r.error.layer, 'client');
  assert.equal(r.error.code, 'client.' + code);
  if (cleanup) assert.equal(r.error.cleanup, cleanup);
  assert.ok(!JSON.stringify(r).includes('private'));
}

test('absolute options, detached or shared bytes, invalid Unicode and oversized input never spawn', async (t) => {
  const h = harness(t);
  for (const opts of [
    { executable: 'relative' },
    { executable: process.execPath, timeoutMs: 0 },
    { executable: process.execPath, timeoutMs: 120001 },
    { executable: process.execPath, timeoutMs: 1.5 },
    { executable: process.execPath, env: {} },
    { executable: process.execPath + '\0' },
    null,
  ]) {
    clientError(createReadonlyClientV1(opts), 'invalid_options', 'not_started');
  }
  const detached = new Uint8Array(3);
  structuredClone(detached.buffer, { transfer: [detached.buffer] });
  for (const bytes of [
    detached,
    new Uint8Array(new SharedArrayBuffer(2)),
    new Uint16Array(2),
    {},
    null,
  ]) {
    clientError(await h.client.validatePlan(bytes), 'invalid_input', 'not_started');
  }
  clientError(
    await h.client.queryImpact(new Uint8Array(), '\ud800'),
    'invalid_input',
    'not_started',
  );
  clientError(
    await h.client.queryImpact(new Uint8Array(), 'x'.repeat(16_385)),
    'request_limit_exceeded',
    'not_started',
  );
  clientError(
    await h.client.validatePlan(new Uint8Array(16_777_216)),
    'request_limit_exceeded',
    'not_started',
  );
  clientError(await h.client.describe({ signal: 'bad' }), 'invalid_options', 'not_started');
  clientError(await h.client.describe({ signal: AbortSignal.abort() }), 'aborted', 'not_started');
  assert.equal(h.spawned(), 0);
});

test('fixed command and minimal environment, busy calls do not queue, close commits once', async (t) => {
  const h = harness(t);
  const ac = new AbortController();
  let settled = 0;
  const pending = h.client.describe({ signal: ac.signal }).then((x) => {
    settled++;
    return x;
  });
  assert.equal(h.spawned(), 1);
  const [exe, argv, options] = h.args();
  assert.equal(exe, process.execPath);
  assert.deepEqual(argv, ['sdk-readonly-v1']);
  assert.equal(options.shell, false);
  assert.equal(options.cwd, undefined);
  assert.deepEqual(
    Object.keys(options.env),
    process.platform === 'win32' && process.env.SystemRoot ? ['SystemRoot'] : [],
  );
  clientError(await h.client.describe(), 'busy', 'not_started');
  assert.equal(h.spawned(), 1);
  const output = response(h.header().request_id, (_, v) => {
    v.package_version = 'some-stack-v5';
  });
  h.child().stdout.end(output);
  await tick();
  assert.equal(settled, 0);
  h.child().finish();
  const result = await pending;
  assert.equal(settled, 1);
  assert.equal(result.ok, true);
  assert.equal(result.value.package_version, 'some-stack-v5');
  assert.equal(getEventListeners(ac.signal, 'abort').length, 0);
  assert.equal(h.spawned(), 1);
});

test('reject a valid-looking frame after nonzero exit or private stderr', async (t) => {
  const h = harness(t);
  const p = h.client.describe();
  h.respond(response(h.header().request_id), 2);
  clientError(await p, 'process_failed', 'observed_exit');
  const q = h.client.describe();
  h.child().stderr.write('private:/path');
  h.child().finish();
  clientError(await q, 'invalid_response', 'observed_exit');
  assert.equal(h.spawned(), 2);
});

test('malformed output, unsafe numbers, duplicate keys, wrong version and association fail closed', async (t) => {
  const h = harness(t);
  const bad = [
    () => Buffer.from('private'),
    () => fixture('invalid-association.response.bin'),
    (id) => Buffer.concat([response(id), Buffer.from('\n')]),
    (id) => response(id).subarray(0, -1),
    (id) =>
      response(id, (h) => {
        h.view = 'capabilities_v2';
      }),
    (id) =>
      response(id, (h) => {
        h.wire_version = 2;
      }),
    (id) =>
      response(id, (h) => {
        h.facade_version = 2;
      }),
    (id) =>
      response(id, (h) => {
        h.operation = 'plan_story';
      }),
    (id) =>
      response(id, (h) => {
        h.extra = true;
      }),
    (id) =>
      response(id, (_, v) => {
        v.operations.reverse();
      }),
    (id) =>
      response(id, (_, v) => {
        v.executable = true;
      }),
    (id) =>
      response(id, (_, v) => {
        v.limits.stderr_bytes = '65536';
      }),
    (id) =>
      response(id, (_, v) => {
        v.limits.stderr_bytes = 9007199254740992;
      }),
    (id) =>
      response(id, (_, v) => {
        v.package_version = '\ud800';
      }),
    ...['"wire_version":1,"wire_\\u0076ersion":1', '"wire_version":1e0', '"wire_version":1.0'].map(
      (badVersion) => (id) => {
        const [head, body] = unpack(response(id));
        return frame(
          Buffer.from(JSON.stringify(head).replace('"wire_version":1', badVersion)),
          body,
        );
      },
    ),
    (id) => {
      const [head, body] = unpack(response(id));
      const b = Buffer.from(body.toString().replace('65536', '65536.0'));
      head.buffers[0].byte_length = b.length;
      return frame(head, b);
    },
    (id) => {
      const [head, body] = unpack(response(id));
      const b = Buffer.from(body.toString().replace('"limits":', '"limits":{},"limits":'));
      head.buffers[0].byte_length = b.length;
      return frame(head, b);
    },
  ];
  for (const invalid of bad) {
    const p = h.client.describe();
    h.respond(invalid(h.header().request_id));
    clientError(await p, 'invalid_response');
  }
  assert.equal(h.spawned(), bad.length);
});

for (const phase of ['writing', 'reading', 'before-exit']) {
  test('abort during ' + phase + ' discards uncommitted data and removes listeners', async (t) => {
    const h = harness(t, { hold: phase === 'writing' });
    const ac = new AbortController();
    const p = h.client.describe({ signal: ac.signal });
    assert.equal(h.spawned(), 1);
    if (phase !== 'writing') {
      const bytes = response(h.header().request_id);
      h.child().stdout.write(phase === 'reading' ? bytes.subarray(0, 17) : bytes);
      await tick();
    }
    ac.abort();
    clientError(await p, 'aborted', 'observed_exit');
    assert.equal(h.signals[0], 'SIGTERM');
    assert.equal(h.spawned(), 1);
    assert.equal(getEventListeners(ac.signal, 'abort').length, 0);
  });
}
test('timeout covers exit wait; unconfirmed child keeps the client locked until exit', async (t) => {
  const h = harness(t, { timeoutMs: 50, stuck: true });
  const p = h.client.describe();
  h.child().stdout.end(response(h.header().request_id));
  clientError(await p, 'timeout', 'unconfirmed');
  assert.deepEqual(h.signals, ['SIGTERM', 'SIGKILL']);
  clientError(await h.client.describe(), 'busy');
  h.child().finish();
  await tick();
  const next = h.client.describe();
  assert.equal(h.spawned(), 2);
  h.respond(response(h.header().request_id));
  assert.equal((await next).ok, true);
});
test('response overflow stops this child, with no public bytes or retry', async (t) => {
  const h = harness(t);
  const p = h.client.describe();
  // Isolate aggregate overflow from the independent invalid-prefix check.
  const chunk = Buffer.alloc(1 << 20);
  chunk.write('STRO');
  chunk.writeUInt32BE(2, 4);
  chunk.write('{}', 8);
  for (let i = 0; i < 65; i++) h.child().stdout.write(chunk);
  clientError(await p, 'response_limit_exceeded', 'observed_exit');
  assert.equal(h.spawned(), 1);
});
test('early validation frame survives EPIPE but other outcomes cannot succeed', async (t) => {
  const h = harness(t, { epipe: true });
  const header = JSON.parse(fixture('proposed-version-error.response.header.json'));
  const p = h.client.describe();
  await tick();
  h.respond(frame(header));
  const e = (await p).error;
  assert.equal(e.layer, 'transport');
  assert.equal(e.code, 'transport.unsupported_wire_version');
  const q = h.client.describe();
  await tick();
  h.respond(response(h.header().request_id));
  clientError(await q, 'process_failed');
  const r = h.client.describe();
  await tick();
  h.respond(Buffer.alloc(0));
  clientError(await r, 'process_failed');
});

test('exact and one-over header and aggregate byte budgets run before copying', async (t) => {
  const h = harness(t);
  const original = h.client.queryImpact(Buffer.alloc(0), 'x');
  const n = Buffer.concat(h.child().input).readUInt32BE(4);
  h.child().finish(2);
  clientError(await original, 'process_failed');
  for (const add of [-1, 0, 1]) {
    const p = h.client.queryImpact(Buffer.alloc(0), 'x'.repeat(1 + 16384 - n + add));
    if (add === 1) {
      clientError(await p, 'request_limit_exceeded', 'not_started');
      continue;
    }
    const raw = Buffer.concat(h.child().input);
    assert.equal(raw.readUInt32BE(4), 16384 + add);
    h.child().finish(2);
    clientError(await p, 'process_failed');
  }
  const estimate = h.client.validatePlan(Buffer.alloc(10_000_000));
  const headerLength = Buffer.concat(h.child().input).readUInt32BE(4);
  h.child().finish(2);
  clientError(await estimate, 'process_failed');
  for (const add of [-1, 0, 1]) {
    const p = h.client.validatePlan(Buffer.alloc(16_777_216 - 8 - headerLength + add));
    if (add === 1) {
      clientError(await p, 'request_limit_exceeded', 'not_started');
      continue;
    }
    assert.equal(
      h.child().input.reduce((n, c) => n + c.length, 0),
      16_777_216 + add,
    );
    h.child().finish(2);
    clientError(await p, 'process_failed');
  }
  assert.equal(h.spawned(), 6);
});
test('bad stderr, one-over response headers and incomplete stdin cannot publish results', async (t) => {
  const h = harness(t, { hold: true });
  const p = h.client.describe();
  h.child().stderr.write(Buffer.alloc(65_537));
  h.child().finish();
  clientError(await p, 'invalid_response');
  const q = h.client.describe();
  h.respond(frame(Buffer.alloc(16_385)));
  clientError(await q, 'response_limit_exceeded');
  const r = h.client.describe();
  h.respond(response(h.header().request_id));
  clientError(await r, 'process_failed');
});
test('no domain promotion or mismatched detail header', async (t) => {
  const h = harness(t);
  const base = {
    protocol: 'storytelling.readonly',
    wire_version: 1,
    facade_version: 1,
    operation: 'video_coverage',
    status: 'domain_error',
    buffers: [],
    domain_error: {
      code: 'video_coverage.invalid_shape',
      path: null,
      details_encoding_error: null,
    },
  };
  const raw = Buffer.from(
    '{"code":"video_coverage.invalid_shape","unknownEvidence":{"verbatim":true}}',
  );
  for (const variant of [
    'valid',
    'null',
    'encoding',
    'wrong-path',
    'wrong-code',
    'extra-view',
    'duplicate-detail',
  ]) {
    const p = h.client.videoCoverage(Buffer.from('{}'));
    const fields = structuredClone(base);
    fields.request_id = h.header().request_id;
    let detail = raw;
    if (variant === 'wrong-path') fields.domain_error.path = '$';
    if (variant === 'wrong-code') fields.domain_error.code = 'other';
    if (variant === 'extra-view') fields.view = 'video_coverage_v1';
    if (variant === 'duplicate-detail')
      detail = Buffer.from('{"code":"video_coverage.invalid_shape","path":null,"path":null}');
    if (variant === 'null')
      detail = Buffer.from('{"code":"video_coverage.invalid_shape","path":null}');
    if (variant === 'encoding') {
      fields.domain_error.details_encoding_error = 'sdk.error_details_encoding_failed';
      detail = Buffer.alloc(0);
    } else fields.buffers = [{ name: 'source_details_json', byte_length: detail.length }];
    h.respond(frame(fields, detail));
    const result = await p;
    if (!['valid', 'null', 'encoding'].includes(variant)) {
      clientError(result, 'invalid_response');
      continue;
    }
    assert.equal(result.error.layer, 'domain');
    assert.equal(result.error.path, null);
    if (variant === 'encoding') assert.equal(result.error.sourceDetailsJson, null);
    else assert.deepEqual(Buffer.from(result.error.sourceDetailsJson), detail);
  }
});
test('malformed prefix can be rejected while a child holds stdout open', async (t) => {
  const h = harness(t, { timeoutMs: 500 });
  const p = h.client.describe();
  h.child().stdout.write(Buffer.from('NOTSTRO!'));
  clientError(await p, 'invalid_response', 'observed_exit');
  assert.deepEqual(h.signals, ['SIGTERM']);
});
test('fully framed output still needs an explicit exit event before unlocking', async (t) => {
  const h = harness(t);
  const p = h.client.describe();
  h.child().stdout.end(response(h.header().request_id));
  await tick();
  h.child().emit('close', 0, null);
  const r = await p;
  clientError(r, 'process_failed');
});

test('parent credentials and request metacharacters never become launch settings', async (t) => {
  const h = harness(t);
  const saved = [process.env.HOST_TOKEN, process.env.MODEL_KEY];
  try {
    process.env.HOST_TOKEN = 'fake-host-only';
    process.env.MODEL_KEY = 'fake-model-only';
    const input = Buffer.from('{"id":"$HOME >& something | ignored ; &"}');
    const id = '$(private) && echo example';
    const q = h.client.queryImpact(input, id);
    const [app, args, opts] = h.args();
    assert.equal(app, process.execPath);
    assert.deepEqual(args, ['sdk-readonly-v1']);
    assert.equal(opts.shell, false);
    assert.equal(opts.cwd, undefined);
    assert.ok(!('HOST_TOKEN' in opts.env));
    assert.ok(!('MODEL_KEY' in opts.env));
    const [head, bytes] = unpack(Buffer.concat(h.child().input));
    assert.deepEqual(bytes, input);
    assert.equal(head.params.change_id, id);
    h.child().finish(1);
    clientError(await q, 'process_failed');
  } finally {
    for (const [index, key] of ['HOST_TOKEN', 'MODEL_KEY'].entries()) {
      if (saved[index] === undefined) delete process.env[key];
      else process.env[key] = saved[index];
    }
  }
});
test('a split header and correlation survive chunk boundaries', async (t) => {
  const h = harness(t);
  const p = h.client.describe();
  const resp = response(h.header().request_id);
  for (const b of resp) h.child().stdout.write(Buffer.from([b]));
  h.child().finish();
  assert.equal((await p).ok, true);
  for (const edit of [
    (h) => (h.request_id = 'foreign'),
    (h) => (h.request_id = null),
    (h) => (h.buffers[0].name = 'record_json'),
    (h) => h.buffers.push({ ...h.buffers[0] }),
  ]) {
    const q = h.client.describe();
    h.respond(response(h.header().request_id, edit));
    clientError(await q, 'invalid_response');
  }
});
