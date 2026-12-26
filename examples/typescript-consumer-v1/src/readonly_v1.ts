// SPDX-License-Identifier: MIT
// One local child per call. No CLI prose, retries, shell or caller-defined argv.
import cp from 'node:child_process';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { object, limits } from './schema.js';
import type { Operation } from './schema.js';
import { decode, permitsBrokenPipe, snapshot, OutputLimit } from './wire.js';
import type { Request } from './wire.js';
import { scalar } from './strict.js';
import type {
  CallOptionsV1,
  CallResultV1,
  CleanupV1,
  ClientConfigV1,
  ClientFailureV1,
  ReadonlyClientV1,
} from './views.js';
export type * from './views.js';

type Code = ClientFailureV1['code'];
function error(operation: Operation | null, code: Code, cleanup: CleanupV1 = 'not_started') {
  return { ok: false, error: { layer: 'client', operation, code, cleanup } } as const;
}
const now = () => performance.now();
function expired(signal: AbortSignal | undefined, until: number): Code | undefined {
  if (signal?.aborted) return 'client.aborted';
  if (now() >= until) return 'client.timeout';
  return undefined;
}

function run(
  req: Request,
  executable: string,
  until: number,
  signal: AbortSignal | undefined,
  unlock: () => void,
): Promise<CallResultV1<unknown>> {
  return new Promise((resolve) => {
    let child: cp.ChildProcessWithoutNullStreams;
    try {
      const env: NodeJS.ProcessEnv = {};
      if (process.platform === 'win32' && process.env.SystemRoot)
        env.SystemRoot = process.env.SystemRoot;
      child = cp.spawn(executable, ['sdk-readonly-v1'], {
        shell: false,
        env,
        stdio: ['pipe', 'pipe', 'pipe'],
        windowsHide: true,
      });
    } catch {
      unlock();
      resolve(error(req.op, 'client.spawn_failed'));
      return;
    }
    let settled = false,
      exited = false,
      ended = false,
      written = false,
      brokenPipe = false;
    let failure: Code | undefined;
    let force: NodeJS.Timeout | undefined, cleanup: NodeJS.Timeout | undefined;
    const chunks: Buffer[] = [];
    const prefix = Buffer.alloc(8);
    let received = 0;
    const abort = () => stop('client.aborted');
    const timer = setTimeout(() => stop('client.timeout'), Math.max(1, Math.ceil(until - now())));
    function finish(result: CallResultV1<unknown>, release = true) {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      clearTimeout(force);
      clearTimeout(cleanup);
      signal?.removeEventListener('abort', abort);
      chunks.length = 0;
      if (release) unlock();
      resolve(result);
    }
    function terminate(sig: NodeJS.Signals) {
      try {
        child.kill(sig);
      } catch {
        /* lack of observed exit is reported below */
      }
    }
    function stop(code: Code) {
      if (settled || failure) return;
      failure = expired(signal, until) ?? code;
      clearTimeout(timer);
      child.stdin.destroy();
      chunks.length = 0;
      if (exited) {
        finish(error(req.op, failure, 'observed_exit'));
        return;
      }
      force = setTimeout(() => {
        if (!exited) terminate('SIGKILL');
      }, 250);
      cleanup = setTimeout(() => {
        if (exited) {
          finish(error(req.op, failure!, 'observed_exit'));
          return;
        }
        // A later exit event releases this instance. Never queue another call.
        finish(error(req.op, failure!, 'unconfirmed'), false);
      }, 1000);
      terminate('SIGTERM');
    }
    function onExit() {
      if (exited) return;
      exited = true;
      if (settled) {
        unlock();
        return;
      }
      if (failure) finish(error(req.op, failure, 'observed_exit'));
    }
    child.once('exit', onExit);
    child.on('error', () => {
      if (child.pid === undefined)
        finish(error(req.op, expired(signal, until) ?? 'client.spawn_failed'));
      else stop('client.process_failed');
    });
    child.stdout.on('data', (chunk: Buffer) => {
      if (settled || failure) return;
      const previous = received;
      received += chunk.length;
      if (received > limits.response_frame_bytes) {
        stop('client.response_limit_exceeded');
        return;
      }
      if (previous < prefix.length) {
        chunk.copy(prefix, previous, 0, Math.min(prefix.length - previous, chunk.length));
        if (received >= prefix.length) {
          const n = prefix.readUInt32BE(4);
          if (prefix.readUInt32BE(0) !== 0x5354524f || n === 0) {
            // STRO
            stop(brokenPipe ? 'client.process_failed' : 'client.invalid_response');
            return;
          }
          if (n > limits.header_bytes) {
            stop('client.response_limit_exceeded');
            return;
          }
        }
      }
      chunks.push(chunk);
    });
    child.stdout.once('end', () => {
      ended = true;
    });
    child.stderr.on('data', () => stop('client.invalid_response'));
    child.stdout.on('error', () => stop('client.process_failed'));
    child.stderr.on('error', () => stop('client.process_failed'));
    child.stdin.on('finish', () => {
      written = true;
    });
    child.stdin.on('error', (err: NodeJS.ErrnoException) => {
      if (err.code === 'EPIPE') brokenPipe = true;
      else stop('client.process_failed');
    });
    child.once('close', (exitCode, exitSignal) => {
      if (settled) return;
      if (!exited) {
        stop('client.process_failed');
        return;
      }
      const reason = expired(signal, until);
      if (reason) {
        stop(reason);
        return;
      }
      if (exitCode !== 0 || exitSignal != null) {
        stop('client.process_failed');
        return;
      }
      if (!ended) {
        stop('client.invalid_response');
        return;
      }
      let result: CallResultV1<unknown>;
      try {
        result = decode(Buffer.concat(chunks, received), req);
      } catch (e) {
        stop(
          brokenPipe
            ? 'client.process_failed'
            : e instanceof OutputLimit
              ? 'client.response_limit_exceeded'
              : 'client.invalid_response',
        );
        return;
      }
      if ((brokenPipe || !written) && !permitsBrokenPipe(result)) {
        stop('client.process_failed');
        return;
      }
      const late = expired(signal, until);
      if (late) stop(late);
      else finish(result);
    });
    signal?.addEventListener('abort', abort, { once: true });
    const reason = expired(signal, until);
    if (reason) {
      stop(reason);
      return;
    }
    try {
      child.stdin.end(req.bytes);
    } catch {
      stop('client.process_failed');
    }
  });
}

