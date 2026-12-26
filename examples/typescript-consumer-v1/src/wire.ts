// SPDX-License-Identifier: MIT
import { types } from 'node:util';
import { checks, exact, limits, object, roles, views } from './schema.js';
import type { Operation, Obj } from './schema.js';
import { insist, parseJson, scalar } from './strict.js';
import type { CallResultV1, DomainFailureV1, TransportFailureV1 } from './views.js';

const protocol = 'storytelling.readonly';
type Invalid = 'client.invalid_input' | 'client.request_limit_exceeded';
export type Request = { id: string; op: Operation; bytes: Buffer };
const invalid: Invalid = 'client.invalid_input',
  over: Invalid = 'client.request_limit_exceeded';
export function snapshot(
  op: Operation,
  id: string,
  inputs: Uint8Array[],
  changeId?: string,
): Request | Invalid {
  if (op === 'query_impact' && typeof changeId !== 'string') return invalid;
  if (changeId !== undefined && !scalar(changeId)) return invalid;
  // Read intrinsic typed-array metadata before allocating or copying any source.
  const arrays: Uint8Array[] = [];
  try {
    for (const data of inputs) {
      if (!types.isUint8Array(data)) return invalid;
      const proto = Object.getPrototypeOf(Uint8Array.prototype);
      const buffer = Reflect.get(proto, 'buffer', data);
      if (types.isSharedArrayBuffer(buffer)) return invalid;
      const offset = Reflect.get(proto, 'byteOffset', data);
      const length = Reflect.get(proto, 'byteLength', data);
      arrays.push(new Uint8Array(buffer, offset, length)); // fails for detached input
    }
  } catch {
    return invalid;
  }
  if (changeId !== undefined && changeId.length > limits.header_bytes) return over;
  const params = op === 'query_impact' ? { change_id: changeId } : {};
  const buffers = arrays.map((b, i) => ({ name: roles[op][i], byte_length: b.byteLength }));
  const header = Buffer.from(
    JSON.stringify({
      protocol,
      wire_version: 1,
      facade_version: 1,
      request_id: id,
      operation: op,
      params,
      buffers,
    }),
  );
  const size = arrays.reduce((n, b) => n + b.byteLength, 8 + header.length);
  if (header.length > limits.header_bytes || size > limits.request_frame_bytes) return over;
  const bytes = Buffer.allocUnsafe(size);
  bytes.write('STRO');
  bytes.writeUInt32BE(header.length, 4);
  bytes.set(header, 8);
  let start = 8 + header.length;
  for (const input of arrays) {
    bytes.set(input, start);
    start += input.length;
  }
  return { id, op, bytes };
}

