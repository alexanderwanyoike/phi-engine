import { Color } from '../math/Color';
import { Vector3 } from '../math/Vector3';
import type { EmitterPatch } from './EmitterPatch';

function snakeCase(key: string): string {
  return key.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
}

function wireValue(value: unknown): unknown {
  if (value instanceof Vector3) return [value.x, value.y, value.z];
  if (value instanceof Color) return value.toArray();
  if (Array.isArray(value)) return value.map(wireValue);
  if (value !== null && typeof value === 'object') {
    return Object.fromEntries(
      Object.entries(value).map(([key, field]) => [snakeCase(key), wireValue(field)]),
    );
  }
  return value;
}

/** The patch in the form of an effect file. */
export function wirePatch(patch: EmitterPatch): Record<string, unknown> {
  return wireValue(patch) as Record<string, unknown>;
}
