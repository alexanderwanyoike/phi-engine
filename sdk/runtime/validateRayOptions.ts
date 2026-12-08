import { RuntimeEntity } from './RuntimeEntity';
import type { RayOptions } from '../physics/RayOptions';
import { validateNames } from './validateCollisionLayers';

export function validateRayOptions(
  options: RayOptions,
  allowed: readonly string[],
  call = 'Physics.intersectRay',
): void {
  const input: unknown = options;
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    throw new Error(`${call} options must be an object, such as {}.`);
  }
  validateNames(options.mask, `${call} options.mask`, allowed);
  if (options.exclude !== undefined) {
    const exclude: unknown = options.exclude;
    if (
      !Array.isArray(exclude) ||
      !exclude.every((entity: unknown) => entity instanceof RuntimeEntity)
    ) {
      throw new Error(`${call} options.exclude must be a list of entities, such as [].`);
    }
  }
  if (options.includeSensors !== undefined && typeof options.includeSensors !== 'boolean') {
    throw new Error(`${call} options.includeSensors must be a boolean, such as true.`);
  }
}
