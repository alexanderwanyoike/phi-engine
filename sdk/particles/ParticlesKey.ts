import { particlesKey } from '../runtime/internal';

export interface ParticlesKey<E extends string> {
  readonly [particlesKey]: true;
  readonly effect: E;
}

/** @hidden */
export function isParticlesKey(value: unknown): value is ParticlesKey<string> {
  return (
    typeof value === 'object' &&
    value !== null &&
    (value as Partial<ParticlesKey<string>>)[particlesKey] === true
  );
}
