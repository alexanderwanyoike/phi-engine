import { isPlainObject } from './isPlainObject';

/**
 * Gives a plain object with no top-level field that is undefined. A step that gives a field a new
 * name makes such a field, if the old save does not have it.
 */
export function withoutMissingFields(value: unknown): unknown {
  if (typeof value !== 'object' || value === null || !isPlainObject(value)) return value;
  return Object.fromEntries(
    Object.entries(value).filter(([, member]: [string, unknown]) => member !== undefined),
  );
}
