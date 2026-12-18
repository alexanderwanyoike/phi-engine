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

/**
 * Gives the entity the parts of the keys from Rust. A part that the SDK refuses keeps the script
 * value, and its error goes in `refused`, so one bad tool value does not stop the phases. A key
 * with no part here passes through. Returns the keys that the entity got.
 */
export function applyWireParts<W>(
  entity: RuntimeEntity,
  wire: W,
  keys: readonly WireDataKey[],
  parts: Partial<Record<WireDataKey, WirePart<W>>>,
  refused: string[],
): WireDataKey[] {
  const applied: WireDataKey[] = [];
  for (const key of keys) {
    try {
      parts[key]?.(entity, wire);
      applied.push(key);
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      refused.push(
        `Entity ${entity.id} keeps its script ${key}, because the value from another tool is not valid: ${reason}`,
      );
    }
  }
  return applied;
}
