import type { RuntimeEntity } from './RuntimeEntity';
import type { WireDataKey } from './WireEntityUpdate';

/** Reads one part of the wire data into the entity. It throws when the SDK refuses the value. */
export type WirePart<W> = (entity: RuntimeEntity, wire: W) => void;

/**
 * A script can keep the object that `get(Type)` gave, so a change of values keeps the object and
 * only a new class or a removal gives a new one.
 */
export function keepHeldObject<T extends object | null>(
  current: T,
  next: T,
  copy: (target: NonNullable<T>, source: NonNullable<T>) => void,
): T {
  if (current === null || next === null || current.constructor !== next.constructor) return next;
  copy(current, next);
  return current;
}

/** Says what a refused part means for the scripts. */
export type DescribeRefusal = (entity: RuntimeEntity, key: WireDataKey, reason: string) => string;

/** The text for a tool change to an entity that the scripts have. */
const keptScriptValue: DescribeRefusal = (entity, key, reason) =>
  `Entity ${entity.id} keeps its script ${key}, because the value from another tool is not valid: ${reason}`;

/**
 * Gives the entity the parts of the keys from Rust. A part that the SDK refuses does not change,
 * and its error goes in `refused`, so one bad value does not stop the phases. A key with no part
 * here passes through. Returns the keys that the entity got.
 */
export function applyWireParts<W>(
  entity: RuntimeEntity,
  wire: W,
  keys: readonly WireDataKey[],
  parts: Partial<Record<WireDataKey, WirePart<W>>>,
  refused: string[],
  describe: DescribeRefusal = keptScriptValue,
): WireDataKey[] {
  const applied: WireDataKey[] = [];
  for (const key of keys) {
    try {
      parts[key]?.(entity, wire);
      applied.push(key);
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      refused.push(describe(entity, key, reason));
    }
  }
  return applied;
}