export function createReadonlyClientV1(
  config: ClientConfigV1,
):
  | { readonly ok: true; readonly client: ReadonlyClientV1 }
  | { readonly ok: false; readonly error: ClientFailureV1 } {
  if (!object(config) || Object.keys(config).some((k) => !['executable', 'timeoutMs'].includes(k)))
    return error(null, 'client.invalid_options');
  const executable = config.executable,
    timeout = config.timeoutMs === undefined ? 30000 : config.timeoutMs;
  if (
    typeof executable !== 'string' ||
    !path.isAbsolute(executable) ||
    (process.platform === 'win32' && !/^[a-z]:[\\/]/i.test(executable)) ||
    executable.includes('\0') ||
    !scalar(executable) ||
    !Number.isInteger(timeout) ||
    timeout < 1 ||
    timeout > 120000
  )
    return error(null, 'client.invalid_options');
  let busy = false,
    serial = 0;
  async function call<T>(
    op: Operation,
    inputs: Uint8Array[],
    options: CallOptionsV1 = {},
    changeId?: string,
  ): Promise<CallResultV1<T>> {
    const until = now() + timeout;
    if (
      !object(options) ||
      Object.keys(options).some((k) => k !== 'signal') ||
      (options.signal !== undefined && !(options.signal instanceof AbortSignal))
    )
      return error(op, 'client.invalid_options');
    const signal = options.signal;
    if (signal?.aborted) return error(op, 'client.aborted');
    if (busy) return error(op, 'client.busy');
    const req = snapshot(op, 'local-' + String(++serial), inputs, changeId);
    if (typeof req === 'string') return error(op, req);
    const reason = expired(signal, until);
    if (reason) return error(op, reason);
    busy = true;
    return run(req, executable, until, signal, () => {
      busy = false;
    }) as Promise<CallResultV1<T>>;
  }
  const client: ReadonlyClientV1 = {
    describe: (opts) => call('describe', [], opts),
    validatePlan: (b, opts) => call('validate_plan', [b], opts),
    renderNarrative: (b, opts) => call('render_narrative', [b], opts),
    trackRevisions: (b, opts) => call('track_revisions', [b], opts),
    queryImpact: (b, id, opts) => call('query_impact', [b], opts, id),
    videoCoverage: (b, opts) => call('video_coverage', [b], opts),
    planStory: (b, opts) => call('plan_story', [b], opts),
    prepareStoryReview: (p, s, c, opts) => call('prepare_story_review', [p, s, c], opts),
    checkStoryReview: (b, p, s, c, opts) => call('check_story_review', [b, p, s, c], opts),
  };
  return { ok: true, client: Object.freeze(client) };
}
