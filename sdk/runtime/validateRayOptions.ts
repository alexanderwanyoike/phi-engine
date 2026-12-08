import { RuntimeEntity } from './RuntimeEntity';
import type { RayOptions } from '../physics/RayOptions';
import { validateNames } from './validateCollisionLayers';

export function validateRayOptions(options: RayOptions, allowed: readonly string[]): void {
  const input: unknown = options;
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    throw new Error('Physics.intersectRay options must be an object, such as {}.');
  }
  validateNames(options.mask, 'Physics.intersectRay options.mask', allowed);
  if (options.exclude !== undefined) {
    const exclude: unknown = options.exclude;
    if (
      !Array.isArray(exclude) ||
      !exclude.every((entity: unknown) => entity instanceof RuntimeEntity)
    ) {
      throw new Error(
        'Physics.intersectRay options.exclude must be a list of entities, such as [].',
      );
    }
  }
  if (options.includeSensors !== undefined && typeof options.includeSensors !== 'boolean') {
    throw new Error('Physics.intersectRay options.includeSensors must be a boolean, such as true.');
  }
}