const early = new Map<string, readonly (string | null)[]>([
  ['transport.invalid_frame', [null]],
  ['transport.header_too_large', [null]],
  ['transport.invalid_header', [null, '$.params']],
  ['transport.unsupported_wire_version', ['$.wire_version']],
  ['transport.unsupported_facade_version', ['$.facade_version']],
  ['transport.unsupported_operation', ['$.operation']],
  ['transport.invalid_buffers', ['$.buffers']],
  ['transport.input_limit_exceeded', [null]],
]);
const common = [
  'protocol',
  'wire_version',
  'facade_version',
  'request_id',
  'operation',
  'status',
  'buffers',
];
export class OutputLimit extends Error {}
function parts(data: Buffer, offset: number, h: Obj, names: string[]): Buffer[] {
  const descriptors = h.buffers;
  insist(Array.isArray(descriptors) && descriptors.length === names.length);
  const result = names.map((name, i) => {
    const d: unknown = descriptors[i];
    exact(d, ['name', 'byte_length']);
    insist(
      d.name === name &&
        typeof d.byte_length === 'number' &&
        Number.isSafeInteger(d.byte_length) &&
        d.byte_length > 0 &&
        d.byte_length <= 4294967295,
    );
    const end = offset + d.byte_length;
    if (end > limits.response_frame_bytes) throw new OutputLimit();
    insist(end <= data.length);
    const part = data.subarray(offset, end);
    offset = end;
    return part;
  });
  insist(offset === data.length);
  return result;
}
const wrapper = Buffer.from('{"ok":true,"planning":');
export function decode(data: Buffer, req: Request): CallResultV1<unknown> {
  const op = req.op;
  insist(data.length >= 8 && data.subarray(0, 4).equals(Buffer.from('STRO')));
  const n = data.readUInt32BE(4);
  if (n > limits.header_bytes) throw new OutputLimit();
  const offset = 8 + n;
  insist(n > 0 && offset <= data.length);
  const h = parseJson(data.subarray(8, offset), 8);
  insist(object(h) && h.protocol === protocol && h.wire_version === 1 && h.facade_version === 1);
  const tied = h.request_id === req.id && h.operation === op;
  if (h.status === 'transport_error') {
    exact(h, [...common, 'error']);
    parts(data, offset, h, []);
    const e = h.error;
    exact(e, ['code', 'path']);
    insist(typeof e.code === 'string' && (typeof e.path === 'string' || e.path === null));
    const paths = early.get(e.code);
    if (paths) {
      insist(paths.includes(e.path) && h.request_id === null && h.operation === null);
    } else {
      insist(
        tied &&
          e.path === null &&
          ['transport.output_limit_exceeded', 'transport.encoding_failed'].includes(e.code),
      );
    }
    return {
      ok: false,
      error: {
        layer: 'transport',
        operation: op,
        code: e.code as TransportFailureV1['code'],
        path: e.path,
      },
    };
  }
  insist(tied);
  if (h.status === 'domain_error') {
    insist(op !== 'describe');
    exact(h, [...common, 'domain_error']);
    const e = h.domain_error;
    exact(e, ['code', 'path', 'details_encoding_error']);
    insist(
      typeof e.code === 'string' &&
        e.code.length > 0 &&
        (typeof e.path === 'string' || e.path === null),
    );
    const failed = e.details_encoding_error;
    insist(failed === null || failed === 'sdk.error_details_encoding_failed');
    const [bytes] = parts(data, offset, h, failed ? [] : ['source_details_json']);
    if (bytes) {
      const details = parseJson(bytes, 64);
      insist(object(details) && details.code === e.code && (details.path ?? null) === e.path);
    }
    const error: DomainFailureV1 = {
      layer: 'domain',
      operation: op,
      code: e.code,
      path: e.path,
      get sourceDetailsJson() {
        return bytes ? new Uint8Array(bytes) : null;
      },
      detailsEncodingError: failed,
    };
    return { ok: false, error };
  }
  exact(h, [...common, 'view']);
  insist(h.status === 'ok' && h.view === views[op]);
  const names =
    op === 'plan_story'
      ? ['result_json', 'proposal_response']
      : op === 'prepare_story_review'
        ? ['record_json', 'compiled_otio', 'bundle_json']
        : ['result_json'];
  const buffers = parts(data, offset, h, names);
  const first = buffers[0]!;
  const view = parseJson(first, 64);
  insist(checks[op](view));
  if (op === 'plan_story') {
    const proposal = buffers[1]!;
    insist(
      proposal.length === wrapper.length + first.length + 1 &&
        proposal.subarray(0, wrapper.length).equals(wrapper) &&
        proposal.subarray(wrapper.length, -1).equals(first) &&
        proposal.at(-1) === 125,
    );
    return {
      ok: true,
      value: {
        planning: view,
        get proposalResponse() {
          return new Uint8Array(proposal);
        },
      },
    };
  }
  if (op === 'prepare_story_review') {
    return {
      ok: true,
      value: {
        record: view,
        get recordJson() {
          return new Uint8Array(first);
        },
        get compiledOtio() {
          return new Uint8Array(buffers[1]!);
        },
        get bundleJson() {
          return new Uint8Array(buffers[2]!);
        },
      },
    };
  }
  return { ok: true, value: view };
}
export function permitsBrokenPipe(result: CallResultV1<unknown>): boolean {
  return !result.ok && result.error.layer === 'transport' && early.has(result.error.code);
}
