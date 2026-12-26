// SPDX-License-Identifier: MIT
// Headers and response views only. Never inspect a domain input, OTIO or bundle.
export function scalar(s: string): boolean {
  return !/[\uD800-\uDFFF]/u.test(s);
}
export function insist(value: unknown): asserts value {
  if (!value) throw new Error('invalid response');
}

// A reviver runs after JSON.parse has collapsed duplicates and rounded numbers.
// Validate the lexical form and decoded member names before accepting either.
export function parseJson(bytes: Uint8Array, maxDepth: number): unknown {
  const s = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes);
  let pos = 0;
  const ws = () => {
    while (pos < s.length && ' \r\n\t'.includes(s[pos]!)) pos++;
  };
  function string(): string {
    const start = pos;
    insist(s[pos++] === '"');
    while (pos < s.length) {
      const ch = s[pos++];
      if (ch === '\\') pos++;
      if (ch === '"') {
        const decoded: string = JSON.parse(s.slice(start, pos));
        insist(scalar(decoded));
        return decoded;
      }
    }
    throw new Error('unterminated string');
  }
  function value(depth: number): unknown {
    ws();
    const token = s[pos];
    if (token === '"') return string();
    if (token === '[' || token === '{') {
      insist(depth <= maxDepth);
      const object = token === '{';
      const end = object ? '}' : ']';
      const result: Record<string, unknown> = {};
      const items: unknown[] = [];
      pos++;
      ws();
      if (s[pos] !== end) {
        while (true) {
          if (object) {
            const key = string();
            insist(!Object.hasOwn(result, key));
            ws();
            insist(s[pos++] === ':');
            Object.defineProperty(result, key, {
              value: value(depth + 1),
              enumerable: true,
              writable: true,
              configurable: true,
            });
          } else items.push(value(depth + 1));
          ws();
          if (s[pos] !== ',') break;
          pos++;
          ws();
        }
      }
      insist(s[pos++] === end);
      return object ? result : items;
    }
    for (const [word, v] of keywords) {
      if (s.startsWith(word, pos)) {
        pos += word.length;
        return v;
      }
    }
    const start = pos;
    if (s[pos] === '-') pos++;
    const digits = pos;
    while (pos < s.length && s.charCodeAt(pos) >= 48 && s.charCodeAt(pos) <= 57) pos++;
    insist(pos > digits && pos - digits <= 16 && !(s[digits] === '0' && pos - digits !== 1));
    const n = Number(s.slice(start, pos));
    insist(Number.isSafeInteger(n) && !Object.is(n, -0));
    return n; // Dot, exponent, or any trailing token fails the enclosing delimiter.
  }
  const result = value(1);
  ws();
  insist(pos === s.length);
  return result;
}
const keywords = [
  ['true', true],
  ['false', false],
  ['null', null],
] as const;
