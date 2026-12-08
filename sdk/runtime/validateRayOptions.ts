import { RuntimeEntity } from './RuntimeEntity';
import type { RayOptions } from '../physics/RayOptions';
import { validateNames } from './validateCollisionLayers';

function describeOption(value: unknown): string {
  if (typeof value === 'string') return JSON.stringify(value);
  if (Array.isArray(value)) return `an array of ${value.length} values`;
  if (value !== null && typeof value === 'object') return 'an object';
  return String(value);
}

export function validateRayOptions(options: RayOptions, allowed: readonly string[]): void {
  const input: unknown = options;
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    throw new Error(
      `Physics.intersectRay options must be an object, such as {}. It got ${describeOption(input)}.`,
    );
  }
  validateNames(options.mask, 'Physics.intersectRay options.mask', allowed);
  if (options.exclude !== undefined) {
    const exclude: unknown = options.exclude;
    if (!Array.isArray(exclude)) {
      throw new Error(
        `Physics.intersectRay options.exclude must be a list of entities, such as []. It got ${describeOption(exclude)}.`,
      );
    }
    const entities: readonly unknown[] = exclude;
    for (const [index, entity] of entities.entries()) {
      if (!(entity instanceof RuntimeEntity)) {
        throw new Error(
          `Physics.intersectRay options.exclude[${index}] must be an entity, such as this.entity. It got ${describeOption(entity)}.`,
        );
      }
    }
  }
  if (options.includeSensors !== undefined && typeof options.includeSensors !== 'boolean') {
    throw new Error(
      `Physics.intersectRay options.includeSensors must be a boolean, such as true. It got ${describeOption(options.includeSensors)}.`,
    );
  }
}
