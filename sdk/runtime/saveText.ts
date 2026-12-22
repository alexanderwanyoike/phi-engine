import { describeOption } from './describeOption';

/** The parse of Rust stops at 128 levels, and the file has levels of its own. */
const MAX_LEVELS = 100;
/** The largest JSON text of one slot. Rust makes the same check. */
const MAX_BYTES = 1024 * 1024;

/** The largest number of bytes that one UTF-16 unit can have in UTF-8. */
const MAX_BYTES_OF_UNIT = 3;

const CUT_HINT = "Cut it with `Array.from(name).slice(0, 8).join('')`.";

/** With the `u` flag, a surrogate matches only when it is not in a pair. */
const HALF_CHARACTER = /[\uD800-\uDFFF]/u;
const HALF_AT_END = /[\uD800-\uDBFF]$/u;

function memberPath(path: string, key: string): string {
  if (!/^[A-Za-z_$][\w$]*$/.test(key)) return `${path}[${JSON.stringify(key)}]`;
  return path ? `${path}.${key}` : key;
}

function utf8Bytes(text: string): number {
  let bytes = 0;
  for (const character of text) {
    const code = character.codePointAt(0) ?? 0;
    if (code < 0x80) bytes += 1;
    else if (code < 0x800) bytes += 2;
    else if (code < 0x10000) bytes += 3;
    else bytes += 4;
  }
  return bytes;
}

/** Tells why JSON cannot keep a value that is not an object, or gives null if it can. */
function refusePlainValue(value: unknown): string | null {
  switch (typeof value) {
    case 'boolean':
      return null;
    case 'number':
      return Number.isFinite(value) ? null : `${value} is not JSON.`;
    case 'string':
      if (!HALF_CHARACTER.test(value)) return null;
      return HALF_AT_END.test(value)
        ? `It ends in the middle of a character. ${CUT_HINT}`
        : `It has half of a character. ${CUT_HINT}`;
    case 'undefined':
      return 'undefined is not JSON. Use null, or leave the field out.';
    case 'bigint':
      return `${value}n is not JSON. Use a number or a text.`;
    case 'symbol':
    case 'function':
    case 'object':
      return `A ${typeof value} is not JSON.`;
  }
}

function isPlainObject(value: object): boolean {
  const prototype: unknown = Object.getPrototypeOf(value);
  return prototype === Object.prototype || prototype === null;
}

function className(value: object): string {
  const { constructor } = value;
  return typeof constructor === 'function' && constructor.name ? constructor.name : 'class';
}

/** `parents` has the objects that contain the value. */
function checkValue(call: string, value: unknown, path: string, parents: readonly object[]): void {
  if (value === null) return;
  if (typeof value !== 'object') {
    const reason = refusePlainValue(value);
    if (reason !== null) throw new Error(`${call} ${path}. ${reason}`);
    return;
  }
  if (parents.includes(value)) {
    throw new Error(`${call} ${path}. It contains itself, and JSON cannot keep that.`);
  }
  if (parents.length === MAX_LEVELS) {
    throw new RangeError(`${call} ${path}. The data has more than ${MAX_LEVELS} levels.`);
  }
  const inside = [...parents, value];
  if (Array.isArray(value)) {
    // `forEach` skips a hole in the array, but JSON would keep it as null.
    for (let index = 0; index < value.length; index += 1) {
      checkValue(call, value[index], `${path}[${index}]`, inside);
    }
    return;
  }
  if (!isPlainObject(value)) {
    throw new Error(
      `${call} ${path || 'the data'}. It is a ${className(value)} object, and a save keeps only plain objects and arrays, such as { x: 1, y: 2 }.`,
    );
  }
  for (const [key, member] of Object.entries(value)) {
    const memberOf = memberPath(path, key);
    if (HALF_CHARACTER.test(key)) {
      throw new Error(`${call} the key ${memberOf}. It has half of a character. ${CUT_HINT}`);
    }
    checkValue(call, member, memberOf, inside);
  }
}

/**
 * Gives the JSON text of the data. Rust could not read a value that is not JSON at the next
 * start, so it is an error at the call. `call` starts each error text.
 */
export function saveText(call: string, value: unknown): string {
  if (value === null || typeof value !== 'object') {
    throw new TypeError(
      `${call} ${describeOption(value)}. It needs an object, such as { level: 1 }.`,
    );
  }
  checkValue(call, value, '', []);
  const text = JSON.stringify(value);
  if (text.length * MAX_BYTES_OF_UNIT > MAX_BYTES) {
    const bytes = utf8Bytes(text);
    if (bytes > MAX_BYTES) {
      throw new RangeError(
        `${call} ${bytes} bytes of JSON. A slot has at most ${MAX_BYTES} bytes.`,
      );
    }
  }
  return text;
}
